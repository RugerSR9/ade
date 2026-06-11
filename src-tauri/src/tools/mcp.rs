//! MCP client manager. Connects to configured MCP servers over stdio or
//! streamable HTTP using the official `rmcp` SDK, and exposes their tools.

use crate::error::{AppError, AppResult};
use crate::model::{McpServerConfig, ToolDescriptor};
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::{StreamableHttpClientTransport, TokioChildProcess};
use rmcp::ServiceExt;
use serde_json::Value;
use std::collections::HashMap;
use tokio::sync::RwLock;

type Client = RunningService<RoleClient, ()>;

#[derive(Default)]
pub struct McpManager {
    clients: RwLock<HashMap<String, Client>>,
    // server_id -> tool names (cache for routing)
    routing: RwLock<HashMap<String, String>>, // tool_name -> server_id
}

impl McpManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Connect a server. Idempotent: reconnects if already connected.
    pub async fn connect(&self, cfg: &McpServerConfig) -> AppResult<()> {
        self.disconnect(&cfg.id).await;

        let client: Client = match cfg.transport.as_str() {
            "stdio" => {
                let cmd = cfg
                    .command
                    .clone()
                    .ok_or_else(|| AppError::Config("stdio MCP server needs a command".into()))?;
                let mut command = tokio::process::Command::new(cmd);
                if let Some(args) = &cfg.args {
                    command.args(args);
                }
                let transport = TokioChildProcess::new(command)
                    .map_err(|e| AppError::Tool(format!("mcp spawn: {e}")))?;
                ()
                    .serve(transport)
                    .await
                    .map_err(|e| AppError::Tool(format!("mcp connect: {e}")))?
            }
            "http" => {
                let url = cfg
                    .url
                    .clone()
                    .ok_or_else(|| AppError::Config("http MCP server needs a url".into()))?;
                let transport = StreamableHttpClientTransport::from_uri(url);
                ()
                    .serve(transport)
                    .await
                    .map_err(|e| AppError::Tool(format!("mcp connect: {e}")))?
            }
            other => return Err(AppError::Config(format!("unknown transport: {other}"))),
        };

        // Cache tool routing.
        if let Ok(tools) = client.list_all_tools().await {
            let mut routing = self.routing.write().await;
            for t in tools {
                routing.insert(t.name.to_string(), cfg.id.clone());
            }
        }

        self.clients.write().await.insert(cfg.id.clone(), client);
        Ok(())
    }

    pub async fn disconnect(&self, server_id: &str) {
        if let Some(client) = self.clients.write().await.remove(server_id) {
            let _ = client.cancel().await;
        }
        self.routing
            .write()
            .await
            .retain(|_, sid| sid != server_id);
    }

    /// List all tools across connected servers.
    pub async fn list_tools(&self) -> Vec<ToolDescriptor> {
        let mut out = Vec::new();
        let clients = self.clients.read().await;
        for (server_id, client) in clients.iter() {
            if let Ok(tools) = client.list_all_tools().await {
                for t in tools {
                    out.push(ToolDescriptor {
                        name: t.name.to_string(),
                        description: t
                            .description
                            .as_ref()
                            .map(|d| d.to_string())
                            .unwrap_or_default(),
                        source: "mcp".into(),
                        server_id: Some(server_id.clone()),
                        dangerous: true, // MCP tools require approval by default
                    });
                }
            }
        }
        out
    }

    pub async fn has_tool(&self, name: &str) -> bool {
        self.routing.read().await.contains_key(name)
    }

    /// (name, description, input_schema) for every connected MCP tool.
    pub async fn specs(&self) -> Vec<(String, String, Value)> {
        let mut out = Vec::new();
        let clients = self.clients.read().await;
        for client in clients.values() {
            if let Ok(tools) = client.list_all_tools().await {
                for t in tools {
                    let schema = serde_json::to_value(&*t.input_schema)
                        .unwrap_or_else(|_| serde_json::json!({ "type": "object" }));
                    out.push((
                        t.name.to_string(),
                        t.description.as_ref().map(|d| d.to_string()).unwrap_or_default(),
                        schema,
                    ));
                }
            }
        }
        out
    }

    /// Invoke an MCP tool by name, routing to the owning server.
    pub async fn call(&self, name: &str, args: &Value) -> AppResult<String> {
        let server_id = self
            .routing
            .read()
            .await
            .get(name)
            .cloned()
            .ok_or_else(|| AppError::Tool(format!("no MCP server provides tool {name}")))?;

        let clients = self.clients.read().await;
        let client = clients
            .get(&server_id)
            .ok_or_else(|| AppError::Tool(format!("MCP server {server_id} not connected")))?;

        let arguments = match args {
            Value::Object(map) => Some(map.clone()),
            Value::Null => None,
            other => {
                let mut m = serde_json::Map::new();
                m.insert("input".into(), other.clone());
                Some(m)
            }
        };

        let mut params = CallToolRequestParams::new(name.to_string());
        params.arguments = arguments;
        let result = client
            .call_tool(params)
            .await
            .map_err(|e| AppError::Tool(format!("mcp call: {e}")))?;

        // Serialize content blocks to text for the model.
        let text = serde_json::to_string(&result.content)
            .unwrap_or_else(|_| "<unserializable tool result>".into());
        if result.is_error.unwrap_or(false) {
            Err(AppError::Tool(text))
        } else {
            Ok(text)
        }
    }
}

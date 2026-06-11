//! Tool layer: built-in workspace-scoped tools plus MCP tools, unified behind
//! a registry with per-agent permission gating.

pub mod builtin;
pub mod mcp;
pub mod permissions;

use crate::db::Db;
use crate::emitter::Emitter;
use crate::error::{AppError, AppResult};
use crate::model::ToolDescriptor;
use crate::providers::ToolSpec;
use crate::workspace::Workspace;
use mcp::McpManager;
use permissions::PermissionManager;
use serde_json::Value;

pub struct Tools {
    pub mcp: McpManager,
    pub permissions: PermissionManager,
}

impl Tools {
    pub fn new() -> Self {
        Self {
            mcp: McpManager::new(),
            permissions: PermissionManager::new(),
        }
    }

    /// All tool descriptors (built-in + connected MCP servers).
    pub async fn descriptors(&self) -> Vec<ToolDescriptor> {
        let mut out = builtin::descriptors();
        out.extend(self.mcp.list_tools().await);
        out
    }

    /// Build provider tool specs for the subset of tools an agent may use.
    /// An empty `allowed` list means "all available tools".
    pub async fn specs_for(&self, allowed: &[String]) -> Vec<ToolSpec> {
        let allow_all = allowed.is_empty();
        let mut specs = Vec::new();

        for d in builtin::descriptors() {
            if allow_all || allowed.contains(&d.name) {
                specs.push(ToolSpec {
                    name: d.name.clone(),
                    description: d.description.clone(),
                    schema: builtin::schema(&d.name),
                });
            }
        }

        for (name, description, schema) in self.mcp.specs().await {
            if allow_all || allowed.contains(&name) {
                specs.push(ToolSpec {
                    name,
                    description,
                    schema,
                });
            }
        }

        specs
    }

    /// Execute a tool by name with permission gating. Returns the textual result.
    #[allow(clippy::too_many_arguments)]
    pub async fn execute(
        &self,
        workspace: &Workspace,
        db: &Db,
        emitter: &Emitter,
        session_id: &str,
        scope: Option<&str>,
        name: &str,
        args_json: &str,
    ) -> AppResult<String> {
        let args: Value = serde_json::from_str(args_json).unwrap_or(Value::Null);

        let dangerous = if builtin::is_builtin(name) {
            builtin::is_dangerous(name)
        } else {
            true // MCP tools require approval by default
        };

        if dangerous {
            let rationale = format!("Agent wants to run '{name}'.");
            let approved = self
                .permissions
                .request(emitter, db, session_id, name, args_json, &rationale)
                .await?;
            if !approved {
                return Err(AppError::PermissionDenied(name.to_string()));
            }
        }

        if builtin::is_builtin(name) {
            builtin::execute(workspace, scope, name, &args).await
        } else if self.mcp.has_tool(name).await {
            self.mcp.call(name, &args).await
        } else {
            Err(AppError::Tool(format!("unknown tool: {name}")))
        }
    }
}

impl Default for Tools {
    fn default() -> Self {
        Self::new()
    }
}

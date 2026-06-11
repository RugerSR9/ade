//! Provider adapter layer. A unified `Provider` trait abstracts Anthropic,
//! OpenAI, and xAI today, with a CLI/SDK adapter seam for the hybrid future.

pub mod anthropic;
pub mod catalog;
pub mod cli_adapter;
pub mod openai;

use crate::error::AppResult;
use crate::model::{ModelInfo, ProviderInfo, ProviderKind};
use crate::secrets;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

// Re-exported so provider submodules can pull them in via `use super::*`.
pub use async_trait::async_trait;
pub use tokio::sync::mpsc;

/// A normalized chat message passed to providers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String, // system | user | assistant | tool
    pub content: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ProviderToolCall>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// A tool advertised to the model.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub schema: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub model: String,
    pub system: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub tools: Vec<ToolSpec>,
    pub max_tokens: u32,
    pub temperature: f32,
}

/// Streamed output from a provider.
#[derive(Debug, Clone)]
pub enum StreamChunk {
    Text(String),
    ToolCall(ProviderToolCall),
    Usage { input: u32, output: u32 },
    Done,
}

#[async_trait]
pub trait Provider: Send + Sync {
    fn kind(&self) -> ProviderKind;
    fn label(&self) -> &str;
    fn models(&self) -> Vec<ModelInfo>;

    /// Stream a completion. Chunks are pushed to `sink` as they arrive.
    async fn stream(
        &self,
        api_key: &str,
        req: ChatRequest,
        sink: mpsc::Sender<StreamChunk>,
    ) -> AppResult<()>;
}

/// Registry of all available providers.
pub struct ProviderRegistry {
    providers: HashMap<ProviderKind, Arc<dyn Provider>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        let mut providers: HashMap<ProviderKind, Arc<dyn Provider>> = HashMap::new();
        providers.insert(
            ProviderKind::Anthropic,
            Arc::new(anthropic::Anthropic::new()),
        );
        providers.insert(ProviderKind::Openai, Arc::new(openai::OpenAi::openai()));
        providers.insert(ProviderKind::Xai, Arc::new(openai::OpenAi::xai()));
        providers.insert(ProviderKind::Cli, Arc::new(cli_adapter::CliAdapter::new()));
        Self { providers }
    }

    pub fn get(&self, kind: ProviderKind) -> Option<Arc<dyn Provider>> {
        self.providers.get(&kind).cloned()
    }

    pub fn models(&self, kind: ProviderKind) -> Vec<ModelInfo> {
        self.providers
            .get(&kind)
            .map(|p| p.models())
            .unwrap_or_default()
    }

    pub fn info(&self) -> Vec<ProviderInfo> {
        let order = [
            ProviderKind::Anthropic,
            ProviderKind::Openai,
            ProviderKind::Xai,
            ProviderKind::Cli,
        ];
        order
            .iter()
            .filter_map(|k| self.providers.get(k))
            .map(|p| ProviderInfo {
                kind: p.kind(),
                label: p.label().to_string(),
                models: p.models(),
                configured: p.kind() == ProviderKind::Cli
                    || secrets::has_secret(&secrets::provider_key_account(p.kind().as_str())),
            })
            .collect()
    }

    /// Look up the cost of a model run in USD.
    pub fn cost(&self, kind: ProviderKind, model: &str, tokens_in: u32, tokens_out: u32) -> f64 {
        let Some(info) = self
            .models(kind)
            .into_iter()
            .find(|m| m.id == model)
        else {
            return 0.0;
        };
        (tokens_in as f64 / 1_000_000.0) * info.input_cost_per_mtok
            + (tokens_out as f64 / 1_000_000.0) * info.output_cost_per_mtok
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Send an HTTP request, retrying on transient failures (429 / 5xx) with
/// exponential backoff. Returns the first success or the last response.
pub(crate) async fn send_with_retry(
    builder: reqwest::RequestBuilder,
) -> AppResult<reqwest::Response> {
    use crate::error::AppError;

    const MAX_ATTEMPTS: u32 = 3;
    let mut attempt = 0;
    loop {
        attempt += 1;
        let req = builder
            .try_clone()
            .ok_or_else(|| AppError::Provider("request not retryable".into()))?;
        match req.send().await {
            Ok(resp) => {
                let status = resp.status();
                let transient = status.as_u16() == 429 || status.is_server_error();
                if transient && attempt < MAX_ATTEMPTS {
                    let delay = 400u64 * 2u64.pow(attempt - 1);
                    tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                    continue;
                }
                return Ok(resp);
            }
            Err(e) => {
                if attempt < MAX_ATTEMPTS && (e.is_timeout() || e.is_connect()) {
                    let delay = 400u64 * 2u64.pow(attempt - 1);
                    tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                    continue;
                }
                return Err(e.into());
            }
        }
    }
}

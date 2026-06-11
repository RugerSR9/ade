//! Hybrid seam: an adapter that fronts external agentic CLIs/SDKs
//! (e.g. Claude Code, Codex, Cursor SDK) behind the same `Provider` trait.
//!
//! This is the extension point for the "hybrid" integration model. A concrete
//! implementation spawns the target CLI as a child process, streams its
//! stdout, and maps the CLI's event protocol onto `StreamChunk`s. It is left
//! as a configurable stub so the rest of the system treats agentic CLIs
//! identically to raw provider APIs.

use super::*;
use crate::error::AppResult;
use crate::model::{ModelInfo, ProviderKind};

pub struct CliAdapter;

impl CliAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Provider for CliAdapter {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Cli
    }
    fn label(&self) -> &str {
        "Agentic CLI / SDK (hybrid)"
    }
    fn models(&self) -> Vec<ModelInfo> {
        vec![ModelInfo {
            id: "cli-default".into(),
            label: "Configured CLI agent".into(),
            context_window: 0,
            input_cost_per_mtok: 0.0,
            output_cost_per_mtok: 0.0,
            supports_tools: true,
        }]
    }

    async fn stream(
        &self,
        _api_key: &str,
        _req: ChatRequest,
        sink: mpsc::Sender<StreamChunk>,
    ) -> AppResult<()> {
        // Placeholder for the child-process bridge. A real implementation would:
        //   1. Spawn the configured CLI (command + args) in the workspace.
        //   2. Feed the request via stdin / a session protocol.
        //   3. Parse streamed stdout events into Text / ToolCall / Usage chunks.
        let _ = sink
            .send(StreamChunk::Text(
                "The agentic CLI adapter is not yet configured. Configure a CLI \
                 command in Settings to route this agent through an external agent."
                    .into(),
            ))
            .await;
        let _ = sink.send(StreamChunk::Done).await;
        Ok(())
    }
}

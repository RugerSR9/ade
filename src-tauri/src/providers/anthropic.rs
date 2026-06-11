//! Anthropic Messages API streaming adapter.

use super::*;
use crate::error::{AppError, AppResult};
use crate::model::{ModelInfo, ProviderKind};
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use serde_json::{json, Value};

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const API_VERSION: &str = "2023-06-01";

pub struct Anthropic {
    client: reqwest::Client,
}

impl Anthropic {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl Provider for Anthropic {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Anthropic
    }
    fn label(&self) -> &str {
        "Claude (Anthropic)"
    }
    fn models(&self) -> Vec<ModelInfo> {
        catalog::anthropic_models()
    }

    async fn stream(
        &self,
        api_key: &str,
        req: ChatRequest,
        sink: mpsc::Sender<StreamChunk>,
    ) -> AppResult<()> {
        let body = build_body(&req);

        let builder = self
            .client
            .post(API_URL)
            .header("x-api-key", api_key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .json(&body);
        let resp = super::send_with_retry(builder).await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Provider(format!("anthropic {status}: {text}")));
        }

        let mut stream = resp.bytes_stream().eventsource();

        // Accumulators for the in-flight tool_use block.
        let mut tool_id = String::new();
        let mut tool_name = String::new();
        let mut tool_args = String::new();
        let mut in_tool = false;
        let mut input_tokens = 0u32;

        while let Some(event) = stream.next().await {
            let event = event.map_err(|e| AppError::Provider(e.to_string()))?;
            let data: Value = match serde_json::from_str(&event.data) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let etype = data.get("type").and_then(|v| v.as_str()).unwrap_or("");
            match etype {
                "message_start" => {
                    if let Some(u) = data.pointer("/message/usage/input_tokens").and_then(|v| v.as_u64()) {
                        input_tokens = u as u32;
                    }
                }
                "content_block_start" => {
                    let block = data.get("content_block");
                    if block.and_then(|b| b.get("type")).and_then(|v| v.as_str()) == Some("tool_use") {
                        in_tool = true;
                        tool_id = block
                            .and_then(|b| b.get("id"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        tool_name = block
                            .and_then(|b| b.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        tool_args.clear();
                    }
                }
                "content_block_delta" => {
                    let delta = data.get("delta");
                    match delta.and_then(|d| d.get("type")).and_then(|v| v.as_str()) {
                        Some("text_delta") => {
                            if let Some(t) = delta.and_then(|d| d.get("text")).and_then(|v| v.as_str()) {
                                let _ = sink.send(StreamChunk::Text(t.to_string())).await;
                            }
                        }
                        Some("input_json_delta") => {
                            if let Some(p) = delta.and_then(|d| d.get("partial_json")).and_then(|v| v.as_str()) {
                                tool_args.push_str(p);
                            }
                        }
                        _ => {}
                    }
                }
                "content_block_stop" => {
                    if in_tool {
                        let _ = sink
                            .send(StreamChunk::ToolCall(ProviderToolCall {
                                id: tool_id.clone(),
                                name: tool_name.clone(),
                                arguments: if tool_args.is_empty() {
                                    "{}".into()
                                } else {
                                    tool_args.clone()
                                },
                            }))
                            .await;
                        in_tool = false;
                    }
                }
                "message_delta" => {
                    if let Some(out) = data.pointer("/usage/output_tokens").and_then(|v| v.as_u64()) {
                        let _ = sink
                            .send(StreamChunk::Usage {
                                input: input_tokens,
                                output: out as u32,
                            })
                            .await;
                    }
                }
                "message_stop" => {
                    let _ = sink.send(StreamChunk::Done).await;
                    break;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn build_body(req: &ChatRequest) -> Value {
    let mut messages: Vec<Value> = Vec::new();
    for m in &req.messages {
        match m.role.as_str() {
            "system" => {} // handled separately
            "tool" => {
                messages.push(json!({
                    "role": "user",
                    "content": [{
                        "type": "tool_result",
                        "tool_use_id": m.tool_call_id.clone().unwrap_or_default(),
                        "content": m.content,
                    }]
                }));
            }
            "assistant" if !m.tool_calls.is_empty() => {
                let mut blocks: Vec<Value> = Vec::new();
                if !m.content.is_empty() {
                    blocks.push(json!({ "type": "text", "text": m.content }));
                }
                for tc in &m.tool_calls {
                    let input: Value =
                        serde_json::from_str(&tc.arguments).unwrap_or(json!({}));
                    blocks.push(json!({
                        "type": "tool_use",
                        "id": tc.id,
                        "name": tc.name,
                        "input": input,
                    }));
                }
                messages.push(json!({ "role": "assistant", "content": blocks }));
            }
            role => {
                messages.push(json!({ "role": role, "content": m.content }));
            }
        }
    }

    let mut body = json!({
        "model": req.model,
        "max_tokens": req.max_tokens,
        "temperature": req.temperature,
        "stream": true,
        "messages": messages,
    });

    if let Some(sys) = &req.system {
        body["system"] = json!(sys);
    }
    if !req.tools.is_empty() {
        let tools: Vec<Value> = req
            .tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.schema,
                })
            })
            .collect();
        body["tools"] = json!(tools);
    }
    body
}

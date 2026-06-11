//! OpenAI-compatible Chat Completions streaming adapter.
//! Used for both OpenAI (ChatGPT) and xAI (Grok), which share the API shape.

use super::*;
use crate::error::{AppError, AppResult};
use crate::model::{ModelInfo, ProviderKind};
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub struct OpenAi {
    client: reqwest::Client,
    kind: ProviderKind,
    label: &'static str,
    base_url: &'static str,
}

impl OpenAi {
    pub fn openai() -> Self {
        Self {
            client: reqwest::Client::new(),
            kind: ProviderKind::Openai,
            label: "ChatGPT (OpenAI)",
            base_url: "https://api.openai.com/v1",
        }
    }

    pub fn xai() -> Self {
        Self {
            client: reqwest::Client::new(),
            kind: ProviderKind::Xai,
            label: "Grok (xAI)",
            base_url: "https://api.x.ai/v1",
        }
    }
}

#[async_trait]
impl Provider for OpenAi {
    fn kind(&self) -> ProviderKind {
        self.kind
    }
    fn label(&self) -> &str {
        self.label
    }
    fn models(&self) -> Vec<ModelInfo> {
        match self.kind {
            ProviderKind::Xai => catalog::xai_models(),
            _ => catalog::openai_models(),
        }
    }

    async fn stream(
        &self,
        api_key: &str,
        req: ChatRequest,
        sink: mpsc::Sender<StreamChunk>,
    ) -> AppResult<()> {
        let body = build_body(&req);
        let url = format!("{}/chat/completions", self.base_url);

        let builder = self.client.post(&url).bearer_auth(api_key).json(&body);
        let resp = super::send_with_retry(builder).await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Provider(format!("{} {status}: {text}", self.label)));
        }

        let mut stream = resp.bytes_stream().eventsource();
        // index -> (id, name, arguments)
        let mut tools: BTreeMap<u64, (String, String, String)> = BTreeMap::new();

        while let Some(event) = stream.next().await {
            let event = event.map_err(|e| AppError::Provider(e.to_string()))?;
            if event.data.trim() == "[DONE]" {
                flush_tools(&mut tools, &sink).await;
                let _ = sink.send(StreamChunk::Done).await;
                break;
            }
            let data: Value = match serde_json::from_str(&event.data) {
                Ok(v) => v,
                Err(_) => continue,
            };

            if let Some(usage) = data.get("usage").filter(|u| !u.is_null()) {
                let input = usage.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                let output = usage
                    .get("completion_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                let _ = sink.send(StreamChunk::Usage { input, output }).await;
            }

            let Some(delta) = data.pointer("/choices/0/delta") else {
                continue;
            };

            if let Some(content) = delta.get("content").and_then(|v| v.as_str()) {
                if !content.is_empty() {
                    let _ = sink.send(StreamChunk::Text(content.to_string())).await;
                }
            }

            if let Some(calls) = delta.get("tool_calls").and_then(|v| v.as_array()) {
                for call in calls {
                    let idx = call.get("index").and_then(|v| v.as_u64()).unwrap_or(0);
                    let entry = tools.entry(idx).or_default();
                    if let Some(id) = call.get("id").and_then(|v| v.as_str()) {
                        entry.0 = id.to_string();
                    }
                    if let Some(name) = call.pointer("/function/name").and_then(|v| v.as_str()) {
                        entry.1 = name.to_string();
                    }
                    if let Some(args) = call.pointer("/function/arguments").and_then(|v| v.as_str()) {
                        entry.2.push_str(args);
                    }
                }
            }
        }
        Ok(())
    }
}

async fn flush_tools(
    tools: &mut BTreeMap<u64, (String, String, String)>,
    sink: &mpsc::Sender<StreamChunk>,
) {
    for (_, (id, name, args)) in std::mem::take(tools) {
        if name.is_empty() {
            continue;
        }
        let _ = sink
            .send(StreamChunk::ToolCall(ProviderToolCall {
                id,
                name,
                arguments: if args.is_empty() { "{}".into() } else { args },
            }))
            .await;
    }
}

fn build_body(req: &ChatRequest) -> Value {
    let mut messages: Vec<Value> = Vec::new();
    if let Some(sys) = &req.system {
        messages.push(json!({ "role": "system", "content": sys }));
    }
    for m in &req.messages {
        match m.role.as_str() {
            "tool" => messages.push(json!({
                "role": "tool",
                "tool_call_id": m.tool_call_id.clone().unwrap_or_default(),
                "content": m.content,
            })),
            "assistant" if !m.tool_calls.is_empty() => {
                let calls: Vec<Value> = m
                    .tool_calls
                    .iter()
                    .map(|tc| {
                        json!({
                            "id": tc.id,
                            "type": "function",
                            "function": { "name": tc.name, "arguments": tc.arguments },
                        })
                    })
                    .collect();
                messages.push(json!({
                    "role": "assistant",
                    "content": m.content,
                    "tool_calls": calls,
                }));
            }
            "system" => {} // already emitted
            role => messages.push(json!({ "role": role, "content": m.content })),
        }
    }

    let mut body = json!({
        "model": req.model,
        "messages": messages,
        "stream": true,
        "stream_options": { "include_usage": true },
        "max_tokens": req.max_tokens,
        "temperature": req.temperature,
    });

    if !req.tools.is_empty() {
        let tools: Vec<Value> = req
            .tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.schema,
                    }
                })
            })
            .collect();
        body["tools"] = json!(tools);
    }
    body
}

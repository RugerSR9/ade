//! Agent runtime. Each turn streams from a provider, runs any tool calls in a
//! loop, persists messages, and emits live events to the UI. Turns run on their
//! own tokio task so many agents execute in parallel.

use crate::cancel::CancelToken;
use crate::error::{AppError, AppResult};
use crate::model::*;
use crate::providers::{ChatMessage, ChatRequest, ProviderToolCall, StreamChunk};
use crate::secrets;
use crate::state::Ctx;
use std::sync::Arc;
use tokio::sync::mpsc;

const MAX_TOOL_ITERATIONS: usize = 8;
const MAX_TOKENS: u32 = 4096;

/// Spawn a user-initiated turn (fire and forget). Registers a cancel token.
pub fn spawn_turn(ctx: Ctx, session_id: String) {
    let cancel = CancelToken::new();
    ctx.running
        .lock()
        .insert(session_id.clone(), cancel.clone());
    tokio::spawn(async move {
        let result = run_turn(ctx.clone(), &session_id, cancel).await;
        if let Err(e) = result {
            ctx.emitter.agent_error(&session_id, &e.to_string());
            if let Ok(mut s) = ctx.get_session(&session_id).await {
                s.status = AgentStatus::Error;
                let _ = ctx.save_session(&s).await;
            }
        }
        ctx.running.lock().remove(&session_id);
    });
}

/// Run a single agent turn to completion and return the final assistant text.
pub async fn run_turn(ctx: Ctx, session_id: &str, cancel: CancelToken) -> AppResult<String> {
    let mut session = ctx.get_session(session_id).await?;
    let provider = ctx
        .providers
        .get(session.provider)
        .ok_or_else(|| AppError::Provider("unknown provider".into()))?;

    let api_key = if session.provider == ProviderKind::Cli {
        String::new()
    } else {
        secrets::get_secret(&secrets::provider_key_account(session.provider.as_str()))?
            .ok_or_else(|| AppError::MissingApiKey(session.provider.as_str().to_string()))?
    };

    let workspace = ctx.require_workspace().await?;
    let mut final_text = String::new();

    for _ in 0..MAX_TOOL_ITERATIONS {
        if cancel.is_cancelled() {
            session.status = AgentStatus::Cancelled;
            ctx.save_session(&session).await?;
            ctx.emitter.agent_status(session_id, AgentStatus::Cancelled);
            return Ok(final_text);
        }

        // Build the request from persisted history.
        let history = ctx.db.get_messages(session_id).await?;
        let messages = history_to_messages(&history);
        let tools = ctx.tools.specs_for(&session.allowed_tools).await;

        let req = ChatRequest {
            model: session.model.clone(),
            system: session.system_prompt.clone(),
            messages,
            tools,
            max_tokens: MAX_TOKENS,
            temperature: 0.7,
        };

        session.status = AgentStatus::Streaming;
        ctx.emitter.agent_status(session_id, AgentStatus::Streaming);

        // Stream the assistant response.
        let (tx, mut rx) = mpsc::channel::<StreamChunk>(64);
        let provider2 = Arc::clone(&provider);
        let key2 = api_key.clone();
        let stream_handle = tokio::spawn(async move { provider2.stream(&key2, req, tx).await });

        let assistant = Message::new(session_id, Role::Assistant, "");
        let mut content = String::new();
        let mut tool_calls: Vec<ProviderToolCall> = Vec::new();
        let mut tokens_in = 0u32;
        let mut tokens_out = 0u32;

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    break;
                }
                chunk = rx.recv() => {
                    let Some(chunk) = chunk else { break; };
                    match chunk {
                        StreamChunk::Text(t) => {
                            content.push_str(&t);
                            ctx.emitter.agent_delta(session_id, &assistant.id, &t);
                        }
                        StreamChunk::ToolCall(tc) => tool_calls.push(tc),
                        StreamChunk::Usage { input, output } => {
                            tokens_in = input;
                            tokens_out = output;
                        }
                        StreamChunk::Done => {}
                    }
                }
            }
        }

        // Surface streaming errors from the provider task.
        match stream_handle.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e),
            Err(e) => return Err(AppError::Other(format!("stream task: {e}"))),
        }

        // Persist the assistant message.
        let mut assistant_msg = assistant;
        assistant_msg.content = content.clone();
        if !tool_calls.is_empty() {
            assistant_msg.tool_calls = Some(
                tool_calls
                    .iter()
                    .map(|tc| ToolCall {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        arguments: tc.arguments.clone(),
                    })
                    .collect(),
            );
        }
        assistant_msg.tokens_out = Some(tokens_out);
        ctx.db.insert_message(&assistant_msg).await?;
        ctx.emitter.agent_message(session_id, &assistant_msg);
        final_text = content;

        // Update usage + cost.
        session.tokens_in += tokens_in;
        session.tokens_out += tokens_out;
        session.cost_usd += ctx.providers.cost(
            session.provider,
            &session.model,
            tokens_in,
            tokens_out,
        );
        ctx.save_session(&session).await?;
        ctx.emitter
            .agent_usage(session_id, session.tokens_in, session.tokens_out, session.cost_usd);

        if tool_calls.is_empty() || cancel.is_cancelled() {
            break;
        }

        // Execute tool calls and append results, then loop for the model's reply.
        session.status = AgentStatus::ToolCall;
        ctx.emitter.agent_status(session_id, AgentStatus::ToolCall);

        for tc in &tool_calls {
            let call = ToolCall {
                id: tc.id.clone(),
                name: tc.name.clone(),
                arguments: tc.arguments.clone(),
            };
            ctx.emitter.agent_tool_call(session_id, &call);

            let result = ctx
                .tools
                .execute(
                    &workspace,
                    &ctx.db,
                    &ctx.emitter,
                    session_id,
                    session.workspace_scope.as_deref(),
                    &tc.name,
                    &tc.arguments,
                )
                .await;

            let (text, is_error) = match result {
                Ok(t) => (t, false),
                Err(e) => (e.to_string(), true),
            };
            ctx.emitter
                .agent_tool_result(session_id, &tc.id, &text, is_error);

            let mut tool_msg = Message::new(session_id, Role::Tool, text);
            tool_msg.tool_call_id = Some(tc.id.clone());
            ctx.db.insert_message(&tool_msg).await?;
        }
    }

    session.status = AgentStatus::Done;
    ctx.save_session(&session).await?;
    ctx.emitter.agent_status(session_id, AgentStatus::Done);
    Ok(final_text)
}

/// One-shot, non-persisted completion that collects streamed text. Used by the
/// King for planning and final aggregation.
pub async fn complete_text(
    ctx: &Ctx,
    provider: ProviderKind,
    model: &str,
    system: Option<String>,
    user: &str,
) -> AppResult<String> {
    let p = ctx
        .providers
        .get(provider)
        .ok_or_else(|| AppError::Provider("unknown provider".into()))?;
    let api_key = if provider == ProviderKind::Cli {
        String::new()
    } else {
        secrets::get_secret(&secrets::provider_key_account(provider.as_str()))?
            .ok_or_else(|| AppError::MissingApiKey(provider.as_str().to_string()))?
    };

    let req = ChatRequest {
        model: model.to_string(),
        system,
        messages: vec![ChatMessage {
            role: "user".into(),
            content: user.to_string(),
            tool_calls: vec![],
            tool_call_id: None,
        }],
        tools: vec![],
        max_tokens: MAX_TOKENS,
        temperature: 0.3,
    };

    let (tx, mut rx) = mpsc::channel::<StreamChunk>(64);
    let handle = tokio::spawn(async move { p.stream(&api_key, req, tx).await });

    let mut out = String::new();
    while let Some(chunk) = rx.recv().await {
        if let StreamChunk::Text(t) = chunk {
            out.push_str(&t);
        }
    }
    match handle.await {
        Ok(Ok(())) => Ok(out),
        Ok(Err(e)) => Err(e),
        Err(e) => Err(AppError::Other(format!("completion task: {e}"))),
    }
}

fn history_to_messages(history: &[Message]) -> Vec<ChatMessage> {
    history
        .iter()
        .filter(|m| m.role != Role::System)
        .map(|m| ChatMessage {
            role: m.role.as_str().to_string(),
            content: m.content.clone(),
            tool_calls: m
                .tool_calls
                .as_ref()
                .map(|tcs| {
                    tcs.iter()
                        .map(|tc| ProviderToolCall {
                            id: tc.id.clone(),
                            name: tc.name.clone(),
                            arguments: tc.arguments.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            tool_call_id: m.tool_call_id.clone(),
        })
        .collect()
}

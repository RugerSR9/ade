//! Typed wrapper around Tauri's event system for streaming backend -> UI updates.

use crate::model::*;
use serde::Serialize;
use serde_json::json;
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter as _};

#[derive(Default)]
pub struct Emitter {
    handle: OnceLock<AppHandle>,
}

impl Emitter {
    pub fn new() -> Self {
        Self {
            handle: OnceLock::new(),
        }
    }

    pub fn set_handle(&self, handle: AppHandle) {
        let _ = self.handle.set(handle);
    }

    fn emit<S: Serialize + Clone>(&self, event: &str, payload: S) {
        if let Some(h) = self.handle.get() {
            let _ = h.emit(event, payload);
        }
    }

    // ---- Agent events (tagged unions matching AgentEvent in types.ts) ----

    pub fn agent_status(&self, session_id: &str, status: AgentStatus) {
        self.emit(
            "agent://event",
            json!({ "type": "status", "sessionId": session_id, "status": status.as_str() }),
        );
    }

    pub fn agent_delta(&self, session_id: &str, message_id: &str, text: &str) {
        self.emit(
            "agent://event",
            json!({ "type": "delta", "sessionId": session_id, "messageId": message_id, "text": text }),
        );
    }

    pub fn agent_message(&self, session_id: &str, message: &Message) {
        self.emit(
            "agent://event",
            json!({ "type": "message", "sessionId": session_id, "message": message }),
        );
    }

    pub fn agent_tool_call(&self, session_id: &str, call: &ToolCall) {
        self.emit(
            "agent://event",
            json!({ "type": "tool_call", "sessionId": session_id, "call": call }),
        );
    }

    pub fn agent_tool_result(&self, session_id: &str, call_id: &str, result: &str, is_error: bool) {
        self.emit(
            "agent://event",
            json!({ "type": "tool_result", "sessionId": session_id, "callId": call_id, "result": result, "isError": is_error }),
        );
    }

    pub fn agent_usage(&self, session_id: &str, tokens_in: u32, tokens_out: u32, cost: f64) {
        self.emit(
            "agent://event",
            json!({ "type": "usage", "sessionId": session_id, "tokensIn": tokens_in, "tokensOut": tokens_out, "costUsd": cost }),
        );
    }

    pub fn agent_error(&self, session_id: &str, message: &str) {
        self.emit(
            "agent://event",
            json!({ "type": "error", "sessionId": session_id, "message": message }),
        );
    }

    /// A new session was created (e.g. a King-spawned sub-agent).
    pub fn agent_created(&self, session: &AgentSession) {
        self.emit("agent://created", session);
    }

    // ---- Orchestrator events ----

    pub fn goal_created(&self, goal: &Goal) {
        self.emit(
            "orchestrator://event",
            json!({ "type": "goal_created", "goal": goal }),
        );
    }

    pub fn task_updated(&self, task: &Task) {
        self.emit(
            "orchestrator://event",
            json!({ "type": "task_updated", "task": task }),
        );
    }

    pub fn task_assigned(&self, task_id: &str, agent_id: &str) {
        self.emit(
            "orchestrator://event",
            json!({ "type": "task_assigned", "taskId": task_id, "agentId": agent_id }),
        );
    }

    pub fn goal_completed(&self, goal_id: &str, summary: &str) {
        self.emit(
            "orchestrator://event",
            json!({ "type": "goal_completed", "goalId": goal_id, "summary": summary }),
        );
    }

    pub fn orchestrator_log(&self, goal_id: &str, message: &str) {
        self.emit(
            "orchestrator://event",
            json!({ "type": "log", "goalId": goal_id, "message": message }),
        );
    }

    // ---- Tools / permissions ----

    pub fn permission_request(&self, req: &PermissionRequest) {
        self.emit("tools://permission", req);
    }

    // ---- Voice ----

    pub fn voice_state(&self, state: &str) {
        self.emit("voice://state", state);
    }

    pub fn voice_transcript(&self, session_id: &str, text: &str) {
        self.emit(
            "voice://transcript",
            json!({ "sessionId": session_id, "text": text }),
        );
    }
}

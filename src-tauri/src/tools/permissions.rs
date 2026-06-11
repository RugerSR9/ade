//! Per-tool permission gating. Dangerous tools require user approval, with an
//! optional "remember" that persists the decision in the workspace database.

use crate::db::Db;
use crate::emitter::Emitter;
use crate::error::AppResult;
use crate::model::PermissionRequest;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::oneshot;

#[derive(Default)]
pub struct PermissionManager {
    // request_id -> (responder, tool_name)
    pending: Mutex<HashMap<String, (oneshot::Sender<bool>, String)>>,
}

impl PermissionManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Request approval for a tool invocation. Returns true if allowed.
    pub async fn request(
        &self,
        emitter: &Emitter,
        db: &Db,
        session_id: &str,
        tool_name: &str,
        arguments: &str,
        rationale: &str,
    ) -> AppResult<bool> {
        // Honor a remembered decision if present.
        if let Some(remembered) = db.remembered_permission(tool_name).await? {
            return Ok(remembered);
        }

        let id = uuid::Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        self.pending
            .lock()
            .insert(id.clone(), (tx, tool_name.to_string()));

        emitter.permission_request(&PermissionRequest {
            id: id.clone(),
            session_id: session_id.to_string(),
            tool_name: tool_name.to_string(),
            arguments: arguments.to_string(),
            rationale: rationale.to_string(),
        });

        // Wait for the user's decision. If the sender is dropped, deny.
        Ok(rx.await.unwrap_or(false))
    }

    /// Resolve a pending request from the UI.
    pub async fn respond(
        &self,
        db: &Db,
        request_id: &str,
        approved: bool,
        remember: bool,
    ) -> AppResult<()> {
        let entry = self.pending.lock().remove(request_id);
        if let Some((tx, tool_name)) = entry {
            let _ = tx.send(approved);
            if remember {
                db.remember_permission(&tool_name, approved).await?;
            }
        }
        Ok(())
    }
}

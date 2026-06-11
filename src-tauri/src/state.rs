//! Central application context shared across Tauri commands and background tasks.

use crate::cancel::CancelToken;
use crate::db::Db;
use crate::emitter::Emitter;
use crate::error::{AppError, AppResult};
use crate::model::{AgentSession, AppSettings, Goal};
use crate::providers::ProviderRegistry;
use crate::tools::Tools;
use crate::voice::VoiceEngine;
use crate::workspace::Workspace;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct AppContext {
    pub db: Db,
    pub workspace: RwLock<Option<Workspace>>,
    pub providers: ProviderRegistry,
    pub tools: Tools,
    pub emitter: Emitter,
    pub voice: VoiceEngine,
    pub settings: RwLock<AppSettings>,

    /// In-memory caches kept hot for fast UI reads.
    pub sessions: RwLock<HashMap<String, AgentSession>>,
    pub goals: RwLock<HashMap<String, Goal>>,
    /// Active agent turns keyed by session id, for cancellation.
    /// Sync mutex so cancellation tokens can be registered without awaiting.
    pub running: Mutex<HashMap<String, CancelToken>>,
}

pub type Ctx = Arc<AppContext>;

impl AppContext {
    pub fn new(db: Db, settings: AppSettings) -> Self {
        Self {
            db,
            workspace: RwLock::new(None),
            providers: ProviderRegistry::new(),
            tools: Tools::new(),
            emitter: Emitter::new(),
            voice: VoiceEngine::new(),
            settings: RwLock::new(settings),
            sessions: RwLock::new(HashMap::new()),
            goals: RwLock::new(HashMap::new()),
            running: Mutex::new(HashMap::new()),
        }
    }

    pub async fn require_workspace(&self) -> AppResult<Workspace> {
        self.workspace
            .read()
            .await
            .clone()
            .ok_or(AppError::NoWorkspace)
    }

    pub async fn get_session(&self, id: &str) -> AppResult<AgentSession> {
        self.sessions
            .read()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::AgentNotFound(id.to_string()))
    }

    /// Persist + cache a session and notify the UI.
    pub async fn save_session(&self, session: &AgentSession) -> AppResult<()> {
        self.db.upsert_session(session).await?;
        self.sessions
            .write()
            .await
            .insert(session.id.clone(), session.clone());
        Ok(())
    }

    /// Construct, persist, and cache a fresh agent session.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_session(
        &self,
        title: String,
        provider: crate::model::ProviderKind,
        model: String,
        system_prompt: Option<String>,
        parent_id: Option<String>,
        task_id: Option<String>,
        allowed_tools: Vec<String>,
        workspace_scope: Option<String>,
    ) -> AppResult<AgentSession> {
        let now = chrono::Utc::now().timestamp_millis();
        let session = AgentSession {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            provider,
            model,
            status: crate::model::AgentStatus::Idle,
            parent_id,
            task_id,
            system_prompt,
            allowed_tools,
            workspace_scope,
            created_at: now,
            updated_at: now,
            tokens_in: 0,
            tokens_out: 0,
            cost_usd: 0.0,
        };
        self.save_session(&session).await?;
        self.emitter.agent_created(&session);
        Ok(session)
    }
}

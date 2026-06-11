//! Tauri command surface. Thin wrappers that delegate to subsystems and return
//! serializable results / `AppError` to the frontend.

use crate::error::{AppError, AppResult};
use crate::king;
use crate::model::*;
use crate::runtime;
use crate::secrets;
use crate::state::Ctx;
use crate::workspace::Workspace;
use serde::Deserialize;
use tauri::State;

// ---- Workspace ----

#[tauri::command]
pub async fn open_workspace(state: State<'_, Ctx>, root: String) -> AppResult<WorkspaceInfo> {
    let ws = Workspace::open(&root)?;
    let info = ws.info();
    *state.workspace.write().await = Some(ws);

    // Hydrate in-memory caches from the database.
    let sessions = state.db.list_sessions().await?;
    let mut map = state.sessions.write().await;
    for s in sessions {
        map.insert(s.id.clone(), s);
    }
    drop(map);

    let goals = state.db.list_goals().await?;
    let mut gmap = state.goals.write().await;
    for g in goals {
        gmap.insert(g.id.clone(), g);
    }
    drop(gmap);

    // Connect enabled MCP servers.
    for cfg in state.db.list_mcp_servers().await? {
        if cfg.enabled {
            let _ = state.tools.mcp.connect(&cfg).await;
        }
    }

    Ok(info)
}

#[tauri::command]
pub async fn current_workspace(state: State<'_, Ctx>) -> AppResult<Option<WorkspaceInfo>> {
    Ok(state.workspace.read().await.as_ref().map(|w| w.info()))
}

// ---- Providers ----

#[tauri::command]
pub async fn list_providers(state: State<'_, Ctx>) -> AppResult<Vec<ProviderInfo>> {
    Ok(state.providers.info())
}

#[tauri::command]
pub async fn list_models(state: State<'_, Ctx>, provider: ProviderKind) -> AppResult<Vec<ModelInfo>> {
    Ok(state.providers.models(provider))
}

#[tauri::command]
pub async fn set_api_key(provider: ProviderKind, key: String) -> AppResult<()> {
    secrets::set_secret(&secrets::provider_key_account(provider.as_str()), &key)
}

#[tauri::command]
pub async fn has_api_key(provider: ProviderKind) -> AppResult<bool> {
    Ok(secrets::has_secret(&secrets::provider_key_account(provider.as_str())))
}

#[tauri::command]
pub async fn clear_api_key(provider: ProviderKind) -> AppResult<()> {
    secrets::delete_secret(&secrets::provider_key_account(provider.as_str()))
}

// ---- Agents ----

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAgentArgs {
    pub title: Option<String>,
    pub provider: ProviderKind,
    pub model: String,
    pub system_prompt: Option<String>,
    pub parent_id: Option<String>,
    pub allowed_tools: Option<Vec<String>>,
    pub workspace_scope: Option<String>,
}

#[tauri::command]
pub async fn create_agent(state: State<'_, Ctx>, args: CreateAgentArgs) -> AppResult<AgentSession> {
    let ctx: Ctx = state.inner().clone();
    let title = args
        .title
        .unwrap_or_else(|| format!("{} agent", args.provider.as_str()));
    let session = ctx
        .create_session(
            title,
            args.provider,
            args.model,
            args.system_prompt,
            args.parent_id,
            None,
            args.allowed_tools.unwrap_or_default(),
            args.workspace_scope,
        )
        .await?;
    Ok(session)
}

#[tauri::command]
pub async fn list_agents(state: State<'_, Ctx>) -> AppResult<Vec<AgentSession>> {
    let mut sessions: Vec<AgentSession> =
        state.sessions.read().await.values().cloned().collect();
    sessions.sort_by_key(|s| s.created_at);
    Ok(sessions)
}

#[tauri::command]
pub async fn get_messages(state: State<'_, Ctx>, session_id: String) -> AppResult<Vec<Message>> {
    state.db.get_messages(&session_id).await
}

#[tauri::command]
pub async fn send_message(
    state: State<'_, Ctx>,
    session_id: String,
    content: String,
) -> AppResult<()> {
    let ctx: Ctx = state.inner().clone();
    // Ensure a workspace is open (tools need it; chat alone could relax this).
    ctx.require_workspace().await?;
    let _ = ctx.get_session(&session_id).await?;

    let msg = Message::new(&session_id, Role::User, content);
    ctx.db.insert_message(&msg).await?;
    ctx.emitter.agent_message(&session_id, &msg);

    runtime::spawn_turn(ctx, session_id);
    Ok(())
}

#[tauri::command]
pub async fn cancel_agent(state: State<'_, Ctx>, session_id: String) -> AppResult<()> {
    if let Some(token) = state.running.lock().get(&session_id) {
        token.cancel();
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_agent(state: State<'_, Ctx>, session_id: String) -> AppResult<()> {
    if let Some(token) = state.running.lock().get(&session_id) {
        token.cancel();
    }
    state.db.delete_session(&session_id).await?;
    state.sessions.write().await.remove(&session_id);
    Ok(())
}

// ---- King / orchestrator ----

#[tauri::command]
pub async fn submit_goal(state: State<'_, Ctx>, prompt: String) -> AppResult<Goal> {
    let ctx: Ctx = state.inner().clone();
    ctx.require_workspace().await?;
    king::submit_goal(ctx, prompt).await
}

#[tauri::command]
pub async fn list_goals(state: State<'_, Ctx>) -> AppResult<Vec<Goal>> {
    let mut goals: Vec<Goal> = state.goals.read().await.values().cloned().collect();
    goals.sort_by_key(|g| std::cmp::Reverse(g.created_at));
    Ok(goals)
}

#[tauri::command]
pub async fn get_goal(state: State<'_, Ctx>, goal_id: String) -> AppResult<Goal> {
    state
        .goals
        .read()
        .await
        .get(&goal_id)
        .cloned()
        .ok_or(AppError::GoalNotFound(goal_id))
}

#[tauri::command]
pub async fn cancel_goal(state: State<'_, Ctx>, goal_id: String) -> AppResult<()> {
    // Cancel all sub-agents belonging to this goal.
    let sessions: Vec<String> = state
        .sessions
        .read()
        .await
        .values()
        .filter(|s| s.parent_id.as_deref() == Some(goal_id.as_str()))
        .map(|s| s.id.clone())
        .collect();
    let running = state.running.lock();
    for sid in sessions {
        if let Some(token) = running.get(&sid) {
            token.cancel();
        }
    }
    Ok(())
}

// ---- Tools / MCP ----

#[tauri::command]
pub async fn list_tools(state: State<'_, Ctx>) -> AppResult<Vec<ToolDescriptor>> {
    Ok(state.tools.descriptors().await)
}

#[tauri::command]
pub async fn list_mcp_servers(state: State<'_, Ctx>) -> AppResult<Vec<McpServerConfig>> {
    state.db.list_mcp_servers().await
}

#[tauri::command]
pub async fn add_mcp_server(state: State<'_, Ctx>, config: McpServerConfig) -> AppResult<()> {
    state.db.upsert_mcp_server(&config).await?;
    if config.enabled {
        state.tools.mcp.connect(&config).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_mcp_server(state: State<'_, Ctx>, id: String) -> AppResult<()> {
    state.tools.mcp.disconnect(&id).await;
    state.db.delete_mcp_server(&id).await
}

#[tauri::command]
pub async fn set_mcp_enabled(state: State<'_, Ctx>, id: String, enabled: bool) -> AppResult<()> {
    let servers = state.db.list_mcp_servers().await?;
    if let Some(mut cfg) = servers.into_iter().find(|c| c.id == id) {
        cfg.enabled = enabled;
        state.db.upsert_mcp_server(&cfg).await?;
        if enabled {
            state.tools.mcp.connect(&cfg).await?;
        } else {
            state.tools.mcp.disconnect(&id).await;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn respond_permission(
    state: State<'_, Ctx>,
    request_id: String,
    approved: bool,
    remember: bool,
) -> AppResult<()> {
    state
        .tools
        .permissions
        .respond(&state.db, &request_id, approved, remember)
        .await
}

// ---- Voice ----

#[tauri::command]
pub async fn start_listening(state: State<'_, Ctx>, session_id: String) -> AppResult<()> {
    state.voice.start_listening(&state.emitter, &session_id)
}

#[tauri::command]
pub async fn stop_listening(state: State<'_, Ctx>) -> AppResult<()> {
    state.voice.stop_listening(&state.emitter, "")
}

#[tauri::command]
pub async fn speak(state: State<'_, Ctx>, text: String) -> AppResult<()> {
    let (rate, voice) = {
        let s = state.settings.read().await;
        (s.voice.tts_rate, s.voice.tts_voice.clone())
    };
    state.voice.speak(&state.emitter, &text, rate, voice.as_deref())
}

#[tauri::command]
pub async fn stop_speaking(state: State<'_, Ctx>) -> AppResult<()> {
    state.voice.stop_speaking(&state.emitter)
}

#[tauri::command]
pub async fn get_voice_config(state: State<'_, Ctx>) -> AppResult<VoiceConfig> {
    Ok(state.settings.read().await.voice.clone())
}

#[tauri::command]
pub async fn set_voice_config(state: State<'_, Ctx>, config: VoiceConfig) -> AppResult<()> {
    state.voice.set_model_path(config.stt_model_path.clone());
    let mut settings = state.settings.write().await;
    settings.voice = config;
    let json = serde_json::to_string(&*settings)?;
    state.db.set_kv("settings", &json).await?;
    Ok(())
}

// ---- Settings ----

#[tauri::command]
pub async fn get_settings(state: State<'_, Ctx>) -> AppResult<AppSettings> {
    Ok(state.settings.read().await.clone())
}

#[tauri::command]
pub async fn save_settings(state: State<'_, Ctx>, settings: AppSettings) -> AppResult<()> {
    state.voice.set_model_path(settings.voice.stt_model_path.clone());
    let json = serde_json::to_string(&settings)?;
    state.db.set_kv("settings", &json).await?;
    *state.settings.write().await = settings;
    Ok(())
}

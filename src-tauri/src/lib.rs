//! ADE backend library. Sets up the application context and Tauri commands.

mod cancel;
mod commands;
mod db;
mod emitter;
mod error;
mod king;
mod model;
mod providers;
mod runtime;
mod secrets;
mod state;
mod tools;
mod voice;
mod workspace;

use db::Db;
use model::AppSettings;
use state::{AppContext, Ctx};
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,ade_lib=debug".into()),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let handle = app.handle().clone();

            let ctx: Ctx = tauri::async_runtime::block_on(async move {
                let config_dir = dirs::config_dir()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("ade");
                let db = Db::connect(&config_dir.join("ade.db"))
                    .await
                    .expect("failed to open database");

                // Load persisted settings or fall back to defaults.
                let settings: AppSettings = match db.get_kv("settings").await {
                    Ok(Some(json)) => serde_json::from_str(&json).unwrap_or_default(),
                    _ => AppSettings::default(),
                };

                let ctx = Arc::new(AppContext::new(db, settings));
                ctx.emitter.set_handle(handle);
                let model_path = ctx.settings.read().await.voice.stt_model_path.clone();
                ctx.voice.set_model_path(model_path);
                ctx
            });

            app.manage(ctx);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_workspace,
            commands::current_workspace,
            commands::list_providers,
            commands::list_models,
            commands::set_api_key,
            commands::has_api_key,
            commands::clear_api_key,
            commands::create_agent,
            commands::list_agents,
            commands::get_messages,
            commands::send_message,
            commands::cancel_agent,
            commands::delete_agent,
            commands::submit_goal,
            commands::list_goals,
            commands::get_goal,
            commands::cancel_goal,
            commands::list_tools,
            commands::list_mcp_servers,
            commands::add_mcp_server,
            commands::remove_mcp_server,
            commands::set_mcp_enabled,
            commands::respond_permission,
            commands::start_listening,
            commands::stop_listening,
            commands::speak,
            commands::stop_speaking,
            commands::get_voice_config,
            commands::set_voice_config,
            commands::get_settings,
            commands::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ADE");
}

// Thin, typed wrappers around Tauri IPC commands exposed by the Rust backend.
import { invoke } from "@tauri-apps/api/core";
import type {
  AgentSession,
  AppSettings,
  Goal,
  McpServerConfig,
  Message,
  ModelInfo,
  ProviderInfo,
  ProviderKind,
  ToolDescriptor,
  VoiceConfig,
  WorkspaceInfo,
} from "./types";

// ---- Workspace ----
export const openWorkspace = (root: string) =>
  invoke<WorkspaceInfo>("open_workspace", { root });
export const currentWorkspace = () =>
  invoke<WorkspaceInfo | null>("current_workspace");

// ---- Providers ----
export const listProviders = () => invoke<ProviderInfo[]>("list_providers");
export const listModels = (provider: ProviderKind) =>
  invoke<ModelInfo[]>("list_models", { provider });
export const setApiKey = (provider: ProviderKind, key: string) =>
  invoke<void>("set_api_key", { provider, key });
export const hasApiKey = (provider: ProviderKind) =>
  invoke<boolean>("has_api_key", { provider });
export const clearApiKey = (provider: ProviderKind) =>
  invoke<void>("clear_api_key", { provider });

// ---- Agents / sessions ----
export interface CreateAgentArgs {
  title?: string;
  provider: ProviderKind;
  model: string;
  systemPrompt?: string;
  parentId?: string;
  allowedTools?: string[];
  workspaceScope?: string;
}
export const createAgent = (args: CreateAgentArgs) =>
  invoke<AgentSession>("create_agent", { args });
export const listAgents = () => invoke<AgentSession[]>("list_agents");
export const getMessages = (sessionId: string) =>
  invoke<Message[]>("get_messages", { sessionId });
export const sendMessage = (sessionId: string, content: string) =>
  invoke<void>("send_message", { sessionId, content });
export const cancelAgent = (sessionId: string) =>
  invoke<void>("cancel_agent", { sessionId });
export const deleteAgent = (sessionId: string) =>
  invoke<void>("delete_agent", { sessionId });

// ---- King Agent / orchestrator ----
export const submitGoal = (prompt: string) =>
  invoke<Goal>("submit_goal", { prompt });
export const listGoals = () => invoke<Goal[]>("list_goals");
export const getGoal = (goalId: string) => invoke<Goal>("get_goal", { goalId });
export const cancelGoal = (goalId: string) =>
  invoke<void>("cancel_goal", { goalId });

// ---- Tools / MCP ----
export const listTools = () => invoke<ToolDescriptor[]>("list_tools");
export const listMcpServers = () =>
  invoke<McpServerConfig[]>("list_mcp_servers");
export const addMcpServer = (config: McpServerConfig) =>
  invoke<void>("add_mcp_server", { config });
export const removeMcpServer = (id: string) =>
  invoke<void>("remove_mcp_server", { id });
export const setMcpEnabled = (id: string, enabled: boolean) =>
  invoke<void>("set_mcp_enabled", { id, enabled });
export const respondPermission = (requestId: string, approved: boolean, remember: boolean) =>
  invoke<void>("respond_permission", { requestId, approved, remember });

// ---- Voice ----
export const startListening = (sessionId: string) =>
  invoke<void>("start_listening", { sessionId });
export const stopListening = () => invoke<void>("stop_listening");
export const speak = (text: string) => invoke<void>("speak", { text });
export const stopSpeaking = () => invoke<void>("stop_speaking");
export const getVoiceConfig = () => invoke<VoiceConfig>("get_voice_config");
export const setVoiceConfig = (config: VoiceConfig) =>
  invoke<void>("set_voice_config", { config });

// ---- Settings ----
export const getSettings = () => invoke<AppSettings>("get_settings");
export const saveSettings = (settings: AppSettings) =>
  invoke<void>("save_settings", { settings });

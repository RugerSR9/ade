// Shared types mirroring the Rust backend (`src-tauri/src/**`).
// Keep these in sync with the serde structs on the Rust side.

export type ProviderKind = "anthropic" | "openai" | "xai" | "cli";

export interface ProviderInfo {
  kind: ProviderKind;
  label: string;
  models: ModelInfo[];
  configured: boolean;
}

export interface ModelInfo {
  id: string;
  label: string;
  contextWindow: number;
  inputCostPerMtok: number;
  outputCostPerMtok: number;
  supportsTools: boolean;
}

export type Role = "system" | "user" | "assistant" | "tool";

export interface ToolCall {
  id: string;
  name: string;
  arguments: string; // JSON-encoded
}

export interface Message {
  id: string;
  sessionId: string;
  role: Role;
  content: string;
  toolCalls?: ToolCall[];
  toolCallId?: string;
  createdAt: number;
  tokensIn?: number;
  tokensOut?: number;
}

export type AgentStatus =
  | "idle"
  | "thinking"
  | "streaming"
  | "tool_call"
  | "waiting_approval"
  | "error"
  | "done"
  | "cancelled";

export interface AgentSession {
  id: string;
  title: string;
  provider: ProviderKind;
  model: string;
  status: AgentStatus;
  parentId?: string; // set for sub-agents spawned by the King
  taskId?: string;
  systemPrompt?: string;
  allowedTools: string[];
  workspaceScope?: string; // sub-path of the workspace this agent is limited to
  createdAt: number;
  updatedAt: number;
  tokensIn: number;
  tokensOut: number;
  costUsd: number;
}

// ---- Streaming events emitted by the backend ----

export type AgentEvent =
  | { type: "status"; sessionId: string; status: AgentStatus }
  | { type: "delta"; sessionId: string; messageId: string; text: string }
  | { type: "message"; sessionId: string; message: Message }
  | { type: "tool_call"; sessionId: string; call: ToolCall }
  | { type: "tool_result"; sessionId: string; callId: string; result: string; isError: boolean }
  | { type: "usage"; sessionId: string; tokensIn: number; tokensOut: number; costUsd: number }
  | { type: "error"; sessionId: string; message: string };

// ---- King Agent / Orchestrator ----

export type TaskStatus =
  | "pending"
  | "planning"
  | "in_progress"
  | "blocked"
  | "review"
  | "done"
  | "failed";

export interface Task {
  id: string;
  goalId: string;
  title: string;
  description: string;
  status: TaskStatus;
  dependsOn: string[];
  assignedAgentId?: string;
  scope: string; // workspace sub-path / scope description
  result?: string;
}

export interface Goal {
  id: string;
  prompt: string;
  status: TaskStatus;
  tasks: Task[];
  createdAt: number;
}

export type OrchestratorEvent =
  | { type: "goal_created"; goal: Goal }
  | { type: "task_updated"; task: Task }
  | { type: "task_assigned"; taskId: string; agentId: string }
  | { type: "goal_completed"; goalId: string; summary: string }
  | { type: "log"; goalId: string; message: string };

// ---- Tools / MCP ----

export interface McpServerConfig {
  id: string;
  name: string;
  transport: "stdio" | "http";
  command?: string;
  args?: string[];
  url?: string;
  enabled: boolean;
}

export interface ToolDescriptor {
  name: string;
  description: string;
  source: "builtin" | "mcp";
  serverId?: string;
  dangerous: boolean;
}

export interface PermissionRequest {
  id: string;
  sessionId: string;
  toolName: string;
  arguments: string;
  rationale: string;
}

// ---- Voice ----

export type VoiceState = "off" | "listening" | "transcribing" | "speaking";

export interface VoiceConfig {
  sttEnabled: boolean;
  ttsEnabled: boolean;
  sttModelPath?: string;
  pushToTalkKey: string;
  vadEnabled: boolean;
  ttsVoice?: string;
  ttsRate: number;
}

// ---- Settings ----

export interface AppSettings {
  theme: "dark" | "light";
  defaultProvider: ProviderKind;
  defaultModel: string;
  maxParallelAgents: number;
  voice: VoiceConfig;
  telemetry: boolean;
}

export interface WorkspaceInfo {
  root: string;
  name: string;
}

// Subscriptions to backend-emitted streaming events.
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AgentEvent,
  AgentSession,
  OrchestratorEvent,
  PermissionRequest,
  VoiceState,
} from "./types";

export const onAgentEvent = (cb: (e: AgentEvent) => void): Promise<UnlistenFn> =>
  listen<AgentEvent>("agent://event", (e) => cb(e.payload));

export const onAgentCreated = (
  cb: (session: AgentSession) => void
): Promise<UnlistenFn> =>
  listen<AgentSession>("agent://created", (e) => cb(e.payload));

export const onOrchestratorEvent = (
  cb: (e: OrchestratorEvent) => void
): Promise<UnlistenFn> =>
  listen<OrchestratorEvent>("orchestrator://event", (e) => cb(e.payload));

export const onPermissionRequest = (
  cb: (req: PermissionRequest) => void
): Promise<UnlistenFn> =>
  listen<PermissionRequest>("tools://permission", (e) => cb(e.payload));

export const onVoiceState = (
  cb: (state: VoiceState) => void
): Promise<UnlistenFn> =>
  listen<VoiceState>("voice://state", (e) => cb(e.payload));

export const onVoiceTranscript = (
  cb: (payload: { sessionId: string; text: string }) => void
): Promise<UnlistenFn> =>
  listen<{ sessionId: string; text: string }>("voice://transcript", (e) =>
    cb(e.payload)
  );

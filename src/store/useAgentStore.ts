import { create } from "zustand";
import type {
  AgentEvent,
  AgentSession,
  Message,
  ToolCall,
} from "@/lib/types";

export type PaneLayout = "tabs" | "grid";

interface ToolActivity {
  call: ToolCall;
  result?: string;
  isError?: boolean;
}

interface AgentState {
  sessions: Record<string, AgentSession>;
  order: string[];
  messages: Record<string, Message[]>;
  toolActivity: Record<string, ToolActivity[]>;
  activeSessionId: string | null;
  openPanes: string[]; // session ids currently shown in the main area
  layout: PaneLayout;

  setSessions: (sessions: AgentSession[]) => void;
  upsertSession: (session: AgentSession) => void;
  removeSession: (id: string) => void;
  setMessages: (sessionId: string, messages: Message[]) => void;
  setActive: (id: string | null) => void;
  openPane: (id: string) => void;
  closePane: (id: string) => void;
  setLayout: (layout: PaneLayout) => void;
  applyEvent: (e: AgentEvent) => void;
}

export const useAgentStore = create<AgentState>((set) => ({
  sessions: {},
  order: [],
  messages: {},
  toolActivity: {},
  activeSessionId: null,
  openPanes: [],
  layout: "tabs",

  setSessions: (sessions) =>
    set(() => {
      const list = Array.isArray(sessions) ? sessions : [];
      return {
        sessions: Object.fromEntries(list.map((s) => [s.id, s])),
        order: list.map((s) => s.id),
      };
    }),

  upsertSession: (session) =>
    set((s) => ({
      sessions: { ...s.sessions, [session.id]: session },
      order: s.order.includes(session.id)
        ? s.order
        : [...s.order, session.id],
    })),

  removeSession: (id) =>
    set((s) => {
      const sessions = { ...s.sessions };
      delete sessions[id];
      return {
        sessions,
        order: s.order.filter((x) => x !== id),
        openPanes: s.openPanes.filter((x) => x !== id),
        activeSessionId:
          s.activeSessionId === id ? null : s.activeSessionId,
      };
    }),

  setMessages: (sessionId, messages) =>
    set((s) => ({ messages: { ...s.messages, [sessionId]: messages } })),

  setActive: (id) => set({ activeSessionId: id }),

  openPane: (id) =>
    set((s) => ({
      openPanes: s.openPanes.includes(id)
        ? s.openPanes
        : [...s.openPanes, id],
      activeSessionId: id,
    })),

  closePane: (id) =>
    set((s) => ({ openPanes: s.openPanes.filter((x) => x !== id) })),

  setLayout: (layout) => set({ layout }),

  applyEvent: (e) =>
    set((s) => {
      switch (e.type) {
        case "status": {
          const session = s.sessions[e.sessionId];
          if (!session) return s;
          return {
            sessions: {
              ...s.sessions,
              [e.sessionId]: { ...session, status: e.status },
            },
          };
        }
        case "delta": {
          const list = s.messages[e.sessionId] ?? [];
          const idx = list.findIndex((m) => m.id === e.messageId);
          let next: Message[];
          if (idx >= 0) {
            next = [...list];
            next[idx] = {
              ...next[idx],
              content: next[idx].content + e.text,
            };
          } else {
            next = [
              ...list,
              {
                id: e.messageId,
                sessionId: e.sessionId,
                role: "assistant",
                content: e.text,
                createdAt: Date.now(),
              },
            ];
          }
          return { messages: { ...s.messages, [e.sessionId]: next } };
        }
        case "message": {
          const list = s.messages[e.sessionId] ?? [];
          const idx = list.findIndex((m) => m.id === e.message.id);
          const next =
            idx >= 0
              ? list.map((m) => (m.id === e.message.id ? e.message : m))
              : [...list, e.message];
          return { messages: { ...s.messages, [e.sessionId]: next } };
        }
        case "tool_call": {
          const list = s.toolActivity[e.sessionId] ?? [];
          return {
            toolActivity: {
              ...s.toolActivity,
              [e.sessionId]: [...list, { call: e.call }],
            },
          };
        }
        case "tool_result": {
          const list = s.toolActivity[e.sessionId] ?? [];
          const next = list.map((t) =>
            t.call.id === e.callId
              ? { ...t, result: e.result, isError: e.isError }
              : t
          );
          return {
            toolActivity: { ...s.toolActivity, [e.sessionId]: next },
          };
        }
        case "usage": {
          const session = s.sessions[e.sessionId];
          if (!session) return s;
          return {
            sessions: {
              ...s.sessions,
              [e.sessionId]: {
                ...session,
                tokensIn: e.tokensIn,
                tokensOut: e.tokensOut,
                costUsd: e.costUsd,
              },
            },
          };
        }
        case "error": {
          const session = s.sessions[e.sessionId];
          if (!session) return s;
          return {
            sessions: {
              ...s.sessions,
              [e.sessionId]: { ...session, status: "error" },
            },
          };
        }
        default:
          return s;
      }
    }),
}));

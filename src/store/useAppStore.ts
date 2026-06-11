import { create } from "zustand";
import type { PermissionRequest, WorkspaceInfo } from "@/lib/types";

export type ViewId =
  | "agents"
  | "orchestrator"
  | "tasks"
  | "tools"
  | "voice"
  | "settings";

interface AppState {
  activeView: ViewId;
  sidebarVisible: boolean;
  panelVisible: boolean;
  commandPaletteOpen: boolean;
  workspace: WorkspaceInfo | null;
  permissionQueue: PermissionRequest[];

  setActiveView: (v: ViewId) => void;
  toggleSidebar: () => void;
  togglePanel: () => void;
  setPanelVisible: (v: boolean) => void;
  setCommandPaletteOpen: (open: boolean) => void;
  setWorkspace: (w: WorkspaceInfo | null) => void;
  pushPermission: (req: PermissionRequest) => void;
  resolvePermission: (id: string) => void;
}

export const useAppStore = create<AppState>((set) => ({
  activeView: "agents",
  sidebarVisible: true,
  panelVisible: true,
  commandPaletteOpen: false,
  workspace: null,
  permissionQueue: [],

  setActiveView: (v) => set({ activeView: v }),
  toggleSidebar: () => set((s) => ({ sidebarVisible: !s.sidebarVisible })),
  togglePanel: () => set((s) => ({ panelVisible: !s.panelVisible })),
  setPanelVisible: (v) => set({ panelVisible: v }),
  setCommandPaletteOpen: (open) => set({ commandPaletteOpen: open }),
  setWorkspace: (w) => set({ workspace: w }),
  pushPermission: (req) =>
    set((s) => ({ permissionQueue: [...s.permissionQueue, req] })),
  resolvePermission: (id) =>
    set((s) => ({
      permissionQueue: s.permissionQueue.filter((r) => r.id !== id),
    })),
}));

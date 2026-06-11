import { create } from "zustand";
import type { AppSettings, ProviderInfo } from "@/lib/types";

const DEFAULT_SETTINGS: AppSettings = {
  theme: "dark",
  defaultProvider: "anthropic",
  defaultModel: "claude-sonnet-4-5",
  maxParallelAgents: 8,
  telemetry: false,
  voice: {
    sttEnabled: false,
    ttsEnabled: false,
    pushToTalkKey: "CmdOrControl+Shift+Space",
    vadEnabled: true,
    ttsRate: 1,
  },
};

interface SettingsState {
  settings: AppSettings;
  providers: ProviderInfo[];
  setSettings: (s: AppSettings) => void;
  patchSettings: (patch: Partial<AppSettings>) => void;
  setProviders: (p: ProviderInfo[]) => void;
  applyTheme: () => void;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: DEFAULT_SETTINGS,
  providers: [],

  setSettings: (s) => {
    set({ settings: s });
    document.documentElement.setAttribute("data-theme", s.theme);
  },
  patchSettings: (patch) =>
    set((state) => ({ settings: { ...state.settings, ...patch } })),
  setProviders: (p) => set({ providers: p }),
  applyTheme: () =>
    document.documentElement.setAttribute("data-theme", get().settings.theme),
}));

export { DEFAULT_SETTINGS };

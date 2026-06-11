import { create } from "zustand";
import type { VoiceState } from "@/lib/types";

interface VoiceStoreState {
  state: VoiceState;
  activeSessionId: string | null;
  lastTranscript: string;
  setState: (s: VoiceState) => void;
  setActiveSession: (id: string | null) => void;
  setLastTranscript: (t: string) => void;
}

export const useVoiceStore = create<VoiceStoreState>((set) => ({
  state: "off",
  activeSessionId: null,
  lastTranscript: "",
  setState: (s) => set({ state: s }),
  setActiveSession: (id) => set({ activeSessionId: id }),
  setLastTranscript: (t) => set({ lastTranscript: t }),
}));

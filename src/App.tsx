import { useEffect } from "react";
import {
  currentWorkspace,
  getSettings,
  listAgents,
  listGoals,
  listProviders,
  sendMessage,
  speak,
} from "@/lib/tauri";
import {
  onAgentCreated,
  onAgentEvent,
  onOrchestratorEvent,
  onPermissionRequest,
  onVoiceState,
  onVoiceTranscript,
} from "@/lib/events";
import { useAppStore } from "@/store/useAppStore";
import { useAgentStore } from "@/store/useAgentStore";
import { useOrchestratorStore } from "@/store/useOrchestratorStore";
import { useSettingsStore } from "@/store/useSettingsStore";
import { useVoiceStore } from "@/store/useVoiceStore";

import { TitleBar } from "@/components/shell/TitleBar";
import { ActivityBar } from "@/components/shell/ActivityBar";
import { SideBar } from "@/components/shell/SideBar";
import { StatusBar } from "@/components/shell/StatusBar";
import { BottomPanel } from "@/components/shell/BottomPanel";
import { CommandPalette } from "@/components/shell/CommandPalette";
import { PermissionDialog } from "@/components/shell/PermissionDialog";
import { Welcome } from "@/components/shell/Welcome";

import { AgentArea } from "@/components/agents/AgentArea";
import { OrchestratorView } from "@/components/orchestrator/OrchestratorView";
import { TasksView } from "@/components/orchestrator/TasksView";
import { ToolsView } from "@/components/tools/ToolsView";
import { VoiceView } from "@/components/voice/VoiceView";
import { SettingsView } from "@/components/settings/SettingsView";

export default function App() {
  const activeView = useAppStore((s) => s.activeView);
  const sidebarVisible = useAppStore((s) => s.sidebarVisible);
  const panelVisible = useAppStore((s) => s.panelVisible);

  // ---- Initial data load ----
  useEffect(() => {
    (async () => {
      try {
        const settings = await getSettings();
        useSettingsStore.getState().setSettings(settings);
        useSettingsStore.getState().setProviders(await listProviders());

        const ws = await currentWorkspace();
        if (ws) {
          useAppStore.getState().setWorkspace(ws);
          useAgentStore.getState().setSessions(await listAgents());
          useOrchestratorStore.getState().setGoals(await listGoals());
        }
      } catch (e) {
        console.error("init failed", e);
      }
    })();
  }, []);

  // ---- Reload data whenever a workspace is opened ----
  const workspace = useAppStore((s) => s.workspace);
  useEffect(() => {
    if (!workspace) return;
    (async () => {
      try {
        useAgentStore.getState().setSessions(await listAgents());
        useOrchestratorStore.getState().setGoals(await listGoals());
      } catch (e) {
        console.error("workspace hydrate failed", e);
      }
    })();
  }, [workspace]);

  // ---- Backend event subscriptions ----
  useEffect(() => {
    const unsubs = [
      onAgentEvent((e) => {
        useAgentStore.getState().applyEvent(e);
        if (
          e.type === "message" &&
          e.message.role === "assistant" &&
          e.message.content.trim() &&
          useSettingsStore.getState().settings.voice.ttsEnabled
        ) {
          speak(e.message.content);
        }
      }),
      onAgentCreated((s) => useAgentStore.getState().upsertSession(s)),
      onOrchestratorEvent((e) => useOrchestratorStore.getState().applyEvent(e)),
      onPermissionRequest((req) => useAppStore.getState().pushPermission(req)),
      onVoiceState((state) => useVoiceStore.getState().setState(state)),
      onVoiceTranscript(({ sessionId, text }) => {
        useVoiceStore.getState().setLastTranscript(text);
        const target = sessionId || useVoiceStore.getState().activeSessionId;
        if (target && text.trim()) sendMessage(target, text);
      }),
    ];
    return () => {
      unsubs.forEach((p) => p.then((fn) => fn()));
    };
  }, []);

  return (
    <div className="flex h-full flex-col">
      <TitleBar />
      <div className="flex min-h-0 flex-1">
        <ActivityBar />
        {sidebarVisible && activeView !== "settings" && <SideBar />}
        <div className="flex min-w-0 flex-1 flex-col">
          <div className="min-h-0 flex-1">
            {!workspace && activeView !== "settings" ? (
              <Welcome />
            ) : (
              <>
                {activeView === "agents" && <AgentArea />}
                {activeView === "orchestrator" && <OrchestratorView />}
                {activeView === "tasks" && <TasksView />}
                {activeView === "tools" && <ToolsView />}
                {activeView === "voice" && <VoiceView />}
                {activeView === "settings" && <SettingsView />}
              </>
            )}
          </div>
          {panelVisible && activeView === "agents" && workspace && <BottomPanel />}
        </div>
      </div>
      <StatusBar />
      <CommandPalette />
      <PermissionDialog />
    </div>
  );
}

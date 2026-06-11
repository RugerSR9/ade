import { useAppStore } from "@/store/useAppStore";
import { AgentExplorer } from "@/components/agents/AgentExplorer";
import { GoalsList } from "@/components/orchestrator/GoalsList";

export function SideBar() {
  const activeView = useAppStore((s) => s.activeView);

  return (
    <div className="flex w-64 flex-col border-r border-border bg-bg-panel">
      {activeView === "agents" && <AgentExplorer />}
      {(activeView === "orchestrator" || activeView === "tasks") && <GoalsList />}
      {activeView === "tools" && (
        <SidebarInfo title="Tools & MCP" text="Manage MCP servers and inspect available tools in the main panel." />
      )}
      {activeView === "voice" && (
        <SidebarInfo title="Voice" text="Configure local speech-to-text and text-to-speech." />
      )}
      {activeView === "settings" && (
        <SidebarInfo title="Settings" text="API keys, defaults, and appearance." />
      )}
    </div>
  );
}

function SidebarInfo({ title, text }: { title: string; text: string }) {
  return (
    <div className="p-3">
      <div className="mb-2 text-2xs font-semibold uppercase tracking-wide text-fg-muted">
        {title}
      </div>
      <p className="text-xs text-fg-muted">{text}</p>
    </div>
  );
}

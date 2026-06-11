import {
  Bot,
  Crown,
  ListTodo,
  Wrench,
  Mic,
  Settings,
} from "lucide-react";
import { useAppStore, type ViewId } from "@/store/useAppStore";
import { cn } from "@/lib/utils";

const items: { id: ViewId; icon: typeof Bot; label: string }[] = [
  { id: "agents", icon: Bot, label: "Agents" },
  { id: "orchestrator", icon: Crown, label: "King Agent" },
  { id: "tasks", icon: ListTodo, label: "Tasks" },
  { id: "tools", icon: Wrench, label: "Tools & MCP" },
  { id: "voice", icon: Mic, label: "Voice" },
];

export function ActivityBar() {
  const activeView = useAppStore((s) => s.activeView);
  const setActiveView = useAppStore((s) => s.setActiveView);

  return (
    <div className="flex w-12 flex-col items-center justify-between border-r border-border bg-bg-panel py-2">
      <div className="flex flex-col items-center gap-1">
        {items.map(({ id, icon: Icon, label }) => (
          <button
            key={id}
            title={label}
            onClick={() => setActiveView(id)}
            className={cn(
              "relative flex h-10 w-10 items-center justify-center rounded text-fg-muted transition-colors hover:text-fg",
              activeView === id && "text-fg"
            )}
          >
            {activeView === id && (
              <span className="absolute left-0 top-1.5 h-7 w-0.5 rounded-r bg-accent" />
            )}
            <Icon size={20} />
          </button>
        ))}
      </div>

      <button
        title="Settings"
        onClick={() => setActiveView("settings")}
        className={cn(
          "flex h-10 w-10 items-center justify-center rounded text-fg-muted hover:text-fg",
          activeView === "settings" && "text-fg"
        )}
      >
        <Settings size={20} />
      </button>
    </div>
  );
}

import { useState, type ReactNode } from "react";
import { ChevronDown, Terminal, ScrollText } from "lucide-react";
import { useAgentStore } from "@/store/useAgentStore";
import { useOrchestratorStore } from "@/store/useOrchestratorStore";
import { useAppStore } from "@/store/useAppStore";
import { cn } from "@/lib/utils";
import { IconButton } from "@/components/ui/IconButton";

type Tab = "tools" | "logs";

// Stable empty references so selectors never return a fresh array (which would
// fail Zustand's Object.is equality check and trigger an infinite render loop).
const EMPTY: never[] = [];

export function BottomPanel() {
  const [tab, setTab] = useState<Tab>("tools");
  const togglePanel = useAppStore((s) => s.togglePanel);
  const activeSessionId = useAgentStore((s) => s.activeSessionId);
  const toolActivity =
    useAgentStore((s) =>
      activeSessionId ? s.toolActivity[activeSessionId] : undefined
    ) ?? EMPTY;
  const activeGoalId = useOrchestratorStore((s) => s.activeGoalId);
  const logs =
    useOrchestratorStore((s) =>
      activeGoalId ? s.logs[activeGoalId] : undefined
    ) ?? EMPTY;

  return (
    <div className="flex h-48 flex-col border-t border-border bg-bg-panel">
      <div className="flex items-center justify-between border-b border-border px-2">
        <div className="flex">
          <PanelTab active={tab === "tools"} onClick={() => setTab("tools")} icon={Terminal}>
            Tool Activity
          </PanelTab>
          <PanelTab active={tab === "logs"} onClick={() => setTab("logs")} icon={ScrollText}>
            King Logs
          </PanelTab>
        </div>
        <IconButton title="Hide panel" onClick={togglePanel}>
          <ChevronDown size={15} />
        </IconButton>
      </div>

      <div className="allow-select flex-1 overflow-auto p-2 font-mono text-2xs leading-relaxed">
        {tab === "tools" &&
          (toolActivity.length === 0 ? (
            <Empty text="No tool calls yet. Tool activity for the active agent appears here." />
          ) : (
            toolActivity.map((t, i) => (
              <div key={i} className="mb-1.5">
                <span className="text-accent">→ {t.call.name}</span>{" "}
                <span className="text-fg-muted">{t.call.arguments}</span>
                {t.result !== undefined && (
                  <div
                    className={cn(
                      "ml-3 whitespace-pre-wrap",
                      t.isError ? "text-danger" : "text-fg-muted"
                    )}
                  >
                    {t.result.slice(0, 600)}
                  </div>
                )}
              </div>
            ))
          ))}

        {tab === "logs" &&
          (logs.length === 0 ? (
            <Empty text="King Agent logs appear here when a goal is running." />
          ) : (
            logs.map((l, i) => (
              <div key={i} className="text-fg-muted">
                {l}
              </div>
            ))
          ))}
      </div>
    </div>
  );
}

function PanelTab({
  active,
  onClick,
  icon: Icon,
  children,
}: {
  active: boolean;
  onClick: () => void;
  icon: typeof Terminal;
  children: ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={cn(
        "flex items-center gap-1.5 border-b-2 px-3 py-1.5 text-xs",
        active
          ? "border-accent text-fg"
          : "border-transparent text-fg-muted hover:text-fg"
      )}
    >
      <Icon size={13} />
      {children}
    </button>
  );
}

function Empty({ text }: { text: string }) {
  return <div className="p-2 text-fg-muted">{text}</div>;
}

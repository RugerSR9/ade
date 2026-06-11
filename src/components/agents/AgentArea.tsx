import { X, LayoutGrid, Columns } from "lucide-react";
import { useAgentStore } from "@/store/useAgentStore";
import { StatusDot } from "@/components/ui/StatusDot";
import { IconButton } from "@/components/ui/IconButton";
import { cn } from "@/lib/utils";
import { AgentPane } from "./AgentPane";

export function AgentArea() {
  const sessions = useAgentStore((s) => s.sessions);
  const openPanes = useAgentStore((s) => s.openPanes);
  const activeSessionId = useAgentStore((s) => s.activeSessionId);
  const layout = useAgentStore((s) => s.layout);
  const setActive = useAgentStore((s) => s.setActive);
  const closePane = useAgentStore((s) => s.closePane);
  const setLayout = useAgentStore((s) => s.setLayout);

  const panes = openPanes.filter((id) => sessions[id]);

  if (panes.length === 0) {
    return (
      <div className="flex h-full flex-col items-center justify-center text-center text-fg-muted">
        <div className="mb-2 text-lg font-semibold text-fg">No agent open</div>
        <p className="max-w-sm text-sm">
          Create an agent from the sidebar, or open an existing one. Run many in
          parallel and switch to Grid view to monitor them side by side.
        </p>
      </div>
    );
  }

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex items-center justify-between border-b border-border bg-bg-panel">
        <div className="flex overflow-x-auto">
          {panes.map((id) => {
            const s = sessions[id];
            return (
              <button
                key={id}
                onClick={() => setActive(id)}
                className={cn(
                  "group flex items-center gap-2 border-r border-border px-3 py-1.5 text-xs",
                  layout === "tabs" && activeSessionId === id
                    ? "bg-bg text-fg"
                    : "bg-bg-panel text-fg-muted hover:text-fg"
                )}
              >
                <StatusDot status={s.status} />
                <span className="max-w-[140px] truncate">{s.title}</span>
                <span
                  onClick={(e) => {
                    e.stopPropagation();
                    closePane(id);
                  }}
                  className="rounded p-0.5 opacity-0 hover:bg-bg-hover group-hover:opacity-100"
                >
                  <X size={12} />
                </span>
              </button>
            );
          })}
        </div>
        <div className="flex items-center gap-0.5 px-1.5">
          <IconButton
            title="Tab view"
            active={layout === "tabs"}
            onClick={() => setLayout("tabs")}
          >
            <Columns size={15} />
          </IconButton>
          <IconButton
            title="Grid view"
            active={layout === "grid"}
            onClick={() => setLayout("grid")}
          >
            <LayoutGrid size={15} />
          </IconButton>
        </div>
      </div>

      <div className="min-h-0 flex-1">
        {layout === "tabs" ? (
          activeSessionId && panes.includes(activeSessionId) ? (
            <AgentPane sessionId={activeSessionId} />
          ) : (
            <AgentPane sessionId={panes[0]} />
          )
        ) : (
          <div
            className="grid h-full gap-px bg-border"
            style={{
              gridTemplateColumns: `repeat(${Math.ceil(Math.sqrt(panes.length))}, minmax(0, 1fr))`,
            }}
          >
            {panes.map((id) => (
              <div key={id} className="min-h-0 overflow-hidden bg-bg">
                <AgentPane sessionId={id} />
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

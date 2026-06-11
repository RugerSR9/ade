import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { useAgentStore } from "@/store/useAgentStore";
import { deleteAgent } from "@/lib/tauri";
import { StatusDot } from "@/components/ui/StatusDot";
import { IconButton } from "@/components/ui/IconButton";
import { cn } from "@/lib/utils";
import { NewAgentDialog } from "./NewAgentDialog";

export function AgentExplorer() {
  const [dialogOpen, setDialogOpen] = useState(false);
  const sessions = useAgentStore((s) => s.sessions);
  const order = useAgentStore((s) => s.order);
  const activeSessionId = useAgentStore((s) => s.activeSessionId);
  const openPane = useAgentStore((s) => s.openPane);
  const removeSession = useAgentStore((s) => s.removeSession);

  // Only top-level agents (sub-agents are shown under the King view).
  const topLevel = order
    .map((id) => sessions[id])
    .filter((s) => s && !s.parentId);

  const handleDelete = async (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    await deleteAgent(id);
    removeSession(id);
  };

  return (
    <>
      <div className="flex items-center justify-between px-3 py-2">
        <span className="text-2xs font-semibold uppercase tracking-wide text-fg-muted">
          Agents
        </span>
        <IconButton title="New agent" onClick={() => setDialogOpen(true)}>
          <Plus size={15} />
        </IconButton>
      </div>

      <div className="flex-1 overflow-auto">
        {topLevel.length === 0 && (
          <div className="px-3 py-2 text-xs text-fg-muted">
            No agents yet. Create one to start chatting.
          </div>
        )}
        {topLevel.map((s) => (
          <div
            key={s.id}
            onClick={() => openPane(s.id)}
            className={cn(
              "group flex cursor-pointer items-center gap-2 px-3 py-1.5 text-[13px] hover:bg-bg-hover",
              activeSessionId === s.id && "bg-bg-active"
            )}
          >
            <StatusDot status={s.status} />
            <div className="min-w-0 flex-1">
              <div className="truncate">{s.title}</div>
              <div className="truncate text-2xs text-fg-muted">
                {s.provider} · {s.model}
              </div>
            </div>
            <IconButton
              title="Delete"
              onClick={(e) => handleDelete(s.id, e)}
              className="opacity-0 group-hover:opacity-100"
            >
              <Trash2 size={13} />
            </IconButton>
          </div>
        ))}
      </div>

      <NewAgentDialog open={dialogOpen} onClose={() => setDialogOpen(false)} />
    </>
  );
}

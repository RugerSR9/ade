import { useOrchestratorStore } from "@/store/useOrchestratorStore";
import { StatusDot } from "@/components/ui/StatusDot";
import { relativeTime, cn } from "@/lib/utils";

export function GoalsList() {
  const goals = useOrchestratorStore((s) => s.goals);
  const order = useOrchestratorStore((s) => s.order);
  const activeGoalId = useOrchestratorStore((s) => s.activeGoalId);
  const setActiveGoal = useOrchestratorStore((s) => s.setActiveGoal);

  const list = order.map((id) => goals[id]).filter(Boolean);

  return (
    <>
      <div className="px-3 py-2 text-2xs font-semibold uppercase tracking-wide text-fg-muted">
        Goals
      </div>
      <div className="flex-1 overflow-auto">
        {list.length === 0 && (
          <div className="px-3 py-2 text-xs text-fg-muted">
            No goals yet. Summon the King to create one.
          </div>
        )}
        {list.map((g) => {
          const done = g.tasks.filter((t) => t.status === "done").length;
          return (
            <div
              key={g.id}
              onClick={() => setActiveGoal(g.id)}
              className={cn(
                "cursor-pointer px-3 py-2 hover:bg-bg-hover",
                activeGoalId === g.id && "bg-bg-active"
              )}
            >
              <div className="flex items-center gap-2">
                <StatusDot status={g.status} kind="task" />
                <span className="line-clamp-2 flex-1 text-[13px]">{g.prompt}</span>
              </div>
              <div className="mt-1 text-2xs text-fg-muted">
                {done}/{g.tasks.length} tasks · {relativeTime(g.createdAt)}
              </div>
            </div>
          );
        })}
      </div>
    </>
  );
}

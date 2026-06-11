import { useOrchestratorStore } from "@/store/useOrchestratorStore";
import { useAgentStore } from "@/store/useAgentStore";
import { StatusDot } from "@/components/ui/StatusDot";

export function TasksView() {
  const goals = useOrchestratorStore((s) => s.goals);
  const activeGoalId = useOrchestratorStore((s) => s.activeGoalId);
  const openPane = useAgentStore((s) => s.openPane);

  const goal = activeGoalId ? goals[activeGoalId] : null;

  if (!goal) {
    return (
      <div className="flex h-full items-center justify-center text-sm text-fg-muted">
        Select a goal in the King Agent view to see its tasks.
      </div>
    );
  }

  return (
    <div className="h-full overflow-auto p-4">
      <h2 className="mb-1 text-sm font-semibold">{goal.prompt}</h2>
      <div className="mb-4 text-2xs text-fg-muted">
        {goal.tasks.filter((t) => t.status === "done").length}/{goal.tasks.length} complete
      </div>

      <div className="space-y-2">
        {goal.tasks.map((t) => (
          <div key={t.id} className="rounded-lg border border-border bg-bg-elevated p-3">
            <div className="flex items-center gap-2">
              <StatusDot status={t.status} kind="task" />
              <span className="flex-1 text-[13px] font-medium">{t.title}</span>
              <span className="text-2xs uppercase text-fg-muted">{t.status}</span>
            </div>
            <p className="mt-1 text-xs text-fg-muted">{t.description}</p>
            <div className="mt-1.5 flex items-center gap-3 text-2xs text-fg-muted">
              <span>scope: {t.scope}</span>
              {t.assignedAgentId && (
                <button
                  onClick={() => openPane(t.assignedAgentId!)}
                  className="text-accent hover:underline"
                >
                  view sub-agent
                </button>
              )}
            </div>
            {t.result && (
              <pre className="allow-select mt-2 max-h-32 overflow-auto whitespace-pre-wrap rounded bg-bg-panel p-2 text-2xs text-fg-muted">
                {t.result}
              </pre>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

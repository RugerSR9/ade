import { Crown } from "lucide-react";
import { useOrchestratorStore } from "@/store/useOrchestratorStore";
import { KingInput } from "./KingInput";
import { TaskGraph } from "./TaskGraph";

export function OrchestratorView() {
  const goals = useOrchestratorStore((s) => s.goals);
  const activeGoalId = useOrchestratorStore((s) => s.activeGoalId);
  const goal = activeGoalId ? goals[activeGoalId] : null;

  return (
    <div className="flex h-full min-h-0 flex-col">
      <KingInput />
      <div className="min-h-0 flex-1">
        {goal ? (
          goal.tasks.length > 0 ? (
            <TaskGraph goal={goal} />
          ) : (
            <Centered text="Planning tasks…" />
          )
        ) : (
          <div className="flex h-full flex-col items-center justify-center text-center text-fg-muted">
            <Crown size={40} className="mb-3 text-warning opacity-60" />
            <div className="text-lg font-semibold text-fg">The King awaits</div>
            <p className="max-w-md text-sm">
              Give the King a goal. It will break the work into a dependency graph
              of scoped tasks and dispatch a sub-agent to each one.
            </p>
          </div>
        )}
      </div>
    </div>
  );
}

function Centered({ text }: { text: string }) {
  return (
    <div className="flex h-full items-center justify-center text-sm text-fg-muted">
      {text}
    </div>
  );
}

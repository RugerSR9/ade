import { create } from "zustand";
import type { Goal, OrchestratorEvent, Task } from "@/lib/types";

interface OrchestratorState {
  goals: Record<string, Goal>;
  order: string[];
  activeGoalId: string | null;
  logs: Record<string, string[]>;

  setGoals: (goals: Goal[]) => void;
  setActiveGoal: (id: string | null) => void;
  applyEvent: (e: OrchestratorEvent) => void;
}

function upsertTask(goal: Goal, task: Task): Goal {
  const idx = goal.tasks.findIndex((t) => t.id === task.id);
  const tasks =
    idx >= 0
      ? goal.tasks.map((t) => (t.id === task.id ? task : t))
      : [...goal.tasks, task];
  return { ...goal, tasks };
}

export const useOrchestratorStore = create<OrchestratorState>((set) => ({
  goals: {},
  order: [],
  activeGoalId: null,
  logs: {},

  setGoals: (goals) =>
    set(() => {
      const list = (Array.isArray(goals) ? goals : []).map((g) => ({
        ...g,
        tasks: Array.isArray(g.tasks) ? g.tasks : [],
      }));
      return {
        goals: Object.fromEntries(list.map((g) => [g.id, g])),
        order: list.map((g) => g.id),
      };
    }),

  setActiveGoal: (id) => set({ activeGoalId: id }),

  applyEvent: (e) =>
    set((s) => {
      switch (e.type) {
        case "goal_created":
          return {
            goals: { ...s.goals, [e.goal.id]: e.goal },
            order: s.order.includes(e.goal.id)
              ? s.order
              : [e.goal.id, ...s.order],
            activeGoalId: e.goal.id,
          };
        case "task_updated": {
          const goal = s.goals[e.task.goalId];
          if (!goal) return s;
          return {
            goals: { ...s.goals, [goal.id]: upsertTask(goal, e.task) },
          };
        }
        case "task_assigned": {
          // find goal containing the task
          const goal = Object.values(s.goals).find((g) =>
            g.tasks.some((t) => t.id === e.taskId)
          );
          if (!goal) return s;
          const tasks = goal.tasks.map((t) =>
            t.id === e.taskId ? { ...t, assignedAgentId: e.agentId } : t
          );
          return { goals: { ...s.goals, [goal.id]: { ...goal, tasks } } };
        }
        case "goal_completed": {
          const goal = s.goals[e.goalId];
          if (!goal) return s;
          return {
            goals: {
              ...s.goals,
              [goal.id]: { ...goal, status: "done" },
            },
          };
        }
        case "log": {
          const list = s.logs[e.goalId] ?? [];
          return { logs: { ...s.logs, [e.goalId]: [...list, e.message] } };
        }
        default:
          return s;
      }
    }),
}));

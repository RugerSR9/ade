import { cn } from "@/lib/utils";
import type { AgentStatus, TaskStatus } from "@/lib/types";

const agentColors: Record<AgentStatus, string> = {
  idle: "bg-fg-muted",
  thinking: "bg-warning animate-pulse",
  streaming: "bg-accent animate-pulse",
  tool_call: "bg-warning animate-pulse",
  waiting_approval: "bg-warning",
  error: "bg-danger",
  done: "bg-success",
  cancelled: "bg-fg-muted",
};

const taskColors: Record<TaskStatus, string> = {
  pending: "bg-fg-muted",
  planning: "bg-warning animate-pulse",
  in_progress: "bg-accent animate-pulse",
  blocked: "bg-danger",
  review: "bg-warning",
  done: "bg-success",
  failed: "bg-danger",
};

export function StatusDot({
  status,
  kind = "agent",
}: {
  status: AgentStatus | TaskStatus;
  kind?: "agent" | "task";
}) {
  const color =
    kind === "agent"
      ? agentColors[status as AgentStatus]
      : taskColors[status as TaskStatus];
  return (
    <span className={cn("inline-block h-2 w-2 shrink-0 rounded-full", color)} />
  );
}

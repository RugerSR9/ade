import { useMemo, type ReactNode } from "react";
import ReactFlow, {
  Background,
  Controls,
  type Edge,
  type Node,
  MarkerType,
} from "reactflow";
import type { Goal, Task } from "@/lib/types";

const statusColor: Record<string, string> = {
  pending: "var(--ade-fg-muted)",
  planning: "var(--ade-warning)",
  in_progress: "var(--ade-accent)",
  blocked: "var(--ade-danger)",
  review: "var(--ade-warning)",
  done: "var(--ade-success)",
  failed: "var(--ade-danger)",
};

/// Assign each task a depth (layer) based on its dependency chain.
function computeDepths(tasks: Task[]): Map<string, number> {
  const byId = new Map(tasks.map((t) => [t.id, t]));
  const memo = new Map<string, number>();
  const visit = (id: string, seen: Set<string>): number => {
    if (memo.has(id)) return memo.get(id)!;
    if (seen.has(id)) return 0;
    seen.add(id);
    const t = byId.get(id);
    if (!t || t.dependsOn.length === 0) {
      memo.set(id, 0);
      return 0;
    }
    const d = 1 + Math.max(...t.dependsOn.map((p) => visit(p, seen)));
    memo.set(id, d);
    return d;
  };
  tasks.forEach((t) => visit(t.id, new Set()));
  return memo;
}

export function TaskGraph({ goal }: { goal: Goal }) {
  const { nodes, edges } = useMemo(() => {
    const depths = computeDepths(goal.tasks);
    const perLayer = new Map<number, number>();

    const nodes: Node[] = goal.tasks.map((t) => {
      const depth = depths.get(t.id) ?? 0;
      const idx = perLayer.get(depth) ?? 0;
      perLayer.set(depth, idx + 1);
      return {
        id: t.id,
        position: { x: depth * 260, y: idx * 120 },
        data: { label: nodeLabel(t) },
        style: {
          background: "var(--ade-bg-elevated)",
          color: "var(--ade-fg)",
          border: `2px solid ${statusColor[t.status] ?? "var(--ade-border)"}`,
          borderRadius: 8,
          fontSize: 12,
          width: 220,
          padding: 8,
        },
      };
    });

    const edges: Edge[] = goal.tasks.flatMap((t) =>
      t.dependsOn.map((dep) => ({
        id: `${dep}-${t.id}`,
        source: dep,
        target: t.id,
        animated: t.status === "in_progress",
        markerEnd: { type: MarkerType.ArrowClosed },
        style: { stroke: "var(--ade-fg-muted)" },
      }))
    );

    return { nodes, edges };
  }, [goal]);

  return (
    <div className="h-full w-full">
      <ReactFlow nodes={nodes} edges={edges} fitView proOptions={{ hideAttribution: true }}>
        <Background color="var(--ade-border)" gap={20} />
        <Controls showInteractive={false} />
      </ReactFlow>
    </div>
  );
}

function nodeLabel(t: Task): ReactNode {
  return (
    <div>
      <div className="mb-1 flex items-center justify-between">
        <span className="font-semibold">{t.title}</span>
        <span
          className="rounded px-1 text-[10px] uppercase"
          style={{ background: statusColor[t.status], color: "#000" }}
        >
          {t.status}
        </span>
      </div>
      <div className="text-[10px] opacity-70">scope: {t.scope}</div>
    </div>
  );
}

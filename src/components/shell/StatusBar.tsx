import { Activity, DollarSign, Mic, Cpu } from "lucide-react";
import { useAgentStore } from "@/store/useAgentStore";
import { useVoiceStore } from "@/store/useVoiceStore";
import { useAppStore } from "@/store/useAppStore";
import { formatCost, formatTokens } from "@/lib/utils";

export function StatusBar() {
  const sessions = useAgentStore((s) => s.sessions);
  const voiceState = useVoiceStore((s) => s.state);
  const workspace = useAppStore((s) => s.workspace);

  const list = Object.values(sessions);
  const active = list.filter(
    (s) => s.status === "streaming" || s.status === "thinking" || s.status === "tool_call"
  ).length;
  const totalCost = list.reduce((acc, s) => acc + s.costUsd, 0);
  const totalTokens = list.reduce((acc, s) => acc + s.tokensIn + s.tokensOut, 0);

  return (
    <div className="flex h-6 items-center justify-between bg-accent px-3 text-2xs text-accent-fg">
      <div className="flex items-center gap-3">
        <span className="flex items-center gap-1">
          <Activity size={11} /> {active} running
        </span>
        <span>{list.length} agents</span>
        {workspace && <span className="opacity-80">{workspace.root}</span>}
      </div>
      <div className="flex items-center gap-3">
        <span className="flex items-center gap-1">
          <Cpu size={11} /> {formatTokens(totalTokens)} tok
        </span>
        <span className="flex items-center gap-1">
          <DollarSign size={11} /> {formatCost(totalCost)}
        </span>
        <span className="flex items-center gap-1 capitalize">
          <Mic size={11} /> {voiceState}
        </span>
      </div>
    </div>
  );
}

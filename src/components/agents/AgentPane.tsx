import { useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import { getMessages } from "@/lib/tauri";
import { useAgentStore } from "@/store/useAgentStore";
import { StatusDot } from "@/components/ui/StatusDot";
import { formatCost, formatTokens } from "@/lib/utils";
import { MessageList } from "./MessageList";
import { MessageInput } from "./MessageInput";

// Stable empty reference so the selector never returns a fresh array (which
// would fail Zustand's Object.is check and cause an infinite render loop).
const EMPTY: never[] = [];

export function AgentPane({ sessionId }: { sessionId: string }) {
  const session = useAgentStore((s) => s.sessions[sessionId]);
  const messages = useAgentStore((s) => s.messages[sessionId]) ?? EMPTY;
  const setMessages = useAgentStore((s) => s.setMessages);

  const { data } = useQuery({
    queryKey: ["messages", sessionId],
    queryFn: () => getMessages(sessionId),
  });

  useEffect(() => {
    if (data) setMessages(sessionId, data);
  }, [data, sessionId, setMessages]);

  if (!session) return null;

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex items-center justify-between border-b border-border bg-bg-elevated px-3 py-1.5">
        <div className="flex items-center gap-2">
          <StatusDot status={session.status} />
          <span className="text-[13px] font-medium">{session.title}</span>
          <span className="text-2xs text-fg-muted">
            {session.provider} · {session.model}
          </span>
        </div>
        <div className="flex items-center gap-3 text-2xs text-fg-muted">
          <span>{formatTokens(session.tokensIn + session.tokensOut)} tok</span>
          <span>{formatCost(session.costUsd)}</span>
        </div>
      </div>

      <MessageList messages={messages} />
      <MessageInput sessionId={sessionId} />
    </div>
  );
}

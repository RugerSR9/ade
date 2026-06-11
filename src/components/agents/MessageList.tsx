import { useEffect, useRef } from "react";
import { Bot, User, Wrench } from "lucide-react";
import type { Message } from "@/lib/types";
import { cn } from "@/lib/utils";

export function MessageList({ messages }: { messages: Message[] }) {
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  const visible = messages.filter((m) => m.role !== "system");

  return (
    <div className="allow-select flex-1 overflow-auto px-4 py-3">
      {visible.length === 0 && (
        <div className="mt-10 text-center text-sm text-fg-muted">
          Send a message to start the conversation.
        </div>
      )}
      {visible.map((m) => (
        <MessageRow key={m.id} message={m} />
      ))}
      <div ref={endRef} />
    </div>
  );
}

function MessageRow({ message }: { message: Message }) {
  const isUser = message.role === "user";
  const isTool = message.role === "tool";

  return (
    <div className="mb-4 flex gap-2.5">
      <div
        className={cn(
          "mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded",
          isUser ? "bg-accent text-accent-fg" : isTool ? "bg-bg-active" : "bg-success/20"
        )}
      >
        {isUser ? <User size={13} /> : isTool ? <Wrench size={13} /> : <Bot size={13} />}
      </div>
      <div className="min-w-0 flex-1">
        <div className="mb-0.5 text-2xs font-medium uppercase tracking-wide text-fg-muted">
          {isTool ? "Tool Result" : message.role}
        </div>
        {isTool ? (
          <pre className="overflow-x-auto whitespace-pre-wrap rounded bg-bg-panel p-2 font-mono text-2xs text-fg-muted">
            {message.content.slice(0, 4000)}
          </pre>
        ) : (
          <div className="whitespace-pre-wrap text-[13px] leading-relaxed">
            {message.content}
            {message.toolCalls?.map((tc) => (
              <div
                key={tc.id}
                className="mt-1.5 rounded border border-border bg-bg-panel px-2 py-1 font-mono text-2xs text-warning"
              >
                ⚙ {tc.name}({tc.arguments})
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

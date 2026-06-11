import { useState } from "react";
import { Send, Square, Mic } from "lucide-react";
import { sendMessage, cancelAgent, startListening, stopListening } from "@/lib/tauri";
import { useAgentStore } from "@/store/useAgentStore";
import { useVoiceStore } from "@/store/useVoiceStore";
import { IconButton } from "@/components/ui/IconButton";

export function MessageInput({ sessionId }: { sessionId: string }) {
  const [text, setText] = useState("");
  const status = useAgentStore((s) => s.sessions[sessionId]?.status);
  const voiceState = useVoiceStore((s) => s.state);
  const setVoiceSession = useVoiceStore((s) => s.setActiveSession);

  const busy =
    status === "streaming" || status === "thinking" || status === "tool_call";
  const listening = voiceState === "listening";

  const submit = async () => {
    const value = text.trim();
    if (!value || busy) return;
    setText("");
    await sendMessage(sessionId, value);
  };

  const toggleVoice = async () => {
    if (listening) {
      await stopListening();
    } else {
      setVoiceSession(sessionId);
      await startListening(sessionId);
    }
  };

  return (
    <div className="border-t border-border p-2.5">
      <div className="flex items-end gap-2 rounded-lg border border-border bg-bg px-2 py-1.5 focus-within:border-accent">
        <textarea
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              submit();
            }
          }}
          rows={1}
          placeholder="Message this agent…  (Enter to send, Shift+Enter for newline)"
          className="max-h-40 flex-1 resize-none bg-transparent py-1 text-[13px] outline-none"
        />
        <IconButton
          title={listening ? "Stop listening" : "Voice input"}
          onClick={toggleVoice}
          className={listening ? "text-danger" : ""}
        >
          <Mic size={16} />
        </IconButton>
        {busy ? (
          <IconButton title="Stop" onClick={() => cancelAgent(sessionId)} className="text-danger">
            <Square size={16} />
          </IconButton>
        ) : (
          <IconButton title="Send" onClick={submit} className="text-accent">
            <Send size={16} />
          </IconButton>
        )}
      </div>
    </div>
  );
}

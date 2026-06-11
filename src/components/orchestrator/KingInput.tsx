import { useState } from "react";
import { Crown, Send } from "lucide-react";
import { submitGoal } from "@/lib/tauri";
import { useOrchestratorStore } from "@/store/useOrchestratorStore";
import { Button } from "@/components/ui/Button";

export function KingInput() {
  const [prompt, setPrompt] = useState("");
  const [busy, setBusy] = useState(false);
  const setActiveGoal = useOrchestratorStore((s) => s.setActiveGoal);

  const submit = async () => {
    const value = prompt.trim();
    if (!value || busy) return;
    setBusy(true);
    try {
      const goal = await submitGoal(value);
      setActiveGoal(goal.id);
      setPrompt("");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="border-b border-border bg-bg-elevated p-3">
      <div className="mb-2 flex items-center gap-2 text-sm font-semibold">
        <Crown size={16} className="text-warning" />
        King Agent
      </div>
      <p className="mb-2 text-xs text-fg-muted">
        Describe a high-level goal. The King decomposes it into scoped tasks and
        spawns sub-agents to complete them in parallel.
      </p>
      <div className="flex items-end gap-2 rounded-lg border border-border bg-bg px-2 py-1.5 focus-within:border-accent">
        <textarea
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) submit();
          }}
          rows={2}
          placeholder="e.g. Build a hero website, a REST API, and a customer portal."
          className="flex-1 resize-none bg-transparent py-1 text-[13px] outline-none"
        />
        <Button variant="primary" size="sm" onClick={submit} disabled={busy}>
          <Send size={13} />
          {busy ? "Planning…" : "Summon"}
        </Button>
      </div>
    </div>
  );
}

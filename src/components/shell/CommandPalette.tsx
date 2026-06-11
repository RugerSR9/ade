import { useEffect, useMemo, useState } from "react";
import { useAppStore, type ViewId } from "@/store/useAppStore";
import { cn } from "@/lib/utils";

interface Command {
  id: string;
  label: string;
  hint?: string;
  run: () => void;
}

export function CommandPalette() {
  const open = useAppStore((s) => s.commandPaletteOpen);
  const setOpen = useAppStore((s) => s.setCommandPaletteOpen);
  const setActiveView = useAppStore((s) => s.setActiveView);
  const togglePanel = useAppStore((s) => s.togglePanel);
  const toggleSidebar = useAppStore((s) => s.toggleSidebar);

  const [query, setQuery] = useState("");
  const [index, setIndex] = useState(0);

  const commands: Command[] = useMemo(() => {
    const go = (v: ViewId, label: string): Command => ({
      id: `view:${v}`,
      label,
      hint: "View",
      run: () => setActiveView(v),
    });
    return [
      go("agents", "Go to Agents"),
      go("orchestrator", "Go to King Agent"),
      go("tasks", "Go to Tasks"),
      go("tools", "Go to Tools & MCP"),
      go("voice", "Go to Voice"),
      go("settings", "Go to Settings"),
      { id: "panel", label: "Toggle Bottom Panel", hint: "Layout", run: togglePanel },
      { id: "sidebar", label: "Toggle Sidebar", hint: "Layout", run: toggleSidebar },
    ];
  }, [setActiveView, togglePanel, toggleSidebar]);

  const filtered = commands.filter((c) =>
    c.label.toLowerCase().includes(query.toLowerCase())
  );

  useEffect(() => {
    if (open) {
      setQuery("");
      setIndex(0);
    }
  }, [open]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "p") {
        e.preventDefault();
        setOpen(true);
      }
      if (e.key === "Escape") setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setOpen]);

  if (!open) return null;

  const choose = (cmd: Command) => {
    cmd.run();
    setOpen(false);
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/30 pt-24"
      onClick={() => setOpen(false)}
    >
      <div
        className="w-[560px] overflow-hidden rounded-lg border border-border bg-bg-elevated shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <input
          autoFocus
          value={query}
          placeholder="Type a command…"
          onChange={(e) => {
            setQuery(e.target.value);
            setIndex(0);
          }}
          onKeyDown={(e) => {
            if (e.key === "ArrowDown") setIndex((i) => Math.min(i + 1, filtered.length - 1));
            if (e.key === "ArrowUp") setIndex((i) => Math.max(i - 1, 0));
            if (e.key === "Enter" && filtered[index]) choose(filtered[index]);
          }}
          className="w-full border-b border-border bg-transparent px-4 py-3 text-sm outline-none"
        />
        <div className="max-h-80 overflow-auto py-1">
          {filtered.map((c, i) => (
            <button
              key={c.id}
              onMouseEnter={() => setIndex(i)}
              onClick={() => choose(c)}
              className={cn(
                "flex w-full items-center justify-between px-4 py-2 text-left text-[13px]",
                i === index ? "bg-bg-active text-fg" : "text-fg-muted"
              )}
            >
              <span>{c.label}</span>
              {c.hint && <span className="text-2xs text-fg-muted">{c.hint}</span>}
            </button>
          ))}
          {filtered.length === 0 && (
            <div className="px-4 py-3 text-sm text-fg-muted">No matching commands</div>
          )}
        </div>
      </div>
    </div>
  );
}

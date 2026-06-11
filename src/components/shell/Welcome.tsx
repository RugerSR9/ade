import { FolderOpen, KeyRound, Crown, Bot } from "lucide-react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { openWorkspace } from "@/lib/tauri";
import { useAppStore } from "@/store/useAppStore";
import { Button } from "@/components/ui/Button";

export function Welcome() {
  const setWorkspace = useAppStore((s) => s.setWorkspace);
  const setActiveView = useAppStore((s) => s.setActiveView);

  const openFolder = async () => {
    try {
      const selected = await openDialog({ directory: true, multiple: false });
      if (typeof selected === "string") {
        setWorkspace(await openWorkspace(selected));
      }
    } catch (e) {
      console.error("open workspace failed", e);
      alert(`Could not open workspace:\n${e}`);
    }
  };

  return (
    <div className="flex h-full items-center justify-center bg-bg p-8">
      <div className="max-w-xl text-center">
        <div className="mb-2 text-3xl font-bold tracking-tight text-accent">ADE</div>
        <p className="mb-8 text-sm text-fg-muted">
          Agentic Development Environment — run many cloud agents in parallel,
          by text or voice, orchestrated by a King Agent.
        </p>

        <div className="mb-8 grid grid-cols-3 gap-3 text-left">
          <Feature icon={Bot} title="Parallel agents" text="Claude, ChatGPT, and Grok side by side." />
          <Feature icon={Crown} title="King Agent" text="Delegates goals to scoped sub-agents." />
          <Feature icon={KeyRound} title="Local & private" text="Keys in Credential Manager; on-device voice." />
        </div>

        <div className="flex items-center justify-center gap-2">
          <Button variant="primary" onClick={openFolder}>
            <FolderOpen size={15} /> Open a Workspace Folder
          </Button>
          <Button variant="subtle" onClick={() => setActiveView("settings")}>
            <KeyRound size={15} /> Add API Keys
          </Button>
        </div>
        <p className="mt-4 text-2xs text-fg-muted">
          Agents are scoped to the folder you open, like a project in VS Code.
        </p>
      </div>
    </div>
  );
}

function Feature({
  icon: Icon,
  title,
  text,
}: {
  icon: typeof Bot;
  title: string;
  text: string;
}) {
  return (
    <div className="rounded-lg border border-border bg-bg-elevated p-3">
      <Icon size={18} className="mb-1.5 text-accent" />
      <div className="text-[13px] font-medium">{title}</div>
      <div className="text-2xs text-fg-muted">{text}</div>
    </div>
  );
}

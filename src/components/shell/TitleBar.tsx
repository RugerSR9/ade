import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X, FolderOpen } from "lucide-react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { useAppStore } from "@/store/useAppStore";
import { openWorkspace } from "@/lib/tauri";
import { IconButton } from "@/components/ui/IconButton";

export function TitleBar() {
  const workspace = useAppStore((s) => s.workspace);
  const setWorkspace = useAppStore((s) => s.setWorkspace);

  const handleOpenFolder = async () => {
    try {
      const selected = await openDialog({ directory: true, multiple: false });
      if (typeof selected === "string") {
        const info = await openWorkspace(selected);
        setWorkspace(info);
      }
    } catch (e) {
      console.error("open workspace failed", e);
      alert(`Could not open workspace:\n${e}`);
    }
  };

  const win = getCurrentWindow();

  return (
    <div
      data-tauri-drag-region
      className="flex h-9 items-center justify-between border-b border-border bg-bg-elevated pl-3 pr-1 select-none"
    >
      <div className="flex items-center gap-3" data-tauri-drag-region>
        <span className="text-xs font-bold tracking-wide text-accent">ADE</span>
        <button
          onClick={handleOpenFolder}
          className="flex items-center gap-1.5 rounded px-2 py-0.5 text-xs text-fg-muted hover:bg-bg-hover hover:text-fg"
        >
          <FolderOpen size={13} />
          {workspace ? workspace.name : "Open Folder…"}
        </button>
      </div>

      <div className="flex items-center">
        <IconButton title="Minimize" onClick={() => win.minimize()}>
          <Minus size={14} />
        </IconButton>
        <IconButton title="Maximize" onClick={() => win.toggleMaximize()}>
          <Square size={12} />
        </IconButton>
        <IconButton
          title="Close"
          onClick={() => win.close()}
          className="hover:bg-danger hover:text-white"
        >
          <X size={14} />
        </IconButton>
      </div>
    </div>
  );
}

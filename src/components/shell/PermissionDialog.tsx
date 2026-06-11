import { useState } from "react";
import { ShieldAlert } from "lucide-react";
import { useAppStore } from "@/store/useAppStore";
import { respondPermission } from "@/lib/tauri";
import { Button } from "@/components/ui/Button";

export function PermissionDialog() {
  const queue = useAppStore((s) => s.permissionQueue);
  const resolve = useAppStore((s) => s.resolvePermission);
  const [remember, setRemember] = useState(false);

  const req = queue[0];
  if (!req) return null;

  const respond = async (approved: boolean) => {
    await respondPermission(req.id, approved, remember);
    resolve(req.id);
    setRemember(false);
  };

  return (
    <div className="fixed inset-0 z-[60] flex items-center justify-center bg-black/50">
      <div className="w-[460px] rounded-lg border border-border bg-bg-elevated shadow-2xl">
        <div className="flex items-center gap-2 border-b border-border px-4 py-3">
          <ShieldAlert size={18} className="text-warning" />
          <h2 className="text-sm font-semibold">Tool permission required</h2>
        </div>
        <div className="p-4">
          <p className="mb-2 text-[13px]">{req.rationale}</p>
          <div className="mb-3 rounded border border-border bg-bg-panel p-2 font-mono text-2xs">
            <div className="text-accent">{req.toolName}</div>
            <div className="mt-1 whitespace-pre-wrap text-fg-muted">{req.arguments}</div>
          </div>
          <label className="flex items-center gap-2 text-xs text-fg-muted">
            <input
              type="checkbox"
              checked={remember}
              onChange={(e) => setRemember(e.target.checked)}
            />
            Remember my choice for this tool
          </label>
        </div>
        <div className="flex justify-end gap-2 border-t border-border px-4 py-3">
          <Button variant="ghost" onClick={() => respond(false)}>
            Deny
          </Button>
          <Button variant="primary" onClick={() => respond(true)}>
            Allow
          </Button>
        </div>
      </div>
    </div>
  );
}

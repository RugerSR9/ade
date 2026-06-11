import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Plus, Trash2, Server, Wrench } from "lucide-react";
import {
  listTools,
  listMcpServers,
  addMcpServer,
  removeMcpServer,
  setMcpEnabled,
} from "@/lib/tauri";
import type { McpServerConfig } from "@/lib/types";
import { Button } from "@/components/ui/Button";
import { Modal } from "@/components/ui/Modal";
import { Field, Select, TextInput } from "@/components/ui/Field";
import { IconButton } from "@/components/ui/IconButton";
import { shortId } from "@/lib/utils";

export function ToolsView() {
  const qc = useQueryClient();
  const [dialogOpen, setDialogOpen] = useState(false);

  const { data: tools = [] } = useQuery({ queryKey: ["tools"], queryFn: listTools });
  const { data: servers = [] } = useQuery({
    queryKey: ["mcpServers"],
    queryFn: listMcpServers,
  });

  const refresh = () => {
    qc.invalidateQueries({ queryKey: ["tools"] });
    qc.invalidateQueries({ queryKey: ["mcpServers"] });
  };

  return (
    <div className="h-full overflow-auto p-4">
      <section className="mb-6">
        <div className="mb-2 flex items-center justify-between">
          <h2 className="flex items-center gap-2 text-sm font-semibold">
            <Server size={15} /> MCP Servers
          </h2>
          <Button size="sm" onClick={() => setDialogOpen(true)}>
            <Plus size={13} /> Add Server
          </Button>
        </div>
        <div className="space-y-2">
          {servers.length === 0 && (
            <p className="text-xs text-fg-muted">
              No MCP servers configured. Add one to give agents extra tools.
            </p>
          )}
          {servers.map((s) => (
            <div
              key={s.id}
              className="flex items-center gap-3 rounded-lg border border-border bg-bg-elevated p-3"
            >
              <input
                type="checkbox"
                checked={s.enabled}
                onChange={async (e) => {
                  await setMcpEnabled(s.id, e.target.checked);
                  refresh();
                }}
              />
              <div className="flex-1">
                <div className="text-[13px] font-medium">{s.name}</div>
                <div className="text-2xs text-fg-muted">
                  {s.transport === "stdio"
                    ? `${s.command} ${(s.args ?? []).join(" ")}`
                    : s.url}
                </div>
              </div>
              <IconButton
                title="Remove"
                onClick={async () => {
                  await removeMcpServer(s.id);
                  refresh();
                }}
              >
                <Trash2 size={14} />
              </IconButton>
            </div>
          ))}
        </div>
      </section>

      <section>
        <h2 className="mb-2 flex items-center gap-2 text-sm font-semibold">
          <Wrench size={15} /> Available Tools
        </h2>
        <div className="grid grid-cols-2 gap-2">
          {tools.map((t) => (
            <div
              key={`${t.source}-${t.name}`}
              className="rounded-lg border border-border bg-bg-elevated p-2.5"
            >
              <div className="flex items-center justify-between">
                <span className="font-mono text-xs">{t.name}</span>
                <span className="text-2xs text-fg-muted">
                  {t.source}
                  {t.dangerous ? " · needs approval" : ""}
                </span>
              </div>
              <p className="mt-0.5 text-2xs text-fg-muted">{t.description}</p>
            </div>
          ))}
        </div>
      </section>

      <AddServerDialog
        open={dialogOpen}
        onClose={() => setDialogOpen(false)}
        onAdded={() => {
          setDialogOpen(false);
          refresh();
        }}
      />
    </div>
  );
}

function AddServerDialog({
  open,
  onClose,
  onAdded,
}: {
  open: boolean;
  onClose: () => void;
  onAdded: () => void;
}) {
  const [name, setName] = useState("");
  const [transport, setTransport] = useState<"stdio" | "http">("stdio");
  const [command, setCommand] = useState("");
  const [args, setArgs] = useState("");
  const [url, setUrl] = useState("");

  const submit = async () => {
    const cfg: McpServerConfig = {
      id: shortId(),
      name: name || "MCP Server",
      transport,
      command: transport === "stdio" ? command : undefined,
      args: transport === "stdio" ? args.split(" ").filter(Boolean) : undefined,
      url: transport === "http" ? url : undefined,
      enabled: true,
    };
    await addMcpServer(cfg);
    setName("");
    setCommand("");
    setArgs("");
    setUrl("");
    onAdded();
  };

  return (
    <Modal open={open} title="Add MCP Server" onClose={onClose}>
      <Field label="Name">
        <TextInput value={name} onChange={(e) => setName(e.target.value)} placeholder="e.g. Git tools" />
      </Field>
      <Field label="Transport">
        <Select value={transport} onChange={(e) => setTransport(e.target.value as "stdio" | "http")}>
          <option value="stdio">stdio (local command)</option>
          <option value="http">streamable HTTP</option>
        </Select>
      </Field>
      {transport === "stdio" ? (
        <>
          <Field label="Command">
            <TextInput value={command} onChange={(e) => setCommand(e.target.value)} placeholder="npx" />
          </Field>
          <Field label="Arguments (space-separated)">
            <TextInput value={args} onChange={(e) => setArgs(e.target.value)} placeholder="-y @modelcontextprotocol/server-filesystem ." />
          </Field>
        </>
      ) : (
        <Field label="URL">
          <TextInput value={url} onChange={(e) => setUrl(e.target.value)} placeholder="https://example.com/mcp" />
        </Field>
      )}
      <div className="mt-2 flex justify-end gap-2">
        <Button variant="ghost" onClick={onClose}>
          Cancel
        </Button>
        <Button variant="primary" onClick={submit}>
          Add Server
        </Button>
      </div>
    </Modal>
  );
}

import { useEffect, useState } from "react";
import { Modal } from "@/components/ui/Modal";
import { Button } from "@/components/ui/Button";
import { Field, Select, TextInput } from "@/components/ui/Field";
import { createAgent } from "@/lib/tauri";
import { useAgentStore } from "@/store/useAgentStore";
import { useSettingsStore } from "@/store/useSettingsStore";
import type { ProviderKind } from "@/lib/types";

export function NewAgentDialog({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const providers = useSettingsStore((s) => s.providers);
  const settings = useSettingsStore((s) => s.settings);
  const upsertSession = useAgentStore((s) => s.upsertSession);
  const openPane = useAgentStore((s) => s.openPane);

  const [title, setTitle] = useState("");
  const [provider, setProvider] = useState<ProviderKind>(settings.defaultProvider);
  const [model, setModel] = useState(settings.defaultModel);
  const [systemPrompt, setSystemPrompt] = useState("");
  const [busy, setBusy] = useState(false);

  const providerInfo = providers.find((p) => p.kind === provider);
  const models = providerInfo?.models ?? [];

  useEffect(() => {
    if (models.length && !models.some((m) => m.id === model)) {
      setModel(models[0].id);
    }
  }, [provider, models, model]);

  const handleCreate = async () => {
    setBusy(true);
    try {
      const session = await createAgent({
        title: title || undefined,
        provider,
        model,
        systemPrompt: systemPrompt || undefined,
      });
      upsertSession(session);
      openPane(session.id);
      onClose();
      setTitle("");
      setSystemPrompt("");
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal open={open} title="New Agent" onClose={onClose}>
      <Field label="Title">
        <TextInput
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          placeholder="e.g. Research assistant"
        />
      </Field>

      <div className="grid grid-cols-2 gap-3">
        <Field label="Provider">
          <Select
            value={provider}
            onChange={(e) => setProvider(e.target.value as ProviderKind)}
          >
            {providers.map((p) => (
              <option key={p.kind} value={p.kind} disabled={!p.configured}>
                {p.label}
                {p.configured ? "" : " (no key)"}
              </option>
            ))}
          </Select>
        </Field>
        <Field label="Model">
          <Select value={model} onChange={(e) => setModel(e.target.value)}>
            {models.map((m) => (
              <option key={m.id} value={m.id}>
                {m.label}
              </option>
            ))}
          </Select>
        </Field>
      </div>

      <Field label="System prompt (optional)">
        <textarea
          value={systemPrompt}
          onChange={(e) => setSystemPrompt(e.target.value)}
          rows={4}
          placeholder="Describe how this agent should behave…"
          className="w-full resize-none rounded border border-border bg-bg px-2.5 py-1.5 text-[13px] outline-none focus:border-accent"
        />
      </Field>

      <div className="mt-2 flex justify-end gap-2">
        <Button variant="ghost" onClick={onClose}>
          Cancel
        </Button>
        <Button variant="primary" onClick={handleCreate} disabled={busy || !providerInfo?.configured}>
          Create Agent
        </Button>
      </div>
    </Modal>
  );
}

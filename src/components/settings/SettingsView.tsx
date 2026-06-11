import { useEffect, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { Check, KeyRound } from "lucide-react";
import {
  saveSettings,
  setApiKey,
  clearApiKey,
  listProviders,
} from "@/lib/tauri";
import type { ProviderKind } from "@/lib/types";
import { useSettingsStore } from "@/store/useSettingsStore";
import { Button } from "@/components/ui/Button";
import { Field, Select, TextInput } from "@/components/ui/Field";

const KEYED_PROVIDERS: { kind: ProviderKind; label: string; url: string }[] = [
  { kind: "anthropic", label: "Anthropic (Claude)", url: "console.anthropic.com" },
  { kind: "openai", label: "OpenAI (ChatGPT)", url: "platform.openai.com" },
  { kind: "xai", label: "xAI (Grok)", url: "console.x.ai" },
];

export function SettingsView() {
  const qc = useQueryClient();
  const settings = useSettingsStore((s) => s.settings);
  const providers = useSettingsStore((s) => s.providers);
  const setSettings = useSettingsStore((s) => s.setSettings);
  const setProviders = useSettingsStore((s) => s.setProviders);

  const [keyInputs, setKeyInputs] = useState<Record<string, string>>({});

  const refreshProviders = async () => {
    const p = await listProviders();
    setProviders(p);
    qc.invalidateQueries({ queryKey: ["providers"] });
  };

  useEffect(() => {
    refreshProviders();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const persist = async (next = settings) => {
    setSettings(next);
    await saveSettings(next);
  };

  const saveKey = async (kind: ProviderKind) => {
    const key = keyInputs[kind]?.trim();
    if (!key) return;
    await setApiKey(kind, key);
    setKeyInputs((s) => ({ ...s, [kind]: "" }));
    await refreshProviders();
  };

  const defaultModels =
    providers.find((p) => p.kind === settings.defaultProvider)?.models ?? [];

  return (
    <div className="mx-auto h-full max-w-2xl overflow-auto p-6">
      <h1 className="mb-5 text-base font-semibold">Settings</h1>

      <section className="mb-6">
        <h2 className="mb-2 flex items-center gap-2 text-sm font-semibold">
          <KeyRound size={15} /> API Keys
        </h2>
        <p className="mb-3 text-xs text-fg-muted">
          Keys are stored in the Windows Credential Manager, never in plain text.
        </p>
        <div className="space-y-3">
          {KEYED_PROVIDERS.map((p) => {
            const configured = providers.find((x) => x.kind === p.kind)?.configured;
            return (
              <div key={p.kind} className="rounded-lg border border-border bg-bg-elevated p-3">
                <div className="mb-1.5 flex items-center justify-between">
                  <span className="text-[13px] font-medium">{p.label}</span>
                  {configured ? (
                    <span className="flex items-center gap-1 text-2xs text-success">
                      <Check size={12} /> configured
                    </span>
                  ) : (
                    <span className="text-2xs text-fg-muted">{p.url}</span>
                  )}
                </div>
                <div className="flex gap-2">
                  <TextInput
                    type="password"
                    placeholder={configured ? "••••••••  (replace)" : "Paste API key"}
                    value={keyInputs[p.kind] ?? ""}
                    onChange={(e) =>
                      setKeyInputs((s) => ({ ...s, [p.kind]: e.target.value }))
                    }
                  />
                  <Button onClick={() => saveKey(p.kind)}>Save</Button>
                  {configured && (
                    <Button
                      variant="ghost"
                      onClick={async () => {
                        await clearApiKey(p.kind);
                        await refreshProviders();
                      }}
                    >
                      Clear
                    </Button>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </section>

      <section className="mb-6">
        <h2 className="mb-3 text-sm font-semibold">Defaults</h2>
        <div className="grid grid-cols-2 gap-3">
          <Field label="Default provider">
            <Select
              value={settings.defaultProvider}
              onChange={(e) =>
                persist({ ...settings, defaultProvider: e.target.value as ProviderKind })
              }
            >
              {providers.map((p) => (
                <option key={p.kind} value={p.kind}>
                  {p.label}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Default model">
            <Select
              value={settings.defaultModel}
              onChange={(e) => persist({ ...settings, defaultModel: e.target.value })}
            >
              {defaultModels.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.label}
                </option>
              ))}
            </Select>
          </Field>
        </div>
        <Field label={`Max parallel agents: ${settings.maxParallelAgents}`} hint="Caps how many sub-agents the King runs concurrently.">
          <input
            type="range"
            min={1}
            max={32}
            value={settings.maxParallelAgents}
            onChange={(e) =>
              persist({ ...settings, maxParallelAgents: parseInt(e.target.value) })
            }
            className="w-full"
          />
        </Field>
      </section>

      <section>
        <h2 className="mb-3 text-sm font-semibold">Appearance</h2>
        <Field label="Theme">
          <Select
            value={settings.theme}
            onChange={(e) =>
              persist({ ...settings, theme: e.target.value as "dark" | "light" })
            }
          >
            <option value="dark">Dark</option>
            <option value="light">Light</option>
          </Select>
        </Field>
      </section>
    </div>
  );
}

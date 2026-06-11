import { useEffect, useState } from "react";
import { Mic, Volume2 } from "lucide-react";
import { getVoiceConfig, setVoiceConfig, speak } from "@/lib/tauri";
import type { VoiceConfig } from "@/lib/types";
import { useVoiceStore } from "@/store/useVoiceStore";
import { Button } from "@/components/ui/Button";
import { Field, TextInput } from "@/components/ui/Field";

export function VoiceView() {
  const [config, setConfig] = useState<VoiceConfig | null>(null);
  const voiceState = useVoiceStore((s) => s.state);
  const lastTranscript = useVoiceStore((s) => s.lastTranscript);

  useEffect(() => {
    getVoiceConfig().then(setConfig);
  }, []);

  if (!config) return null;

  const save = async (next: VoiceConfig) => {
    setConfig(next);
    await setVoiceConfig(next);
  };

  return (
    <div className="h-full overflow-auto p-4">
      <h2 className="mb-1 text-sm font-semibold">Voice</h2>
      <p className="mb-4 text-xs text-fg-muted">
        Fully local speech. STT runs on-device via Whisper; TTS uses native
        Windows voices. Current state:{" "}
        <span className="capitalize text-fg">{voiceState}</span>
      </p>

      <section className="mb-5 rounded-lg border border-border bg-bg-elevated p-3">
        <div className="mb-2 flex items-center gap-2 text-[13px] font-medium">
          <Mic size={15} /> Speech-to-Text (Whisper)
        </div>
        <label className="mb-2 flex items-center gap-2 text-xs">
          <input
            type="checkbox"
            checked={config.sttEnabled}
            onChange={(e) => save({ ...config, sttEnabled: e.target.checked })}
          />
          Enable microphone input (push-to-talk)
        </label>
        <Field label="Whisper model path (.bin)" hint="A GGML model, e.g. models/ggml-base.en.bin. Build with --features local-stt.">
          <TextInput
            value={config.sttModelPath ?? ""}
            onChange={(e) => save({ ...config, sttModelPath: e.target.value })}
            placeholder="models/ggml-base.en.bin"
          />
        </Field>
        <label className="flex items-center gap-2 text-xs">
          <input
            type="checkbox"
            checked={config.vadEnabled}
            onChange={(e) => save({ ...config, vadEnabled: e.target.checked })}
          />
          Voice activity detection
        </label>
      </section>

      <section className="mb-5 rounded-lg border border-border bg-bg-elevated p-3">
        <div className="mb-2 flex items-center gap-2 text-[13px] font-medium">
          <Volume2 size={15} /> Text-to-Speech (Windows voices)
        </div>
        <label className="mb-2 flex items-center gap-2 text-xs">
          <input
            type="checkbox"
            checked={config.ttsEnabled}
            onChange={(e) => save({ ...config, ttsEnabled: e.target.checked })}
          />
          Speak agent replies aloud
        </label>
        <Field label={`Speech rate: ${config.ttsRate.toFixed(1)}x`}>
          <input
            type="range"
            min={0.5}
            max={2}
            step={0.1}
            value={config.ttsRate}
            onChange={(e) => save({ ...config, ttsRate: parseFloat(e.target.value) })}
            className="w-full"
          />
        </Field>
        <Button size="sm" onClick={() => speak("Hello from A D E. Voice is working.")}>
          Test voice
        </Button>
      </section>

      {lastTranscript && (
        <div className="rounded-lg border border-border bg-bg-panel p-3 text-xs">
          <div className="mb-1 text-2xs uppercase text-fg-muted">Last transcript</div>
          {lastTranscript}
        </div>
      )}
    </div>
  );
}

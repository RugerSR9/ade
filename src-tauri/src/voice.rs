//! Local voice engine.
//!
//! - TTS: Windows native voices via the built-in `System.Speech` synthesizer
//!   (invoked through PowerShell), so it works with no extra native deps.
//! - STT: local Whisper (whisper.cpp via `whisper-rs`), compiled behind the
//!   `local-stt` feature since it needs a C++ toolchain and a GGML model.
//!
//! The engine emits `voice://state` and `voice://transcript` events; the UI
//! decides what to do with a transcript (e.g. send it to the active agent).

use crate::emitter::Emitter;
use crate::error::{AppError, AppResult};
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VoiceState {
    Off,
    Listening,
    Transcribing,
    Speaking,
}

impl VoiceState {
    fn as_str(&self) -> &'static str {
        match self {
            VoiceState::Off => "off",
            VoiceState::Listening => "listening",
            VoiceState::Transcribing => "transcribing",
            VoiceState::Speaking => "speaking",
        }
    }
}

pub struct VoiceEngine {
    state: Mutex<VoiceState>,
    model_path: Mutex<Option<String>>,
    #[cfg(feature = "local-stt")]
    recorder: Mutex<Option<stt::Recorder>>,
}

impl VoiceEngine {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(VoiceState::Off),
            model_path: Mutex::new(None),
            #[cfg(feature = "local-stt")]
            recorder: Mutex::new(None),
        }
    }

    pub fn set_model_path(&self, path: Option<String>) {
        *self.model_path.lock() = path;
    }

    fn set_state(&self, emitter: &Emitter, state: VoiceState) {
        *self.state.lock() = state;
        emitter.voice_state(state.as_str());
    }

    // ---- STT (push-to-talk: start records, stop transcribes) ----

    #[cfg(feature = "local-stt")]
    pub fn start_listening(&self, emitter: &Emitter, _session_id: &str) -> AppResult<()> {
        let rec = stt::Recorder::start()?;
        *self.recorder.lock() = Some(rec);
        self.set_state(emitter, VoiceState::Listening);
        Ok(())
    }

    #[cfg(feature = "local-stt")]
    pub fn stop_listening(&self, emitter: &Emitter, session_id: &str) -> AppResult<()> {
        let Some(rec) = self.recorder.lock().take() else {
            return Ok(());
        };
        self.set_state(emitter, VoiceState::Transcribing);
        let samples = rec.stop();
        let model = self
            .model_path
            .lock()
            .clone()
            .ok_or_else(|| AppError::Voice("no STT model configured".into()))?;
        let text = stt::transcribe(&model, &samples)?;
        emitter.voice_transcript(session_id, &text);
        self.set_state(emitter, VoiceState::Off);
        Ok(())
    }

    #[cfg(not(feature = "local-stt"))]
    pub fn start_listening(&self, _emitter: &Emitter, _session_id: &str) -> AppResult<()> {
        Err(AppError::Voice(
            "local STT is not enabled. Rebuild with `--features local-stt` and set a Whisper model path.".into(),
        ))
    }

    #[cfg(not(feature = "local-stt"))]
    pub fn stop_listening(&self, _emitter: &Emitter, _session_id: &str) -> AppResult<()> {
        Err(AppError::Voice("local STT is not enabled.".into()))
    }

    // ---- TTS ----

    pub fn speak(&self, emitter: &Emitter, text: &str, rate: f32, voice: Option<&str>) -> AppResult<()> {
        self.set_state(emitter, VoiceState::Speaking);
        let result = tts::speak(text, rate, voice);
        self.set_state(emitter, VoiceState::Off);
        result
    }

    pub fn stop_speaking(&self, emitter: &Emitter) -> AppResult<()> {
        tts::stop();
        self.set_state(emitter, VoiceState::Off);
        Ok(())
    }
}

impl Default for VoiceEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ---- TTS implementation ----

mod tts {
    use super::*;

    #[cfg(windows)]
    pub fn speak(text: &str, rate: f32, voice: Option<&str>) -> AppResult<()> {
        // Map a 0.5..2.0 multiplier onto System.Speech's -10..10 rate scale.
        let sapi_rate = (((rate - 1.0) * 10.0).round() as i32).clamp(-10, 10);
        let safe = text.replace('\'', "''");
        let voice_line = match voice {
            Some(v) if !v.is_empty() => {
                format!("$s.SelectVoice('{}');", v.replace('\'', "''"))
            }
            _ => String::new(),
        };
        let script = format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             {voice_line} $s.Rate = {sapi_rate}; $s.Speak('{safe}');"
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .spawn()
            .map_err(|e| AppError::Voice(format!("tts: {e}")))?;
        Ok(())
    }

    #[cfg(not(windows))]
    pub fn speak(_text: &str, _rate: f32, _voice: Option<&str>) -> AppResult<()> {
        Err(AppError::Voice("TTS is only implemented on Windows.".into()))
    }

    pub fn stop() {
        // Best-effort: terminate any speaking PowerShell host.
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("taskkill")
                .args(["/F", "/IM", "powershell.exe"])
                .spawn();
        }
    }
}

// ---- STT implementation (feature-gated) ----

#[cfg(feature = "local-stt")]
mod stt {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::mpsc;

    /// Owns a capture thread; sends collected samples back on stop.
    pub struct Recorder {
        stop_tx: mpsc::Sender<()>,
        samples_rx: mpsc::Receiver<Vec<f32>>,
    }

    impl Recorder {
        pub fn start() -> AppResult<Self> {
            let (stop_tx, stop_rx) = mpsc::channel::<()>();
            let (samples_tx, samples_rx) = mpsc::channel::<Vec<f32>>();

            // cpal streams are not Send; run on a dedicated thread.
            std::thread::spawn(move || {
                let host = cpal::default_host();
                let Some(device) = host.default_input_device() else {
                    let _ = samples_tx.send(Vec::new());
                    return;
                };
                let config = match device.default_input_config() {
                    Ok(c) => c,
                    Err(_) => {
                        let _ = samples_tx.send(Vec::new());
                        return;
                    }
                };
                let sample_rate = config.sample_rate().0;
                let channels = config.channels() as usize;
                let buffer = Arc::new(Mutex::new(Vec::<f32>::new()));
                let buf2 = buffer.clone();

                let stream = device.build_input_stream(
                    &config.into(),
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        let mut b = buf2.lock();
                        // Downmix to mono.
                        for frame in data.chunks(channels) {
                            let avg = frame.iter().sum::<f32>() / channels as f32;
                            b.push(avg);
                        }
                    },
                    move |err| eprintln!("audio stream error: {err}"),
                    None,
                );
                let stream = match stream {
                    Ok(s) => s,
                    Err(_) => {
                        let _ = samples_tx.send(Vec::new());
                        return;
                    }
                };
                let _ = stream.play();
                // Record until told to stop.
                let _ = stop_rx.recv();
                drop(stream);

                let raw = buffer.lock().clone();
                let resampled = resample_to_16k(&raw, sample_rate);
                let _ = samples_tx.send(resampled);
            });

            Ok(Recorder {
                stop_tx,
                samples_rx,
            })
        }

        pub fn stop(self) -> Vec<f32> {
            let _ = self.stop_tx.send(());
            self.samples_rx.recv().unwrap_or_default()
        }
    }

    /// Linear resample to whisper's required 16 kHz mono.
    fn resample_to_16k(input: &[f32], from_rate: u32) -> Vec<f32> {
        if from_rate == 16_000 || input.is_empty() {
            return input.to_vec();
        }
        let ratio = 16_000f32 / from_rate as f32;
        let out_len = (input.len() as f32 * ratio) as usize;
        let mut out = Vec::with_capacity(out_len);
        for i in 0..out_len {
            let src = i as f32 / ratio;
            let idx = src as usize;
            let frac = src - idx as f32;
            let a = input.get(idx).copied().unwrap_or(0.0);
            let b = input.get(idx + 1).copied().unwrap_or(a);
            out.push(a + (b - a) * frac);
        }
        out
    }

    pub fn transcribe(model_path: &str, samples: &[f32]) -> AppResult<String> {
        use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

        if samples.is_empty() {
            return Ok(String::new());
        }
        let ctx = WhisperContext::new_with_params(model_path, WhisperContextParameters::default())
            .map_err(|e| AppError::Voice(format!("whisper load: {e}")))?;
        let mut state = ctx
            .create_state()
            .map_err(|e| AppError::Voice(format!("whisper state: {e}")))?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some("en"));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        state
            .full(params, samples)
            .map_err(|e| AppError::Voice(format!("whisper run: {e}")))?;

        let n = state
            .full_n_segments()
            .map_err(|e| AppError::Voice(e.to_string()))?;
        let mut text = String::new();
        for i in 0..n {
            if let Ok(seg) = state.full_get_segment_text(i) {
                text.push_str(&seg);
            }
        }
        Ok(text.trim().to_string())
    }
}

# ADE — Agentic Development Environment

A high-performance, Windows-first desktop app for running **many cloud agents in
parallel** via text and voice. It looks like VS Code, but it is an *agent
cockpit* — there is no text editor or code view, just agents.

Built with **Tauri 2 + Rust + React** for a tiny footprint (~40–90 MB idle RAM,
~5–15 MB bundle) and a native tool/voice engine.

## Features

- **Parallel agents** across Claude (Anthropic), ChatGPT (OpenAI), and Grok
  (xAI), each streaming on its own async task. View them in tabs or a live grid.
- **King Agent orchestrator** — give it a high-level goal ("build a hero site, an
  API, and a customer portal") and it decomposes the work into a scoped task DAG,
  spawns a sub-agent per task (bounded by your parallelism budget), and
  aggregates the results.
- **Tool layer** — workspace-scoped filesystem, shell, and web tools, plus any
  **MCP server** (stdio or streamable HTTP) via the official `rmcp` SDK. Dangerous
  tools require per-tool approval (with optional "remember").
- **Local voice** — on-device speech-to-text (Whisper) and native Windows
  text-to-speech. Nothing leaves your machine.
- **Secure by design** — API keys live in the Windows Credential Manager; tools
  are sandboxed to the workspace root; Tauri capabilities restrict the frontend.

## Architecture

```
React UI (Vite/Tailwind/Zustand)  ──Tauri IPC/events──►  Rust core (tokio)
                                                          ├─ providers/  (Anthropic, OpenAI, xAI, CLI seam)
                                                          ├─ runtime     (parallel agent turns + tool loop)
                                                          ├─ king        (planner, task DAG, sub-agents)
                                                          ├─ tools/      (builtin + MCP, permissions)
                                                          ├─ voice       (Whisper STT, SAPI TTS)
                                                          └─ db + secrets (SQLite, Credential Manager)
```

## Prerequisites

- **Node.js** 18+ and **npm**
- **Rust** (stable) via [rustup](https://rustup.rs)
- **Tauri prerequisites** for Windows: the
  [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
  and **WebView2** (preinstalled on Windows 11).

## Getting started

```bash
# 1. Install JS dependencies
npm install

# 2. Generate app icons (one time) from any 1024x1024 PNG
npm run tauri icon path/to/icon.png

# 3. Run in development
npm run tauri:dev
```

Then in the app:

1. Open **Settings** → paste your Anthropic / OpenAI / xAI API keys.
2. Click **Open Folder** to choose a workspace (agents are scoped to it).
3. Create an agent, or go to the **King Agent** view and summon a goal.

## Building a release (Windows installer)

```bash
npm run tauri:build
```

Produces an **NSIS installer** under `src-tauri/target/release/bundle/`.

### Auto-update

Update support is pre-wired in `src-tauri/tauri.conf.json` (`plugins.updater`).
Set `active: true`, add your release `endpoints`, and a signing `pubkey` to
enable it.

## Local voice (Whisper STT)

Text-to-speech works out of the box on Windows (System.Speech). On-device STT
uses whisper.cpp and is compiled behind a feature flag (it needs a C++ toolchain
and a model):

```bash
# Download a GGML model, e.g. ggml-base.en.bin, into ./models
# Then build with the feature enabled:
cd src-tauri
cargo build --features local-stt
```

Set the model path in **Voice** settings. Use the mic button on an agent for
push-to-talk; the transcript is sent to that agent automatically.

## Adding MCP servers

In **Tools & MCP → Add Server**:

- **stdio**: e.g. command `npx`, args `-y @modelcontextprotocol/server-filesystem .`
- **HTTP**: a streamable HTTP MCP endpoint URL.

Enabled servers connect automatically and expose their tools to agents.

## Project layout

```
src/            React frontend (components, stores, lib)
src-tauri/      Rust backend
  src/
    providers/  provider adapters + model catalog
    tools/      builtin tools, MCP client, permissions
    runtime.rs  agent turn engine
    king.rs     King Agent orchestrator
    voice.rs    STT/TTS engine
    db.rs       SQLite persistence
    commands.rs Tauri command surface
```

## Notes

- Cross-platform is intentionally deferred. OS-specific pieces (TTS, keychain)
  sit behind seams so macOS/Linux can be added later without a core rewrite.
- The `cli` provider is a hybrid seam for wrapping agentic CLIs/SDKs (Claude
  Code, Codex, Cursor SDK) behind the same interface as raw provider APIs.

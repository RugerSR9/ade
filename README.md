<div align="center">

# ADE — Agentic Development Environment

**A Windows-first desktop cockpit for running many cloud AI agents in parallel — by text and voice — coordinated by a King Agent orchestrator.**

It looks like VS Code, but there is no editor or code view. It is an *agent cockpit*: tabs and grids of live agents instead of files.

[![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![React](https://img.shields.io/badge/React-18-61DAFB?logo=react&logoColor=black)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-5-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?logo=windows&logoColor=white)](#prerequisites)

</div>

---

## Table of contents

- [What is ADE?](#what-is-ade)
- [Features](#features)
- [Screenshots](#screenshots)
- [Tech stack](#tech-stack)
- [Architecture](#architecture)
- [Prerequisites](#prerequisites)
- [Getting started](#getting-started)
- [Supported models](#supported-models)
- [Local voice (Whisper STT + Windows TTS)](#local-voice-whisper-stt--windows-tts)
- [Adding MCP servers](#adding-mcp-servers)
- [Building a release](#building-a-release-windows-installer)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Project layout](#project-layout)
- [Troubleshooting](#troubleshooting)
- [Roadmap & notes](#roadmap--notes)
- [Contributing](#contributing)
- [License](#license)

---

## What is ADE?

ADE lets you operate a fleet of cloud agents the way an IDE lets you operate files. You open a **workspace folder**, spin up agents backed by **Claude, ChatGPT, or Grok**, and run them **side by side** — each streaming independently. A **King Agent** can take a single high-level goal, break it into a dependency graph of scoped tasks, and dispatch a sub-agent per task.

It is built on **Tauri 2 + Rust** for a tiny footprint (≈40–90 MB idle RAM, ≈5–15 MB bundle) with a native tool and voice engine, and a **React + TypeScript** frontend styled to feel like VS Code.

## Features

- **🤖 Parallel agents** across Claude (Anthropic), ChatGPT (OpenAI), and Grok (xAI). Each agent streams on its own async task; view them in **tabs** or a live **grid**.
- **👑 King Agent orchestrator** — give it a high-level goal (e.g. *"build a hero site, an API, and a customer portal"*) and it decomposes the work into a **scoped task DAG**, spawns a sub-agent per task (bounded by your parallelism budget), and aggregates the results. The DAG is visualized with React Flow.
- **🛠️ Tool layer** — workspace-scoped **filesystem**, **shell**, and **web** tools, plus any **MCP server** (stdio or streamable HTTP) via the official `rmcp` SDK. Dangerous tools require **per-tool approval** (with optional "remember my choice").
- **🎙️ Local voice** — on-device **speech-to-text** (whisper.cpp) and native **Windows text-to-speech** (System.Speech). Nothing leaves your machine. Push-to-talk routes the transcript straight to the active agent.
- **🔐 Secure by design** — API keys live in the **Windows Credential Manager** (never on disk in plaintext); tools are sandboxed to the workspace root with path-traversal protection; Tauri capabilities restrict what the frontend can do.
- **📊 Cost & usage tracking** — per-agent token and USD cost accounting, surfaced live in the status bar.
- **🗂️ Project-based workspaces** — open a folder and every agent and tool is scoped to it, like a project in VS Code.

## Screenshots

> _Add screenshots/GIFs here once you have them, e.g._
>
> ```
> docs/screenshot-agents.png      # tabbed/grid agent view
> docs/screenshot-king.png        # King Agent task DAG
> docs/screenshot-tools.png       # Tools & MCP panel
> ```

## Tech stack

| Layer | Technology |
| --- | --- |
| **Shell / runtime** | [Tauri 2](https://tauri.app), Rust, [tokio](https://tokio.rs) |
| **Frontend** | React 18, TypeScript, [Vite](https://vitejs.dev), [Tailwind CSS](https://tailwindcss.com), [Zustand](https://github.com/pmndrs/zustand), [TanStack Query](https://tanstack.com/query) |
| **Visualization** | [React Flow](https://reactflow.dev) (task DAG), [dockview](https://dockview.dev), [xterm.js](https://xtermjs.org) |
| **Networking** | `reqwest` (streaming SSE), `eventsource-stream` |
| **Persistence** | `sqlx` + SQLite |
| **Secrets** | `keyring` (Windows Credential Manager) |
| **MCP** | `rmcp` (official Rust MCP SDK) |
| **Voice** | `whisper-rs` (STT, feature-gated) + Windows System.Speech (TTS) |

## Architecture

```
React UI (Vite / Tailwind / Zustand)  ──Tauri IPC + events──►  Rust core (tokio)
                                                                ├─ providers/  Anthropic, OpenAI, xAI, CLI seam
                                                                ├─ runtime     parallel agent turns + tool loop
                                                                ├─ king        planner, task DAG, sub-agents
                                                                ├─ tools/      builtin (fs/shell/web) + MCP, permissions
                                                                ├─ voice       Whisper STT, SAPI TTS
                                                                └─ db + secrets  SQLite, Credential Manager
```

The frontend never talks to provider APIs directly — it issues Tauri commands and subscribes to streaming events. All model calls, tool execution, and secret handling happen in the Rust core.

## Prerequisites

- **Node.js** 18+ and **npm**
- **Rust** (stable) via [rustup](https://rustup.rs) — `winget install Rustlang.Rustup`
- **Windows build tools:**
  - [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (the "Desktop development with C++" workload)
  - **WebView2** runtime (preinstalled on Windows 11)

## Getting started

```bash
# 1. Install JS dependencies
npm install

# 2. Generate app icons once from any 1024x1024 PNG (required before first run)
npm run tauri icon path/to/icon.png

# 3. Run in development (compiles the Rust core on first launch)
npm run tauri:dev
```

Then, in the app:

1. Open **Settings** and paste your **Anthropic / OpenAI / xAI** API keys (stored in Credential Manager).
2. Click **Open Folder** to choose a workspace — agents are scoped to it.
3. Create an agent and start chatting, **or** open the **King Agent** view and submit a goal.

## Supported models

The model catalog lives in [`src-tauri/src/providers/catalog.rs`](src-tauri/src/providers/catalog.rs) — edit it to add or update models and pricing.

| Provider | Models |
| --- | --- |
| **Anthropic** | Claude Opus 4.5, Claude Sonnet 4.5, Claude Haiku 4.5 |
| **OpenAI** | GPT-5.1, GPT-5.1 mini, o4 (reasoning) |
| **xAI** | Grok 4, Grok 4 Fast |

> The **CLI provider** is a hybrid adapter seam for wrapping agentic CLIs/SDKs (Claude Code, Codex, Cursor SDK, etc.) behind the same interface as the raw provider APIs.

## Local voice (Whisper STT + Windows TTS)

Text-to-speech works out of the box on Windows (System.Speech). On-device **speech-to-text** uses whisper.cpp and is compiled behind a feature flag, since it needs a C++ toolchain and a model file:

```bash
# Download a GGML model (e.g. ggml-base.en.bin) into ./models, then:
cd src-tauri
cargo build --features local-stt
```

Set the model path in **Voice** settings. Use the mic button on an agent for push-to-talk — the transcript is sent to that agent automatically.

## Adding MCP servers

In **Tools & MCP → Add Server**:

- **stdio** — e.g. command `npx`, args `-y @modelcontextprotocol/server-filesystem .`
- **HTTP** — a streamable HTTP MCP endpoint URL.

Enabled servers connect automatically on workspace open and expose their tools to agents (subject to the permission gate).

## Building a release (Windows installer)

```bash
npm run tauri:build
```

Produces an **NSIS installer** under `src-tauri/target/release/bundle/`.

### Auto-update

Update support is pre-wired in [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) (`plugins.updater`). Set `active: true`, add your release `endpoints`, and a signing `pubkey` to enable it.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl` + `Shift` + `P` | Open the command palette |
| `Esc` | Close the command palette / dialogs |

## Project layout

```
src/                React frontend
  components/        shell, agents, orchestrator, tools, voice, settings, ui
  store/             Zustand stores
  lib/               Tauri IPC wrappers, event subscriptions, types, utils
src-tauri/          Rust backend
  src/
    providers/       provider adapters + model catalog
    tools/           builtin tools, MCP client, permissions
    runtime.rs       agent turn engine (streaming + tool loop)
    king.rs          King Agent orchestrator
    voice.rs         STT/TTS engine
    db.rs            SQLite persistence
    secrets.rs       Credential Manager integration
    commands.rs      Tauri command surface (IPC)
  capabilities/      Tauri permission capabilities
  tauri.conf.json    app / bundle / updater config
```

## Troubleshooting

- **`cargo metadata ... program not found` on `tauri:dev`** — Rust isn't installed or isn't on `PATH`. Install via `winget install Rustlang.Rustup`, then reopen your terminal.
- **First run fails on missing icons** — run `npm run tauri icon path/to/1024x1024.png` once before `npm run tauri:dev`.
- **A panel shows an error instead of working** — the app has a root error boundary that surfaces render errors (message + stack) rather than going blank. Copy that text when filing an issue.
- **STT does nothing** — the `local-stt` feature is off by default; build with `--features local-stt` and set a GGML model path in Voice settings.

## Roadmap & notes

- Cross-platform support is intentionally deferred. OS-specific pieces (TTS, keychain) sit behind seams so macOS/Linux can be added later without a core rewrite.
- Provider integration is **hybrid**: raw APIs today, with an adapter seam for agentic CLIs/SDKs.

## Contributing

Issues and pull requests are welcome. For larger changes, please open an issue first to discuss the approach. When contributing Rust changes, run `cargo build` (and `cargo build --features local-stt` if touching voice); for the frontend, `npm run build` runs the TypeScript check and Vite build.

## License

No license has been specified yet. Add a `LICENSE` file (e.g. MIT or Apache-2.0) to define how others may use this project.

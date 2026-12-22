# Architecture

## Overview

Vienna is a two-process application:

```
┌──────────────────────────────┐         ┌──────────────────────────────┐
│  vienna (Rust binary)        │         │  vienna-engine (Python)      │
│                              │ stdin/  │                              │
│  clap CLI · ratatui TUI      │ stdout  │  agent loop · Ollama client  │
│  config.toml · SQLite ·      │ ──────► │  tool registry · integrations│
│  OS keychain · updater       │ JSON-   │  Gmail · Outlook · Calendar  │
│                              │ lines   │  Firecrawl · prompts         │
└──────────────────────────────┘         └──────────────────────────────┘
```

## Why Rust + Python

- **Rust** gives a single fast, safe, cross-platform binary for everything
  user-facing: argument parsing, terminal UI, config, local DB, credential
  storage, subprocess management, updates.
- **Python** is where the AI ecosystem lives: the agent loop, prompt
  engineering, and HTTP integrations are faster to build and iterate there.

## Engine protocol (v1)

Newline-delimited JSON on stdin/stdout:

```json
→ {"v":1,"id":"req-1","method":"chat","params":{"message":"...","_config":{...},"_secrets":{...}}}
← {"v":1,"id":"req-1","ok":true,"result":{"reply":"...","sources":[...]}}
← {"v":1,"id":"req-2","ok":false,"error":{"code":"not_configured","message":"..."}}
```

- `stdout` carries **only** protocol frames; logs go to `stderr`.
- Every request has an id; responses are matched asynchronously with
  per-request timeouts (120s default, 600s for chat).
- Engine crash ⇒ all pending requests fail cleanly; `kill_on_drop` ensures
  no orphan processes.
- Engine resolution order: `VIENNA_ENGINE_BIN` → bundled binary/package next
  to the executable → data-dir engine (+ bundled venv) → dev env overrides →
  installed `python -m vienna_engine`.

## Agent loop

`python/vienna_engine/agent/loop.py` implements a bounded tool-calling loop
(max 6 iterations): system prompt (profile + integrations + time) → Ollama
`/api/chat` with tool schemas → execute validated tools → feed results back →
final grounded answer with deduplicated sources.

Tools: `get_profile`, `list_unread_email`, `search_email`, `get_email`,
`list_calendar_events`, `create_calendar_event`, `delete_calendar_event`,
`web_search`, `scrape_url`, `add_task`, `list_tasks`.

Calendar mutations return a `requires_confirmation` preview unless
`confirmed=true` — the model must relay details and get user consent first.

## Local storage

SQLite (`rusqlite`, WAL mode) at the platform data dir:

- `profile` — key/value user profile
- `conversations`, `messages` — chat history
- `tasks` — follow-ups
- `kv` — misc preferences

Secrets never touch SQLite — they live in the OS keychain.

## Configuration flow

`vienna config` (Rust) performs OAuth flows itself (localhost callback
server), verifies each integration with real HTTP calls, stores secrets via
`keyring`, and writes `config.toml`. The Python engine receives
`_config`/`_secrets` per request — it holds no credentials at rest.

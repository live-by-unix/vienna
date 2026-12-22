# Architecture

Vienna is a two-process, local-first application.

```
┌──────────────────────────────┐         ┌──────────────────────────────┐
│  vienna (Rust)               │         │  vienna-engine (Python)      │
│                              │ stdin/  │                              │
│  clap · ratatui · config     │ stdout  │  agent loop · Ollama client  │
│  SQLite · OS keychain ·      │ ──────► │  tool registry · integrations│
│  engine lifecycle · updater  │ JSON-   │  Gmail · Outlook · Calendar  │
│                              │ lines   │  Firecrawl · prompts         │
└──────────────────────────────┘         └──────────────────────────────┘
```

## Responsibilities

**Rust (`crates/vienna-cli`)** owns everything user-facing: argument
parsing, the Ratatui TUI, `config.toml`, the SQLite database, OS credential
storage, OAuth flows, engine subprocess management, update checks, and
release packaging.

**Python (`python/vienna_engine`)** owns the intelligence: the agent loop,
system prompts, context assembly, Ollama HTTP API communication, tool
execution, and all third-party integrations.

## Engine protocol (v1)

Newline-delimited JSON on stdin/stdout. Python's stdout carries only
protocol frames; diagnostics go to stderr. Requests have ids and structured
`{code, message}` errors; calls have timeouts; a crashed engine fails all
pending requests cleanly and is never left orphaned.

## Agent loop

Bounded iterations (max 6): system prompt built from profile + enabled
integrations + current time → Ollama `/api/chat` with tool schemas →
validated tool execution → results fed back → final grounded answer with
deduplicated sources. Calendar mutations return a confirmation preview
unless explicitly confirmed.

## Storage & secrets

- SQLite at the platform data dir: profile, conversations, messages, tasks.
- Secrets in the OS keychain, passed to the engine per-request over the
  local pipe — never written to disk by the engine.

Full details: [docs/architecture](/docs/architecture.md)

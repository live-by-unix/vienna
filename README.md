<div align="center">

```
  _    _____ _____ _   _ _   _    _
 | |  |_   _| ____| \ | | \ | |  / \
 | |    | | |  _| |  \| |  \| | / _ \
 | |___ | | | |___| |\  | |\  |/ ___ \
 |_____| |_| |_____|_| \_|_| \_/_/   \_\
```

# Vienna

**Your life. Your data. Your AI.**

[![CI](https://github.com/live-by-unix/vienna/actions/workflows/ci.yml/badge.svg)](https://github.com/live-by-unix/vienna/actions/workflows/ci.yml)
[![License: BSD-3-Clause](https://img.shields.io/badge/License-BSD--3--Clause-blue.svg)](LICENSE)
[![Website](https://img.shields.io/badge/website-live--by--unix.github.io%2Fvienna-8b5cf6)](https://live-by-unix.github.io/vienna/)

Vienna is an open-source, **local-first** personal AI agent that lives in your
terminal. Powered by [Ollama](https://ollama.com), it connects your email,
calendar, personal profile, and web research into one intelligent assistant —
with all AI inference running on your machine.

[Website](https://live-by-unix.github.io/vienna/) ·
[Documentation](https://live-by-unix.github.io/vienna/docs/) ·
[Releases](https://github.com/live-by-unix/vienna/releases) ·
[Report a bug](https://github.com/live-by-unix/vienna/issues)

</div>

---

## What Vienna does

```bash
vienna config     # one-time setup wizard
vienna chat       # talk to your personal AI
```

Ask things like:

- *"Summarize my unread emails."*
- *"What does my day look like tomorrow?"*
- *"Do I have anything planned this weekend?"*
- *"Find interesting activities near me."*
- *"What emails require a response?"*
- *"Schedule a meeting with Alex tomorrow at 2 PM."*
- *"Recommend something interesting based on my interests."*

Vienna is a real tool-using agent: it decides which integrations are relevant,
retrieves actual data, reasons over it locally with your Ollama model, and
cites its sources. It never invents emails, events, or web findings.

## Features

- **Local AI only** — inference runs through your Ollama instance. No data is
  sent to remote model providers.
- **Email** — Gmail or Outlook (Microsoft 365), read-only: unread lists,
  search, full message bodies.
- **Google Calendar** — event listing, availability checks, conflict
  detection, and event creation/update/delete **with explicit confirmation**.
- **Web research** — [Firecrawl](https://firecrawl.dev)-powered search and
  page extraction with source attribution.
- **Personal profile** — `vienna whoareu` stores your context locally; it
  personalizes answers without being stuffed into every prompt.
- **Daily briefing** — `vienna summarize` produces a unified email +
  calendar + priorities report.
- **Tasks** — AI-suggested follow-ups stored locally.
- **Terminal-native** — Ratatui interfaces (`--tui`), scrollable viewers,
  `--dumpall` for piping, `NO_COLOR` support.
- **Privacy-first** — secrets in the OS keychain (macOS Keychain, Windows
  Credential Manager, Linux Secret Service), local SQLite storage, no
  telemetry, no analytics, no tracking.
- **Self-updating** — `vienna update` checks official GitHub releases,
  verifies SHA-256 checksums, and smoke-tests binaries before installing.

## Installation

### Prebuilt binaries (recommended)

```bash
curl -fsSL https://raw.githubusercontent.com/live-by-unix/vienna/main/scripts/install.sh -o /tmp/vienna-install.sh
less /tmp/vienna-install.sh   # review what it does
bash /tmp/vienna-install.sh
```

Or download an archive manually from
[Releases](https://github.com/live-by-unix/vienna/releases) and extract it —
each archive contains the `vienna` binary plus the Python engine with
vendored dependencies. Any `python3` on your PATH (3.9+) can run it —
no Rust, Cargo, pip, or venv setup needed.

| Platform | Asset |
|---|---|
| macOS Apple Silicon | `vienna-*-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `vienna-*-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `vienna-*-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `vienna-*-aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `vienna-*-x86_64-pc-windows-msvc.zip` |

Verify `SHA256SUMS` before installing. The installer places `vienna` in
`~/.local/bin` and the engine in the platform data directory.

### From source

Requirements: Rust (stable), Python 3.12+, [Ollama](https://ollama.com).

```bash
git clone https://github.com/live-by-unix/vienna.git
cd vienna
cargo build --release -p vienna
pip install -e ".[dev]"          # engine deps (httpx)

# Point Vienna at the engine (dev mode):
export VIENNA_ENGINE_PYTHON="$PWD/.venv/bin/python"
export VIENNA_ENGINE_PATH="$PWD/python"
./target/release/vienna config
```

## Quick start

1. **Install and start Ollama**, then pull a model:

   ```bash
   ollama serve &
   ollama pull qwen3        # or llama3.1, gemma3, ...
   ```

2. **Configure Vienna**:

   ```bash
   vienna config
   ```

   The wizard walks you through Ollama, Firecrawl (optional), your email
   provider (Gmail *or* Outlook), Google Calendar (optional), and your time
   zone — verifying each connection for real before saving.

3. **Chat**:

   ```bash
   vienna chat
   ```

## Commands

| Command | Description |
|---|---|
| `vienna` | Home screen: status + interactive chat |
| `vienna config [--dumpall]` | Setup wizard / print config |
| `vienna chat [msg] [--tui] [--dumpall]` | Chat with your agent |
| `vienna whoareu [--dumpall]` | Personal profile editor |
| `vienna summarize [--tui] [--dumpall]` | Unified daily briefing |
| `vienna status` | Integration status |
| `vienna models` | List/select Ollama models |
| `vienna tasks [--tui] [--dumpall]` | Tasks & follow-ups |
| `vienna calendar [--days N]` | Upcoming events |
| `vienna email [--limit N]` | Unread email summary |
| `vienna research <query>` | Web research via Firecrawl |
| `vienna update [--check]` | Check/install updates |
| `vienna version` | Version & build info |
| `vienna doctor` | Diagnose everything |
| `vienna export [--output DIR]` | Export data as JSON |
| `vienna logout [--provider P]` | Revoke credentials |

Global flags: `--tui` (interactive Ratatui UI) and `--dumpall` (complete,
untruncated, pipe-friendly output).

## Architecture

```
┌─────────────────────────────────────────────┐
│  vienna (Rust)                              │
│  CLI · config · SQLite · keychain · TUI     │
│  spawns and manages the engine subprocess   │
└──────────────────┬──────────────────────────┘
                   │ JSON-lines over stdin/stdout (protocol v1)
┌──────────────────▼──────────────────────────┐
│  vienna-engine (Python)                     │
│  agent loop · tool registry · prompts       │
│  Ollama · Gmail · Outlook · Calendar ·      │
│  Firecrawl                                  │
└─────────────────────────────────────────────┘
```

- **Rust** owns the executable, CLI, config, SQLite, OS credential storage,
  engine lifecycle, logging, updates, and packaging.
- **Python** owns agent orchestration, Ollama communication, integrations,
  context assembly, and source attribution.
- Secrets live in the OS keychain and are passed to the engine only over the
  local stdin pipe — never written to config files, logs, or prompts.

See [docs/architecture.md](https://live-by-unix.github.io/vienna/docs/architecture)
for details.

## Security & privacy

- **All AI inference is local** (Ollama). Vienna never sends prompts or data
  to remote model providers.
- External network access happens **only** for the integrations you enable:
  Gmail, Outlook, Google Calendar, Firecrawl, and GitHub (updates).
- Credentials are stored in the OS credential store, never in plaintext.
- Email/web content is treated as **untrusted data** — prompt-injection
  resistant by design.
- Calendar writes require explicit user confirmation.
- No telemetry, analytics, or tracking of any kind.

Read more: [Privacy](https://live-by-unix.github.io/vienna/docs/privacy) ·
[Security](https://live-by-unix.github.io/vienna/docs/security)

## Data locations

| Platform | Config | Database |
|---|---|---|
| macOS | `~/Library/Application Support/dev.live-by-unix.vienna/config.toml` | `…/vienna.db` |
| Linux | `$XDG_CONFIG_HOME/dev.live-by-unix.vienna/` or `~/.config/…` | `$XDG_DATA_HOME/dev.live-by-unix.vienna/vienna.db` |
| Windows | `%APPDATA%\dev.live-by-unix.vienna\` | `%APPDATA%\dev.live-by-unix.vienna\vienna.db` |

Override with `VIENNA_CONFIG_DIR` / `VIENNA_DATA_DIR`.

## Development

```bash
scripts/test.sh      # fmt + clippy + cargo test + ruff + mypy + pytest
scripts/build.sh     # debug build
scripts/package.sh aarch64-apple-darwin dist/   # release bundle
```

See [docs/development.md](https://live-by-unix.github.io/vienna/docs/development)
and [CONTRIBUTING.md](CONTRIBUTING.md).

## Supported platforms

macOS (Apple Silicon, Intel), Linux (x86_64, ARM64), Windows (x86_64).
Requires Ollama; integrations require their respective accounts/credentials.

## License

BSD-3-Clause — see [LICENSE](LICENSE).

---

<div align="center">
Made with care · <a href="https://live-by-unix.github.io/vienna/">live-by-unix.github.io/vienna</a>
</div>

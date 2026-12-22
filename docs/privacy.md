# Privacy

Vienna is local-first. This page states exactly what stays on your machine
and what leaves it.

## Stays local

- **AI inference** — all prompts go to your Ollama instance
  (`http://localhost:11434` by default). No remote model provider is used,
  ever.
- **Profile, conversations, tasks** — stored in `vienna.db` (SQLite) in the
  platform data directory.
- **Secrets** — OS keychain only (never plaintext files).
- **Logs** — `RUST_LOG` output goes to stderr locally; secrets are scrubbed
  before anything could be logged.

## Leaves your machine (only what you enable)

| Destination | What is sent | When |
|---|---|---|
| Google APIs | OAuth tokens, API requests for Gmail/Calendar | configured integrations |
| Microsoft Graph | OAuth tokens, API requests for Outlook mail/events | configured integrations |
| Firecrawl | Your research query + scraped public URLs | `research`/agent web tools |
| GitHub | Version check / release download | `vienna update` |
| Ollama | Everything — but it's localhost | every AI call |

## What is never sent

- Email/calendar **contents** to Firecrawl or any third party.
- Credentials to Ollama prompts or logs.
- Any telemetry, analytics, or usage data — Vienna has none.

## Your controls

- `vienna logout --provider …` revokes tokens and deletes secrets.
- `vienna export` gives you a portable JSON copy.
- Delete `vienna.db` and the engine bundle to remove everything.
- `VIENNA_DATA_DIR`/`VIENNA_CONFIG_DIR` relocate all local state.

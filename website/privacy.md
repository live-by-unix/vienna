# Privacy & Security

## What stays on your machine

- **All AI inference** — prompts go only to your local Ollama instance.
  Vienna has no remote model provider and never will.
- **Profile, chats, tasks** — local SQLite (`vienna.db`).
- **Secrets** — OS keychain (macOS Keychain, Windows Credential Manager,
  Linux Secret Service). `config.toml` contains no secrets.
- **Logs** — local stderr only; secrets are scrubbed.

## What can leave your machine

Only when you enable the integration:

| Service | Data sent |
|---|---|
| Google (Gmail/Calendar) | OAuth tokens + API requests |
| Microsoft Graph (Outlook) | OAuth tokens + API requests |
| Firecrawl | Your research query + public URLs only |
| GitHub | Version metadata + release downloads (`vienna update`) |
| Ollama | Everything — but it's localhost |

Email and calendar **contents are never sent to Firecrawl** or any AI
provider other than your local model.

## Safeguards

- Minimal OAuth scopes (`gmail.readonly`, `calendar.readonly` +
  `calendar.events`, `Mail.Read`)
- Calendar create/update/delete require **explicit confirmation**
- Email/web content wrapped as untrusted data — cannot override instructions
- No telemetry, analytics, or tracking — none exists in the codebase
- `vienna update` verifies SHA-256 checksums and smoke-tests binaries

## Your controls

```bash
vienna logout --provider all   # revoke tokens, delete secrets
vienna export                  # portable JSON copy of your data
```

Or delete the data directory entirely.

Details: [Privacy](/docs/privacy.md) · [Security](/docs/security.md) ·
[SECURITY.md](https://github.com/live-by-unix/vienna/blob/main/SECURITY.md)

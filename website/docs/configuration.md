# Configuration

## `vienna config`

The interactive wizard configures, in order:

1. **Ollama** — server URL (default `http://localhost:11434`), model list and
   selection, optional inference test.
2. **Firecrawl** — API key (stored in the OS keychain), verified with a real
   search request.
3. **Email provider** — exactly one of **Gmail** or **Outlook**, or skip.
4. **Google Calendar** — optional; shares Google sign-in when Gmail is used.
   Lists your calendars and lets you pick one.
5. **Time zone** — IANA name (e.g. `Europe/Vienna`), used for "tomorrow" and
   scheduling.

Every integration is verified with a real API call before the wizard reports
success. `vienna config --dumpall` prints the current (non-secret)
configuration as JSON.

## config.toml reference

Location: platform config dir (see [README](https://github.com/live-by-unix/vienna#data-locations)).

```toml
ollama_url = "http://localhost:11434"
model = "qwen3:8b"
email_provider = "gmail"        # "gmail" | "outlook" | absent
google_client_id = "..."
calendar_id = "primary"
calendar_enabled = true
gmail_enabled = true
outlook_enabled = false
outlook_client_id = "..."
outlook_tenant = "common"
firecrawl_enabled = true
setup_complete = true
timezone = "Europe/Vienna"
```

`config.toml` **never contains secrets**. API keys and OAuth tokens live in
the OS credential store under the `vienna` service.

## OAuth apps you must create

### Google (Gmail and/or Calendar)

1. Go to <https://console.cloud.google.com/apis/credentials> → **Create
   credentials → OAuth client ID → Desktop app**.
2. Enable the APIs you need: **Gmail API** and/or **Google Calendar API**
   (APIs & Services → Library).
3. On the consent screen, add yourself as a test user (or publish the app).
4. Enter the client ID + secret in `vienna config`.

Scopes used: `gmail.readonly` (email), `calendar.readonly` +
`calendar.events` (calendar). Tokens are refreshed automatically; revoke at
<https://myaccount.google.com/permissions> or via `vienna logout --provider google`.

### Microsoft (Outlook)

1. Go to <https://portal.azure.com> → **Microsoft Entra ID → App registrations →
   New registration** (any name, *Accounts in any organizational directory and
   personal Microsoft accounts*).
2. Under **Authentication → Add platform → Mobile and desktop applications**,
   add redirect URI `http://localhost`.
3. **API permissions**: add Microsoft Graph delegated `Mail.Read`,
   `Calendars.Read`, `User.Read`, `offline_access`.
4. Enter the Application (client) ID in `vienna config`.

### Firecrawl

Get an API key at <https://firecrawl.dev> and paste it into `vienna config`.
Only your research queries are sent to Firecrawl — never email or calendar
contents.

## Environment variables

| Variable | Purpose |
|---|---|
| `VIENNA_DATA_DIR` | Override data dir (db, engine bundle) |
| `VIENNA_CONFIG_DIR` | Override config dir |
| `VIENNA_ENGINE_BIN` | Path to a `vienna-engine` executable |
| `VIENNA_ENGINE_PYTHON` / `VIENNA_ENGINE_PATH` | Dev overrides for the Python interpreter and package dir |
| `RUST_LOG` | Structured logging (e.g. `vienna=debug`) |
| `NO_COLOR` | Disable terminal colors |

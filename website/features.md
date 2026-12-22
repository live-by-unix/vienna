# Features

## The agent

Vienna is a real tool-using agent, not a chat wrapper. It runs a bounded
agent loop: intent → relevant data retrieval → local reasoning → tool
execution → grounded, source-cited answers.

- Structured tool registry with schema validation
- Max-iteration bound, per-call timeouts, size-capped results
- Source references for email, calendar, and web findings
- Conversation history persisted locally

## Integrations

| Integration | What Vienna does |
|---|---|
| **Ollama** | Local LLM inference — the only AI path |
| **Gmail** | Unread lists, search, full message bodies (read-only) |
| **Outlook** | Same capabilities via Microsoft Graph |
| **Google Calendar** | Events, availability, conflicts, booking with confirmation |
| **Firecrawl** | Web search + page scraping with source links |

## Commands

`config` · `chat` · `whoareu` · `summarize` · `status` · `models` · `tasks` ·
`calendar` · `email` · `research` · `update` · `version` · `doctor` ·
`export` · `logout` — all documented in the [CLI reference](/cli).

## Terminal experience

- Ratatui full-screen UI via `--tui`
- Scrollable result viewers
- `--dumpall` for complete, pipe-friendly output
- `NO_COLOR` support, spinner/progress indicators
- Consistent exit codes for scripting

## Security

- Secrets in OS keychain (macOS/Windows/Linux Secret Service)
- OAuth with minimal scopes, localhost callback flows
- Calendar writes require explicit user confirmation
- Untrusted email/web content fenced off from instructions
- Self-update verifies SHA-256 checksums and smoke-tests binaries

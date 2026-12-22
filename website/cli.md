# CLI reference

Global flags: `--tui` opens the Ratatui interface · `--dumpall` prints
complete, untruncated output suitable for piping.

Exit codes: `0` ok · `1` error · `2` usage · `3` not configured ·
`4` engine failure.

| Command | Description |
|---|---|
| `vienna` | Home screen: status, greeting, interactive chat REPL |
| `vienna config [--dumpall]` | Interactive setup wizard / print config JSON |
| `vienna chat [message] [--conversation ID] [--tui] [--dumpall]` | Chat with the agent |
| `vienna whoareu [--tui] [--dumpall]` | Personal profile editor |
| `vienna summarize [--tui] [--dumpall]` | Unified daily briefing |
| `vienna status` | Config summary + live Ollama/engine checks |
| `vienna models` | List Ollama models, change default |
| `vienna tasks [--tui] [--dumpall]` | Tasks & AI-suggested follow-ups |
| `vienna calendar [--days N] [--dumpall]` | Upcoming events |
| `vienna email [--limit N] [--dumpall]` | Unread email summary |
| `vienna research <query> [--dumpall]` | Web research via Firecrawl |
| `vienna update [--check]` | Check/install verified updates |
| `vienna version` | Version & build info |
| `vienna doctor` | Diagnose config, DB, credentials, Ollama, engine |
| `vienna export [--output DIR]` | Export data as JSON (no secrets) |
| `vienna logout [--provider P]` | Revoke provider credentials |

Machine-readable output: `--dumpall` emits JSON on stdout for
`summarize`, `email`, `calendar`, `tasks`, `whoareu`, `chat`.

See also: [docs/commands](/docs/commands.md) for details and examples.

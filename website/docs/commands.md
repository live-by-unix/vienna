# Commands

All commands support `--tui` (interactive Ratatui interface) and `--dumpall`
(complete, untruncated, pipe-friendly output) where meaningful.

Exit codes: `0` ok · `1` error · `2` usage · `3` not configured · `4` engine failure.

## `vienna`

Home screen: ASCII banner, version, Ollama status, model, integration status,
a greeting with real upcoming-event/unread counts, then an interactive chat
REPL. First run offers to launch `vienna config`.

## `vienna config [--dumpall]`

Interactive setup wizard — see [Configuration](configuration.md). `--dumpall`
prints the current config as JSON.

## `vienna chat [message] [--conversation ID]`

Chat with your agent. With a message argument, prints one answer; without,
enters the REPL (`exit` to quit). `--tui` opens the full-screen chat
interface. Conversations persist in the local SQLite database.

## `vienna whoareu [--dumpall]`

Profile editor: view, edit, delete, export, reset your personal profile.
Fields include name, location, time zone, occupation, interests, hobbies,
preferences, food, schedule, communication style, and free-form notes.

## `vienna summarize [--tui] [--dumpall]`

Unified briefing: unread email digest, today's/tomorrow's/upcoming events,
conflicts, and suggested priorities — all from real data. Sections that can't
be generated are marked unavailable.

## `vienna status`

Config summary plus live probes of Ollama and the Python engine.

## `vienna models`

Lists installed Ollama models and lets you change the default (saved to
config). Does not download models.

## `vienna tasks [--tui] [--dumpall]`

Open tasks stored locally, plus AI-suggested follow-ups derived from your
actual email/calendar data.

## `vienna calendar [--days N]`

Upcoming events from Google Calendar (or Outlook if configured), with times,
locations, and sources.

## `vienna email [--limit N]`

Unread email summary with sender, subject, date, and snippet.

## `vienna research <query>`

Web research via Firecrawl: titles, URLs, descriptions — with source links.

## `vienna update [--check]`

Checks GitHub Releases for a newer version. With confirmation, downloads the
platform archive, verifies SHA-256 against `SHA256SUMS`, smoke-tests the
binary (`vienna version`), then swaps it in (old binary kept as `.old`).

## `vienna version`

Version, build type, repository and protocol info.

## `vienna doctor`

Diagnostics: config validity, database health, credential store access,
Ollama reachability, installed model, engine protocol, network — each with an
actionable fix when something fails.

## `vienna export [--output DIR]`

Exports profile, tasks, and conversation metadata as timestamped JSON.
Never includes secrets or credentials.

## `vienna logout [--provider firecrawl|google|outlook|all]`

Revokes provider tokens where supported (Google token revocation) and deletes
local credentials from the OS keychain. Updates config accordingly.

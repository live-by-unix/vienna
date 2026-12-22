# FAQ

**Is my data sent to the cloud?**
Only to the specific services you connect (Gmail, Outlook, Google Calendar,
Firecrawl, GitHub for updates). AI inference is 100% local via Ollama.

**Do I need Python installed?**
No — release binaries bundle the engine and its dependencies. Any `python3`
on your PATH (3.9+) is enough; nothing else to install.

**Which Ollama models work?**
Any chat model; tool-calling support improves agent behavior. Recommended:
`qwen3:8b`, `llama3.1:8b`, `gemma3`. Run `vienna models` to switch.

**Can I use both Gmail and Outlook?**
No — Vienna is designed around exactly one email provider. Pick in
`vienna config`.

**Can Vienna send emails or delete events on its own?**
No. It is read-only for email, and every calendar write requires your
explicit confirmation in chat.

**Where is my data stored?**
`vienna.db` (SQLite) in the platform data dir — profile, chats, tasks.
Secrets in the OS keychain. See [Privacy](privacy.md).

**Does it work offline?**
Chat with your profile/tasks works offline if Ollama is local. Email,
calendar, and web research need network access to their services.

**How do I update?**
`vienna update` — checks GitHub Releases, verifies SHA-256, smoke-tests,
installs.

**Is there a GUI?**
No — Vienna is terminal-only by design (`--tui` gives a full-screen
interface inside the terminal).

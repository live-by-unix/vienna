# Getting started

## 1. Install Ollama and a model

```bash
# macOS
brew install ollama && ollama serve &
# or download from https://ollama.com

ollama pull qwen3
```

Any Ollama chat model works. `qwen3:8b`, `llama3.1:8b`, and `gemma3` are
good defaults; larger models handle multi-tool requests better.

## 2. Install Vienna

See [Installation](/installation). Then verify:

```bash
vienna doctor
```

## 3. Run the setup wizard

```bash
vienna config
```

The wizard configures — with real verification for each step:

1. **Ollama** — URL, model list, interactive selection, inference test
2. **Firecrawl** — optional API key for web research
3. **Email** — Gmail *or* Outlook (OAuth, read-only)
4. **Google Calendar** — optional; event read + confirmed booking
5. **Time zone** — for "tomorrow", scheduling, and conflicts

Every step can be skipped; integrations are independent.

## 4. Chat

```bash
vienna chat
```

Try:

- *"Summarize my unread emails."*
- *"What does my day look like tomorrow?"*
- *"Do I have anything planned this weekend?"*
- *"Find interesting activities near me."*
- *"Schedule a meeting with Alex tomorrow at 2 PM."* (asks for confirmation first)

Or jump straight into the full-screen UI with `vienna chat --tui`.

## 5. Make it yours

```bash
vienna whoareu      # your profile: interests, location, preferences
vienna summarize   # daily briefing: email + calendar + priorities
vienna tasks       # follow-ups Vienna suggested from real data
```

Next: [Commands reference](/cli) · [How chat works](/docs/chat.md) ·
[Troubleshooting](/docs/troubleshooting.md)

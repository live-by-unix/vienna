---
layout: home

hero:
  name: Vienna
  text: Your life. Your data. Your AI.
  tagline: An open-source, local-first personal AI agent that lives in your terminal. Powered by Ollama — email, calendar, profile and web research in one assistant.
  image:
    src: /logo.svg
    alt: Vienna
  actions:
    - theme: brand
      text: Get started
      link: /getting-started
    - theme: alt
      text: View on GitHub
      link: https://github.com/live-by-unix/vienna
    - theme: alt
      text: Documentation
      link: /docs/

features:
  - title: Local-first AI
    details: All inference runs on your Ollama instance. No prompts, emails, or personal data ever reach a remote model provider.
  - title: Email & Calendar
    details: Gmail or Outlook plus Google Calendar — read, summarize, search, and book events with explicit confirmation.
  - title: Real agent, real sources
    details: A bounded tool-calling loop retrieves actual data and cites sources. It never invents emails, events, or findings.
  - title: Web research
    details: Firecrawl-powered search and page extraction for recommendations, events, and answers — with links.
  - title: Your profile
    details: vienna whoareu stores your context locally so answers are personal without stuffing prompts.
  - title: Terminal-native
    details: Ratatui interfaces, scrollable viewers, --dumpall for piping, NO_COLOR support. No GUI, no accounts, no telemetry.

---

## See it in action

Real output from a working install (`vienna status` / `vienna doctor`):

<div class="terminal-demo">
<span class="prompt">$</span> vienna status<br>
<br>
Vienna status<br>
&nbsp;&nbsp;<span class="accent">●</span> Version&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;0.1.0<br>
&nbsp;&nbsp;<span class="accent">●</span> Model&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;qwen3:8b<br>
&nbsp;&nbsp;<span class="accent">●</span> Ollama URL&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http://localhost:11434<br>
&nbsp;&nbsp;<span class="dim">○</span> Email&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;not configured<br>
&nbsp;&nbsp;<span class="dim">○</span> Calendar&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;disabled<br>
&nbsp;&nbsp;<span class="dim">○</span> Firecrawl&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;disabled<br>
&nbsp;&nbsp;<span class="accent">●</span> Setup&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;complete<br>
<br>
Live checks<br>
<span class="ok">✓</span> Ollama is reachable<br>
<span class="ok">✓</span> Python engine is healthy
</div>

<div class="terminal-demo">
<span class="prompt">$</span> vienna doctor<br>
<br>
<span class="ok">✓</span> config.toml loads correctly<br>
<span class="ok">✓</span> SQLite database healthy<br>
<span class="ok">✓</span> OS credential store accessible<br>
<span class="ok">✓</span> Ollama reachable<br>
<span class="ok">✓</span> model 'qwen3:8b' is installed<br>
<span class="ok">✓</span> Python engine responded<br>
·&nbsp;&nbsp;engine version 0.1.0<br>
<span class="ok">✓</span> Outbound network works<br>
<br>
<span class="ok">✓ All checks passed.</span>
</div>

## Quick start

```bash
# 1. Install Ollama + a model
ollama pull qwen3

# 2. Install Vienna
curl -fsSL https://raw.githubusercontent.com/live-by-unix/vienna/main/scripts/install.sh -o /tmp/vienna-install.sh
bash /tmp/vienna-install.sh

# 3. Configure and chat
vienna config
vienna chat
```

## Built with

**Rust** for the CLI, TUI, config, SQLite and credential storage ·
**Python** for the agent loop and integrations ·
**Ollama** for local inference · **SQLite** for local data ·
OS keychain for secrets.

## Privacy, stated plainly

- AI inference: **100% local** (Ollama)
- Secrets: **OS keychain only**
- Telemetry: **none, ever**
- Network: only the integrations you enable (Gmail, Outlook, Calendar,
  Firecrawl, GitHub updates)

[Privacy details →](/privacy) · [Security model →](/docs/security.md)

## Releases & binaries

Prebuilt archives for macOS (arm64/x86_64), Linux (x86_64/arm64) and Windows
(x86_64), each bundling the Python engine + vendored deps — any `python3` on PATH works.
SHA-256 checksums published for every release.

[GitHub Releases →](https://github.com/live-by-unix/vienna/releases) ·
[Changelog →](/changelog)

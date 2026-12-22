# Changelog

All notable changes to Vienna are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-22

### Added

- Rust CLI (`vienna`) with clap: `config`, `chat`, `whoareu`, `summarize`,
  `status`, `models`, `tasks`, `calendar`, `email`, `research`, `update`,
  `version`, `doctor`, `export`, `logout`
- Python engine subprocess with versioned JSON-lines protocol
- Ollama integration (local inference only)
- Gmail (read-only) and Outlook/Microsoft Graph email integrations
- Google Calendar read + confirmed create/update/delete
- Firecrawl web research with source attribution
- Tool-using agent loop with bounded iterations and source collection
- Personal profile editor (`whoareu`) in local SQLite
- Unified daily briefing (`summarize`)
- Ratatui `--tui` interfaces and `--dumpall` output mode
- OS keychain credential storage (macOS/Windows/Linux)
- `vienna update` with SHA-256 verification and binary smoke tests
- Interactive OAuth flows with localhost callback for Google and Microsoft
- Comprehensive test suite: 18 Rust tests, 36 Python tests
- VitePress documentation site deployed to GitHub Pages
- Cross-platform release packaging with checksums

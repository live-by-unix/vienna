# Contributing

Vienna is BSD-3-Clause open source. Contributions of all kinds are welcome —
code, docs, bug reports, and ideas.

- **Repository:** <https://github.com/live-by-unix/vienna>
- **Issues:** <https://github.com/live-by-unix/vienna/issues>
- **Good first areas:** integrations, TUI polish, docs, tests

## Development setup

```bash
cargo build -p vienna
python3 -m venv .venv && .venv/bin/pip install -e ".[dev]"
export VIENNA_ENGINE_PYTHON="$PWD/.venv/bin/python"
export VIENNA_ENGINE_PATH="$PWD/python"
```

## Before you submit

```bash
scripts/test.sh
```

must pass completely: Rust fmt/clippy/tests, ruff, mypy strict, pytest.

## Ground rules

- Terminal-only — no GUI, no web dashboard
- No telemetry, no remote AI inference
- No secrets or personal data in code/tests
- Docs must match shipped behavior
- Security issues → private advisory, not public issues

Full guide: [docs/contributing](/docs/contributing.md) and
[docs/development](/docs/development.md)

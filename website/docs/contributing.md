# Contributing

Thanks for helping build Vienna. Issues and PRs are welcome at
<https://github.com/live-by-unix/vienna>.

## Development setup

See [docs/development.md](development.md). Quick version:

```bash
cargo build -p vienna
python3 -m venv .venv && .venv/bin/pip install -e ".[dev]"
export VIENNA_ENGINE_PYTHON="$PWD/.venv/bin/python"
export VIENNA_ENGINE_PATH="$PWD/python"
```

## Before submitting

```bash
scripts/test.sh
```

must pass: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
`ruff check`, `ruff format --check`, `mypy --strict`, `pytest`.

## Guidelines

- Keep the CLI terminal-only — no GUI, no web dashboard.
- No telemetry, analytics, or remote AI calls.
- Never commit secrets or real personal data; tests use mocks/fixtures.
- New engine protocol methods need matching Rust call sites and tests.
- Docs must match behavior — don't document unimplemented features.
- Conventional-ish commit messages are fine; keep PRs focused.

## Reporting security issues

Please do **not** open public issues for vulnerabilities — see
[SECURITY.md](https://github.com/live-by-unix/vienna/blob/main/SECURITY.md).

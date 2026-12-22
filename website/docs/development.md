# Development

## Layout

```
crates/vienna-cli/   Rust CLI (clap, tokio, rusqlite, keyring, ratatui)
python/vienna_engine/ Python engine (httpx, agent loop, integrations)
tests/python/        pytest suite (36 tests)
tests/integration/   end-to-end smoke scripts
docs/                this documentation
website/             VitePress site → GitHub Pages
scripts/             build/test/package/install helpers
```

## Setup

```bash
# Rust
cargo build -p vienna

# Python engine (dev)
python3 -m venv .venv
.venv/bin/pip install -e ".[dev]"
export VIENNA_ENGINE_PYTHON="$PWD/.venv/bin/python"
export VIENNA_ENGINE_PATH="$PWD/python"
```

## Test

```bash
scripts/test.sh    # fmt --check, clippy -D warnings, cargo test,
                   # ruff check + format --check, mypy strict, pytest
```

Or individually:

```bash
cargo fmt --check && cargo clippy -p vienna --all-targets -- -D warnings
cargo test -p vienna
.venv/bin/ruff check python tests && .venv/bin/ruff format --check python tests
.venv/bin/mypy python
.venv/bin/python -m pytest tests/python -q
```

## Conventions

- Rust: `cargo fmt` style, clippy-clean, `thiserror` for errors, structured
  `tracing` to stderr.
- Python: ruff (line length 100), `mypy --strict`, pytest.
- Protocol changes bump `PROTOCOL_VERSION` in both `engine/mod.rs` and
  `vienna_engine/protocol.py`.
- Never commit secrets; tests must not require real accounts (use respx
  mocks; live tests are opt-in via env vars).

## Releasing

Tag a release (`git tag v0.2.0 && git push --tags`) — `release.yml` builds
all platform targets, smoke-tests them, generates `SHA256SUMS`, and publishes
the GitHub Release.

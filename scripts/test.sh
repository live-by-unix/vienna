#!/usr/bin/env bash
# Run the full Vienna test suite (Rust + Python).
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== Rust fmt =="
cargo fmt --check

echo "== Rust clippy =="
cargo clippy -p vienna --all-targets -- -D warnings

echo "== Rust tests =="
cargo test -p vienna

echo "== Python env =="
if [[ ! -d .venv ]]; then
  python3 -m venv .venv
  .venv/bin/pip install -q -e ".[dev]"
fi

echo "== Python lint =="
.venv/bin/ruff check python tests
.venv/bin/ruff format --check python tests

echo "== Python types =="
.venv/bin/mypy python

echo "== Python tests =="
.venv/bin/python -m pytest tests/python -q

echo "All checks passed."

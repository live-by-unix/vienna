#!/usr/bin/env bash
# End-to-end smoke test: exercises the built binary + Python engine.
# Requires: cargo build, .venv with engine deps, VIENNA_ENGINE_* env or installed engine.
set -euo pipefail
cd "$(dirname "$0")/../.."

BIN="${VIENNA_BIN:-target/debug/vienna}"
[[ -x "$BIN" ]] || { echo "build first: cargo build -p vienna"; exit 1; }

echo "== version =="
"$BIN" version | grep -q "vienna"

echo "== help =="
"$BIN" --help | grep -q "chat"

echo "== whoareu dumpall =="
"$BIN" whoareu --dumpall | grep -q "\["

echo "== tasks dumpall =="
"$BIN" tasks --dumpall | grep -q '"tasks"'

echo "== doctor (engine must respond) =="
"$BIN" doctor 2>&1 | grep -q "Python engine responded"

echo "== email not-configured path =="
"$BIN" email --dumpall | grep -qi "not configured\|unread"

echo "== calendar not-configured path =="
"$BIN" calendar --dumpall | grep -qi "not configured\|events"

echo "OK — smoke test passed"

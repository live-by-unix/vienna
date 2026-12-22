#!/usr/bin/env bash
# End-to-end smoke test: exercises the built binary + Python engine.
# Requires: cargo build, .venv with engine deps, VIENNA_ENGINE_* env or installed engine.
set -euo pipefail
cd "$(dirname "$0")/../.."

BIN="${VIENNA_BIN:-target/debug/vienna}"
[[ -x "$BIN" ]] || { echo "build first: cargo build -p vienna"; exit 1; }

# Run a command, capture combined output, then assert on it.
# (Avoids pipefail/SIGPIPE issues with `cmd | grep -q`.)
check() {
  local name="$1" pattern="$2"; shift 2
  local out
  set +e
  out="$("$@" 2>&1)"
  local rc=$?
  set -e
  printf '%s\n' "$out"
  [[ $rc -eq 0 ]] || echo "  (exit code $rc — tolerated)"
  grep -q "$pattern" <<<"$out" || { echo "FAIL: '$name' — pattern '$pattern' not found"; exit 1; }
}

echo "== version =="
check version "vienna" "$BIN" version

echo "== help =="
check help "chat" "$BIN" --help

echo "== whoareu dumpall =="
check whoareu "\[" "$BIN" whoareu --dumpall

echo "== tasks dumpall =="
check tasks '"tasks"' "$BIN" tasks --dumpall

echo "== doctor (engine must respond) =="
# doctor exits non-zero when optional checks fail (e.g. no Ollama on CI);
# what matters here is that the engine protocol responds at all.
check doctor "Python engine responded" "$BIN" doctor

echo "== email not-configured path =="
check email "not configured\|unread" "$BIN" email --dumpall

echo "== calendar not-configured path =="
check calendar "not configured\|events" "$BIN" calendar --dumpall

echo "OK — smoke test passed"

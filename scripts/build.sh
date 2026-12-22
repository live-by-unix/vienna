#!/usr/bin/env bash
# Build the Vienna release binary (debug by default; pass --release).
set -euo pipefail
cd "$(dirname "$0")/.."
PROFILE="debug"
if [[ "${1:-}" == "--release" ]]; then PROFILE="release"; fi
cargo build -p vienna --profile "$PROFILE"
echo "binary: target/$PROFILE/vienna"

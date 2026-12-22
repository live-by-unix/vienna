#!/usr/bin/env bash
# Package Vienna for distribution: binary + Python engine bundle + checksums.
# Usage: scripts/package.sh <target-triple> <output-dir>
#   e.g. scripts/package.sh aarch64-apple-darwin dist/
set -euo pipefail
cd "$(dirname "$0")/.."

TRIPLE="${1:?usage: package.sh <target-triple> <outdir>}"
OUT="${2:?usage: package.sh <target-triple> <outdir>}"
VERSION="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)"/\1/')"
NAME="vienna-${VERSION}-${TRIPLE}"
PKG="$OUT/$NAME"

cargo build --release -p vienna --target "$TRIPLE" 2>/dev/null || {
  echo "note: cross target '$TRIPLE' not installed; building host binary instead"
  cargo build --release -p vienna
}

BIN_DIR="target/release"
[[ -f "target/$TRIPLE/release/vienna" || -f "target/$TRIPLE/release/vienna.exe" ]] && \
  BIN_DIR="target/$TRIPLE/release"
BIN="$BIN_DIR/vienna"
[[ -f "$BIN" ]] || BIN="$BIN_DIR/vienna.exe"
[[ -f "$BIN" ]] || { echo "binary not found"; exit 1; }

mkdir -p "$PKG/engine"
cp "$BIN" "$PKG/"
cp -R python/vienna_engine "$PKG/engine/"
cp scripts/install.sh "$PKG/install.sh" 2>/dev/null || true
cp scripts/install.ps1 "$PKG/install.ps1" 2>/dev/null || true
find "$PKG" -name "__pycache__" -type d -exec rm -rf {} + 2>/dev/null || true

# Vendor engine deps (httpx and its pure-python deps) so any python3 >= 3.9
# on the user's machine can run the engine — no pip/venv needed at runtime.
mkdir -p "$PKG/engine"
if command -v python3 >/dev/null; then
  python3 -m pip install -q --target="$PKG/engine/pylibs" \
    "httpx>=0.27,<1.0" 2>/dev/null || \
    echo "warn: could not vendor engine deps into pylibs/"
fi
find "$PKG" -name "__pycache__" -type d -exec rm -rf {} + 2>/dev/null || true
rm -rf "$PKG/engine/pylibs/bin" 2>/dev/null || true

cat > "$PKG/VERSION" <<EOF
vienna $VERSION
built: $(date -u +%Y-%m-%dT%H:%M:%SZ)
target: $TRIPLE
EOF

# Archive
OUT_ABS="$(cd "$OUT" && pwd)"
cd "$OUT"
if [[ "$TRIPLE" == *windows* ]]; then
  (cd "$NAME" && zip -qr "../$NAME.zip" .)
  ARCHIVE="$NAME.zip"
else
  tar -czf "$NAME.tar.gz" "$NAME"
  ARCHIVE="$NAME.tar.gz"
fi
if command -v shasum >/dev/null; then
  (cd "$OUT_ABS" && shasum -a 256 "$ARCHIVE") >> "$OUT_ABS/SHA256SUMS"
else
  (cd "$OUT_ABS" && sha256sum "$ARCHIVE") >> "$OUT_ABS/SHA256SUMS"
fi
echo "packaged: $OUT/$ARCHIVE"

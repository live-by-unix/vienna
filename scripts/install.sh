#!/usr/bin/env bash
# Install Vienna on macOS/Linux from a release tarball or from source.
#
# What this script does:
#   1. Downloads (or uses a local) vienna-<ver>-<target>.tar.gz from GitHub Releases.
#   2. Verifies its SHA-256 checksum against SHA256SUMS.
#   3. Installs the `vienna` binary to ~/.local/bin (or /usr/local/bin with sudo).
#   4. Installs the bundled Python engine into the Vienna data directory,
#      including a self-contained venv (no system Python needed at runtime).
#
# It does NOT touch your shell rc files, does NOT run as root unless you ask,
# and does NOT send any data anywhere. Review before piping to sh:
#   curl -fsSL <url> | less
set -euo pipefail

REPO="live-by-unix/vienna"
INSTALL_BIN_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
case "$OS:$ARCH" in
  darwin:arm64|darwin:aarch64) TARGET="aarch64-apple-darwin" ;;
  darwin:x86_64)               TARGET="x86_64-apple-darwin" ;;
  linux:x86_64|linux:amd64)    TARGET="x86_64-unknown-linux-gnu" ;;
  linux:aarch64|linux:arm64)   TARGET="aarch64-unknown-linux-gnu" ;;
  *) die "unsupported platform $OS/$ARCH — build from source instead" ;;
esac

# Optional local tarball: ./install.sh /path/to/vienna-*.tar.gz
if [[ $# -ge 1 && -f "$1" ]]; then
  ARCHIVE="$1"
else
  # Resolve latest release tag
  TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | grep -m1 '"tag_name"' | sed 's/.*"tag_name": *"\([^"]*\)".*/\1/')"
  [[ -n "$TAG" ]] || die "could not determine latest release"
  BASE="https://github.com/$REPO/releases/download/$TAG"
  ARCHIVE="$TARGET.tar.gz"
  NAME="vienna-${TAG#v}-${TARGET}"
  log "Downloading $NAME"
  curl -fsSL "$BASE/$NAME.tar.gz" -o "/tmp/$NAME.tar.gz"
  curl -fsSL "$BASE/SHA256SUMS" -o "/tmp/SHA256SUMS"
  log "Verifying checksum"
  (cd /tmp && grep " $NAME.tar.gz$" SHA256SUMS | shasum -a 256 -c -) \
    || die "checksum mismatch — aborting"
  ARCHIVE="/tmp/$NAME.tar.gz"
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
tar -xzf "$ARCHIVE" -C "$WORK"
PKG_DIR="$(find "$WORK" -maxdepth 1 -type d -name 'vienna-*' | head -1)"
[[ -n "$PKG_DIR" ]] || die "unexpected archive layout"

log "Installing vienna binary to $INSTALL_BIN_DIR"
mkdir -p "$INSTALL_BIN_DIR"
cp "$PKG_DIR/vienna" "$INSTALL_BIN_DIR/vienna"
chmod +x "$INSTALL_BIN_DIR/vienna"

# Data dir (matches directories crate ProjectDirs layout)
DATA_DIR="$HOME/Library/Application Support/dev.live-by-unix.vienna"
[[ "$OS" == "linux" ]] && DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/dev.live-by-unix.vienna"
ENGINE_DIR="$DATA_DIR/engine"
log "Installing Python engine to $ENGINE_DIR"
mkdir -p "$ENGINE_DIR"
rm -rf "$ENGINE_DIR/vienna_engine"
cp -R "$PKG_DIR/engine/vienna_engine" "$ENGINE_DIR/"
if [[ -d "$PKG_DIR/engine/pylibs" ]]; then
  rm -rf "$ENGINE_DIR/pylibs"
  cp -R "$PKG_DIR/engine/pylibs" "$ENGINE_DIR/pylibs"
fi
if [[ -d "$PKG_DIR/engine/venv" ]]; then
  rm -rf "$ENGINE_DIR/venv"
  cp -R "$PKG_DIR/engine/venv" "$ENGINE_DIR/venv"
fi

cat <<EOF

Done. Next steps:
  1. Ensure Ollama is running:  ollama serve
  2. Pull a model:             ollama pull qwen3
  3. Configure Vienna:         vienna config
  4. Chat:                     vienna chat

If '$INSTALL_BIN_DIR' is not on your PATH, add it:
  export PATH="$INSTALL_BIN_DIR:\$PATH"
EOF

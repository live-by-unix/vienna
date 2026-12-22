# Installation

## Requirements

- **Ollama** — local model runtime ([ollama.com](https://ollama.com))
- A supported OS: macOS, Linux, or Windows
- For source builds: Rust stable, Python 3.12+

Prebuilt archives bundle the Python engine and its dependencies — **you do not
need to install Python** when using release binaries.

## Prebuilt binaries

Download from [GitHub Releases](https://github.com/live-by-unix/vienna/releases):

| Platform | Archive |
|---|---|
| macOS Apple Silicon | `vienna-<ver>-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `vienna-<ver>-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `vienna-<ver>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `vienna-<ver>-aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `vienna-<ver>-x86_64-pc-windows-msvc.zip` |

Each release also publishes `SHA256SUMS`. Verify before installing:

```bash
shasum -a 256 -c SHA256SUMS   # macOS
sha256sum -c SHA256SUMS       # Linux
```

Extract and run the included `install.sh` (macOS/Linux) — it installs the
binary to `~/.local/bin` and the engine into the Vienna data directory:

```bash
tar -xzf vienna-*.tar.gz
cd vienna-*/
./install.sh
```

Or use the one-liner installer (it prints what it does first):

```bash
curl -fsSL https://raw.githubusercontent.com/live-by-unix/vienna/main/scripts/install.sh -o /tmp/vienna-install.sh
less /tmp/vienna-install.sh
bash /tmp/vienna-install.sh
```

### Windows

Extract the `.zip`, then run `install.ps1` (or copy `vienna.exe` to a
directory on your PATH and copy `engine/` into
`%APPDATA%\dev.live-by-unix.vienna\engine\`).

## From source

```bash
git clone https://github.com/live-by-unix/vienna.git
cd vienna
cargo build --release -p vienna
python3 -m venv .venv && .venv/bin/pip install -e ".[dev]"
export VIENNA_ENGINE_PYTHON="$PWD/.venv/bin/python"
export VIENNA_ENGINE_PATH="$PWD/python"
```

Put those two env vars in your shell profile, or install the engine bundle
into the data directory as the release installer does.

## Ollama setup

```bash
ollama serve          # start the server (usually auto-starts on macOS/Windows)
ollama pull qwen3     # download a model — qwen3:8b is a good default
```

Any Ollama-compatible model works. Larger models (14B+) give better tool use;
8B models are fine on modest hardware.

## Verify

```bash
vienna doctor
```

`vienna doctor` checks the config, database, credential store, Ollama,
model availability, engine health, and network — with suggested fixes.

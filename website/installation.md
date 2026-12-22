# Installation

Vienna ships as a single binary plus a bundled Python engine with vendored
dependencies — no Rust, Cargo, or pip required. Any `python3` (3.9+) on your
PATH runs the engine.

## Prebuilt archives

From [GitHub Releases](https://github.com/live-by-unix/vienna/releases):

| Platform | Asset |
|---|---|
| macOS Apple Silicon | `vienna-<ver>-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `vienna-<ver>-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `vienna-<ver>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `vienna-<ver>-aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `vienna-<ver>-x86_64-pc-windows-msvc.zip` |

```bash
# macOS / Linux
curl -fsSLO https://github.com/live-by-unix/vienna/releases/latest/download/vienna-<ver>-<target>.tar.gz
tar -xzf vienna-<ver>-<target>.tar.gz
cd vienna-*/ && ./install.sh
```

Or the one-liner (review it first — it prints every step):

```bash
curl -fsSL https://raw.githubusercontent.com/live-by-unix/vienna/main/scripts/install.sh -o /tmp/vienna-install.sh
less /tmp/vienna-install.sh && bash /tmp/vienna-install.sh
```

Verify integrity with `SHA256SUMS` from the same release.

## From source

```bash
git clone https://github.com/live-by-unix/vienna.git && cd vienna
cargo build --release -p vienna
python3 -m venv .venv && .venv/bin/pip install -e ".[dev]"
export VIENNA_ENGINE_PYTHON="$PWD/.venv/bin/python"
export VIENNA_ENGINE_PATH="$PWD/python"
```

## Requirements

- **Ollama** — `ollama serve` + `ollama pull qwen3` (or any chat model)
- Optional integrations need their own accounts/credentials

Full details: [docs/installation](/docs/installation.md)

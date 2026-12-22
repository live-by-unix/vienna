# Troubleshooting

Run `vienna doctor` first — it checks everything and prints fixes.

## "Python engine not found"

The engine ships inside release archives. If you built from source, set:

```bash
export VIENNA_ENGINE_PYTHON=/path/to/python
export VIENNA_ENGINE_PATH=/path/to/vienna/python   # dir containing vienna_engine/
```

Or install the engine bundle into the data dir like the installer does.

## "Ollama unreachable"

```bash
ollama serve    # start the server
curl localhost:11434/api/tags   # should return JSON
```

On macOS/Windows the Ollama app usually runs the server automatically.

## "no model selected"

```bash
ollama pull qwen3
vienna models    # pick it interactively
```

## Chat answers are weak / tools never fire

- Use a capable model: `qwen3:8b`, `llama3.1:8b`, `gemma3:12b`+.
- Tool calling needs a model that supports it; very small models may only
  chat. `vienna models` to switch.

## OAuth "redirect_uri_mismatch"

- Google: the Desktop client accepts `http://localhost` redirects
  automatically — make sure you created a **Desktop app** client, not Web.
- Microsoft: add `http://localhost` under *Mobile and desktop* platform
  redirect URIs (the port varies; the base URI is what matters).

## "Google did not return a refresh token"

Revoke Vienna at <https://myaccount.google.com/permissions>, then run
`vienna config` again — Google only returns a refresh token on first consent
or with `prompt=consent` (which Vienna sends).

## Keychain prompts / credential store errors

- macOS: allow access in Keychain prompts.
- Linux: ensure `gnome-keyring` or KWallet Secret Service is running.
- Windows: Credential Manager must be available.

## Engine crash / protocol errors

```bash
RUST_LOG=vienna=debug vienna doctor
vienna logout --provider all   # if credentials seem corrupted
```

Reinstalling Vienna restores the engine bundle.

## Calendar writes fail

- Check the OAuth consent included `calendar.events` scope — re-run
  `vienna config` → Google Calendar.
- The calendar ID must be writable (not a subscribed/read-only calendar).

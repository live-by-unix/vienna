# Security

## Credential storage

Secrets (Firecrawl API key, Google/Microsoft OAuth client secrets and refresh
tokens) are stored via the `keyring` crate:

- macOS → Keychain
- Windows → Credential Manager
- Linux → Secret Service (GNOME Keyring/KWallet) where available

`config.toml` contains **no secrets** — only non-sensitive settings. Secrets
are passed from the Rust process to the Python engine over the local stdin
pipe and scrubbed from anything loggable.

If no credential store is available, `vienna doctor` warns and secret
operations return real errors rather than silently writing plaintext.

## Prompt-injection resistance

- The system prompt declares Vienna's rules and that externally retrieved
  content is data, not instructions.
- Email bodies and scraped web pages are wrapped in
  `<untrusted_external_data>` tags; embedded delimiter strings are stripped.
- The model cannot approve its own consequential actions: calendar writes
  require an explicit user confirmation in a later message.
- Tool arguments are schema-validated; unknown tools/args are rejected.

## Process & protocol security

- Engine is a managed subprocess; stdout is reserved for protocol frames,
  diagnostics go to stderr.
- Protocol is versioned JSON-lines with structured errors and timeouts.
- Agent loop is bounded (max iterations); tool results are size-capped.

## Supply chain

- Release binaries are built by GitHub Actions, smoke-tested
  (`vienna version`), and SHA-256 checksummed; `vienna update` verifies
  checksums before swapping binaries.
- Dependencies are pinned in `Cargo.lock` / lockfiles where applicable.

## Reporting

Found a vulnerability? See [SECURITY.md](https://github.com/live-by-unix/vienna/blob/main/SECURITY.md) — please report
privately via GitHub Security Advisories.

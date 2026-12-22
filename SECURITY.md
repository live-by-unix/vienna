# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| latest release | ✅ |
| older releases | ❌ |

## Reporting a vulnerability

Please report security vulnerabilities **privately** via
[GitHub Security Advisories](https://github.com/live-by-unix/vienna/security/advisories/new)
for this repository. Do not open public issues for security reports.

Please include:

- A description of the vulnerability and its impact
- Steps to reproduce or a proof of concept
- Affected versions/components

We aim to acknowledge reports within 72 hours and provide a fix or
mitigation timeline.

## Scope notes

Vienna's threat model assumes a single-user, local-first application:

- Secrets are expected to live in the OS credential store.
- AI inference is local (Ollama); remote providers are out of scope.
- Third-party services (Google, Microsoft, Firecrawl) are trusted integrations
  configured by the user — issues in their APIs are not Vienna
  vulnerabilities, though integration mishandling (e.g. leaking tokens)
  definitely is.

## Security practices in this project

- Minimal OAuth scopes; tokens in OS keychain only
- `config.toml` never stores secrets
- Untrusted email/web content wrapped and labeled for the model
- Calendar mutations require explicit user confirmation
- Release artifacts are checksummed and smoke-tested before install

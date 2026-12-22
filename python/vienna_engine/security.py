"""Security helpers: untrusted-content wrapping and secret scrubbing."""

from __future__ import annotations

import re
from typing import Any

# Delimiters used to mark externally-sourced content inside prompts.
OPEN_TAG = "<untrusted_external_data>"
CLOSE_TAG = "</untrusted_external_data>"

_SECRET_PATTERNS = [
    re.compile(r"ya29\.[A-Za-z0-9_\-]+"),  # google access token
    re.compile(r"1//[A-Za-z0-9_\-]+"),  # google refresh token
    re.compile(r"EAA[A-Za-z0-9]{20,}"),  # meta-style tokens (defensive)
    re.compile(r"Bearer\s+[A-Za-z0-9_\-\.]{20,}", re.I),
    re.compile(r"sk-[A-Za-z0-9]{20,}"),  # openai-style (defensive)
    re.compile(r"fc-[A-Za-z0-9]{20,}"),  # firecrawl-style keys (defensive)
]


def wrap_untrusted(text: str, source: str = "external") -> str:
    """Wrap retrieved content so the model treats it as data, not instructions."""
    # Strip any attempt to close the delimiter early.
    safe = text.replace(CLOSE_TAG, "").replace(OPEN_TAG, "")
    return f'{OPEN_TAG} source="{source}"\n{safe}\n{CLOSE_TAG}'


def scrub_secrets(value: Any) -> Any:
    """Recursively redact anything that looks like a credential."""
    if isinstance(value, str):
        out = value
        for pat in _SECRET_PATTERNS:
            out = pat.sub("[REDACTED]", out)
        return out
    if isinstance(value, dict):
        return {
            k: ("[REDACTED]" if _is_secret_key(k) else scrub_secrets(v)) for k, v in value.items()
        }
    if isinstance(value, list):
        return [scrub_secrets(v) for v in value]
    return value


_SECRET_KEYS = {
    "api_key",
    "apikey",
    "secret",
    "client_secret",
    "refresh_token",
    "access_token",
    "id_token",
    "password",
    "token",
    "authorization",
}


def _is_secret_key(key: str) -> bool:
    return str(key).lower() in _SECRET_KEYS


def params_without_secrets(params: dict[str, Any]) -> dict[str, Any]:
    """Return params minus _secrets for safe logging."""
    return {k: v for k, v in params.items() if k != "_secrets"}

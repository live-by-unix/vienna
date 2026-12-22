"""Shared HTTP helpers for integrations.

All external calls go through here so timeouts, user-agent and error
normalisation stay consistent. No secrets are ever logged.
"""

from __future__ import annotations

import contextlib

import httpx

from ..protocol import EngineError

DEFAULT_TIMEOUT = 30.0


def client(timeout: float = DEFAULT_TIMEOUT) -> httpx.Client:
    return httpx.Client(
        timeout=httpx.Timeout(timeout, connect=10.0),
        headers={"User-Agent": "vienna/0.1 (+https://github.com/live-by-unix/vienna)"},
        follow_redirects=True,
    )


def raise_for_status(resp: httpx.Response, service: str) -> None:
    if resp.status_code in (401, 403):
        raise EngineError(
            "auth_required", f"{service} rejected credentials (HTTP {resp.status_code})"
        )
    if resp.status_code == 404:
        raise EngineError("integration", f"{service}: resource not found (HTTP 404)")
    if resp.status_code >= 400:
        detail = ""
        with contextlib.suppress(Exception):
            detail = resp.text[:300]
        raise EngineError("integration", f"{service} HTTP {resp.status_code}: {detail}")


def net_error(service: str, exc: Exception) -> EngineError:
    return EngineError("network", f"{service} unreachable: {exc}")

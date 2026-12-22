"""OAuth token helpers for Google and Microsoft.

Access tokens are cached in memory only; refresh tokens come from the
secrets map supplied by the CLI (OS keychain).
"""

from __future__ import annotations

import time
from typing import Any

from ..protocol import EngineError
from . import http

_google_cache: dict[str, tuple[str, float]] = {}
_ms_cache: dict[str, tuple[str, float]] = {}


def google_access_token(secrets: dict[str, Any]) -> str:
    client_id = secrets.get("google_client_id")
    client_secret = secrets.get("google_client_secret")
    refresh = secrets.get("google_refresh_token")
    if not (client_id and client_secret and refresh):
        raise EngineError(
            "auth_required",
            "Google account not connected — run 'vienna config' to sign in",
        )
    key = f"{client_id}:{refresh[-8:]}"
    cached = _google_cache.get(key)
    if cached and cached[1] > time.time() + 30:
        return cached[0]
    with http.client() as c:
        try:
            resp = c.post(
                "https://oauth2.googleapis.com/token",
                data={
                    "client_id": client_id,
                    "client_secret": client_secret,
                    "refresh_token": refresh,
                    "grant_type": "refresh_token",
                },
            )
        except Exception as e:
            raise http.net_error("google oauth", e) from e
        http.raise_for_status(resp, "google oauth")
        body = resp.json()
    token = body.get("access_token")
    if not isinstance(token, str) or not token:
        raise EngineError("auth_required", "google token refresh returned no access_token")
    _google_cache[key] = (token, time.time() + int(body.get("expires_in", 3600)))
    return token


def microsoft_access_token(secrets: dict[str, Any], tenant: str = "common") -> str:
    client_id = secrets.get("outlook_client_id")
    refresh = secrets.get("outlook_refresh_token")
    if not (client_id and refresh):
        raise EngineError(
            "auth_required",
            "Microsoft account not connected — run 'vienna config' to sign in",
        )
    client_secret = secrets.get("outlook_client_secret")
    key = f"{client_id}:{tenant}:{refresh[-8:]}"
    cached = _ms_cache.get(key)
    if cached and cached[1] > time.time() + 30:
        return cached[0]
    data = {
        "client_id": client_id,
        "refresh_token": refresh,
        "grant_type": "refresh_token",
        "scope": "offline_access User.Read Mail.Read Calendars.Read",
    }
    if client_secret:
        data["client_secret"] = client_secret
    with http.client() as c:
        try:
            resp = c.post(
                f"https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token",
                data=data,
            )
        except Exception as e:
            raise http.net_error("microsoft oauth", e) from e
        http.raise_for_status(resp, "microsoft oauth")
        body = resp.json()
    token = body.get("access_token")
    if not isinstance(token, str) or not token:
        raise EngineError("auth_required", "microsoft token refresh returned no access_token")
    _ms_cache[key] = (token, time.time() + int(body.get("expires_in", 3600)))
    return token

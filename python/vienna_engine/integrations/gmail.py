"""Gmail integration via the Gmail REST API (read-only scope)."""

from __future__ import annotations

import base64
from typing import Any

from ..protocol import EngineError
from . import http, oauth

API = "https://gmail.googleapis.com/gmail/v1/users/me"


def _headers(secrets: dict[str, Any]) -> dict[str, str]:
    return {"Authorization": f"Bearer {oauth.google_access_token(secrets)}"}


def _decode_body(payload: dict[str, Any]) -> str:
    """Extract plain-text body from a Gmail message payload."""
    parts = payload.get("parts") or []
    candidates = [payload] if payload.get("body", {}).get("data") else []
    for p in parts:
        candidates.append(p)
        candidates.extend(p.get("parts") or [])
    for c in candidates:
        mime = c.get("mimeType", "")
        data = c.get("body", {}).get("data")
        if data and mime in ("text/plain", "text/html"):
            try:
                text = base64.urlsafe_b64decode(data + "===").decode("utf-8", "replace")
            except Exception:
                continue
            if mime == "text/html":
                text = _strip_html(text)
            return text[:8000]
    return ""


def _strip_html(html: str) -> str:
    import re

    text = re.sub(r"<style[\s\S]*?</style>", " ", html, flags=re.I)
    text = re.sub(r"<script[\s\S]*?</script>", " ", text, flags=re.I)
    text = re.sub(r"<[^>]+>", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def _headers_map(payload: dict[str, Any]) -> dict[str, str]:
    out = {}
    for h in payload.get("headers", []):
        out[h.get("name", "").lower()] = h.get("value", "")
    return out


def _snippet(msg: dict[str, Any]) -> dict[str, Any]:
    payload = msg.get("payload", {})
    headers = _headers_map(payload)
    return {
        "id": msg.get("id"),
        "thread_id": msg.get("threadId"),
        "from": headers.get("from", ""),
        "to": headers.get("to", ""),
        "subject": headers.get("subject", "(no subject)"),
        "date": headers.get("date", ""),
        "snippet": msg.get("snippet", ""),
        "label_ids": msg.get("labelIds", []),
        "unread": "UNREAD" in msg.get("labelIds", []),
    }


def list_messages(
    secrets: dict[str, Any],
    query: str | None = None,
    unread_only: bool = False,
    limit: int = 10,
) -> list[dict[str, Any]]:
    q_parts = []
    if unread_only:
        q_parts.append("is:unread")
    if query:
        q_parts.append(query)
    params: dict[str, Any] = {"maxResults": min(limit, 50)}
    if q_parts:
        params["q"] = " ".join(q_parts)
    with http.client() as c:
        try:
            resp = c.get(f"{API}/messages", params=params, headers=_headers(secrets))
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("gmail", e) from e
        http.raise_for_status(resp, "gmail")
        ids = [m["id"] for m in resp.json().get("messages", [])]
        out = []
        for mid in ids[:limit]:
            try:
                m = c.get(
                    f"{API}/messages/{mid}",
                    params={"format": "metadata"},
                    headers=_headers(secrets),
                ).json()
                out.append(_snippet(m))
            except Exception:
                continue
        return out


def get_message(secrets: dict[str, Any], message_id: str) -> dict[str, Any]:
    with http.client() as c:
        try:
            resp = c.get(
                f"{API}/messages/{message_id}",
                params={"format": "full"},
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("gmail", e) from e
        http.raise_for_status(resp, "gmail")
        msg = resp.json()
    item = _snippet(msg)
    item["body"] = _decode_body(msg.get("payload", {}))
    return item


def unread_count(secrets: dict[str, Any]) -> int:
    with http.client() as c:
        try:
            resp = c.get(
                f"{API}/messages",
                params={"q": "is:unread", "maxResults": 500},
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("gmail", e) from e
        http.raise_for_status(resp, "gmail")
        return int(resp.json().get("resultSizeEstimate", 0))


def verify(secrets: dict[str, Any]) -> dict[str, Any]:
    """Connection check used by status/doctor."""
    msgs = list_messages(secrets, unread_only=True, limit=1)
    return {"ok": True, "unread_sample": len(msgs)}

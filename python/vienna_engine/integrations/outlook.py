"""Outlook / Microsoft 365 integration via Microsoft Graph."""

from __future__ import annotations

from datetime import UTC, datetime, timedelta
from typing import Any

from ..protocol import EngineError
from . import http, oauth

GRAPH = "https://graph.microsoft.com/v1.0"


def _headers(secrets: dict[str, Any], tenant: str = "common") -> dict[str, str]:
    return {"Authorization": f"Bearer {oauth.microsoft_access_token(secrets, tenant)}"}


def _fmt_message(m: dict[str, Any]) -> dict[str, Any]:
    sender = (m.get("from") or {}).get("emailAddress", {})
    return {
        "id": m.get("id"),
        "from": sender.get("name") or sender.get("address", ""),
        "to": ", ".join(
            r.get("emailAddress", {}).get("address", "") for r in (m.get("toRecipients") or [])[:5]
        ),
        "subject": m.get("subject", "(no subject)"),
        "date": m.get("receivedDateTime", ""),
        "snippet": m.get("bodyPreview", ""),
        "is_read": m.get("isRead", True),
        "has_attachments": m.get("hasAttachments", False),
    }


def list_messages(
    secrets: dict[str, Any],
    tenant: str,
    query: str | None = None,
    unread_only: bool = False,
    limit: int = 10,
) -> list[dict[str, Any]]:
    params: dict[str, Any] = {
        "$top": min(limit, 50),
        "$orderby": "receivedDateTime desc",
        "$select": (
            "id,subject,from,toRecipients,receivedDateTime,bodyPreview,isRead,hasAttachments"
        ),
    }
    if unread_only:
        params["$filter"] = "isRead eq false"
    if query:
        params["$search"] = f'"{query}"'
    with http.client() as c:
        try:
            resp = c.get(f"{GRAPH}/me/messages", params=params, headers=_headers(secrets, tenant))
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("microsoft graph", e) from e
        http.raise_for_status(resp, "microsoft graph")
        return [_fmt_message(m) for m in resp.json().get("value", [])]


def get_message(secrets: dict[str, Any], tenant: str, message_id: str) -> dict[str, Any]:
    with http.client() as c:
        try:
            resp = c.get(
                f"{GRAPH}/me/messages/{message_id}",
                params={
                    "$select": "subject,from,toRecipients,receivedDateTime,body,hasAttachments"
                },
                headers=_headers(secrets, tenant),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("microsoft graph", e) from e
        http.raise_for_status(resp, "microsoft graph")
        m = resp.json()
    item = _fmt_message(m)
    body = (m.get("body") or {}).get("content", "")
    item["body"] = (
        _strip_html(body)[:8000]
        if (m.get("body") or {}).get("contentType") == "html"
        else body[:8000]
    )
    return item


def _strip_html(html: str) -> str:
    import re

    text = re.sub(r"<style[\s\S]*?</style>", " ", html, flags=re.I)
    text = re.sub(r"<script[\s\S]*?</script>", " ", text, flags=re.I)
    text = re.sub(r"<[^>]+>", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def list_events(
    secrets: dict[str, Any],
    tenant: str,
    days: int = 7,
    max_results: int = 50,
) -> list[dict[str, Any]]:
    now = datetime.now(UTC)
    end = now + timedelta(days=days)
    params: dict[str, Any] = {
        "$top": min(max_results, 100),
        "$orderby": "start/dateTime",
        "$filter": (
            f"start/dateTime ge '{now.isoformat()}' and start/dateTime le '{end.isoformat()}'"
        ),
        "$select": "id,subject,start,end,location,bodyPreview,isAllDay,webLink",
    }
    with http.client() as c:
        try:
            resp = c.get(f"{GRAPH}/me/events", params=params, headers=_headers(secrets, tenant))
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("microsoft graph", e) from e
        http.raise_for_status(resp, "microsoft graph")
        out = []
        for ev in resp.json().get("value", []):
            start = ev.get("start", {})
            endd = ev.get("end", {})
            out.append(
                {
                    "id": ev.get("id"),
                    "title": ev.get("subject", "(no title)"),
                    "start": start.get("dateTime"),
                    "end": endd.get("dateTime"),
                    "all_day": ev.get("isAllDay", False),
                    "location": (ev.get("location") or {}).get("displayName", ""),
                    "description": (ev.get("bodyPreview") or "")[:500],
                    "attendees": [],
                    "html_link": ev.get("webLink", ""),
                    "status": "confirmed",
                    "calendar": "outlook",
                }
            )
        return out


def verify(secrets: dict[str, Any], tenant: str = "common") -> dict[str, Any]:
    msgs = list_messages(secrets, tenant, unread_only=True, limit=1)
    return {"ok": True, "unread_sample": len(msgs)}

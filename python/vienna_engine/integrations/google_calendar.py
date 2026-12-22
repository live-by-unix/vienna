"""Google Calendar integration via the Calendar REST API."""

from __future__ import annotations

from datetime import UTC, datetime, timedelta
from typing import Any

from ..protocol import EngineError
from . import http, oauth

API = "https://www.googleapis.com/calendar/v3"


def _headers(secrets: dict[str, Any]) -> dict[str, str]:
    return {"Authorization": f"Bearer {oauth.google_access_token(secrets)}"}


def _parse_dt(value: str | None) -> datetime | None:
    if not value:
        return None
    try:
        return datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError:
        return None


def _fmt_event(ev: dict[str, Any]) -> dict[str, Any]:
    start = ev.get("start", {})
    end = ev.get("end", {})
    return {
        "id": ev.get("id"),
        "title": ev.get("summary", "(no title)"),
        "start": start.get("dateTime") or start.get("date"),
        "end": end.get("dateTime") or end.get("date"),
        "all_day": "date" in start and "dateTime" not in start,
        "location": ev.get("location", ""),
        "description": (ev.get("description") or "")[:500],
        "attendees": [a.get("email") for a in ev.get("attendees", []) if a.get("email")],
        "html_link": ev.get("htmlLink", ""),
        "status": ev.get("status", "confirmed"),
        "calendar": "google-calendar",
    }


def list_events(
    secrets: dict[str, Any],
    calendar_id: str = "primary",
    days: int = 7,
    max_results: int = 50,
) -> list[dict[str, Any]]:
    now = datetime.now(UTC)
    time_min = now.isoformat()
    time_max = (now + timedelta(days=days)).isoformat()
    with http.client() as c:
        try:
            resp = c.get(
                f"{API}/calendars/{calendar_id}/events",
                params={
                    "timeMin": time_min,
                    "timeMax": time_max,
                    "maxResults": min(max_results, 250),
                    "singleEvents": "true",
                    "orderBy": "startTime",
                },
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("google calendar", e) from e
        http.raise_for_status(resp, "google calendar")
        items = resp.json().get("items", [])
    return [_fmt_event(e) for e in items]


def list_calendars(secrets: dict[str, Any]) -> list[dict[str, Any]]:
    with http.client() as c:
        try:
            resp = c.get(
                f"{API}/users/me/calendarList",
                params={"maxResults": 100},
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("google calendar", e) from e
        http.raise_for_status(resp, "google calendar")
        return [
            {"id": i.get("id"), "summary": i.get("summary"), "primary": i.get("primary", False)}
            for i in resp.json().get("items", [])
        ]


def create_event(
    secrets: dict[str, Any],
    calendar_id: str,
    title: str,
    start: str,
    end: str,
    description: str = "",
    location: str = "",
    attendees: list[str] | None = None,
    timezone: str = "UTC",
) -> dict[str, Any]:
    """Create an event. Caller MUST have obtained explicit user confirmation."""
    body: dict[str, Any] = {
        "summary": title,
        "start": {"dateTime": start, "timeZone": timezone},
        "end": {"dateTime": end, "timeZone": timezone},
    }
    if description:
        body["description"] = description
    if location:
        body["location"] = location
    if attendees:
        body["attendees"] = [{"email": a} for a in attendees]
    with http.client() as c:
        try:
            resp = c.post(
                f"{API}/calendars/{calendar_id}/events",
                params={"sendUpdates": "all" if attendees else "none"},
                json=body,
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("google calendar", e) from e
        http.raise_for_status(resp, "google calendar")
        ev = resp.json()
    return {
        "id": ev.get("id"),
        "title": ev.get("summary"),
        "start": (ev.get("start") or {}).get("dateTime"),
        "end": (ev.get("end") or {}).get("dateTime"),
        "html_link": ev.get("htmlLink"),
        "status": "created",
    }


def update_event(
    secrets: dict[str, Any],
    calendar_id: str,
    event_id: str,
    patch: dict[str, Any],
) -> dict[str, Any]:
    """Patch an existing event. Requires explicit user confirmation."""
    with http.client() as c:
        try:
            resp = c.patch(
                f"{API}/calendars/{calendar_id}/events/{event_id}",
                params={"sendUpdates": "all"},
                json=patch,
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("google calendar", e) from e
        http.raise_for_status(resp, "google calendar")
        ev = resp.json()
    return {"id": ev.get("id"), "title": ev.get("summary"), "status": "updated"}


def delete_event(
    secrets: dict[str, Any],
    calendar_id: str,
    event_id: str,
) -> dict[str, Any]:
    """Delete an event. Requires explicit user confirmation."""
    with http.client() as c:
        try:
            resp = c.delete(
                f"{API}/calendars/{calendar_id}/events/{event_id}",
                params={"sendUpdates": "all"},
                headers=_headers(secrets),
            )
        except EngineError:
            raise
        except Exception as e:
            raise http.net_error("google calendar", e) from e
        http.raise_for_status(resp, "google calendar")
    return {"id": event_id, "status": "deleted"}


def conflicts(
    secrets: dict[str, Any],
    calendar_id: str,
    start: str,
    end: str,
) -> list[dict[str, Any]]:
    """Return events overlapping [start, end)."""
    s, e = _parse_dt(start), _parse_dt(end)
    if not s or not e:
        return []
    events = list_events(secrets, calendar_id, days=max(1, (e - s).days + 2))
    out = []
    for ev in events:
        es, ee = _parse_dt(ev.get("start")), _parse_dt(ev.get("end"))
        if es and ee and es < e and ee > s:
            out.append(ev)
    return out


def verify(secrets: dict[str, Any], calendar_id: str = "primary") -> dict[str, Any]:
    events = list_events(secrets, calendar_id, days=1, max_results=1)
    return {"ok": True, "sample_events": len(events)}

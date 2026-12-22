"""Tool registry: definitions, validation, execution with limits."""

from __future__ import annotations

import json
from typing import Any

from ..integrations import firecrawl, gmail, google_calendar, outlook
from ..protocol import EngineError
from ..security import scrub_secrets, wrap_untrusted

MAX_TOOL_RESULT_CHARS = 12000
TOOL_TIMEOUT_SECS = 90

# Ollama-compatible tool schemas.
TOOLS: list[dict[str, Any]] = [
    {
        "type": "function",
        "function": {
            "name": "get_profile",
            "description": "Get the user's personal profile (name, location, interests).",
            "parameters": {"type": "object", "properties": {}, "required": []},
        },
    },
    {
        "type": "function",
        "function": {
            "name": "list_unread_email",
            "description": "List unread emails from the configured provider (Gmail or Outlook).",
            "parameters": {
                "type": "object",
                "properties": {
                    "limit": {"type": "integer", "description": "Max messages (default 10)"},
                },
                "required": [],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "search_email",
            "description": "Search emails by query (Gmail q-syntax or Outlook keyword search).",
            "parameters": {
                "type": "object",
                "properties": {
                    "query": {"type": "string"},
                    "limit": {"type": "integer"},
                },
                "required": ["query"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "get_email",
            "description": "Get full content of one email by message id.",
            "parameters": {
                "type": "object",
                "properties": {"message_id": {"type": "string"}},
                "required": ["message_id"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "list_calendar_events",
            "description": "List upcoming calendar events for the next N days.",
            "parameters": {
                "type": "object",
                "properties": {
                    "days": {"type": "integer", "description": "Days ahead (default 7)"},
                },
                "required": [],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "create_calendar_event",
            "description": (
                "Create a Google Calendar event. ONLY call after the user has "
                "explicitly confirmed the details in conversation. Set confirmed=true "
                "only when the user clearly agreed."
            ),
            "parameters": {
                "type": "object",
                "properties": {
                    "title": {"type": "string"},
                    "start": {"type": "string", "description": "ISO 8601 datetime with offset"},
                    "end": {"type": "string", "description": "ISO 8601 datetime with offset"},
                    "description": {"type": "string"},
                    "location": {"type": "string"},
                    "attendees": {"type": "array", "items": {"type": "string"}},
                    "confirmed": {"type": "boolean"},
                },
                "required": ["title", "start", "end", "confirmed"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "delete_calendar_event",
            "description": "Delete a calendar event. ONLY after explicit user confirmation.",
            "parameters": {
                "type": "object",
                "properties": {
                    "event_id": {"type": "string"},
                    "confirmed": {"type": "boolean"},
                },
                "required": ["event_id", "confirmed"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "web_search",
            "description": "Search the web via Firecrawl. Returns titles, URLs, descriptions.",
            "parameters": {
                "type": "object",
                "properties": {
                    "query": {"type": "string"},
                    "limit": {"type": "integer"},
                },
                "required": ["query"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "scrape_url",
            "description": "Fetch and extract readable content from a URL via Firecrawl.",
            "parameters": {
                "type": "object",
                "properties": {"url": {"type": "string"}},
                "required": ["url"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "add_task",
            "description": "Save a follow-up task locally (e.g. 'reply to Alex about Q3').",
            "parameters": {
                "type": "object",
                "properties": {"title": {"type": "string"}},
                "required": ["title"],
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "list_tasks",
            "description": "List locally stored open tasks and follow-ups.",
            "parameters": {"type": "object", "properties": {}, "required": []},
        },
    },
]

_TOOL_NAMES = {t["function"]["name"] for t in TOOLS}


def validate_args(name: str, args: dict[str, Any]) -> dict[str, Any]:
    spec = next(t["function"]["parameters"] for t in TOOLS if t["function"]["name"] == name)
    required = spec.get("required", [])
    for r in required:
        if r not in args or args[r] in (None, ""):
            raise EngineError("tool", f"tool '{name}' missing required arg '{r}'")
    props = spec.get("properties", {})
    out = {}
    for k, v in args.items():
        if k not in props:
            continue  # drop unknown args rather than failing
        ptype = props[k].get("type")
        if ptype == "integer" and not isinstance(v, int):
            try:
                v = int(v)
            except (TypeError, ValueError):
                raise EngineError("tool", f"tool '{name}' arg '{k}' must be integer") from None
        if ptype == "boolean" and not isinstance(v, bool):
            v = bool(v)
        out[k] = v
    return out


class ToolContext:
    """Everything a tool needs: config, secrets, memory."""

    def __init__(self, config: dict[str, Any], secrets: dict[str, Any], memory: Any):
        self.config = config
        self.secrets = secrets
        self.memory = memory

    @property
    def provider(self) -> str | None:
        return self.config.get("email_provider")

    @property
    def calendar_id(self) -> str:
        return self.config.get("calendar_id") or "primary"

    @property
    def tenant(self) -> str:
        return self.config.get("outlook_tenant") or "common"


def _email_list(
    ctx: ToolContext,
    query: str | None = None,
    unread_only: bool = False,
    limit: int = 10,
) -> list[dict[str, Any]]:
    provider = ctx.provider
    if provider == "gmail":
        return gmail.list_messages(ctx.secrets, query=query, unread_only=unread_only, limit=limit)
    if provider == "outlook":
        return outlook.list_messages(
            ctx.secrets, ctx.tenant, query=query, unread_only=unread_only, limit=limit
        )
    raise EngineError("not_configured", "no email provider configured — run 'vienna config'")


def _email_get(ctx: ToolContext, message_id: str) -> dict[str, Any]:
    if ctx.provider == "gmail":
        return gmail.get_message(ctx.secrets, message_id)
    if ctx.provider == "outlook":
        return outlook.get_message(ctx.secrets, ctx.tenant, message_id)
    raise EngineError("not_configured", "no email provider configured")


def _calendar_list(ctx: ToolContext, days: int = 7) -> list[dict[str, Any]]:
    if not ctx.config.get("calendar_enabled"):
        raise EngineError("not_configured", "Google Calendar not configured — run 'vienna config'")
    return google_calendar.list_events(ctx.secrets, ctx.calendar_id, days=days)


def _calendar_create(ctx: ToolContext, args: dict[str, Any]) -> dict[str, Any]:
    if not ctx.config.get("calendar_enabled"):
        raise EngineError("not_configured", "Google Calendar not configured")
    if not args.get("confirmed"):
        # Return a preview instead of creating — agent must re-ask user.
        clashes = google_calendar.conflicts(
            ctx.secrets, ctx.calendar_id, args["start"], args["end"]
        )
        return {
            "requires_confirmation": True,
            "event": {
                "title": args["title"],
                "start": args["start"],
                "end": args["end"],
                "description": args.get("description", ""),
                "location": args.get("location", ""),
                "attendees": args.get("attendees", []),
                "calendar_id": ctx.calendar_id,
                "timezone": ctx.config.get("timezone") or "UTC",
            },
            "conflicts": clashes,
            "note": "Show these details to the user and ask for confirmation. "
            "Call again with confirmed=true only after the user agrees.",
        }
    return google_calendar.create_event(
        ctx.secrets,
        ctx.calendar_id,
        args["title"],
        args["start"],
        args["end"],
        description=args.get("description", ""),
        location=args.get("location", ""),
        attendees=args.get("attendees") or None,
        timezone=ctx.config.get("timezone") or "UTC",
    )


def _calendar_delete(ctx: ToolContext, args: dict[str, Any]) -> dict[str, Any]:
    if not args.get("confirmed"):
        return {"requires_confirmation": True, "event_id": args["event_id"]}
    if not ctx.config.get("calendar_enabled"):
        raise EngineError("not_configured", "Google Calendar not configured")
    return google_calendar.delete_event(ctx.secrets, ctx.calendar_id, args["event_id"])


def execute_tool(name: str, raw_args: Any, ctx: ToolContext) -> dict[str, Any]:
    if name not in _TOOL_NAMES:
        raise EngineError("tool", f"unknown tool '{name}'")
    args = raw_args if isinstance(raw_args, dict) else {}
    args = validate_args(name, args)

    result: Any
    sources: list[dict[str, Any]] = []

    if name == "get_profile":
        result = {"profile": ctx.memory.profile_text() or "(empty)"}
    elif name == "list_unread_email":
        items = _email_list(ctx, unread_only=True, limit=int(args.get("limit", 10)))
        result = {"count": len(items), "messages": items}
        sources = [
            {
                "title": m.get("subject"),
                "from": m.get("from"),
                "date": m.get("date"),
                "detail": f"{ctx.provider or 'email'} message {m.get('id')}",
            }
            for m in items[:10]
        ]
    elif name == "search_email":
        items = _email_list(ctx, query=args["query"], limit=int(args.get("limit", 10)))
        result = {"count": len(items), "messages": items}
        sources = [
            {
                "title": m.get("subject"),
                "from": m.get("from"),
                "date": m.get("date"),
                "detail": f"{ctx.provider or 'email'} message {m.get('id')}",
            }
            for m in items[:10]
        ]
    elif name == "get_email":
        msg = _email_get(ctx, args["message_id"])
        body = wrap_untrusted(msg.get("body", ""), f"{ctx.provider} email")
        result = {**{k: v for k, v in msg.items() if k != "body"}, "body": body}
        sources = [
            {
                "title": msg.get("subject"),
                "from": msg.get("from"),
                "date": msg.get("date"),
                "detail": f"{ctx.provider} message {msg.get('id')}",
            }
        ]
    elif name == "list_calendar_events":
        events = _calendar_list(ctx, days=int(args.get("days", 7)))
        result = {"count": len(events), "events": events}
        sources = [
            {
                "title": e.get("title"),
                "detail": f"{e.get('start', '')} → {e.get('end', '')} · google-calendar",
            }
            for e in events[:15]
        ]
    elif name == "create_calendar_event":
        result = _calendar_create(ctx, args)
        if result.get("id") or result.get("status") == "created":
            sources = [{"title": args["title"], "detail": "google-calendar event created"}]
    elif name == "delete_calendar_event":
        result = _calendar_delete(ctx, args)
    elif name == "web_search":
        if not ctx.config.get("firecrawl_enabled"):
            raise EngineError("not_configured", "Firecrawl not configured — run 'vienna config'")
        key = ctx.secrets.get("firecrawl_api_key")
        if not key:
            raise EngineError("auth_required", "Firecrawl API key missing")
        items = firecrawl.search(key, args["query"], limit=int(args.get("limit", 5)))
        result = {"count": len(items), "results": items}
        sources = [{"title": i.get("title"), "url": i.get("url"), "detail": "web"} for i in items]
    elif name == "scrape_url":
        if not ctx.config.get("firecrawl_enabled"):
            raise EngineError("not_configured", "Firecrawl not configured")
        key = ctx.secrets.get("firecrawl_api_key")
        if not key:
            raise EngineError("auth_required", "Firecrawl API key missing")
        page = firecrawl.scrape(key, args["url"])
        content = wrap_untrusted(page.get("content", ""), page.get("url", "web"))
        result = {**page, "content": content}
        sources = [{"title": page.get("title"), "url": page.get("url"), "detail": "web"}]
    elif name == "add_task":
        ctx.memory.add_task(args["title"], "agent")
        result = {"added": args["title"]}
    elif name == "list_tasks":
        result = {"tasks": ctx.memory.tasks()}
    else:  # pragma: no cover - guarded above
        raise EngineError("tool", f"unhandled tool '{name}'")

    text = json.dumps(scrub_secrets(result), ensure_ascii=False, default=str)
    if len(text) > MAX_TOOL_RESULT_CHARS:
        text = text[:MAX_TOOL_RESULT_CHARS] + "…[truncated]"
    return {
        "tool": name,
        "result": scrub_secrets(result),
        "sources": sources,
        "_text": text,
    }

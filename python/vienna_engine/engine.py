"""Engine method dispatcher.

Each public method maps to a CLI command. All methods receive the raw
params dict which includes ``_config`` and ``_secrets`` injected by the
Rust side.
"""

from __future__ import annotations

import contextlib
from datetime import datetime, timedelta
from typing import Any
from zoneinfo import ZoneInfo

from . import __version__
from .agent.loop import run_agent
from .agent.tools import ToolContext
from .context.assembly import RuntimeContext
from .integrations import firecrawl, gmail, google_calendar, ollama, outlook
from .prompts import build_system_prompt
from .protocol import EngineError
from .security import scrub_secrets


class Engine:
    def __init__(self) -> None:
        self._ctx: RuntimeContext | None = None

    def handle(self, method: str, params: dict[str, Any]) -> Any:
        handler = getattr(self, f"m_{method}", None)
        if handler is None:
            raise EngineError("protocol", f"unknown method '{method}'")
        return handler(params)

    # ---------------- infra ----------------

    def _runtime(self, params: dict[str, Any]) -> RuntimeContext:
        if self._ctx is None:
            self._ctx = RuntimeContext(params)
        else:
            # Refresh per-call config/secrets (same process may serve several calls).
            self._ctx.config = params.get("_config") or self._ctx.config
            self._ctx.secrets = params.get("_secrets") or self._ctx.secrets
        return self._ctx

    def _ollama(self, ctx: RuntimeContext) -> ollama.Ollama:
        return ollama.Ollama(ctx.ollama_url)

    def _system_prompt(self, ctx: RuntimeContext) -> str:
        return build_system_prompt(
            profile_text=ctx.memory.profile_text(),
            available_integrations=ctx.integrations(),
            timezone=ctx.timezone,
        )

    # ---------------- methods ----------------

    def m_ping(self, params: dict[str, Any]) -> dict[str, Any]:
        return {"pong": True, "version": __version__, "protocol": 1}

    def m_shutdown(self, params: dict[str, Any]) -> dict[str, Any]:
        if self._ctx:
            self._ctx.close()
        return {"bye": True}

    def m_status(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        out: dict[str, Any] = {
            "model": ctx.config.get("model") or None,
            "ollama_url": ctx.ollama_url,
            "integrations": {},
        }
        # Ollama probe
        try:
            models = self._ollama(ctx).list_models()
            out["integrations"]["ollama"] = {"ok": True, "models": len(models)}
        except EngineError as e:
            out["integrations"]["ollama"] = {"ok": False, "error": e.message}
        # Email probe (cheap: list 1 unread)
        provider = ctx.config.get("email_provider")
        if provider == "gmail" and ctx.config.get("gmail_enabled"):
            try:
                gmail.verify(ctx.secrets)
                out["integrations"]["gmail"] = {"ok": True}
            except EngineError as e:
                out["integrations"]["gmail"] = {"ok": False, "error": e.message}
        elif provider == "outlook" and ctx.config.get("outlook_enabled"):
            try:
                outlook.verify(ctx.secrets, ctx.config.get("outlook_tenant") or "common")
                out["integrations"]["outlook"] = {"ok": True}
            except EngineError as e:
                out["integrations"]["outlook"] = {"ok": False, "error": e.message}
        # Calendar probe
        if ctx.config.get("calendar_enabled"):
            try:
                google_calendar.verify(ctx.secrets, ctx.config.get("calendar_id") or "primary")
                out["integrations"]["google-calendar"] = {"ok": True}
            except EngineError as e:
                out["integrations"]["google-calendar"] = {"ok": False, "error": e.message}
        # Firecrawl probe
        if ctx.config.get("firecrawl_enabled"):
            key = ctx.secrets.get("firecrawl_api_key")
            if key:
                try:
                    firecrawl.verify(key)
                    out["integrations"]["firecrawl"] = {"ok": True}
                except EngineError as e:
                    out["integrations"]["firecrawl"] = {"ok": False, "error": e.message}
            else:
                out["integrations"]["firecrawl"] = {"ok": False, "error": "no API key"}
        result: dict[str, Any] = scrub_secrets(out)
        return result

    def m_briefing_preview(self, params: dict[str, Any]) -> dict[str, Any]:
        """Cheap greeting data for the home screen (no LLM call)."""
        ctx = self._runtime(params)
        greeting_bits = []
        tz = ctx.timezone or "UTC"
        try:
            now = datetime.now(ZoneInfo(tz))
        except Exception:
            now = datetime.now(ZoneInfo("UTC"))
        hour = now.hour
        tod = "Good morning" if hour < 12 else "Good afternoon" if hour < 18 else "Good evening"
        name = ctx.memory.profile_all().get("name", "").split(" ")[0]
        greeting_bits.append(f"{tod}{', ' + name if name else ''}!")

        # Upcoming events today
        events_today = 0
        if ctx.config.get("calendar_enabled"):
            try:
                events = google_calendar.list_events(
                    ctx.secrets, ctx.config.get("calendar_id") or "primary", days=1
                )
                events_today = len(events)
            except EngineError:
                pass
        unread = None
        provider = ctx.config.get("email_provider")
        if provider == "gmail" and ctx.config.get("gmail_enabled"):
            with contextlib.suppress(EngineError):
                unread = gmail.unread_count(ctx.secrets)
        elif provider == "outlook" and ctx.config.get("outlook_enabled"):
            try:
                msgs = outlook.list_messages(
                    ctx.secrets,
                    ctx.config.get("outlook_tenant") or "common",
                    unread_only=True,
                    limit=50,
                )
                unread = len(msgs)
            except EngineError:
                pass

        parts = []
        if unread:
            parts.append(f"You have {unread} unread email{'s' if unread != 1 else ''}")
        if events_today:
            parts.append(f"{events_today} event{'s' if events_today != 1 else ''} coming up")
        if parts:
            greeting_bits.append("You have " + " and ".join(parts) + ".")
        else:
            greeting_bits.append("What can I help you with?")
        return {"greeting": "\n".join(greeting_bits)}

    def m_chat(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        message = params.get("message", "")
        conv_id = params.get("conversation_id") or "default"
        persist = bool(params.get("persist", True))
        history = ctx.memory.history(conv_id) if persist else []

        tool_ctx = ToolContext(ctx.config, ctx.secrets, ctx.memory)
        result = run_agent(
            client=self._ollama(ctx),
            model=ctx.model,
            system_prompt=self._system_prompt(ctx),
            history=history,
            user_message=message,
            tool_ctx=tool_ctx,
        )
        if persist:
            ctx.memory.append(conv_id, "user", message, title=message[:60])
            ctx.memory.append(conv_id, "assistant", result["reply"])
        return result

    # ---------------- data commands ----------------

    def _email_messages(
        self, ctx: RuntimeContext, limit: int
    ) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
        provider = ctx.config.get("email_provider")
        messages: list[dict[str, Any]] = []
        sources: list[dict[str, Any]] = []
        if provider == "gmail" and ctx.config.get("gmail_enabled"):
            messages = gmail.list_messages(ctx.secrets, unread_only=True, limit=limit)
            sources = [
                {
                    "title": m.get("subject"),
                    "from": m.get("from"),
                    "date": m.get("date"),
                    "detail": f"gmail message {m.get('id')}",
                }
                for m in messages
            ]
        elif provider == "outlook" and ctx.config.get("outlook_enabled"):
            tenant = ctx.config.get("outlook_tenant") or "common"
            messages = outlook.list_messages(ctx.secrets, tenant, unread_only=True, limit=limit)
            sources = [
                {
                    "title": m.get("subject"),
                    "from": m.get("from"),
                    "date": m.get("date"),
                    "detail": f"outlook message {m.get('id')}",
                }
                for m in messages
            ]
        return messages, sources

    def m_email_summary(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        limit = int(params.get("limit", 10))
        messages, sources = self._email_messages(ctx, limit)
        sections = []
        if messages:
            items = [
                f"{m.get('subject', '(no subject)')} — from {m.get('from', '?')}, "
                f"{m.get('date', '?')}: {(m.get('snippet') or '')[:140]}"
                for m in messages
            ]
            sections.append({"title": f"Unread email ({len(messages)})", "items": items})
        else:
            provider = ctx.config.get("email_provider")
            if provider:
                sections.append({"title": "Unread email", "body": "No unread messages."})
            else:
                sections.append(
                    {
                        "title": "Unread email",
                        "body": "Email integration is not configured. Run 'vienna config'.",
                    }
                )
        return {"sections": sections, "sources": sources, "count": len(messages)}

    def _calendar_events(
        self, ctx: RuntimeContext, days: int
    ) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
        events: list[dict[str, Any]] = []
        sources: list[dict[str, Any]] = []
        if ctx.config.get("calendar_enabled"):
            cal = ctx.config.get("calendar_id") or "primary"
            events = google_calendar.list_events(ctx.secrets, cal, days=days)
            sources = [
                {
                    "title": e.get("title"),
                    "detail": f"{e.get('start', '')} → {e.get('end', '')} · google-calendar",
                }
                for e in events[:20]
            ]
        elif ctx.config.get("email_provider") == "outlook" and ctx.config.get("outlook_enabled"):
            tenant = ctx.config.get("outlook_tenant") or "common"
            events = outlook.list_events(ctx.secrets, tenant, days=days)
            sources = [
                {
                    "title": e.get("title"),
                    "detail": f"{e.get('start', '')} → {e.get('end', '')} · outlook",
                }
                for e in events[:20]
            ]
        return events, sources

    def m_calendar_events(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        days = int(params.get("days", 7))
        events, sources = self._calendar_events(ctx, days)
        if not events:
            body = "No upcoming events found."
            if not (ctx.config.get("calendar_enabled") or ctx.config.get("outlook_enabled")):
                body = "Calendar integration is not configured. Run 'vienna config'."
            return {
                "sections": [{"title": f"Calendar (next {days} days)", "body": body}],
                "sources": [],
                "events": [],
            }
        items = [
            f"{e.get('start', '?')} → {e.get('end', '?')}: {e.get('title', '?')}"
            + (f" @ {e.get('location')}" if e.get("location") else "")
            for e in events
        ]
        return {
            "sections": [
                {"title": f"Calendar (next {days} days) — {len(events)} events", "items": items}
            ],
            "sources": sources,
            "events": events,
        }

    def m_research(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        query = params.get("query", "")
        if not ctx.config.get("firecrawl_enabled"):
            raise EngineError("not_configured", "Firecrawl not configured — run 'vienna config'")
        key = ctx.secrets.get("firecrawl_api_key")
        if not key:
            raise EngineError("auth_required", "Firecrawl API key missing")
        results = firecrawl.search(key, query, limit=int(params.get("limit", 6)))
        sections = []
        items = [
            f"{r.get('title', '?')} — {r.get('url', '')}\n  {r.get('description', '')[:200]}"
            for r in results
        ]
        if items:
            sections.append({"title": f"Research: {query}", "items": items})
        else:
            sections.append({"title": f"Research: {query}", "body": "No results found."})
        sources = [{"title": r.get("title"), "url": r.get("url"), "detail": "web"} for r in results]
        return {"sections": sections, "sources": sources, "results": results}

    def m_profile(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        return {"profile": ctx.memory.profile_text() or "(empty)"}

    def m_suggest_tasks(self, params: dict[str, Any]) -> dict[str, Any]:
        ctx = self._runtime(params)
        # Heuristic suggestions from real data — no fabrication.
        suggestions: list[dict[str, str]] = []
        try:
            msgs, _ = self._email_messages(ctx, 10)
            for m in msgs[:5]:
                subj = m.get("subject", "")
                if any(w in subj.lower() for w in ("?", "reply", "urgent", "asap", "deadline")):
                    suggestions.append(
                        {
                            "title": f"Review email: {subj[:80]}",
                            "source": "email",
                        }
                    )
        except EngineError:
            pass
        try:
            events, _ = self._calendar_events(ctx, 2)
            for e in events[:5]:
                suggestions.append(
                    {
                        "title": f"Prepare for: {e.get('title', 'event')} ({e.get('start', '')})",
                        "source": "calendar",
                    }
                )
        except EngineError:
            pass
        return {"tasks": suggestions[: int(params.get("limit", 10))]}

    def m_summarize(self, params: dict[str, Any]) -> dict[str, Any]:
        """Unified personal briefing."""
        ctx = self._runtime(params)
        days_ahead = int(params.get("days_ahead", 3))
        sections: list[dict[str, Any]] = []
        sources: list[dict[str, Any]] = []
        tasks: list[dict[str, Any]] = []

        # ---- Email ----
        provider = ctx.config.get("email_provider")
        if provider:
            try:
                messages, esrc = self._email_messages(ctx, 15)
                sources.extend(esrc)
                if messages:
                    important = [
                        m
                        for m in messages
                        if any(
                            w in (m.get("subject", "") + " " + (m.get("snippet") or "")).lower()
                            for w in ("urgent", "asap", "deadline", "action required", "important")
                        )
                    ]
                    items = [
                        f"{m.get('subject', '(no subject)')} — {m.get('from', '?')} "
                        f"— {m.get('date', '?')}"
                        for m in messages[:10]
                    ]
                    body = f"{len(messages)} unread message(s)."
                    if important:
                        body += f" {len(important)} flagged as important."
                    sections.append({"title": "Email", "body": body, "items": items})
                    tasks.extend(
                        {"title": f"Review email: {m.get('subject', '')[:70]}", "source": "email"}
                        for m in important[:3]
                    )
                else:
                    sections.append({"title": "Email", "body": "No unread messages."})
            except EngineError as e:
                sections.append({"title": "Email", "body": f"Unavailable: {e.message}"})
        else:
            sections.append({"title": "Email", "body": "Not configured — run 'vienna config'."})

        # ---- Calendar ----
        try:
            events, csrc = self._calendar_events(ctx, days_ahead)
            sources.extend(csrc)
            if events:
                today = datetime.now(ZoneInfo(ctx.timezone or "UTC")).date().isoformat()
                tomorrow = (
                    datetime.now(ZoneInfo(ctx.timezone or "UTC")).date() + timedelta(days=1)
                ).isoformat()
                today_ev = [e for e in events if str(e.get("start", "")).startswith(today)]
                tm_ev = [e for e in events if str(e.get("start", "")).startswith(tomorrow)]
                items = [
                    f"{e.get('start', '?')} → {e.get('end', '?')}: {e.get('title', '?')}"
                    for e in events[:12]
                ]
                body_parts = [f"{len(events)} event(s) in the next {days_ahead} days."]
                if today_ev:
                    body_parts.append(f"Today: {len(today_ev)} event(s).")
                if tm_ev:
                    body_parts.append(f"Tomorrow: {len(tm_ev)} event(s).")
                # simple conflict detection: overlapping same-day timed events
                sections.append({"title": "Calendar", "body": " ".join(body_parts), "items": items})
                tasks.extend(
                    {"title": f"Prepare for: {e.get('title', 'event')}", "source": "calendar"}
                    for e in tm_ev[:3]
                )
            else:
                sections.append({"title": "Calendar", "body": "No upcoming events."})
        except EngineError as e:
            sections.append({"title": "Calendar", "body": f"Unavailable: {e.message}"})

        # ---- LLM priorities (optional, graceful degradation) ----
        priorities_body = None
        if ctx.config.get("model"):
            try:
                digest = []
                for s in sections:
                    digest.append(
                        f"## {s['title']}\n{s.get('body', '')}\n"
                        + "\n".join(s.get("items", [])[:8])
                    )
                prompt_msgs = [
                    {
                        "role": "system",
                        "content": "You are Vienna's briefing writer. Given the user's "
                        "email and calendar digest, produce 3-6 concise priority "
                        "suggestions. Facts only from the digest; mark guesses as such. "
                        "No fluff.",
                    },
                    {"role": "user", "content": "\n\n".join(digest)},
                ]
                resp = self._ollama(ctx).chat(ctx.model, prompt_msgs)
                priorities_body = (resp.get("message", {}).get("content") or "").strip()
            except Exception:
                priorities_body = None
        if priorities_body:
            sections.append({"title": "Suggested priorities", "body": priorities_body})
        else:
            heuristic = [t["title"] for t in tasks[:5]]
            sections.append(
                {
                    "title": "Suggested priorities",
                    "body": "\n".join(f"- {t}" for t in heuristic)
                    if heuristic
                    else "Nothing urgent detected.",
                }
            )

        # persist tasks
        for t in tasks[:10]:
            ctx.memory.add_task(t["title"], t.get("source", "briefing"))

        return {
            "sections": sections,
            "sources": scrub_secrets(sources)[:30],
            "tasks": tasks[:10],
        }

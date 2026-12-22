"""Agent execution loop: plan → tool calls → grounded answer."""

from __future__ import annotations

import json
from typing import Any

from ..integrations import ollama
from ..protocol import EngineError
from ..security import scrub_secrets
from .tools import TOOLS, ToolContext, execute_tool

MAX_ITERATIONS = 6


def run_agent(
    *,
    client: ollama.Ollama,
    model: str,
    system_prompt: str,
    history: list[dict[str, str]],
    user_message: str,
    tool_ctx: ToolContext,
) -> dict[str, Any]:
    """Run the tool-using agent loop. Returns {reply, sources, tasks, iterations}."""
    messages: list[dict[str, Any]] = [{"role": "system", "content": system_prompt}]
    for h in history[-20:]:
        role = h.get("role")
        if role in ("user", "assistant"):
            messages.append({"role": role, "content": h.get("content", "")})
    messages.append({"role": "user", "content": user_message})

    all_sources: list[dict[str, Any]] = []
    tasks: list[dict[str, Any]] = []
    iterations = 0
    last_error: str | None = None

    for _ in range(MAX_ITERATIONS):
        iterations += 1
        try:
            resp = client.chat(model, messages, tools=TOOLS)
        except EngineError:
            raise
        except Exception as e:
            raise EngineError("engine", f"ollama chat failed: {e}") from e

        msg = resp.get("message", {})
        tool_calls = msg.get("tool_calls") or []

        if not tool_calls:
            reply = (msg.get("content") or "").strip()
            if not reply:
                reply = "(The model returned an empty response. Try rephrasing.)"
            return {
                "reply": reply,
                "sources": _dedupe_sources(all_sources),
                "tasks": tasks,
                "iterations": iterations,
            }

        # Append the assistant message with tool calls.
        messages.append(
            {"role": "assistant", "content": msg.get("content") or "", "tool_calls": tool_calls}
        )

        for call in tool_calls:
            fn = call.get("function", {})
            name = fn.get("name", "")
            args = fn.get("arguments", {})
            if isinstance(args, str):
                try:
                    args = json.loads(args)
                except json.JSONDecodeError:
                    args = {}
            try:
                out = execute_tool(name, args, tool_ctx)
            except EngineError as e:
                out = {
                    "tool": name,
                    "error": {"code": e.code, "message": e.message},
                    "_text": json.dumps({"error": e.code, "message": e.message}),
                }
            except Exception as e:
                out = {
                    "tool": name,
                    "error": {"code": "tool", "message": str(e)},
                    "_text": json.dumps({"error": "tool", "message": str(e)}),
                }

            all_sources.extend(out.get("sources", []))
            # Surface suggested tasks from tool results.
            if name == "list_tasks":
                tasks = out.get("result", {}).get("tasks", [])

            messages.append(
                {
                    "role": "tool",
                    "content": out.get("_text") or str(out.get("result", "")),
                    "tool_name": name,
                }
            )
            last_error = (
                out.get("error", {}).get("message") if isinstance(out.get("error"), dict) else None
            )

    # Iteration cap hit — ask for a final answer without tools.
    messages.append(
        {
            "role": "user",
            "content": "Please give your final answer now based on what you found. "
            "If something failed, say so.",
        }
    )
    try:
        resp = client.chat(model, messages)
        reply = (resp.get("message", {}).get("content") or "").strip()
    except Exception:
        reply = "I gathered some information but couldn't complete the full answer."
    if last_error:
        reply += f"\n\n(Note: a tool error occurred: {last_error})"
    return {
        "reply": reply or "(no response)",
        "sources": _dedupe_sources(all_sources),
        "tasks": tasks,
        "iterations": iterations,
    }


def _dedupe_sources(sources: list[dict[str, Any]]) -> list[dict[str, Any]]:
    seen = set()
    out = []
    for s in sources:
        key = (s.get("title"), s.get("url") or s.get("detail"))
        if key in seen:
            continue
        seen.add(key)
        out.append(scrub_secrets(s))
    return out[:30]

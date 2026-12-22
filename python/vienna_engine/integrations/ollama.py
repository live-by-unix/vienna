"""Ollama client — local model inference only. Never remote providers."""

from __future__ import annotations

from typing import Any

from . import http


class Ollama:
    def __init__(self, base_url: str):
        self.base = base_url.rstrip("/")

    def list_models(self) -> list[str]:
        with http.client(timeout=10) as c:
            try:
                resp = c.get(f"{self.base}/api/tags")
            except Exception as e:
                raise http.net_error("ollama", e) from e
            http.raise_for_status(resp, "ollama")
            data = resp.json()
        return [m.get("name", "") for m in data.get("models", []) if m.get("name")]

    def chat(
        self,
        model: str,
        messages: list[dict[str, Any]],
        tools: list[dict[str, Any]] | None = None,
        options: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        payload: dict[str, Any] = {
            "model": model,
            "messages": messages,
            "stream": False,
        }
        if tools:
            payload["tools"] = tools
        if options:
            payload["options"] = options
        with http.client(timeout=600) as c:
            try:
                resp = c.post(f"{self.base}/api/chat", json=payload)
            except Exception as e:
                raise http.net_error("ollama", e) from e
            http.raise_for_status(resp, "ollama")
            result: dict[str, Any] = resp.json()
            return result

    def test(self, model: str) -> None:
        self.chat(model, [{"role": "user", "content": "Reply with the word OK"}])

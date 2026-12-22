"""Runtime context: config + secrets + memory assembled per request."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from ..memory.db import Memory
from ..protocol import EngineError


class RuntimeContext:
    """Per-request context built from the CLI-supplied params."""

    def __init__(self, params: dict[str, Any]):
        self.config: dict[str, Any] = params.get("_config") or {}
        self.secrets: dict[str, Any] = params.get("_secrets") or {}
        self._memory: Memory | None = None

    @property
    def memory(self) -> Memory:
        if self._memory is None:
            db_path = self.config.get("db_path")
            if not db_path:
                raise EngineError("engine", "no database path in config")
            self._memory = Memory(Path(db_path))
        return self._memory

    @property
    def ollama_url(self) -> str:
        return self.config.get("ollama_url") or "http://localhost:11434"

    @property
    def model(self) -> str:
        model = self.config.get("model") or ""
        if not model:
            raise EngineError("not_configured", "no Ollama model selected — run 'vienna models'")
        return model

    @property
    def timezone(self) -> str | None:
        return self.config.get("timezone")

    def integrations(self) -> list[str]:
        out = []
        if self.config.get("calendar_enabled"):
            out.append("google-calendar")
        provider = self.config.get("email_provider")
        if provider == "gmail" and self.config.get("gmail_enabled"):
            out.append("gmail")
        if provider == "outlook" and self.config.get("outlook_enabled"):
            out.append("outlook-microsoft-graph")
        if self.config.get("firecrawl_enabled"):
            out.append("firecrawl-web-research")
        out.append("local-sqlite")
        return out

    def close(self) -> None:
        if self._memory is not None:
            self._memory.close()
            self._memory = None

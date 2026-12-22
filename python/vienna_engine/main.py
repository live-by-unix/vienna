"""Engine entry point."""

from __future__ import annotations

from typing import Any

from .engine import Engine
from .protocol import dispatch_loop

_engine: Engine | None = None


def _handler(method: str, params: dict[str, Any]) -> object:
    global _engine
    if _engine is None:
        _engine = Engine()
    return _engine.handle(method, params)


def main() -> int:
    return dispatch_loop(_handler)

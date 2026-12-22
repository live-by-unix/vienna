"""JSON-lines protocol loop.

Request:  {"v":1,"id":"...","method":"...","params":{...}}
Response: {"v":1,"id":"...","ok":true,"result":{...}}
       or {"v":1,"id":"...","ok":false,"error":{"code":"...","message":"..."}}
"""

from __future__ import annotations

import json
import sys
import traceback
from collections.abc import Callable
from typing import Any

from . import PROTOCOL_VERSION


class EngineError(Exception):
    """Structured engine error with a protocol error code."""

    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code = code
        self.message = message


def _log(msg: str) -> None:
    print(f"[vienna-engine] {msg}", file=sys.stderr, flush=True)


def dispatch_loop(handler: Callable[[str, dict[str, Any]], Any]) -> int:
    """Read requests from stdin, write responses to stdout, until EOF/shutdown."""
    _log("engine started")
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
        except json.JSONDecodeError as e:
            _log(f"bad JSON on stdin: {e}")
            continue

        req_id = req.get("id", "?")
        method = req.get("method", "")
        params = req.get("params") or {}
        version = req.get("v")

        if version != PROTOCOL_VERSION:
            _send(
                {
                    "v": PROTOCOL_VERSION,
                    "id": req_id,
                    "ok": False,
                    "error": {"code": "protocol", "message": f"unsupported protocol v{version}"},
                }
            )
            continue

        try:
            result = handler(method, params)
            _send({"v": PROTOCOL_VERSION, "id": req_id, "ok": True, "result": result})
        except EngineError as e:
            _send(
                {
                    "v": PROTOCOL_VERSION,
                    "id": req_id,
                    "ok": False,
                    "error": {"code": e.code, "message": e.message},
                }
            )
        except Exception as e:
            _log(f"method {method!r} crashed: {e}\n{traceback.format_exc()}")
            _send(
                {
                    "v": PROTOCOL_VERSION,
                    "id": req_id,
                    "ok": False,
                    "error": {"code": "engine", "message": f"{type(e).__name__}: {e}"},
                }
            )
        if method == "shutdown":
            break
    _log("engine stopped")
    return 0


def _send(obj: dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()

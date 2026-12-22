import json

from vienna_engine.engine import Engine
from vienna_engine.protocol import EngineError, dispatch_loop


def test_ping():
    engine = Engine()
    result = engine.handle("ping", {})
    assert result["pong"] is True
    assert result["protocol"] == 1


def test_unknown_method():
    engine = Engine()
    try:
        engine.handle("does_not_exist", {})
        raise AssertionError("should raise")
    except EngineError as e:
        assert e.code == "protocol"


def test_profile_empty(tmp_path):
    engine = Engine()
    db = str(tmp_path / "vienna.db")
    result = engine.handle("profile", {"_config": {"db_path": db}, "_secrets": {}})
    assert result["profile"] == "(empty)"


def test_suggest_tasks_no_integrations(tmp_path):
    engine = Engine()
    db = str(tmp_path / "vienna.db")
    result = engine.handle(
        "suggest_tasks",
        {"_config": {"db_path": db}, "_secrets": {}},
    )
    assert result["tasks"] == []


def test_email_summary_not_configured(tmp_path):
    engine = Engine()
    db = str(tmp_path / "vienna.db")
    result = engine.handle(
        "email_summary",
        {"_config": {"db_path": db, "email_provider": None}, "_secrets": {}, "limit": 5},
    )
    sections = result["sections"]
    assert "not configured" in sections[0]["body"]


def test_calendar_events_not_configured(tmp_path):
    engine = Engine()
    db = str(tmp_path / "vienna.db")
    result = engine.handle(
        "calendar_events",
        {"_config": {"db_path": db}, "_secrets": {}, "days": 7},
    )
    assert "not configured" in result["sections"][0]["body"]


def test_chat_requires_model(tmp_path):
    engine = Engine()
    db = str(tmp_path / "vienna.db")
    try:
        engine.handle(
            "chat",
            {
                "_config": {"db_path": db, "model": "", "ollama_url": "http://x"},
                "_secrets": {},
                "message": "hi",
                "conversation_id": "c1",
            },
        )
        raise AssertionError("should raise")
    except EngineError as e:
        assert e.code == "not_configured"


def test_dispatch_loop_protocol(capsys):
    """Feed requests through dispatch_loop via monkeypatched stdin/stdout."""
    import io
    import sys

    requests = [
        {"v": 1, "id": "a", "method": "ping", "params": {}},
        {"v": 1, "id": "b", "method": "shutdown", "params": {}},
    ]
    stdin = io.StringIO("\n".join(json.dumps(r) for r in requests) + "\n")
    stdout = io.StringIO()
    old_in, old_out = sys.stdin, sys.stdout
    sys.stdin, sys.stdout = stdin, stdout
    try:
        rc = dispatch_loop(Engine().handle)
    finally:
        sys.stdin, sys.stdout = old_in, old_out
    assert rc == 0
    lines = [json.loads(line) for line in stdout.getvalue().strip().splitlines()]
    assert lines[0]["ok"] is True and lines[0]["result"]["pong"] is True
    assert lines[1]["ok"] is True


def test_protocol_error_response(capsys):
    import io
    import sys

    bad = {"v": 99, "id": "x", "method": "ping", "params": {}}
    stdin = io.StringIO(
        json.dumps(bad)
        + "\n"
        + json.dumps({"v": 1, "id": "y", "method": "shutdown", "params": {}})
        + "\n"
    )
    stdout = io.StringIO()
    old_in, old_out = sys.stdin, sys.stdout
    sys.stdin, sys.stdout = stdin, stdout
    try:
        dispatch_loop(Engine().handle)
    finally:
        sys.stdin, sys.stdout = old_in, old_out
    lines = [json.loads(line) for line in stdout.getvalue().strip().splitlines()]
    assert lines[0]["ok"] is False
    assert lines[0]["error"]["code"] == "protocol"

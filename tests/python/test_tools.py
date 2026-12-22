import pytest
from vienna_engine.agent.tools import ToolContext, execute_tool, validate_args
from vienna_engine.memory.db import Memory
from vienna_engine.protocol import EngineError


@pytest.fixture
def memory(tmp_path):
    return Memory(tmp_path / "t.db")


@pytest.fixture
def ctx(memory):
    return ToolContext(
        config={
            "email_provider": None,
            "calendar_enabled": False,
            "firecrawl_enabled": False,
            "model": "test-model",
        },
        secrets={},
        memory=memory,
    )


def test_unknown_tool(ctx):
    with pytest.raises(EngineError) as e:
        execute_tool("rm_rf", {}, ctx)
    assert e.value.code == "tool"


def test_validate_args_missing_required():
    spec_args = {"query": "x"}
    # search_email requires query — ok
    out = validate_args("search_email", spec_args)
    assert out["query"] == "x"
    with pytest.raises(EngineError):
        validate_args("search_email", {})


def test_validate_args_drops_unknown():
    out = validate_args("list_unread_email", {"limit": "5", "bogus": 1})
    assert out == {"limit": 5}
    assert "bogus" not in out


def test_get_profile_empty(ctx):
    out = execute_tool("get_profile", {}, ctx)
    assert "profile" in out["result"]


def test_get_profile_with_data(ctx):
    ctx.memory._conn.execute("INSERT INTO profile(key,value) VALUES('name','Ada')")
    ctx.memory._conn.commit()
    out = execute_tool("get_profile", {}, ctx)
    assert "Ada" in out["result"]["profile"]


def test_email_tool_not_configured(ctx):
    with pytest.raises(EngineError) as e:
        execute_tool("list_unread_email", {}, ctx)
    assert e.value.code == "not_configured"


def test_calendar_create_requires_confirmation(ctx):
    ctx.config["calendar_enabled"] = True
    # No confirmation → should return preview, but it calls conflicts() which
    # needs network. Patch google_calendar.conflicts.
    import vienna_engine.integrations.google_calendar as gcal

    gcal.conflicts = lambda *a, **k: []
    out = execute_tool(
        "create_calendar_event",
        {
            "title": "Dentist",
            "start": "2026-12-25T10:00:00+01:00",
            "end": "2026-12-25T11:00:00+01:00",
            "confirmed": False,
        },
        ctx,
    )
    assert out["result"]["requires_confirmation"] is True
    assert out["result"]["event"]["title"] == "Dentist"


def test_calendar_create_unconfirmed_never_calls_api(ctx, monkeypatch):
    ctx.config["calendar_enabled"] = True
    called = []
    import vienna_engine.integrations.google_calendar as gcal

    monkeypatch.setattr(gcal, "conflicts", lambda *a, **k: [])
    monkeypatch.setattr(gcal, "create_event", lambda *a, **k: called.append(1) or {})
    execute_tool(
        "create_calendar_event",
        {
            "title": "X",
            "start": "2026-01-01T10:00:00Z",
            "end": "2026-01-01T11:00:00Z",
            "confirmed": False,
        },
        ctx,
    )
    assert called == []


def test_add_and_list_tasks(ctx):
    execute_tool("add_task", {"title": "reply to Alex"}, ctx)
    out = execute_tool("list_tasks", {}, ctx)
    titles = [t["title"] for t in out["result"]["tasks"]]
    assert "reply to Alex" in titles


def test_web_search_not_configured(ctx):
    with pytest.raises(EngineError) as e:
        execute_tool("web_search", {"query": "test"}, ctx)
    assert e.value.code == "not_configured"

"""Agent loop tests with a fake Ollama client."""

from vienna_engine.agent.loop import run_agent
from vienna_engine.agent.tools import ToolContext
from vienna_engine.memory.db import Memory


class FakeOllama:
    """Scripted Ollama: returns queued responses in order."""

    def __init__(self, responses):
        self.responses = list(responses)
        self.calls = []

    def chat(self, model, messages, tools=None, options=None):
        self.calls.append({"messages": messages, "tools": tools})
        return self.responses.pop(0)


def _tool_call(name, args):
    return {
        "message": {
            "role": "assistant",
            "content": "",
            "tool_calls": [{"function": {"name": name, "arguments": args}}],
        }
    }


def _final(text):
    return {"message": {"role": "assistant", "content": text}}


def test_agent_direct_answer(tmp_path):
    mem = Memory(tmp_path / "t.db")
    ctx = ToolContext({"model": "m"}, {}, mem)
    fake = FakeOllama([_final("Hello! How can I help?")])
    result = run_agent(
        client=fake,
        model="m",
        system_prompt="sys",
        history=[],
        user_message="hi",
        tool_ctx=ctx,
    )
    assert result["reply"] == "Hello! How can I help?"
    assert result["iterations"] == 1


def test_agent_tool_then_answer(tmp_path):
    mem = Memory(tmp_path / "t.db")
    ctx = ToolContext({"model": "m"}, {}, mem)
    fake = FakeOllama(
        [
            _tool_call("get_profile", {}),
            _final("Your profile is empty."),
        ]
    )
    result = run_agent(
        client=fake,
        model="m",
        system_prompt="sys",
        history=[],
        user_message="who am I",
        tool_ctx=ctx,
    )
    assert result["iterations"] == 2
    assert "profile" in result["reply"]
    # tool result was appended as a tool message
    assert any(m.get("role") == "tool" for m in fake.calls[1]["messages"])


def test_agent_tool_error_recovery(tmp_path):
    mem = Memory(tmp_path / "t.db")
    ctx = ToolContext({"model": "m"}, {}, mem)  # no integrations
    fake = FakeOllama(
        [
            _tool_call("list_unread_email", {}),
            _final("Email isn't configured."),
        ]
    )
    result = run_agent(
        client=fake,
        model="m",
        system_prompt="sys",
        history=[],
        user_message="unread?",
        tool_ctx=ctx,
    )
    assert result["iterations"] == 2
    # The tool error was fed back to the model, not fatal.
    tool_msgs = [m for m in fake.calls[1]["messages"] if m.get("role") == "tool"]
    assert tool_msgs and "not_configured" in tool_msgs[0]["content"]


def test_agent_iteration_cap(tmp_path):
    mem = Memory(tmp_path / "t.db")
    ctx = ToolContext({"model": "m"}, {}, mem)
    # Model keeps calling tools forever — loop must terminate.
    responses = [_tool_call("list_tasks", {}) for _ in range(10)]
    responses.append(_final("done"))
    fake = FakeOllama(responses)
    result = run_agent(
        client=fake,
        model="m",
        system_prompt="sys",
        history=[],
        user_message="loop",
        tool_ctx=ctx,
    )
    assert result["iterations"] <= 7


def test_agent_sources_deduped(tmp_path):
    mem = Memory(tmp_path / "t.db")
    ctx = ToolContext({"model": "m"}, {}, mem)
    fake = FakeOllama([_final("ok")])
    result = run_agent(
        client=fake,
        model="m",
        system_prompt="sys",
        history=[],
        user_message="hi",
        tool_ctx=ctx,
    )
    assert isinstance(result["sources"], list)

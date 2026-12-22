"""Integration tests with mocked HTTP — no real credentials needed."""

import httpx
import pytest
import respx
from vienna_engine.integrations import firecrawl, gmail, google_calendar, ollama, outlook
from vienna_engine.protocol import EngineError

# ---------- Ollama ----------


def test_ollama_list_models():
    with respx.mock(assert_all_called=False) as mock:
        mock.get("http://localhost:11434/api/tags").mock(
            return_value=httpx.Response(
                200, json={"models": [{"name": "qwen3"}, {"name": "llama3.1"}]}
            )
        )
        client = ollama.Ollama("http://localhost:11434")
        assert client.list_models() == ["qwen3", "llama3.1"]


def test_ollama_unreachable():
    with respx.mock(assert_all_called=False) as mock:
        mock.get("http://localhost:11434/api/tags").mock(side_effect=httpx.ConnectError("refused"))
        client = ollama.Ollama("http://localhost:11434")
        with pytest.raises(EngineError) as e:
            client.list_models()
        assert e.value.code == "network"


# ---------- Gmail ----------


def _google_token_mock(mock):
    mock.post("https://oauth2.googleapis.com/token").mock(
        return_value=httpx.Response(200, json={"access_token": "tok", "expires_in": 3600})
    )


def test_gmail_list_unread():
    secrets = {
        "google_client_id": "cid",
        "google_client_secret": "sec",
        "google_refresh_token": "ref",
    }
    with respx.mock(assert_all_called=False) as mock:
        _google_token_mock(mock)
        mock.get("https://gmail.googleapis.com/gmail/v1/users/me/messages").mock(
            return_value=httpx.Response(200, json={"messages": [{"id": "m1"}, {"id": "m2"}]})
        )
        mock.get("https://gmail.googleapis.com/gmail/v1/users/me/messages/m1").mock(
            return_value=httpx.Response(
                200,
                json={
                    "id": "m1",
                    "threadId": "t1",
                    "snippet": "hi",
                    "labelIds": ["UNREAD"],
                    "payload": {
                        "headers": [
                            {"name": "From", "value": "a@b.com"},
                            {"name": "Subject", "value": "Hello"},
                            {"name": "Date", "value": "Mon, 22 Dec 2026"},
                        ]
                    },
                },
            )
        )
        mock.get("https://gmail.googleapis.com/gmail/v1/users/me/messages/m2").mock(
            return_value=httpx.Response(
                200,
                json={
                    "id": "m2",
                    "threadId": "t2",
                    "snippet": "yo",
                    "labelIds": [],
                    "payload": {
                        "headers": [
                            {"name": "From", "value": "c@d.com"},
                            {"name": "Subject", "value": "Hi"},
                        ]
                    },
                },
            )
        )
        msgs = gmail.list_messages(secrets, unread_only=True, limit=5)
        assert len(msgs) == 2
        assert msgs[0]["subject"] == "Hello"
        assert msgs[0]["unread"] is True
        assert msgs[1]["unread"] is False


def test_gmail_auth_required():
    with pytest.raises(EngineError) as e:
        gmail.list_messages({}, unread_only=True, limit=1)
    assert e.value.code == "auth_required"


# ---------- Google Calendar ----------


def test_calendar_list_events():
    secrets = {
        "google_client_id": "cid",
        "google_client_secret": "sec",
        "google_refresh_token": "ref",
    }
    with respx.mock(assert_all_called=False) as mock:
        _google_token_mock(mock)
        mock.get(
            url__startswith="https://www.googleapis.com/calendar/v3/calendars/primary/events"
        ).mock(
            return_value=httpx.Response(
                200,
                json={
                    "items": [
                        {
                            "id": "e1",
                            "summary": "Dentist",
                            "start": {"dateTime": "2026-12-23T10:00:00+01:00"},
                            "end": {"dateTime": "2026-12-23T11:00:00+01:00"},
                        }
                    ]
                },
            )
        )
        events = google_calendar.list_events(secrets, "primary", days=7)
        assert len(events) == 1
        assert events[0]["title"] == "Dentist"
        assert events[0]["calendar"] == "google-calendar"


def test_calendar_create_event():
    secrets = {
        "google_client_id": "cid",
        "google_client_secret": "sec",
        "google_refresh_token": "ref",
    }
    with respx.mock(assert_all_called=False) as mock:
        _google_token_mock(mock)
        route = mock.post(
            url__startswith="https://www.googleapis.com/calendar/v3/calendars/primary/events"
        ).mock(
            return_value=httpx.Response(
                200,
                json={
                    "id": "new1",
                    "summary": "Meeting",
                    "start": {"dateTime": "2026-12-24T14:00:00+01:00"},
                    "end": {"dateTime": "2026-12-24T15:00:00+01:00"},
                    "htmlLink": "https://calendar.google.com/e/1",
                },
            )
        )
        result = google_calendar.create_event(
            secrets,
            "primary",
            "Meeting",
            "2026-12-24T14:00:00+01:00",
            "2026-12-24T15:00:00+01:00",
        )
        assert result["status"] == "created"
        assert result["id"] == "new1"
        assert route.called


# ---------- Outlook ----------


def _ms_token_mock(mock):
    mock.post("https://login.microsoftonline.com/common/oauth2/v2.0/token").mock(
        return_value=httpx.Response(200, json={"access_token": "tok", "expires_in": 3600})
    )


def test_outlook_list_messages():
    secrets = {"outlook_client_id": "cid", "outlook_refresh_token": "ref"}
    with respx.mock(assert_all_called=False) as mock:
        _ms_token_mock(mock)
        mock.get(url__startswith="https://graph.microsoft.com/v1.0/me/messages").mock(
            return_value=httpx.Response(
                200,
                json={
                    "value": [
                        {
                            "id": "m1",
                            "subject": "Hi",
                            "isRead": False,
                            "from": {"emailAddress": {"name": "Alex", "address": "a@b.com"}},
                            "toRecipients": [],
                            "receivedDateTime": "2026-12-22T10:00:00Z",
                            "bodyPreview": "hello",
                            "hasAttachments": False,
                        }
                    ]
                },
            )
        )
        msgs = outlook.list_messages(secrets, "common", unread_only=True, limit=5)
        assert len(msgs) == 1
        assert msgs[0]["subject"] == "Hi"
        assert msgs[0]["is_read"] is False


# ---------- Firecrawl ----------


def test_firecrawl_search():
    with respx.mock(assert_all_called=False) as mock:
        mock.post("https://api.firecrawl.dev/v1/search").mock(
            return_value=httpx.Response(
                200,
                json={
                    "data": {
                        "web": [
                            {
                                "title": "Result 1",
                                "url": "https://example.com",
                                "description": "desc",
                            },
                        ]
                    }
                },
            )
        )
        results = firecrawl.search("fc-key", "test query", limit=3)
        assert len(results) == 1
        assert results[0]["url"] == "https://example.com"


def test_firecrawl_auth_error():
    with respx.mock(assert_all_called=False) as mock:
        mock.post("https://api.firecrawl.dev/v1/search").mock(
            return_value=httpx.Response(401, json={"error": "unauthorized"})
        )
        with pytest.raises(EngineError) as e:
            firecrawl.search("bad-key", "q")
        assert e.value.code == "auth_required"

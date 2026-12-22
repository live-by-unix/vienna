"""Firecrawl web research integration.

Firecrawl is used ONLY for public web research. Email/calendar contents are
never sent to Firecrawl — only the user's research query is transmitted.
"""

from __future__ import annotations

from typing import Any

from . import http

BASE = "https://api.firecrawl.dev/v1"


def _headers(api_key: str) -> dict[str, str]:
    return {"Authorization": f"Bearer {api_key}"}


def search(api_key: str, query: str, limit: int = 5) -> list[dict[str, Any]]:
    with http.client(timeout=60) as c:
        try:
            resp = c.post(
                f"{BASE}/search",
                json={"query": query, "limit": min(limit, 10)},
                headers=_headers(api_key),
            )
        except Exception as e:
            raise http.net_error("firecrawl", e) from e
        http.raise_for_status(resp, "firecrawl")
        data = resp.json()
    results = []
    for item in data.get("data", {}).get("web", []) or data.get("data", []) or []:
        if isinstance(item, dict):
            results.append(
                {
                    "title": item.get("title")
                    or item.get("metadata", {}).get("title")
                    or item.get("url", ""),
                    "url": item.get("url", ""),
                    "description": item.get("description") or item.get("markdown", "")[:500],
                }
            )
    return results[:limit]


def scrape(api_key: str, url: str) -> dict[str, Any]:
    with http.client(timeout=90) as c:
        try:
            resp = c.post(
                f"{BASE}/scrape",
                json={"url": url, "formats": ["markdown"]},
                headers=_headers(api_key),
            )
        except Exception as e:
            raise http.net_error("firecrawl", e) from e
        http.raise_for_status(resp, "firecrawl")
        data = resp.json().get("data", {})
    meta = data.get("metadata", {})
    return {
        "title": meta.get("title") or meta.get("og:title") or url,
        "url": meta.get("sourceURL") or meta.get("url") or url,
        "content": (data.get("markdown") or data.get("content") or "")[:12000],
    }


def verify(api_key: str) -> dict[str, Any]:
    results = search(api_key, "vienna", limit=1)
    return {"ok": True, "sample_results": len(results)}

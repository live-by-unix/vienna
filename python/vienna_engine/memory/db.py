"""Local SQLite access — mirrors the Rust-side schema.

The database path is supplied by the CLI in ``_config['db_path']`` so both
sides always agree, including when VIENNA_DATA_DIR overrides locations.
"""

from __future__ import annotations

import json
import sqlite3
from pathlib import Path
from typing import Any

SCHEMA = """
CREATE TABLE IF NOT EXISTS profile (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS kv (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS conversations (
    id         TEXT PRIMARY KEY,
    title      TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS messages (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    conv_id    TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role       TEXT NOT NULL,
    content    TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS tasks (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    title      TEXT NOT NULL,
    status     TEXT NOT NULL DEFAULT 'open',
    source     TEXT NOT NULL DEFAULT 'user',
    created_at TEXT NOT NULL,
    UNIQUE(title, status)
);
"""


class Memory:
    def __init__(self, db_path: str | Path):
        self.path = Path(db_path)
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self._conn = sqlite3.connect(str(self.path))
        self._conn.row_factory = sqlite3.Row
        self._conn.execute("PRAGMA journal_mode=WAL")
        self._conn.execute("PRAGMA foreign_keys=ON")
        self._conn.executescript(SCHEMA)
        self._conn.commit()

    # ---- profile ----
    def profile_all(self) -> dict[str, str]:
        rows = self._conn.execute("SELECT key, value FROM profile ORDER BY key").fetchall()
        return {r["key"]: r["value"] for r in rows}

    def profile_text(self) -> str:
        return "\n".join(f"- {k}: {v}" for k, v in self.profile_all().items())

    # ---- kv ----
    def kv_get(self, key: str) -> str | None:
        row = self._conn.execute("SELECT value FROM kv WHERE key=?", (key,)).fetchone()
        return row["value"] if row else None

    def kv_set(self, key: str, value: str) -> None:
        self._conn.execute(
            "INSERT INTO kv(key,value) VALUES(?,?) "
            "ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            (key, value),
        )
        self._conn.commit()

    # ---- conversations ----
    def history(self, conv_id: str, limit: int = 20) -> list[dict[str, str]]:
        rows = self._conn.execute(
            "SELECT role, content FROM messages WHERE conv_id=? ORDER BY id DESC LIMIT ?",
            (conv_id, limit),
        ).fetchall()
        return [{"role": r["role"], "content": r["content"]} for r in reversed(rows)]

    def append(self, conv_id: str, role: str, content: str, title: str = "") -> None:
        import datetime

        now = datetime.datetime.now(datetime.UTC).isoformat()
        self._conn.execute(
            "INSERT OR IGNORE INTO conversations(id,title,created_at,updated_at) VALUES(?,?,?,?)",
            (conv_id, title, now, now),
        )
        self._conn.execute(
            "INSERT INTO messages(conv_id,role,content,created_at) VALUES(?,?,?,?)",
            (conv_id, role, content, now),
        )
        self._conn.execute("UPDATE conversations SET updated_at=? WHERE id=?", (now, conv_id))
        self._conn.commit()

    # ---- tasks ----
    def add_task(self, title: str, source: str = "agent") -> None:
        import datetime

        now = datetime.datetime.now(datetime.UTC).isoformat()
        self._conn.execute(
            "INSERT OR IGNORE INTO tasks(title,status,source,created_at) VALUES(?,'open',?,?)",
            (title, source, now),
        )
        self._conn.commit()

    def tasks(self, include_done: bool = False) -> list[dict[str, Any]]:
        sql = "SELECT id,title,status,source,created_at FROM tasks"
        if not include_done:
            sql += " WHERE status != 'done'"
        sql += " ORDER BY id DESC"
        return [dict(r) for r in self._conn.execute(sql).fetchall()]

    def close(self) -> None:
        self._conn.close()


def dumps(obj: Any) -> str:
    return json.dumps(obj, ensure_ascii=False, default=str)

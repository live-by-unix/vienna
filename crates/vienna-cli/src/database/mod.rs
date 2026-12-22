use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

use crate::config::paths;
use crate::error::Result;

/// Local SQLite store for profile, conversations, tasks and preferences.
/// Secrets are never stored here — they live in the OS credential store.
pub struct Database {
    conn: Mutex<Connection>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProfileEntry {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub status: String,
    pub source: String,
    pub created_at: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
}

const SCHEMA: &str = "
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
CREATE INDEX IF NOT EXISTS idx_messages_conv ON messages(conv_id);
CREATE TABLE IF NOT EXISTS tasks (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    title      TEXT NOT NULL,
    status     TEXT NOT NULL DEFAULT 'open',
    source     TEXT NOT NULL DEFAULT 'user',
    created_at TEXT NOT NULL,
    UNIQUE(title, status)
);
";

impl Database {
    pub fn open() -> Result<Self> {
        Self::open_at(&paths::database_file())
    }

    pub fn open_at(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    // ---------- profile ----------

    pub fn profile_get(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let v: Option<String> = conn
            .query_row(
                "SELECT value FROM profile WHERE key=?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        Ok(v)
    }

    pub fn profile_set(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO profile(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn profile_delete(&self, key: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM profile WHERE key=?1", params![key])?;
        Ok(())
    }

    pub fn profile_all(&self) -> Result<Vec<ProfileEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT key, value FROM profile ORDER BY key")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ProfileEntry {
                    key: r.get(0)?,
                    value: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn profile_clear(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM profile", [])?;
        Ok(())
    }

    // ---------- kv ----------

    pub fn kv_get(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let v: Option<String> = conn
            .query_row("SELECT value FROM kv WHERE key=?1", params![key], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(v)
    }

    pub fn kv_set(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO kv(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    // ---------- conversations / messages ----------

    pub fn create_conversation(&self, id: &str, title: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO conversations(id,title,created_at,updated_at)
             VALUES(?1,?2,?3,?3)",
            params![id, title, now],
        )?;
        Ok(())
    }

    pub fn append_message(&self, conv_id: &str, role: &str, content: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO messages(conv_id,role,content,created_at) VALUES(?1,?2,?3,?4)",
            params![conv_id, role, content, now],
        )?;
        conn.execute(
            "UPDATE conversations SET updated_at=?2 WHERE id=?1",
            params![conv_id, now],
        )?;
        Ok(())
    }

    pub fn recent_messages(&self, conv_id: &str, limit: usize) -> Result<Vec<Message>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT role, content, created_at FROM messages
             WHERE conv_id=?1 ORDER BY id DESC LIMIT ?2",
        )?;
        let mut rows = stmt.query(params![conv_id, limit as i64])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(Message {
                role: row.get(0)?,
                content: row.get(1)?,
                created_at: row.get(2)?,
            });
        }
        out.reverse();
        Ok(out)
    }

    pub fn list_conversations(&self, limit: usize) -> Result<Vec<Conversation>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, created_at, updated_at FROM conversations
             ORDER BY updated_at DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(Conversation {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    created_at: r.get(2)?,
                    updated_at: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    // ---------- tasks ----------

    pub fn add_task(&self, title: &str, source: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO tasks(title,status,source,created_at)
             VALUES(?1,'open',?2,?3)",
            params![title, source, now],
        )?;
        Ok(())
    }

    pub fn list_tasks(&self, include_done: bool) -> Result<Vec<Task>> {
        let conn = self.conn.lock().unwrap();
        let sql = if include_done {
            "SELECT id,title,status,source,created_at FROM tasks ORDER BY id DESC"
        } else {
            "SELECT id,title,status,source,created_at FROM tasks
             WHERE status != 'done' ORDER BY id DESC"
        };
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Task {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    status: r.get(2)?,
                    source: r.get(3)?,
                    created_at: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn set_task_status(&self, id: i64, status: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET status=?2 WHERE id=?1",
            params![id, status],
        )?;
        Ok(())
    }

    // ---------- export ----------

    /// Export all user-owned data as JSON. Never includes secrets.
    pub fn export_all(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "profile": self.profile_all()?,
            "tasks": self.list_tasks(true)?,
            "conversations": self.list_conversations(1000)?,
        }))
    }

    /// Delete all user data (profile, conversations, tasks). Keeps schema.
    pub fn wipe_user_data(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "DELETE FROM profile; DELETE FROM messages; DELETE FROM conversations;
             DELETE FROM tasks; DELETE FROM kv;",
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn profile_crud() {
        let dir = TempDir::new().unwrap();
        let db = Database::open_at(&dir.path().join("t.db")).unwrap();
        assert_eq!(db.profile_get("name").unwrap(), None);
        db.profile_set("name", "Ada").unwrap();
        assert_eq!(db.profile_get("name").unwrap().as_deref(), Some("Ada"));
        db.profile_set("name", "Grace").unwrap();
        assert_eq!(db.profile_get("name").unwrap().as_deref(), Some("Grace"));
        db.profile_delete("name").unwrap();
        assert_eq!(db.profile_get("name").unwrap(), None);
    }

    #[test]
    fn conversations_and_messages() {
        let dir = TempDir::new().unwrap();
        let db = Database::open_at(&dir.path().join("t.db")).unwrap();
        db.create_conversation("c1", "hello").unwrap();
        db.append_message("c1", "user", "hi").unwrap();
        db.append_message("c1", "assistant", "hello!").unwrap();
        let msgs = db.recent_messages("c1", 10).unwrap();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].role, "user");
        assert_eq!(msgs[1].content, "hello!");
    }

    #[test]
    fn tasks_dedupe_and_status() {
        let dir = TempDir::new().unwrap();
        let db = Database::open_at(&dir.path().join("t.db")).unwrap();
        db.add_task("reply to Alex", "agent").unwrap();
        db.add_task("reply to Alex", "agent").unwrap(); // ignored
        assert_eq!(db.list_tasks(false).unwrap().len(), 1);
        let id = db.list_tasks(false).unwrap()[0].id;
        db.set_task_status(id, "done").unwrap();
        assert_eq!(db.list_tasks(false).unwrap().len(), 0);
        assert_eq!(db.list_tasks(true).unwrap().len(), 1);
    }

    #[test]
    fn export_and_wipe() {
        let dir = TempDir::new().unwrap();
        let db = Database::open_at(&dir.path().join("t.db")).unwrap();
        db.profile_set("name", "Ada").unwrap();
        db.add_task("task", "test").unwrap();
        let export = db.export_all().unwrap();
        assert!(export["profile"].is_array());
        db.wipe_user_data().unwrap();
        assert!(db.profile_all().unwrap().is_empty());
        assert!(db.list_tasks(true).unwrap().is_empty());
    }
}

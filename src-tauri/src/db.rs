use crate::config::app_data_dir;
use crate::models::{CalendarEvent, NoteItem, NotificationItem, StashItem, TodoItem};
use chrono::Local;
use rusqlite::{params, Connection};
use std::sync::Mutex;
use uuid::Uuid;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open() -> Result<Self, String> {
        let path = app_data_dir().join("tishrin.db");
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        db.seed_if_empty()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                date TEXT NOT NULL,
                time TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'local',
                color TEXT,
                notes TEXT
            );
            CREATE TABLE IF NOT EXISTS todos (
                id TEXT PRIMARY KEY,
                text TEXT NOT NULL,
                done INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS stash (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                size_bytes INTEGER NOT NULL DEFAULT 0,
                added_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                text TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS notifications (
                id TEXT PRIMARY KEY,
                app_name TEXT NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                timestamp_ms INTEGER NOT NULL,
                otp_code TEXT,
                otp_expires_ms INTEGER
            );
            CREATE TABLE IF NOT EXISTS totp_accounts (
                id TEXT PRIMARY KEY,
                issuer TEXT NOT NULL,
                label TEXT NOT NULL,
                secret_b32 TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            ",
        )
        .map_err(|e| e.to_string())
    }

    fn seed_if_empty(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let event_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))
            .unwrap_or(0);
        if event_count == 0 {
            let today = Local::now().format("%Y-%m-%d").to_string();
            conn.execute(
                "INSERT INTO events (id, title, date, time, source, color) VALUES (?1, ?2, ?3, ?4, 'local', '#c9623c')",
                params![Uuid::new_v4().to_string(), "Welcome to Tishrīn", &today, ""],
            )
            .map_err(|e| e.to_string())?;
        }
        let todo_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM todos", [], |r| r.get(0))
            .unwrap_or(0);
        if todo_count == 0 {
            let now = chrono::Utc::now().timestamp_millis();
            conn.execute(
                "INSERT INTO todos (id, text, done, created_at) VALUES (?1, ?2, 0, ?3)",
                params![Uuid::new_v4().to_string(), "Try pressing Win to search or do math", now],
            )
            .map_err(|e| e.to_string())?;
            conn.execute(
                "INSERT INTO todos (id, text, done, created_at) VALUES (?1, ?2, 0, ?3)",
                params![Uuid::new_v4().to_string(), "Pick a wallpaper to recolor Tishrīn", now + 1],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn list_events(&self) -> Result<Vec<CalendarEvent>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, title, date, time, source, color, notes FROM events ORDER BY date ASC, time ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(CalendarEvent {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    date: r.get(2)?,
                    time: r.get(3)?,
                    source: r.get(4)?,
                    color: r.get(5)?,
                    notes: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn add_event(&self, event: CalendarEvent) -> Result<CalendarEvent, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO events (id, title, date, time, source, color, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![event.id, event.title, event.date, event.time, event.source, event.color, event.notes],
        )
        .map_err(|e| e.to_string())?;
        Ok(event)
    }

    pub fn delete_event(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM events WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_todos(&self) -> Result<Vec<TodoItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, text, done, created_at FROM todos ORDER BY done ASC, created_at DESC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(TodoItem {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    done: r.get::<_, i64>(2)? != 0,
                    created_at: r.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn add_todo(&self, text: &str) -> Result<TodoItem, String> {
        let item = TodoItem {
            id: Uuid::new_v4().to_string(),
            text: text.trim().to_string(),
            done: false,
            created_at: chrono::Utc::now().timestamp_millis(),
        };
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO todos (id, text, done, created_at) VALUES (?1, ?2, 0, ?3)",
            params![item.id, item.text, item.created_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(item)
    }

    pub fn toggle_todo(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE todos SET done = CASE WHEN done = 0 THEN 1 ELSE 0 END WHERE id = ?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_todo(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM todos WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_stash(&self) -> Result<Vec<StashItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, name, path, size_bytes, added_at FROM stash ORDER BY added_at DESC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(StashItem {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    path: r.get(2)?,
                    size_bytes: r.get::<_, i64>(3)? as u64,
                    added_at: r.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn add_stash_path(&self, path: &str) -> Result<StashItem, String> {
        let p = std::path::Path::new(path);
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        let size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let item = StashItem {
            id: Uuid::new_v4().to_string(),
            name,
            path: path.to_string(),
            size_bytes,
            added_at: chrono::Utc::now().timestamp_millis(),
        };
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO stash (id, name, path, size_bytes, added_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![item.id, item.name, item.path, item.size_bytes as i64, item.added_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(item)
    }

    pub fn remove_stash(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM stash WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn clear_stash(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM stash", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_notes(&self) -> Result<Vec<NoteItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, text, updated_at FROM notes ORDER BY updated_at DESC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(NoteItem {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    updated_at: r.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn save_note(&self, id: Option<String>, text: &str) -> Result<NoteItem, String> {
        let item = NoteItem {
            id: id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            text: text.to_string(),
            updated_at: chrono::Utc::now().timestamp_millis(),
        };
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO notes (id, text, updated_at) VALUES (?1, ?2, ?3)",
            params![item.id, item.text, item.updated_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(item)
    }

    pub fn delete_note(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM notes WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn record_notification(&self, n: &NotificationItem) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO notifications (id, app_name, title, body, timestamp_ms, otp_code, otp_expires_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![n.id, n.app_name, n.title, n.body, n.timestamp_ms, n.otp_code, n.otp_expires_ms],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "DELETE FROM notifications WHERE id NOT IN (SELECT id FROM notifications ORDER BY timestamp_ms DESC LIMIT 50)",
            [],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_notifications(&self) -> Result<Vec<NotificationItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, app_name, title, body, timestamp_ms, otp_code, otp_expires_ms FROM notifications ORDER BY timestamp_ms DESC LIMIT 30")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(NotificationItem {
                    id: r.get(0)?,
                    app_name: r.get(1)?,
                    title: r.get(2)?,
                    body: r.get(3)?,
                    timestamp_ms: r.get(4)?,
                    otp_code: r.get(5)?,
                    otp_expires_ms: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn add_totp_account(&self, issuer: &str, label: &str, secret_b32: &str) -> Result<String, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().timestamp_millis();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO totp_accounts (id, issuer, label, secret_b32, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, issuer, label, secret_b32, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn list_totp_raw(&self) -> Result<Vec<(String, String, String, String)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, issuer, label, secret_b32 FROM totp_accounts ORDER BY created_at ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn delete_totp_account(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM totp_accounts WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_notification(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM notifications WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn clear_notifications(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM notifications", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

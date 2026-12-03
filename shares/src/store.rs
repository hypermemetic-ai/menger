//! The file: `shares`, a row for each public note or ticket, and `pictures`,
//! the one picture of a public note's slot as it was last drawn. Unsharing
//! deletes both.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use tokio::sync::Notify;

/// What is shared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Note,
    Ticket,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Note => "note",
            Kind::Ticket => "ticket",
        }
    }
}

/// One public thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Share {
    pub kind: Kind,
    /// A note's id, a ticket's uid.
    pub id: String,
    /// Unix seconds, and the principal who shared it.
    pub at: i64,
    pub by: String,
}

/// A slot's picture: what was drawn (`key`), and its PNG — none when it
/// could not be drawn, kept so the same slot is not tried again at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub key: String,
    pub at: i64,
    pub png: Option<Vec<u8>>,
}

/// The store over `shares.db`.
pub struct SharesStore {
    conn: Mutex<Connection>,
    /// Told on every share: the picture-taker need not wait for its turn.
    pub changed: Notify,
}

impl std::fmt::Debug for SharesStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharesStore").finish_non_exhaustive()
    }
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

impl SharesStore {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(dir);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS shares (kind TEXT NOT NULL, id TEXT NOT NULL, at INTEGER NOT NULL, by TEXT NOT NULL, PRIMARY KEY (kind, id));
             CREATE TABLE IF NOT EXISTS pictures (note TEXT PRIMARY KEY, key TEXT NOT NULL, at INTEGER NOT NULL, png BLOB);",
        )?;
        Ok(Self { conn: Mutex::new(conn), changed: Notify::new() })
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Shares it; shared already, it stays as it was.
    pub fn publish(&self, kind: Kind, id: &str, by: &str) -> rusqlite::Result<Share> {
        {
            let conn = self.lock();
            conn.execute("INSERT OR IGNORE INTO shares (kind, id, at, by) VALUES (?1, ?2, ?3, ?4)", params![kind.as_str(), id, now(), by])?;
        }
        self.changed.notify_one();
        Ok(self.get(kind, id)?.unwrap_or(Share { kind, id: id.into(), at: now(), by: by.into() }))
    }

    /// Private again, its picture with it; whether it was public.
    pub fn unpublish(&self, kind: Kind, id: &str) -> rusqlite::Result<bool> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let was = tx.execute("DELETE FROM shares WHERE kind = ?1 AND id = ?2", params![kind.as_str(), id])? > 0;
        if kind == Kind::Note {
            tx.execute("DELETE FROM pictures WHERE note = ?1", [id])?;
        }
        tx.commit()?;
        Ok(was)
    }

    pub fn get(&self, kind: Kind, id: &str) -> rusqlite::Result<Option<Share>> {
        self.lock()
            .query_row("SELECT at, by FROM shares WHERE kind = ?1 AND id = ?2", params![kind.as_str(), id], |r| Ok(Share { kind, id: id.to_string(), at: r.get(0)?, by: r.get(1)? }))
            .optional()
    }

    /// Everything public, the newest first.
    pub fn list(&self) -> rusqlite::Result<Vec<Share>> {
        let conn = self.lock();
        let mut stmt = conn.prepare("SELECT kind, id, at, by FROM shares ORDER BY at DESC, rowid DESC")?;
        let rows = stmt.query_map([], |r| {
            let kind = if r.get::<_, String>(0)? == "note" { Kind::Note } else { Kind::Ticket };
            Ok(Share { kind, id: r.get(1)?, at: r.get(2)?, by: r.get(3)? })
        })?;
        rows.collect()
    }

    pub fn picture(&self, note: &str) -> rusqlite::Result<Option<Picture>> {
        self.lock().query_row("SELECT key, at, png FROM pictures WHERE note = ?1", [note], |r| Ok(Picture { key: r.get(0)?, at: r.get(1)?, png: r.get(2)? })).optional()
    }

    /// Keeps the picture, only while the note is public: one made private
    /// while it was being drawn keeps none.
    pub fn keep_picture(&self, note: &str, key: &str, png: Option<Vec<u8>>) -> rusqlite::Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO pictures (note, key, at, png) SELECT ?1, ?2, ?3, ?4 WHERE EXISTS (SELECT 1 FROM shares WHERE kind = 'note' AND id = ?1)",
            params![note, key, now(), png],
        )?;
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.lock().query_row("SELECT count(*) FROM shares", [], |r| r.get::<_, i64>(0)).unwrap_or(0) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_then_private_takes_the_picture_too() {
        let dir = tempfile::tempdir().unwrap();
        let s = SharesStore::open(&dir.path().join("shares.db")).unwrap();
        assert_eq!(s.get(Kind::Note, "7k3mq2xa").unwrap(), None);
        s.keep_picture("7k3mq2xa", "k", Some(vec![1])).unwrap();
        assert_eq!(s.picture("7k3mq2xa").unwrap(), None, "a private note keeps no picture");
        let first = s.publish(Kind::Note, "7k3mq2xa", "a").unwrap();
        assert_eq!(s.publish(Kind::Note, "7k3mq2xa", "b").unwrap(), first, "shared again: as it was");
        assert_eq!(s.get(Kind::Ticket, "7k3mq2xa").unwrap(), None, "a ticket of the same letters is not");
        s.keep_picture("7k3mq2xa", "k", Some(vec![1])).unwrap();
        assert_eq!(s.picture("7k3mq2xa").unwrap().unwrap().png, Some(vec![1]));
        assert!(s.unpublish(Kind::Note, "7k3mq2xa").unwrap());
        assert!(!s.unpublish(Kind::Note, "7k3mq2xa").unwrap());
        assert_eq!((s.get(Kind::Note, "7k3mq2xa").unwrap(), s.picture("7k3mq2xa").unwrap(), s.count()), (None, None, 0));
    }
}

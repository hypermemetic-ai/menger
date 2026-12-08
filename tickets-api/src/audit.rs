//! ACCESS-77: the record of every call — when, who (and, in a view as a
//! member, who was really acting), by which door, the method, what it named,
//! and how it ended. Written at the doors that dispatch a call (menger's
//! `menger.call` and `/mcp`), read by `audit` and `views`; nothing deletes
//! or edits a record but the retention below.
//!
//! **Its own file**, `audit.db` beside the tickets file (`<stem>.audit.db`
//! beside a scratch one), not the tickets store's: the store commits each
//! write with a full fsync under its write lock, and a record of every read
//! there would put a disk sync and that lock on the path of every call. Here
//! one thread owns the file and commits what has come in as one transaction
//! (a group commit: one fsync for a batch), off the call path.
//!
//! **The queue** is bounded ([`QUEUE_MAX`]). A record is handed to it with
//! `try_send`, never waiting for room:
//!
//! - a **read**'s record when the queue is full is dropped, counted
//!   ([`Audit::dropped`]) and logged loudly — the read goes on;
//! - a **write**'s (or any call of a view as a member) is *kept or the call
//!   is refused*: its caller waits for the batch holding it to commit, and a
//!   full queue or a failed commit refuses the call before it runs.
//!
//! **What a call named** is held to an allowlist of parameter names that
//! identify ([`NAMED`]: ids, filters and queries, scopes, organizations,
//! routes) — never a body, a token, a key or a code — at most
//! [`NAMED_MAX`] of them, each cut to [`NAMED_VALUE_MAX`] bytes.
//!
//! **Retention**: a read's record older than the operator's bound
//! (`--audit-retention-days`, [`RETENTION_DAYS_DEFAULT`]) is dropped by the
//! writer thread; a write's, and every call of a view, are kept.

use serde_json::Value;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How many records may wait for the writer.
pub const QUEUE_MAX: usize = 65_536;
/// The most records one commit takes.
const BATCH_MAX: usize = 2_048;
/// A read's record is kept this many days unless the operator says.
pub const RETENTION_DAYS_DEFAULT: u64 = 90;
/// The most parameters one record names.
pub const NAMED_MAX: usize = 8;
/// The longest value a named parameter keeps, in bytes.
pub const NAMED_VALUE_MAX: usize = 200;
/// The most records one read of the record answers.
pub const PAGE_MAX: usize = 1_000;

/// The parameters a record names: those that say what a call was about.
/// Never `body`, `token`, `key`, `seed`, `code` (a pairing code), `value`
/// (an answer), `source`, `props` or anything not listed.
pub const NAMED: &[&str] = &[
    "id", "ids", "uid", "ticket", "parent", "epic", "epics", "under", "to", "note", "doc", "org", "team", "member", "principal",
    "filter", "query", "q", "scope", "role", "route", "layout", "slot", "component", "bundle", "version", "name", "log", "repo",
    "path", "input", "status", "kind", "at",
];

/// What `params` named: each of [`NAMED`] it carries, as text (a list
/// joined with ", "), in that order, held to the bounds.
pub fn named(params: &Value) -> Vec<(String, String)> {
    let text = |v: &Value| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Array(a) => Some(a.iter().filter_map(|x| x.as_str().map(str::to_string).or_else(|| x.as_i64().map(|n| n.to_string()))).collect::<Vec<_>>().join(", ")).filter(|s| !s.is_empty()),
        _ => None,
    };
    NAMED.iter().filter_map(|k| params.get(*k).and_then(text).map(|v| (k.to_string(), clip(&v, NAMED_VALUE_MAX)))).take(NAMED_MAX).collect()
}

/// The users page's opaque id of `principal` (ACCESS-65's: what a record
/// is found by, so a page asks by it and never by a principal). Empty for
/// no one.
pub fn member_of(principal: &str) -> String {
    use sha2::{Digest, Sha256};
    if principal.is_empty() {
        return String::new();
    }
    format!("{:x}", Sha256::digest(format!("menger/member/{principal}")))
}

fn clip(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

/// How a call ended, as the record says it.
pub mod outcome {
    /// Begun and not ended yet (an open-ended call, or one still running).
    pub const OPEN: &str = "open";
    pub const ANSWERED: &str = "answered";
    pub const REFUSED: &str = "refused";
    pub const FAILED: &str = "failed";
}

/// One record.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entry {
    /// Its place in the record (from 1; set by [`Audit::begin`]).
    pub id: u64,
    /// When, unix milliseconds.
    pub at_ms: i64,
    /// Who called (a principal; empty for no one).
    pub principal: String,
    /// Who called, by the users page's id ([`member_of`]; set by `begin`).
    pub member: String,
    /// In a view as a member: the admin who was really acting.
    pub acting: Option<String>,
    /// In a view as a member: the view's id.
    pub view: Option<String>,
    /// The door: `socket` or `mcp`.
    pub door: String,
    pub method: String,
    pub named: Vec<(String, String)>,
    /// A write (a method a viewer does not hold): kept past retention.
    pub write: bool,
    /// [`outcome`]'s words.
    pub outcome: String,
    /// The refusal's or failure's kind (`forbidden`, `unauthenticated`, …).
    pub error_kind: Option<String>,
    /// When it ended, unix milliseconds.
    pub ended_ms: Option<i64>,
}

/// What a read of the record asks for; every field narrows.
#[derive(Debug, Clone, Default)]
pub struct Query {
    pub principal: Option<String>,
    /// By the users page's id.
    pub member: Option<String>,
    pub view: Option<String>,
    pub method: Option<String>,
    /// A value any named parameter holds (a ticket's id, …), whole or in a list.
    pub target: Option<String>,
    pub since_ms: Option<i64>,
    pub until_ms: Option<i64>,
    /// Only records after this one (a page's `next`).
    pub after: Option<u64>,
    /// Newest first (default: oldest first).
    pub newest_first: bool,
    pub limit: Option<usize>,
}

enum Msg {
    Begin(Entry, Option<std::sync::mpsc::Sender<Result<(), String>>>),
    End { id: u64, outcome: String, error_kind: Option<String>, ended_ms: i64 },
    Flush(std::sync::mpsc::Sender<()>),
}

/// The record: its queue, its writer thread, and a read connection.
pub struct Audit {
    tx: SyncSender<Msg>,
    next: AtomicU64,
    read: Mutex<rusqlite::Connection>,
    dropped: AtomicU64,
}

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS calls (
    id INTEGER PRIMARY KEY, at INTEGER NOT NULL, principal TEXT NOT NULL, member TEXT NOT NULL, acting TEXT, view TEXT,
    door TEXT NOT NULL, method TEXT NOT NULL, named TEXT NOT NULL, write INTEGER NOT NULL,
    outcome TEXT NOT NULL, error_kind TEXT, ended INTEGER);
  CREATE INDEX IF NOT EXISTS calls_principal ON calls (principal, id);
  CREATE INDEX IF NOT EXISTS calls_member ON calls (member, id);
  CREATE INDEX IF NOT EXISTS calls_view ON calls (view, id) WHERE view IS NOT NULL;
  CREATE INDEX IF NOT EXISTS calls_at ON calls (at);";

impl Audit {
    /// The record in the file at `path` (made when absent), reads kept
    /// `retention_days`.
    pub fn open(path: &Path, retention_days: u64) -> anyhow::Result<Arc<Self>> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let conn = rusqlite::Connection::open(path)?;
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        conn.execute_batch("PRAGMA synchronous = FULL;")?;
        conn.execute_batch(SCHEMA)?;
        let last: i64 = conn.query_row("SELECT COALESCE(MAX(id), 0) FROM calls", [], |r| r.get(0))?;
        let read = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
        let (tx, rx) = sync_channel(QUEUE_MAX);
        let keep = Duration::from_secs(retention_days.max(1) * 86_400);
        std::thread::Builder::new().name("menger-audit".into()).spawn(move || writer(conn, rx, keep))?;
        Ok(Arc::new(Self { tx, next: AtomicU64::new(last as u64 + 1), read: Mutex::new(read), dropped: AtomicU64::new(0) }))
    }

    /// How many reads' records a full queue has dropped since the start.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Hands `entry` to the writer and answers its id at once, not waiting
    /// for it to be written: a read's record. `None` when the queue is full
    /// (counted and logged) or the writer is gone.
    pub fn begin(&self, mut entry: Entry) -> Option<u64> {
        entry.id = self.next.fetch_add(1, Ordering::Relaxed);
        entry.member = member_of(&entry.principal);
        let id = entry.id;
        match self.tx.try_send(Msg::Begin(entry, None)) {
            Ok(()) => Some(id),
            Err(e) => {
                let n = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
                if n == 1 || n % 1000 == 0 {
                    let why = if matches!(e, TrySendError::Full(_)) { "its queue is full" } else { "its writer is gone" };
                    tracing::error!(target: "menger::audit", dropped = n, "ACCESS-77: a read's record was not kept: {why}");
                }
                None
            }
        }
    }

    /// Hands `entry` to the writer and waits until it is committed: a
    /// write's record, or a view's call. `Err` (the call is then refused)
    /// when the queue is full, the writer is gone, or the commit failed.
    pub async fn begin_sure(&self, mut entry: Entry) -> Result<u64, String> {
        entry.id = self.next.fetch_add(1, Ordering::Relaxed);
        entry.member = member_of(&entry.principal);
        let id = entry.id;
        let (ack, done) = std::sync::mpsc::channel();
        self.tx.try_send(Msg::Begin(entry, Some(ack))).map_err(|e| match e {
            TrySendError::Full(_) => "the record of calls is full for a moment: try again".to_string(),
            TrySendError::Disconnected(_) => "the record of calls is not being written".to_string(),
        })?;
        tokio::task::spawn_blocking(move || done.recv().unwrap_or_else(|_| Err("the record of calls stopped".into())))
            .await
            .map_err(|e| e.to_string())??;
        Ok(id)
    }

    /// Says how the call `id` ended. Never waits; a full queue loses it (logged).
    pub fn end(&self, id: u64, outcome: &str, error_kind: Option<String>) {
        let ended_ms = chrono::Utc::now().timestamp_millis();
        if self.tx.try_send(Msg::End { id, outcome: outcome.into(), error_kind, ended_ms }).is_err() {
            tracing::error!(target: "menger::audit", id, "ACCESS-77: how a call ended was not kept: the record's queue is full");
        }
    }

    /// Waits until everything handed to the writer so far is written.
    pub async fn flush(&self) {
        let (ack, done) = std::sync::mpsc::channel();
        if self.tx.send(Msg::Flush(ack)).is_ok() {
            let _ = tokio::task::spawn_blocking(move || done.recv()).await;
        }
    }

    /// The records `q` asks for, after everything handed in so far is written.
    pub async fn query(self: &Arc<Self>, q: Query) -> Result<Vec<Entry>, String> {
        self.flush().await;
        let me = Arc::clone(self);
        tokio::task::spawn_blocking(move || me.read_now(&q)).await.map_err(|e| e.to_string())?
    }

    fn read_now(&self, q: &Query) -> Result<Vec<Entry>, String> {
        use rusqlite::types::Value as V;
        let mut sql = String::from("SELECT id,at,principal,member,acting,view,door,method,named,write,outcome,error_kind,ended FROM calls WHERE 1=1");
        let mut args: Vec<(&str, V)> = Vec::new();
        let mut and = |clause: &str, name: &'static str, v: V| {
            sql.push_str(clause);
            args.push((name, v));
        };
        if let Some(p) = &q.principal {
            and(" AND principal = :p", ":p", p.clone().into());
        }
        if let Some(m) = &q.member {
            and(" AND member = :mb", ":mb", m.clone().into());
        }
        if let Some(v) = &q.view {
            and(" AND view = :v", ":v", v.clone().into());
        }
        if let Some(m) = &q.method {
            and(" AND method = :m", ":m", m.clone().into());
        }
        if let Some(t) = &q.target {
            // The value whole, or one of a list's (", "-joined).
            and(" AND EXISTS (SELECT 1 FROM json_each(calls.named) j WHERE (', ' || json_extract(j.value, '$[1]') || ', ') LIKE ('%, ' || :t || ', %'))", ":t", t.clone().into());
        }
        if let Some(s) = q.since_ms {
            and(" AND at >= :s", ":s", s.into());
        }
        if let Some(u) = q.until_ms {
            and(" AND at < :u", ":u", u.into());
        }
        if let Some(a) = q.after {
            and(if q.newest_first { " AND id < :a" } else { " AND id > :a" }, ":a", (a as i64).into());
        }
        sql.push_str(if q.newest_first { " ORDER BY id DESC" } else { " ORDER BY id" });
        sql.push_str(&format!(" LIMIT {}", q.limit.unwrap_or(PAGE_MAX).clamp(1, PAGE_MAX)));
        let conn = self.read.lock().map_err(|_| "the record's reader is poisoned".to_string())?;
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let named_args: Vec<(&str, &dyn rusqlite::ToSql)> = args.iter().map(|(n, v)| (*n, v as &dyn rusqlite::ToSql)).collect();
        let rows = stmt
            .query_map(named_args.as_slice(), |r| {
                let named: String = r.get(8)?;
                Ok(Entry {
                    id: r.get::<_, i64>(0)? as u64, at_ms: r.get(1)?, principal: r.get(2)?, member: r.get(3)?, acting: r.get(4)?, view: r.get(5)?,
                    door: r.get(6)?, method: r.get(7)?, named: serde_json::from_str(&named).unwrap_or_default(), write: r.get::<_, i64>(9)? != 0,
                    outcome: r.get(10)?, error_kind: r.get(11)?, ended_ms: r.get(12)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }
}

/// The writer thread: a batch at a time, one transaction each, the acks
/// answered after the commit; the retention every ten minutes.
fn writer(mut conn: rusqlite::Connection, rx: Receiver<Msg>, keep: Duration) {
    let mut swept = Instant::now() - Duration::from_secs(3600);
    while let Ok(first) = rx.recv() {
        let mut batch = vec![first];
        while batch.len() < BATCH_MAX {
            match rx.try_recv() {
                Ok(m) => batch.push(m),
                Err(_) => break,
            }
        }
        let mut acks = Vec::new();
        let mut flushes = Vec::new();
        let committed = (|| -> rusqlite::Result<()> {
            let tx = conn.transaction()?;
            {
                let mut insert = tx.prepare_cached("INSERT OR IGNORE INTO calls (id,at,principal,member,acting,view,door,method,named,write,outcome,error_kind,ended) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)")?;
                let mut update = tx.prepare_cached("UPDATE calls SET outcome = ?2, error_kind = COALESCE(?3, error_kind), ended = ?4 WHERE id = ?1 AND outcome = 'open'")?;
                for m in batch.drain(..) {
                    match m {
                        Msg::Begin(e, ack) => {
                            let named = serde_json::to_string(&e.named).unwrap_or_else(|_| "[]".into());
                            insert.execute(rusqlite::params![e.id as i64, e.at_ms, e.principal, e.member, e.acting, e.view, e.door, e.method, named, e.write as i64, e.outcome, e.error_kind, e.ended_ms])?;
                            acks.extend(ack);
                        }
                        Msg::End { id, outcome, error_kind, ended_ms } => {
                            update.execute(rusqlite::params![id as i64, outcome, error_kind, ended_ms])?;
                        }
                        Msg::Flush(ack) => flushes.push(ack),
                    }
                }
            }
            tx.commit()
        })();
        let answer = committed.map_err(|e| {
            tracing::error!(target: "menger::audit", "ACCESS-77: a batch of the record of calls was not written: {e}");
            format!("the record of calls could not be written: {e}")
        });
        for ack in acks {
            let _ = ack.send(answer.clone());
        }
        for f in flushes {
            let _ = f.send(());
        }
        if swept.elapsed() > Duration::from_secs(600) {
            swept = Instant::now();
            let before = chrono::Utc::now().timestamp_millis() - keep.as_millis() as i64;
            if let Err(e) = conn.execute("DELETE FROM calls WHERE write = 0 AND view IS NULL AND at < ?1", [before]) {
                tracing::error!(target: "menger::audit", "ACCESS-77: the record's retention did not run: {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(principal: &str, method: &str, named: &[(&str, &str)], write: bool) -> Entry {
        Entry {
            at_ms: chrono::Utc::now().timestamp_millis(), principal: principal.into(), door: "socket".into(), method: method.into(),
            named: named.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), write, outcome: outcome::OPEN.into(), ..Default::default()
        }
    }

    #[test]
    fn named_keeps_the_allowlist_and_its_bounds() {
        let p = serde_json::json!({ "id": "DOCS-1", "body": "secret text", "token": "mgs_x", "code": "ABCD", "ids": ["A-1", "A-2"], "query": "x".repeat(500) });
        let n = named(&p);
        assert_eq!(n[0], ("id".to_string(), "DOCS-1".to_string()));
        assert_eq!(n[1], ("ids".to_string(), "A-1, A-2".to_string()));
        assert_eq!(n[2].1.len(), NAMED_VALUE_MAX);
        assert_eq!(n.len(), 3, "no body, token or code: {n:?}");
    }

    #[tokio::test]
    async fn records_are_kept_in_order_ended_and_read_by_target_through_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.db");
        let audit = Audit::open(&path, 90).unwrap();
        let a = audit.begin(entry("key:aa", "tickets.get", &[("id", "DOCS-1")], false)).unwrap();
        let b = audit.begin_sure(entry("key:aa", "tickets.update_many", &[("ids", "DOCS-1, DOCS-2")], true)).await.unwrap();
        audit.begin(entry("key:bb", "tickets.get", &[("id", "DOCS-10")], false)).unwrap();
        audit.end(a, outcome::ANSWERED, None);
        audit.end(b, outcome::REFUSED, Some("forbidden".into()));
        let all = audit.query(Query::default()).await.unwrap();
        assert_eq!(all.iter().map(|e| e.id).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!((all[0].outcome.as_str(), all[1].outcome.as_str(), all[1].error_kind.as_deref()), ("answered", "refused", Some("forbidden")));
        let docs1 = audit.query(Query { target: Some("DOCS-1".into()), ..Default::default() }).await.unwrap();
        assert_eq!(docs1.iter().map(|e| e.id).collect::<Vec<_>>(), [1, 2], "a target alone or in a list, never DOCS-10");
        let mine = audit.query(Query { principal: Some("key:bb".into()), ..Default::default() }).await.unwrap();
        assert_eq!(mine.len(), 1);
        let by_member = audit.query(Query { member: Some(member_of("key:bb")), ..Default::default() }).await.unwrap();
        assert_eq!(by_member, mine, "found by the users page's id as by the principal");
        let page = audit.query(Query { limit: Some(1), after: Some(1), ..Default::default() }).await.unwrap();
        assert_eq!(page.iter().map(|e| e.id).collect::<Vec<_>>(), [2]);
        drop(audit);
        let again = Audit::open(&path, 90).unwrap();
        let id = again.begin(entry("key:aa", "tickets.get", &[], false)).unwrap();
        assert_eq!(id, 4, "the record goes on where it was");
        assert_eq!(again.query(Query::default()).await.unwrap().len(), 4);
    }

    #[tokio::test]
    async fn retention_drops_old_reads_alone() {
        let dir = tempfile::tempdir().unwrap();
        let audit = Audit::open(&dir.path().join("audit.db"), 90).unwrap();
        let old = |write, view: Option<&str>| Entry { at_ms: 1_000, view: view.map(str::to_string), ..entry("key:aa", "tickets.get", &[], write) };
        // The writer sweeps after its first batch: the old read goes, the old write and the old view's call stay.
        audit.begin_sure(old(false, None)).await.unwrap();
        audit.begin_sure(old(true, None)).await.unwrap();
        audit.begin_sure(old(false, Some("0123456789abcdef0123456789abcdef"))).await.unwrap();
        audit.begin(entry("key:aa", "tickets.get", &[], false)).unwrap();
let left: Vec<(bool, bool)> = audit.query(Query::default()).await.unwrap().iter().map(|e| (e.write, e.view.is_some())).collect();
        assert_eq!(left, [(true, false), (false, true), (false, false)], "the old read went; the old write, the old view's call and the new read stayed");
    }
}

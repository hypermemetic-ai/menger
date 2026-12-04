//! ACCESS-73: the note a person who holds nothing leaves for the admins —
//! one a principal, kept beside the tickets so that a restart keeps it (the
//! waiting list itself is in memory and is emptied by one). Beside the note
//! is what the waiting list said of its writer when they wrote it (name,
//! provider, since when they waited), so that after a restart the list names
//! them again before they come back. It goes when they are given a grant of
//! their own ([`Store::forget_waiting_note`], from `Access`'s one place a
//! grant takes someone off the list). A note is answered to its writer and
//! to an admin of `*` alone, and never logged.
//!
//! Bounded as the waiting list is (ACCESS-1: "Nothing a caller does grows
//! memory without bound"): at most [`NOTES_MAX`] notes, the waiting list's
//! own [`crate::access::WAITING_MAX`]. A new writer at the bound puts the
//! oldest note out (by when it was written), in the same transaction and
//! the cache; replacing one's own note puts no one out.
use super::Store;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A note as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingNote {
    /// What they wrote: trimmed, at most 1 KiB (the parameter's type,
    /// `vocab::RequestNote`, holds it).
    pub note: String,
    /// When they wrote it, unix seconds.
    pub at: i64,
    /// What the waiting list said of them when they wrote it.
    pub name: Option<String>,
    pub provider: Option<String>,
    pub since: i64,
}

pub(super) type WaitingNotes = BTreeMap<String, WaitingNote>;

/// The most notes kept: the waiting list's bound.
pub const NOTES_MAX: usize = crate::access::WAITING_MAX;

/// The notes that go so that `kept` holds at most `max`: the oldest by when
/// they were written (then by principal), never `but` (a writer replacing
/// its own note, or one about to be kept).
fn put_out(kept: &WaitingNotes, max: usize, but: Option<&str>) -> Vec<String> {
    let mut by_age: Vec<(i64, &String)> = kept.iter().filter(|(p, _)| Some(p.as_str()) != but).map(|(p, n)| (n.at, p)).collect();
    let room = max.saturating_sub(usize::from(but.is_some()));
    if by_age.len() <= room {
        return Vec::new();
    }
    by_age.sort();
    by_age.iter().take(by_age.len() - room).map(|(_, p)| (*p).clone()).collect()
}

pub(super) fn load(conn: &rusqlite::Connection, max: usize) -> rusqlite::Result<WaitingNotes> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS waiting_notes (
        principal TEXT PRIMARY KEY NOT NULL, note TEXT NOT NULL, written_at INTEGER NOT NULL,
        name TEXT, provider TEXT, since INTEGER NOT NULL)",
    )?;
    let mut kept = WaitingNotes::new();
    let mut stmt = conn.prepare("SELECT principal,note,written_at,name,provider,since FROM waiting_notes")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let note = WaitingNote { note: row.get(1)?, at: row.get(2)?, name: row.get(3)?, provider: row.get(4)?, since: row.get(5)? };
        kept.insert(row.get(0)?, note);
    }
    // A write never keeps more than the bound, so a file holds more only if
    // it was written before the bound or by hand: the newest are kept, the
    // rest dropped from the file and the cache all the same.
    for gone in put_out(&kept, max, None) {
        conn.execute("DELETE FROM waiting_notes WHERE principal = ?1", [&gone])?;
        kept.remove(&gone);
    }
    Ok(kept)
}

impl Store {
    /// The note `principal` left, if any.
    pub(crate) fn waiting_note(&self, principal: &str) -> Option<WaitingNote> {
        self.tickets.read().expect("store lock poisoned").waiting_notes.get(principal).cloned()
    }

    /// Every note kept, by principal.
    pub(crate) fn waiting_notes(&self) -> WaitingNotes {
        self.tickets.read().expect("store lock poisoned").waiting_notes.clone()
    }

    /// Keeps `note` as `principal`'s, over the one before; in the file, then
    /// the cache. At [`NOTES_MAX`] a new writer puts the oldest note out.
    pub(crate) async fn keep_waiting_note(&self, principal: String, note: WaitingNote) -> Result<WaitingNote, String> {
        self.keep_waiting_note_within(principal, note, NOTES_MAX).await
    }

    /// [`Store::keep_waiting_note`] with the bound given (a test's is small).
    pub(super) async fn keep_waiting_note_within(&self, principal: String, note: WaitingNote, max: usize) -> Result<WaitingNote, String> {
        let serial = self.serial().await;
        // Read under the write's guard: no other note is kept meanwhile.
        let out = put_out(&self.tickets.read().expect("store lock poisoned").waiting_notes, max, Some(&principal));
        self.write(
            serial,
            move |tx| {
                for gone in &out {
                    tx.execute("DELETE FROM waiting_notes WHERE principal = ?1", [gone])?;
                }
                tx.execute(
                    "INSERT INTO waiting_notes (principal,note,written_at,name,provider,since) VALUES (?1,?2,?3,?4,?5,?6)
                     ON CONFLICT(principal) DO UPDATE SET note=?2, written_at=?3, name=?4, provider=?5, since=?6",
                    (&principal, &note.note, note.at, &note.name, &note.provider, note.since),
                )?;
                Ok((principal, note, out))
            },
            |cache, (p, note, out)| {
                for gone in out {
                    cache.waiting_notes.remove(gone);
                }
                cache.waiting_notes.insert(p.clone(), note.clone());
            },
            |(_, note, _), (), _| note,
        )
        .await
        .map_err(|e| e.to_string())
    }

    /// `principal` holds a grant of its own now: its note goes. Most calls
    /// find none in the cache and write nothing; one that does is removed
    /// behind the call, which does not wait.
    pub(crate) fn forget_waiting_note(self: &Arc<Self>, principal: &str) {
        if !self.tickets.read().expect("store lock poisoned").waiting_notes.contains_key(principal) {
            return;
        }
        let (store, principal) = (self.clone(), principal.to_owned());
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move { store.drop_waiting_note(principal).await });
        }
    }

    /// The write behind [`Store::forget_waiting_note`].
    pub(crate) async fn drop_waiting_note(&self, principal: String) {
        let serial = self.serial().await;
        if !self.tickets.read().expect("store lock poisoned").waiting_notes.contains_key(&principal) {
            return;
        }
        let gone = self
            .write(
                serial,
                move |tx| {
                    tx.execute("DELETE FROM waiting_notes WHERE principal = ?1", [&principal])?;
                    Ok(principal)
                },
                |cache, p| {
                    cache.waiting_notes.remove(p);
                },
                |_, (), _| (),
            )
            .await;
        if let Err(e) = gone {
            tracing::warn!("could not drop a waiting note: {e}");
        }
    }
}

//! ACCESS-77: every view as a member — who viewed (the admin's principal and
//! name), whom (the member's principal and name), when it began, when it ends
//! at the latest, when it was exited (Exit: the view's own `logout`) and when
//! the person viewed acknowledged its notice. Kept beside the tickets, in the
//! store's file, behind the cache.
//!
//! A view's trail is not here: it is the record of every call
//! ([`crate::audit`]) read for the view's id, which its session carries and
//! the call layer writes beside each call.
//!
//! No method removes a view or changes one but these: `session.view_as`
//! begins it, the view's `logout` ends it, and the person viewed
//! acknowledges it. Views are kept for good: each is an admin's deliberate
//! act, a row of a few hundred bytes.
use super::Store;
use std::collections::BTreeMap;

/// A view as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub id: String,
    pub viewer: String,
    pub viewer_name: String,
    pub member: String,
    pub member_name: String,
    pub began: i64,
    pub expires_at: i64,
    pub exited_at: Option<i64>,
    pub acknowledged_at: Option<i64>,
}

impl View {
    /// When it ended — exited, or past its end — and how; none while it runs.
    pub fn ended(&self, now: i64) -> Option<(i64, &'static str)> {
        match self.exited_at {
            Some(at) => Some((at, "exited")),
            None if now >= self.expires_at => Some((self.expires_at, "expired")),
            None => None,
        }
    }
}

pub(super) type Views = BTreeMap<String, View>;

pub(super) fn load(conn: &rusqlite::Connection) -> rusqlite::Result<Views> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS views (
            id TEXT PRIMARY KEY NOT NULL, viewer TEXT NOT NULL, viewer_name TEXT NOT NULL,
            member TEXT NOT NULL, member_name TEXT NOT NULL, began INTEGER NOT NULL,
            expires_at INTEGER NOT NULL, exited_at INTEGER, acknowledged_at INTEGER);",
    )?;
    let mut views = Views::new();
    let mut stmt = conn.prepare("SELECT id,viewer,viewer_name,member,member_name,began,expires_at,exited_at,acknowledged_at FROM views")?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let view = View {
            id: r.get(0)?, viewer: r.get(1)?, viewer_name: r.get(2)?, member: r.get(3)?, member_name: r.get(4)?,
            began: r.get(5)?, expires_at: r.get(6)?, exited_at: r.get(7)?, acknowledged_at: r.get(8)?,
        };
        views.insert(view.id.clone(), view);
    }
    Ok(views)
}

impl Store {
    /// The view `id`.
    pub fn view(&self, id: &str) -> Option<View> {
        self.tickets.read().expect("store lock poisoned").views.get(id).cloned()
    }

    /// Every view of `member` (a principal), oldest first.
    pub fn views_of(&self, member: &str) -> Vec<View> {
        let cache = self.tickets.read().expect("store lock poisoned");
        let mut out: Vec<View> = cache.views.values().filter(|v| v.member == member).cloned().collect();
        out.sort_by_key(|v| (v.began, v.id.clone()));
        out
    }

    /// Every view, oldest first.
    pub fn all_views(&self) -> Vec<View> {
        let mut out: Vec<View> = self.tickets.read().expect("store lock poisoned").views.values().cloned().collect();
        out.sort_by_key(|v| (v.began, v.id.clone()));
        out
    }

    /// Each view as it begins or its notice is acknowledged: its id.
    pub fn views_begun(&self) -> tokio::sync::broadcast::Receiver<String> {
        self.tx.views.subscribe()
    }

    /// Keeps a view as it begins; in the file, then the cache, then said to
    /// the open `views.watch`es.
    pub async fn begin_view(&self, view: View) -> Result<(), String> {
        let serial = self.serial().await;
        if self.tickets.read().expect("store lock poisoned").views.contains_key(&view.id) {
            return Err("a view with this id is kept already".into());
        }
        self.write(
            serial,
            move |tx| {
                tx.execute(
                    "INSERT INTO views (id,viewer,viewer_name,member,member_name,began,expires_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    (&view.id, &view.viewer, &view.viewer_name, &view.member, &view.member_name, view.began, view.expires_at),
                )?;
                Ok(view)
            },
            |cache, view| {
                cache.views.insert(view.id.clone(), view.clone());
            },
            |view, (), tx| {
                let _ = tx.views.send(view.id);
            },
        )
        .await
        .map_err(|e| e.to_string())
    }

    /// Ends the view `id` at `at` — its Exit, or a session that could not be
    /// opened. Kept once: a later end changes nothing.
    pub async fn end_view(&self, id: &str, at: i64) -> Result<(), String> {
        let serial = self.serial().await;
        let id = id.to_string();
        self.write(
            serial,
            move |tx| {
                tx.execute("UPDATE views SET exited_at = ?2 WHERE id = ?1 AND exited_at IS NULL", (&id, at))?;
                Ok(id)
            },
            move |cache, id| {
                if let Some(v) = cache.views.get_mut(id).filter(|v| v.exited_at.is_none()) {
                    v.exited_at = Some(at);
                }
            },
            |_, (), _| (),
        )
        .await
        .map_err(|e| e.to_string())
    }

    /// The person viewed has seen the notice of the view `id`: kept once
    /// (a second answers the first's time), and said to their open pages.
    pub async fn acknowledge_view(&self, id: &str, at: i64) -> Result<i64, String> {
        let serial = self.serial().await;
        match self.tickets.read().expect("store lock poisoned").views.get(id) {
            None => return Err("no such view".into()),
            Some(View { acknowledged_at: Some(first), .. }) => return Ok(*first),
            Some(_) => {}
        }
        let id = id.to_string();
        self.write(
            serial,
            move |tx| {
                tx.execute("UPDATE views SET acknowledged_at = ?2 WHERE id = ?1", (&id, at))?;
                Ok(id)
            },
            move |cache, id| {
                if let Some(v) = cache.views.get_mut(id) {
                    v.acknowledged_at = Some(at);
                }
            },
            move |id, (), tx| {
                let _ = tx.views.send(id);
                at
            },
        )
        .await
        .map_err(|e| e.to_string())
    }
}

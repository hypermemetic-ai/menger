//! Discussions attached to application routes. The parent is an access scope and an
//! anchor, so creating a discussion never creates an editor document.
use crate::caller::{Caller, Callers, NotesRequest};
use crate::vocab::{NoteId, ThreadId, ThreadRoute, ThreadText};
use crate::{NotesStore, Seam};
use futures::{stream, Stream, TryStreamExt};
use menger_tickets_client::vocab::TicketRef;
use menger_tickets_client::{members::Role, TicketsClient, TicketsEvent};
use plexus_rpc::core::plexus::HubTransport;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const TABLES: &str = "
CREATE TABLE IF NOT EXISTS canvas_thread_entries (note TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, PRIMARY KEY(note,key));
CREATE TABLE IF NOT EXISTS page_threads (
 id TEXT PRIMARY KEY, org TEXT NOT NULL, ticket TEXT, note TEXT,
 route TEXT NOT NULL, anchor TEXT NOT NULL, body TEXT NOT NULL,
 principal TEXT NOT NULL, author TEXT NOT NULL, at INTEGER NOT NULL,
 resolved INTEGER NOT NULL DEFAULT 0, legacy_doc TEXT UNIQUE);
CREATE INDEX IF NOT EXISTS page_threads_route ON page_threads(route,resolved,id);
CREATE TABLE IF NOT EXISTS page_thread_replies (
 seq INTEGER PRIMARY KEY, thread TEXT NOT NULL REFERENCES page_threads(id),
 body TEXT NOT NULL, principal TEXT NOT NULL, author TEXT NOT NULL, at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS page_thread_replies_thread ON page_thread_replies(thread,seq);
";

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PageAnchor {
    pub route: String,
    pub path: String,
    pub fx: f64,
    pub fy: f64,
}
impl PageAnchor {
    fn valid(&self) -> bool {
        self.route.starts_with("#/")
            && self.route.len() <= 4096
            && self.path.len() <= 2048
            && !self.path.is_empty()
            && self.fx.is_finite()
            && self.fy.is_finite()
            && (0.0..=1.0).contains(&self.fx)
            && (0.0..=1.0).contains(&self.fy)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PageThread {
    pub id: String,
    pub org: String,
    pub ticket: Option<String>,
    pub note: Option<String>,
    pub anchor: PageAnchor,
    pub text: String,
    pub by: String,
    pub at: i64,
    pub resolved: bool,
    pub legacy_doc: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Message {
    pub text: String,
    pub by: String,
    pub at: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ThreadsEvent {
    Ready,
    Changed { id: String },
    May { held: bool },
    Thread { thread: PageThread },
    Message { message: Message },
    Page { next: Option<String> },
    NotFound,
    Refused { message: String },
}
const COLUMNS: &str = "id,org,ticket,note,anchor,body,author,at,resolved,legacy_doc";
fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PageThread> {
    let raw: String = r.get(4)?;
    let anchor = serde_json::from_str(&raw).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(4, rusqlite::types::Type::Text, Box::new(e))
    })?;
    Ok(PageThread {
        id: r.get(0)?,
        org: r.get(1)?,
        ticket: r.get(2)?,
        note: r.get(3)?,
        anchor,
        text: r.get(5)?,
        by: r.get(6)?,
        at: r.get(7)?,
        resolved: r.get(8)?,
        legacy_doc: r.get(9)?,
    })
}
fn find(db: &Connection, id: &str) -> rusqlite::Result<Option<PageThread>> {
    db.query_row(
        &format!("SELECT {COLUMNS} FROM page_threads WHERE id=?"),
        [id],
        row,
    )
    .optional()
}
fn refused(e: impl std::fmt::Display) -> ThreadsEvent {
    ThreadsEvent::Refused {
        message: e.to_string(),
    }
}

pub fn migrate(db: &mut Connection) -> Result<(), crate::store::StoreError> {
    let tx = db.transaction()?;
    tx.execute_batch(TABLES)?;
    // Only machine-stamped, self-owned page comments qualify. Titles alone
    // also occur on ordinary notes written by people.
    tx.execute("INSERT OR IGNORE INTO page_threads
        (id,org,route,anchor,body,principal,author,at,legacy_doc)
        SELECT d.id,d.org,m.value->>'$.route',m.value,m.value->>'$.text',d.created_by,d.by,
        COALESCE(m.value->>'$.at',d.created_at*1000),d.id
        FROM docs d JOIN note_slots s ON s.id=d.id, json_each(s.props) m
        WHERE m.key='menger.page-comment.'||d.id AND json_type(m.value,'$.thread') IS NULL
        AND m.value->>'$.note'=d.id AND d.deleted_at IS NULL AND d.title LIKE 'Comment on %'
        AND json_type(m.value,'$.text')='text' AND json_type(m.value,'$.path')='text'
        AND json_type(m.value,'$.fx') IN ('real','integer') AND json_type(m.value,'$.fy') IN ('real','integer')
        AND m.value->>'$.route' LIKE '#/%'",[])?;
    let old = {
        let mut stmt=tx.prepare("SELECT id, props FROM note_slots WHERE props LIKE '%menger.comment.%' OR props LIKE '%menger.reply.%' OR props LIKE '%menger.answer.%' OR props LIKE '%menger.resolved.%'")?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        rows
    };
    for (id, raw) in old {
        let props: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&raw)
            .map_err(|e| crate::store::StoreError::BadUpdate(e.to_string()))?;
        if props.keys().any(|k| canvas_key(k)) {
            let other = crate::slot::split_canvas(&tx, &id, props)?;
            tx.execute(
                "UPDATE note_slots SET props=? WHERE id=?",
                params![other, id],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub(crate) fn canvas_key(key: &str) -> bool {
    [
        "menger.comment.",
        "menger.reply.",
        "menger.answer.",
        "menger.resolved.",
    ]
    .iter()
    .any(|prefix| key.starts_with(prefix))
}
#[derive(Clone)]
pub struct ThreadsActivation {
    store: Arc<NotesStore>,
    seam: Seam,
    callers: Callers,
}
impl ThreadsActivation {
    pub fn new(store: Arc<NotesStore>, seam: Seam) -> Self {
        Self {
            store,
            seam,
            callers: Callers,
        }
    }
    async fn allowed(
        &self,
        u: &Caller,
        t: &PageThread,
        grant: &str,
        write: bool,
    ) -> Result<bool, String> {
        if !self.seam.holds(u.context(), grant, &t.org)? {
            return Ok(false);
        }
        if let Some(id) = t.note.as_ref().or(t.legacy_doc.as_ref()) {
            let n = self.store.get(id).await;
            return Ok(n.is_ok_and(|n| n.org == t.org)
                && self.seam.holds(u.context(), "notes.get", &t.org)?);
        }
        if let Some(id) = &t.ticket {
            let service = self.seam.service().ok_or("ticket service unavailable")?;
            let client = TicketsClient::new(HubTransport::as_(service, u.context().clone()));
            let events = client
                .may(id.parse()?, if write { Role::Editor } else { Role::Viewer })
                .try_collect::<Vec<_>>()
                .await
                .map_err(|e| e.to_string())?;
            return Ok(events
                .iter()
                .any(|e| matches!(e, TicketsEvent::May { held: true, .. })));
        }
        Ok(true)
    }
    async fn load(
        &self,
        u: &Caller,
        id: &str,
        grant: &str,
        write: bool,
    ) -> Result<PageThread, ThreadsEvent> {
        let id = id.to_owned();
        let t = self
            .store
            .blocking(move |s| Ok(find(&s.lock(), &id)?))
            .await
            .map_err(refused)?
            .ok_or(ThreadsEvent::NotFound)?;
        if self.allowed(u, &t, grant, write).await.map_err(refused)? {
            Ok(t)
        } else {
            Err(ThreadsEvent::NotFound)
        }
    }
    async fn open(
        &self,
        u: Caller,
        org: Option<String>,
        ticket: Option<String>,
        note: Option<String>,
        anchor: PageAnchor,
        text: String,
    ) -> Result<PageThread, ThreadsEvent> {
        if !anchor.valid() || ticket.is_some() && note.is_some() {
            return Err(refused("Invalid thread anchor or parent"));
        }
        let orgs = self.seam.orgs(u.context()).await.map_err(refused)?;
        let org = if let Some(id) = &note {
            self.store
                .get(id)
                .await
                .map_err(|_| ThreadsEvent::NotFound)?
                .org
        } else if let Some(org) = org {
            org
        } else {
            orgs.iter()
                .find(|org| {
                    self.seam
                        .holds(u.context(), "threads.create", org)
                        .unwrap_or(false)
                })
                .cloned()
                .ok_or(ThreadsEvent::NotFound)?
        };
        if !orgs.contains(&org) {
            return Err(ThreadsEvent::NotFound);
        }
        let mut t = PageThread {
            id: String::new(),
            org,
            ticket,
            note,
            anchor,
            text,
            by: u.name(),
            at: crate::store::now_ms(),
            resolved: false,
            legacy_doc: None,
        };
        if !self
            .allowed(&u, &t, "threads.create", true)
            .await
            .map_err(refused)?
        {
            return Err(ThreadsEvent::NotFound);
        }
        self.store.blocking(move|s|{
            let db=s.lock();t.id=crate::vocab::mint(|id|find(&db,id).ok().flatten().is_some());
            db.execute("INSERT INTO page_threads(id,org,ticket,note,route,anchor,body,principal,author,at) VALUES(?,?,?,?,?,?,?,?,?,?)",
                params![t.id,t.org,t.ticket,t.note,t.anchor.route,serde_json::to_string(&t.anchor).expect("finite anchor"),t.text,u.principal(),t.by,t.at])?;
            let _=s.thread_changes.send(t.id.clone());
            Ok(t)
        }).await.map_err(refused)
    }
}
#[plexus_rpc::macros::activation(auth="required",request=NotesRequest,typed_params,
    roles(viewer=["get","list","may","watch"],editor=[viewer,"create","reply","resolve","canvas","move"]))]
impl ThreadsActivation {
    /// Write a canvas conversation, including an associated ink change in the same transaction.
    #[plexus_rpc::macros::method(group = "write")]
    pub async fn canvas(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        id: NoteId,
        patch: crate::vocab::SlotProps,
    ) -> impl Stream<Item = crate::NotesEvent> + Send + 'static {
        let a = self.clone();
        stream::once(async move {
            if let Err(e) =
                crate::streams::reached(&a.store, &a.seam, &user, id.as_str(), "threads.canvas")
                    .await
            {
                return e;
            }
            let patch = patch.into_map();
            if !patch.keys().any(|k| canvas_key(k))
                || !patch
                    .keys()
                    .all(|k| canvas_key(k) || k.starts_with("menger.ink."))
            {
                return crate::NotesEvent::Refused{reason:"invalid_canvas_patch".into(),message:"A canvas thread patch must name a conversation and may also update its ink.".into()};
            }
            crate::slot_calls::props(a.store, a.seam, user, id.into_string(), patch).await
        })
    }
    /// Leave a discussion at an element on a page. Its author and timestamp come from the service.
    #[plexus_rpc::macros::method(group = "write")]
    pub async fn create(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        org: Option<menger_tickets_client::address::OrgId>,
        ticket: Option<TicketRef>,
        note: Option<NoteId>,
        anchor: PageAnchor,
        text: ThreadText,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        stream::once(async move {
            a.open(
                user,
                org.map(|v| v.to_string()),
                ticket.map(|v| v.to_string()),
                note.map(|v| v.into_string()),
                anchor,
                text.into_string(),
            )
            .await
            .map(|thread| ThreadsEvent::Thread { thread })
            .unwrap_or_else(|e| e)
        })
    }
    /// Whether the caller can read or contribute to a thread. Used by the media service.
    #[plexus_rpc::macros::method(group = "read")]
    pub async fn may(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        id: ThreadId,
        write: bool,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        stream::once(async move {
            match a
                .load(
                    &user,
                    id.as_str(),
                    if write {
                        "threads.reply"
                    } else {
                        "threads.get"
                    },
                    write,
                )
                .await
            {
                Ok(_) => ThreadsEvent::May { held: true },
                Err(ThreadsEvent::NotFound) => ThreadsEvent::May { held: false },
                Err(e) => e,
            }
        })
    }
    /// Read a thread and its replies in posting order.
    #[plexus_rpc::macros::method(group = "read")]
    pub async fn get(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        id: ThreadId,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        async_stream::stream! {
            let t=match a.load(&user,id.as_str(),"threads.get",false).await{Ok(t)=>t,Err(e)=>{yield e;return;}};
            yield ThreadsEvent::Thread{thread:t};
            let rows=a.store.blocking(move|s|{let db=s.lock();let mut stmt=db.prepare("SELECT body,author,at FROM page_thread_replies WHERE thread=? ORDER BY seq")?;
                let rows=stmt.query_map([id.as_str()],|r|Ok(Message{text:r.get(0)?,by:r.get(1)?,at:r.get(2)?}))?.collect::<Result<Vec<_>,_>>()?;Ok(rows)}).await;
            match rows{Ok(rows)=>for message in rows{yield ThreadsEvent::Message{message}},Err(e)=>yield refused(e)}
        }
    }
    /// List readable open discussions, optionally at an exact route. Follow each page cursor.
    #[plexus_rpc::macros::method(group = "read")]
    pub async fn list(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        route: Option<ThreadRoute>,
        after: Option<ThreadId>,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        async_stream::stream! {
            let route=route.map(|r|r.into_string());
            let mut cursor=after.map(|x|x.into_string()).unwrap_or_default();let mut sent=0;
            loop {
                let after=cursor.clone();let route=route.clone();
                let rows=a.store.blocking(move|s|{let db=s.lock();let mut stmt=db.prepare(&format!("SELECT {COLUMNS} FROM page_threads WHERE resolved=0 AND id>?1 AND (?2 IS NULL OR route=?2) ORDER BY id LIMIT 100"))?;
                    let out=stmt.query_map(params![after,route],row)?.collect::<Result<Vec<_>,_>>()?;Ok(out)}).await;
                let rows=match rows{Ok(rows)=>rows,Err(e)=>{yield refused(e);return;}};
                let end=rows.len()<100;
                for thread in rows{cursor=thread.id.clone();match a.allowed(&user,&thread,"threads.list",false).await{
                  Ok(true)=>{sent+=1;yield ThreadsEvent::Thread{thread};if sent==100{yield ThreadsEvent::Page{next:Some(cursor)};return;}},
                  Ok(false)=>{},Err(e)=>{yield refused(e);return;}
                }}
                if end{yield ThreadsEvent::Page{next:None};return;}
            }
        }
    }
    /// Subscribe to changes a reader may see. Ready asks the client to refresh its snapshot.
    #[plexus_rpc::macros::method(group = "read")]
    pub async fn watch(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        let mut changes = a.store.thread_changes.subscribe();
        async_stream::stream! {
            yield ThreadsEvent::Ready;
            loop{
                if user.again().is_err(){break}
                match tokio::time::timeout(std::time::Duration::from_secs(30),changes.recv()).await{
                    Err(_)=>continue,
                    Ok(Err(tokio::sync::broadcast::error::RecvError::Closed))=>break,
                    Ok(Err(tokio::sync::broadcast::error::RecvError::Lagged(_)))=>yield ThreadsEvent::Ready,
                    Ok(Ok(id))=>if a.load(&user,&id,"threads.watch",false).await.is_ok(){yield ThreadsEvent::Changed{id}},
                }
            }
        }
    }
    /// Add a Markdown reply to an existing conversation.
    #[plexus_rpc::macros::method(group = "write")]
    pub async fn reply(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        id: ThreadId,
        text: ThreadText,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        stream::once(async move {
            if let Err(e) = a.load(&user, id.as_str(), "threads.reply", true).await {
                return e;
            }
            let message = Message {
                text: text.into_string(),
                by: user.name(),
                at: crate::store::now_ms(),
            };
            a.store.blocking(move|s|{s.lock().execute("INSERT INTO page_thread_replies(thread,body,principal,author,at) VALUES(?,?,?,?,?)",params![id.as_str(),message.text,user.principal(),message.by,message.at])?;let _=s.thread_changes.send(id.into_string());Ok(message)}).await.map(|message|ThreadsEvent::Message{message}).unwrap_or_else(refused)
        })
    }
    /// Move a discussion's pin to another position on its original page.
    #[plexus_rpc::macros::method(name = "move", group = "write")]
    pub async fn relocate(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        id: ThreadId,
        anchor: PageAnchor,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        stream::once(async move {
            let current = match a.load(&user, id.as_str(), "threads.move", true).await {
                Ok(thread) => thread,
                Err(event) => return event,
            };
            if !anchor.valid() || anchor.route != current.anchor.route {
                return refused("A pin must stay on its original page and within its target");
            }
            let saved = match serde_json::to_string(&anchor) {
                Ok(json) => json,
                Err(error) => return refused(error),
            };
            let result = a
                .store
                .blocking(move |s| {
                    let db = s.lock();
                    let changed = db.execute(
                        "UPDATE page_threads SET anchor=?1 WHERE id=?2 AND anchor<>?1",
                        params![saved, id.as_str()],
                    )?;
                    let thread = find(&db, id.as_str())?;
                    if changed > 0 {
                        let _ = s.thread_changes.send(id.into_string());
                    }
                    Ok(thread)
                })
                .await;
            match result {
                Ok(Some(thread)) => ThreadsEvent::Thread { thread },
                Ok(None) => ThreadsEvent::NotFound,
                Err(error) => refused(error),
            }
        })
    }

    /// Resolve a conversation, or reopen it.
    #[plexus_rpc::macros::method(group = "write")]
    pub async fn resolve(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        id: ThreadId,
        open: Option<bool>,
    ) -> impl Stream<Item = ThreadsEvent> + Send + 'static {
        let a = self.clone();
        stream::once(async move {
            let mut t = match a.load(&user, id.as_str(), "threads.resolve", true).await {
                Ok(t) => t,
                Err(e) => return e,
            };
            t.resolved = !open.unwrap_or(false);
            a.store
                .blocking(move |s| {
                    s.lock().execute(
                        "UPDATE page_threads SET resolved=? WHERE id=?",
                        params![t.resolved, t.id],
                    )?;
                    let _ = s.thread_changes.send(t.id.clone());
                    Ok(t)
                })
                .await
                .map(|thread| ThreadsEvent::Thread { thread })
                .unwrap_or_else(refused)
        })
    }
}

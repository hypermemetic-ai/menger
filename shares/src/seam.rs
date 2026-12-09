//! **The seam** — the shares service as a client of the services beside it.
//! Whether a caller may share a thing is asked as that caller; what a public
//! thing says is read as the server's own caller, and only by the shell once
//! the share is there ([`Seam::read_note`], [`Seam::read_ticket`]).

use futures::TryStreamExt;
use menger_notes::{Fill, NotesClient, NotesEvent};
use menger_tickets_client::members::Role;
use menger_tickets_client::vocab::TicketRef;
use menger_tickets_client::{TicketsClient, TicketsEvent};
use plexus_rpc::core::plexus::{AuthContext, DynamicHub, HubTransport};
use std::sync::{Arc, OnceLock, Weak};

/// Where the running service is, and the server's own caller.
#[derive(Clone, Default)]
pub struct Seam {
    at: Arc<OnceLock<(Weak<DynamicHub>, AuthContext)>>,
}

impl std::fmt::Debug for Seam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Seam").field("attached", &self.at.get().is_some()).finish()
    }
}

/// Whether the caller holds a role on a note or ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// It does: the note's id, the ticket's uid.
    Held(String),
    /// It reads the thing and does not hold the role.
    NotHeld,
    /// None in its reach.
    NotFound,
}

/// What a public thing says: its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    /// The note's id; the ticket's id now (`NOTES-22`).
    pub id: String,
    pub title: String,
    pub body: String,
    /// When it was last written (unix seconds).
    pub at: i64,
    /// A ticket's kind and status, in words.
    pub kind: Option<String>,
    pub status: Option<String>,
}

/// A word of the tickets service's vocabulary, as its wire spells it.
fn said(v: &impl serde::Serialize) -> Option<String> {
    serde_json::to_value(v).ok()?.as_str().map(str::to_string)
}

impl Seam {
    /// The service this one is registered in, and the server's own caller.
    pub fn attach(&self, service: &Arc<DynamicHub>, system: AuthContext) {
        let _ = self.at.set((Arc::downgrade(service), system));
    }

    fn service(&self) -> Result<(Arc<DynamicHub>, AuthContext), String> {
        let (at, system) = self.at.get().ok_or("the shares service is not attached to a running service")?;
        Ok((at.upgrade().ok_or("the running service has stopped")?, system.clone()))
    }

    /// `notes.may` as `caller`.
    pub async fn note_may(&self, caller: &AuthContext, id: &str, role: Role) -> Result<Answer, String> {
        let (service, _) = self.service()?;
        Ok(match menger_notes::seam::may(service, caller.clone(), id, role).await? {
            menger_notes::seam::Answer::Held(id) => Answer::Held(id),
            menger_notes::seam::Answer::NotHeld => Answer::NotHeld,
            menger_notes::seam::Answer::NotFound => Answer::NotFound,
        })
    }

    /// `tickets.may` as `caller`, then the ticket's uid.
    pub async fn ticket_may(&self, caller: &AuthContext, name: &str, role: Role) -> Result<Answer, String> {
        let (service, _) = self.service()?;
        let tickets = TicketsClient::new(HubTransport::as_(service, caller.clone()));
        let named = |s: &str| s.parse::<TicketRef>().map_err(|e| format!("{s}: {e}"));
        let events = tickets.may(named(name)?, role).try_collect::<Vec<_>>().await.map_err(|e| format!("tickets.may: {e}"))?;
        let id = match events.as_slice() {
            [TicketsEvent::May { id, held: true, .. }] => id.to_string(),
            [TicketsEvent::May { held: false, .. }] => return Ok(Answer::NotHeld),
            [TicketsEvent::NotFound { .. }] => return Ok(Answer::NotFound),
            other => return Err(format!("tickets.may answered {other:?}")),
        };
        let events = tickets.get(named(&id)?, None).try_collect::<Vec<_>>().await.map_err(|e| format!("tickets.get: {e}"))?;
        Ok(events
            .iter()
            .find_map(|e| match e {
                TicketsEvent::Ticket { ticket } if ticket.uid.is_some() => Some(Answer::Held(ticket.uid.as_str().to_string())),
                _ => None,
            })
            .unwrap_or(Answer::NotFound))
    }

    /// A note's words as the server reads them; `None`: none (or deleted).
    pub async fn read_note(&self, id: &str) -> Result<Option<Read>, String> {
        let (service, system) = self.service()?;
        let notes = NotesClient::new(HubTransport::as_(service, system));
        let events = notes.get(id.parse()?).try_collect::<Vec<_>>().await.map_err(|e| format!("notes.get: {e}"))?;
        for e in events {
            match e {
                NotesEvent::Note { note } => return Ok(Some(Read { id: note.id, title: note.title, body: note.body.unwrap_or_default(), at: note.at, kind: None, status: None })),
                NotesEvent::NotFound { .. } => return Ok(None),
                NotesEvent::Error { message } => return Err(format!("notes.get: {message}")),
                _ => {}
            }
        }
        Ok(None)
    }

    /// What fills a note's slot now, and its props as JSON text — **as a
    /// visitor may be sent them** ([`for_visitor`]): every reader of this
    /// (the public data, the files it may serve, the link's picture) is one
    /// that answers someone signed out, so the filter is here and no caller
    /// can forget it (NOTES-26). The fill names no one either.
    pub async fn read_slot(&self, id: &str) -> Result<Option<(Fill, String)>, String> {
        let (service, system) = self.service()?;
        let notes = NotesClient::new(HubTransport::as_(service, system));
        let events = notes.slot(id.parse()?).try_collect::<Vec<_>>().await.map_err(|e| format!("notes.slot: {e}"))?;
        Ok(events.into_iter().find_map(|e| match e {
            NotesEvent::Slot { slot } => {
                let props = serde_json::to_string(&for_visitor(slot.props)).unwrap_or_else(|_| "{}".into());
                slot.fill.map(|f| (Fill { say: None, by: String::new(), principal: String::new(), ..f }, props))
            }
            _ => None,
        }))
    }

    /// A ticket's words by its uid, as the server reads them; `None`: none
    /// (or deleted).
    pub async fn read_ticket(&self, uid: &str) -> Result<Option<Read>, String> {
        let (service, system) = self.service()?;
        let tickets = TicketsClient::new(HubTransport::as_(service, system));
        let name: TicketRef = uid.parse().map_err(|e| format!("{uid}: {e}"))?;
        let events = tickets.get(name, None).try_collect::<Vec<_>>().await.map_err(|e| format!("tickets.get: {e}"))?;
        for e in events {
            match e {
                TicketsEvent::Ticket { ticket: t } => return Ok(Some(Read { id: t.id.to_string(), title: t.title.to_string(), body: t.body.to_string(), at: t.updated_unix, kind: said(&t.kind), status: said(&t.status) })),
                TicketsEvent::NotFound { .. } | TicketsEvent::Deleted { .. } => return Ok(None),
                TicketsEvent::Error { message } => return Err(format!("tickets.get: {message}")),
                _ => {}
            }
        }
        Ok(None)
    }
}

/// The app's own props a visitor's page reads (`editor-screen`, `note-slot`:
/// whether the note opens on its words, `"text"`). A layout word, no one's.
pub const VISITOR_PROPS: &[&str] = &["menger.noteLayout"];

/// NOTES-26: a slot's props as a visitor may be sent them. The app keeps its
/// own on a slot under `menger.` (comments, replies, answers, ink, a canvas's
/// pages, who resolved what): each is left out but [`VISITOR_PROPS`]; and no
/// `by`, at any depth, is in what stays — no one's name is sent.
pub fn for_visitor(props: serde_json::Map<String, serde_json::Value>) -> serde_json::Map<String, serde_json::Value> {
    fn unnamed(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(o) => {
                o.remove("by");
                o.values_mut().for_each(unnamed);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(unnamed),
            _ => {}
        }
    }
    props
        .into_iter()
        .filter(|(k, _)| !k.starts_with("menger.") || VISITOR_PROPS.contains(&k.as_str()))
        .filter(|(k, _)| k != "by")
        .map(|(k, mut v)| {
            unnamed(&mut v);
            (k, v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_visitor_is_sent_no_comment_mark_or_name() {
        let hash = "a".repeat(64);
        let props = json!({
            "nodes": 6,
            "items": [{"label": "x", "by": "builder", "deep": {"by": "owner", "keep": 1}}],
            "by": "owner",
            "menger.comment.lf-1": {"text": "nice", "by": "builder"},
            "menger.reply.lf-1.r1": {"text": "the owner's words", "by": "owner"},
            "menger.answer.q1": {"value": "yes"},
            "menger.ink.p1": {"stroke": [1, 2]},
            "menger.resolved.lf-1": true,
            "menger.canvas": {"frames": [{"id": "f", "by": "builder"}]},
            "menger.file": hash,
            "menger.noteLayout": "text",
            "mengerish": 1,
        });
        let serde_json::Value::Object(props) = props else { unreachable!() };
        let out = serde_json::Value::Object(for_visitor(props));
        assert_eq!(
            out,
            json!({"nodes": 6, "items": [{"label": "x", "deep": {"keep": 1}}], "menger.noteLayout": "text", "mengerish": 1}),
        );
        let text = out.to_string();
        assert!(!text.contains("\"by\"") && !text.contains(&hash) && !text.contains("builder"), "{text}");
    }
}

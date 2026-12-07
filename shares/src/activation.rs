//! The `shares` activation — the one declaration.

use crate::caller::{Caller, Callers, SharesRequest};
use crate::seam::{Answer, Seam};
use crate::store::{Kind, Share, SharesStore};
use futures::Stream;
use menger_notes::NoteId;
use menger_tickets_client::members::Role;
use menger_tickets_client::vocab::TicketRef;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// What `shares` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SharesEvent {
    /// Whether a note or ticket is public, and whether you may change that.
    Share {
        kind: Kind,
        /// A note's id, a ticket's uid.
        id: String,
        public: bool,
        /// You are an admin of it.
        may: bool,
        /// Its public address on this origin.
        path: String,
        /// When it was shared (unix seconds), and by whom.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<String>,
    },
    /// No such note or ticket in your reach.
    NotFound,
    /// Not done, and why.
    Refused { reason: String, message: String },
    /// The service failed, or was asked for nothing.
    Error { message: String },
}

/// The activation.
#[derive(Clone)]
pub struct SharesActivation {
    store: Arc<SharesStore>,
    seam: Seam,
    callers: Callers,
}

impl SharesActivation {
    pub fn new(store: Arc<SharesStore>, seam: Seam) -> Self {
        Self { store, seam, callers: Callers }
    }

    /// The thing named, and what the caller may: held admin or not.
    async fn named(&self, user: &Caller, note: Option<&NoteId>, ticket: Option<&TicketRef>) -> Result<(Kind, String, bool), SharesEvent> {
        let ask = |role| async move {
            match (note, ticket) {
                (Some(n), None) => self.seam.note_may(user.context(), n.as_str(), role).await.map(|a| (Kind::Note, a)),
                (None, Some(t)) => self.seam.ticket_may(user.context(), t.as_str(), role).await.map(|a| (Kind::Ticket, a)),
                _ => Err("say one note or one ticket".to_string()),
            }
        };
        let error = |message| SharesEvent::Error { message };
        match ask(Role::Viewer).await.map_err(error)? {
            (kind, Answer::Held(id)) => {
                let may = matches!(ask(Role::Admin).await.map_err(error)?, (_, Answer::Held(_)));
                Ok((kind, id, may))
            }
            _ => Err(SharesEvent::NotFound),
        }
    }

    fn said(&self, kind: Kind, id: String, may: bool, share: Option<Share>) -> SharesEvent {
        let path = match kind {
            Kind::Note => format!("/n/{id}"),
            Kind::Ticket => format!("/t/{id}"),
        };
        let (at, by) = share.map(|s| (s.at, s.by)).unzip();
        SharesEvent::Share { kind, id, public: at.is_some(), may, path, at, by }
    }

    async fn get_it(self, user: Caller, note: Option<NoteId>, ticket: Option<TicketRef>) -> SharesEvent {
        match self.named(&user, note.as_ref(), ticket.as_ref()).await {
            Err(e) => e,
            Ok((kind, id, may)) => match self.store.get(kind, &id) {
                Ok(share) => self.said(kind, id, may, share),
                Err(e) => SharesEvent::Error { message: e.to_string() },
            },
        }
    }

    async fn set(self, user: Caller, note: Option<NoteId>, ticket: Option<TicketRef>, public: bool) -> SharesEvent {
        let (kind, id) = match self.named(&user, note.as_ref(), ticket.as_ref()).await {
            Err(e) => return e,
            Ok((kind, _, false)) => return SharesEvent::Refused { reason: "forbidden".into(), message: format!("only an admin of the {} may change who reads it", kind.as_str()) },
            Ok((kind, id, true)) => (kind, id),
        };
        let done = if public { self.store.publish(kind, &id, user.principal()).map(Some) } else { self.store.unpublish(kind, &id).map(|_| None) };
        match done {
            Ok(share) => self.said(kind, id, true, share),
            Err(e) => SharesEvent::Error { message: format!("{e} (nothing changed)") },
        }
    }
}

/// Shares: one note or one ticket made public, for anyone to read with no sign-in, and private again.
#[plexus_rpc::macros::activation(
    auth = "required",
    request = SharesRequest,
    typed_params,
    roles(viewer = ["get"], editor = [viewer])
)]
impl SharesActivation {
    /// Whether a note or ticket is public; yields share { kind, id, public, may, path }.
    ///
    /// `path` is its public address on this origin (`/n/<id>`, `/t/<uid>`),
    /// public or not; `may` says whether you may change it. `not_found` for
    /// one you cannot see. Viewer.
    #[plexus_rpc::macros::method(group = "read", example(note = "a note", params = r#"{"note": "7k3mq2xa"}"#), example(note = "a ticket", params = r#"{"ticket": "KILN-4"}"#))]
    pub async fn get(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The note (this or a ticket).
        note: Option<NoteId>,
        /// The ticket (this or a note).
        ticket: Option<TicketRef>,
    ) -> impl Stream<Item = SharesEvent> + Send + 'static {
        futures::stream::once(self.clone().get_it(user, note, ticket))
    }

    /// Make one note or one ticket public: anyone with its address reads its title, words and files, signed out; yields share.
    ///
    /// Its children, threads, history and marks stay private. A file is
    /// served with it while it is public, attached to it and named in its
    /// words. What others save while it is public cannot be taken back.
    /// `refused { reason: forbidden }` unless you are an admin of it. Admin.
    #[plexus_rpc::macros::method(group = "write", example(note = "a note", params = r#"{"note": "7k3mq2xa"}"#))]
    pub async fn publish(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The note (this or a ticket).
        note: Option<NoteId>,
        /// The ticket (this or a note).
        ticket: Option<TicketRef>,
    ) -> impl Stream<Item = SharesEvent> + Send + 'static {
        futures::stream::once(self.clone().set(user, note, ticket, true))
    }

    /// Make it private again, its files and its picture with it; yields share.
    ///
    /// Its public address goes to the sign-in page and its files answer 404
    /// at once. `refused { reason: forbidden }` unless you are an admin of
    /// it. Admin.
    #[plexus_rpc::macros::method(group = "write", example(note = "a note", params = r#"{"note": "7k3mq2xa"}"#))]
    pub async fn unpublish(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The note (this or a ticket).
        note: Option<NoteId>,
        /// The ticket (this or a note).
        ticket: Option<TicketRef>,
    ) -> impl Stream<Item = SharesEvent> + Send + 'static {
        futures::stream::once(self.clone().set(user, note, ticket, false))
    }
}

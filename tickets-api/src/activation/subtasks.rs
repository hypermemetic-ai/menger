//! TICKETS-28: `tickets subtasks` — a ticket's subtasks, named by the
//! store: `create` (the next free `<parent>.N`, hidden) and `list` (a
//! parent's, in `.N` order).
//!
//! A `#[plexus_macros::child]` of `tickets` on the frame (ACCESS-13), as
//! `commits` is: `tickets.subtasks.create` / `list` on the wire, its client
//! `SubtasksClient` reached as `client.subtasks()`. Its grants are its own
//! `roles(...)`: `list` is the viewer's, `create` the editor's (filed under
//! the parent as `tickets.create` is, ACCESS-21).

use crate::types::{Kind, TicketsEvent};
use crate::vocab::{Body, Cursor, TicketRef, Title};
#[cfg(feature = "server")]
use super::*;
#[cfg(feature = "server")]
use crate::access::Access;
#[cfg(feature = "server")]
use crate::store::Store;
#[cfg(feature = "server")]
use std::sync::Arc;

/// A ticket's subtasks: made and listed.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct SubtasksActivation {
    pub(super) store: Arc<Store>,
    pub(super) access: Access,
}

menger_tickets_client::declare_subtasks!(r#"feature = "server""#);

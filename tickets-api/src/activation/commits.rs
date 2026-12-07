//! ACCESS-15: `tickets commits` — the commits that finished a ticket
//! (SDLC-9): `link` (was `tickets link_commits`), `unlink` (was
//! `tickets unlink_commits`).
//!
//! A `#[plexus_macros::child]` of `tickets` on the frame (ACCESS-13, README
//! "The frame"): mounted by `Tickets::commits`, so its methods are
//! `tickets.commits.link` / `tickets.commits.unlink` on the wire and its
//! client is `CommitsClient`, reached from the parent's as
//! `client.commits()` (MACRO-16). Every method takes the `VerifiedUser`
//! the dispatch resolves, typed parameters and `///` docs; its body is the
//! permit and the store's answer, through the helpers beside
//! `activation/mod.rs` (`answered!`, `cells_stream`).
//!
//! Its grants: the child's own `roles(...)` say `commits.<method>`; the service
//! gates a child's call by its whole path (`tickets.commits.<method>`, with
//! the method's own `target`) and seeds its roles qualified the same way
//! (MACRO-20: plexus-core's `DynamicHub` indexes a static child; the call
//! reaches it with the caller whole — principal, session, ceiling).

use crate::types::TicketsEvent;
use crate::vocab::{CommitRef, TicketRef};
#[cfg(feature = "server")]
use super::*;
#[cfg(feature = "server")]
use crate::access::Access;
#[cfg(feature = "server")]
use crate::store::Store;
#[cfg(feature = "server")]
use std::sync::Arc;

/// The commits that finished a ticket: linked and unlinked (SDLC-9).
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct CommitsActivation {
    pub(super) store: Arc<Store>,
    pub(super) access: Access,
}

menger_tickets_client::declare_commits!(r#"feature = "server""#);

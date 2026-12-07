//! ACCESS-16: `tickets nav` — what the nav and the menus ask (MNG-10,
//! SCALE-16, FILTER-4, FILTER-13, FILTER-15): `groups`, `extents`, `tree`,
//! `counts`, `facets`, `member`, at `tickets.nav.<method>`.
//!
//! A child of `tickets` (`#[plexus_macros::child] fn nav` in
//! `activation/mod.rs`), declared on the frame as its parent is (README
//! "The frame"): `auth = "required"`, `request = MengerRequest`, every
//! caller a `VerifiedUser` resolved before the body, typed parameters, every
//! description a `///` doc, every body a line through the helpers beside
//! `activation/mod.rs` (`reads.rs`' `listed`, `member_events`,
//! `tree_events`; `overview.rs`' `counts_stream`, `facets_stream`) — each
//! answer through the caller's reach (ACCESS-10). The parent's client
//! reaches it as `client.nav()` (MACRO-16); its tests are
//! `activation/tests/nav.rs`.
//!
//! Its roles are declared in its own `roles(...)` (`nav.<method>`); the gate
//! asks a child's call by its whole path, `tickets.nav.<method>`, which is
//! how `Tickets::child_roles` hands them to the service's book (MACRO-20: the
//! service indexes no child).
#![allow(clippy::too_many_arguments)]

use crate::types::{Row, TicketsEvent};
use crate::vocab::{Cursor, FilterText, ShortcodeRef, TicketRef, Zone};
#[cfg(feature = "server")]
use super::{counts_stream, dressing, facets_stream, listed, member_events, tree_events, TreeAsk};
#[cfg(feature = "server")]
use crate::access::{Access, MengerRequest, VerifiedUser};
#[cfg(feature = "server")]
use crate::store::Store;
#[cfg(feature = "server")]
use futures::Stream;
#[cfg(feature = "server")]
use std::sync::Arc;

/// What the nav and the menus ask: the roll-ups, the extents, the tree under a filter, its counts and facets, and membership.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct NavActivation {
    store: Arc<Store>,
    access: Access,
}

#[cfg(feature = "server")]
impl NavActivation {
    /// Over the parent's store and access rule — what `tickets`' `nav`
    /// accessor hands the router.
    pub fn new(store: Arc<Store>, access: Access) -> Self {
        Self { store, access }
    }
}

menger_tickets_client::declare_nav!(r#"feature = "server""#);

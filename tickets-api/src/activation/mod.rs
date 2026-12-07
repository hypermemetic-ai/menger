//! Plexus RPC surface for tickets — **the one declaration** (MFE-11).
//!
//! This `impl` is both halves of menger's `tickets` activation:
//!
//! | build | what the macro emits from it |
//! |---|---|
//! | `server` (default; the menger binary) | the `Activation` impl, dispatch, the schema, these bodies |
//! | `default-features = false` (the browser app, wasm32) | `TicketsClient<T>` — one typed method per `#[method]`, over the activation's own types |
//!
//! The client comes from the plexus-client dependency, and the crate's
//! `server` feature gates the server half of the expansion (MACRO-13's
//! defaults; the type is `TicketsActivation`, its stem the namespace) — this impl block included — behind the `server` feature, and
//! the author's own server-only items (the struct, its store, the imports)
//! sit behind the same `cfg`. The declarations in
//! `tickets-client/src/declarations/` also generate the standalone clients.
//!
//! ACCESS-13: **on the frame** (README "The frame") — `auth = "required"`,
//! `request = MengerRequest`; every method's caller a `VerifiedUser` the
//! dispatch resolves before the body (`#[from_auth(self.access.verify)]`);
//! every description a `///` doc (the method's first sentence the summary
//! synapse lists); every body a few lines through the helpers beside this
//! file (`answered!` and `events::answer`, the `*_stream`s in `reads.rs`,
//! `update.rs`, `delete.rs`, `queue.rs`, `watch.rs`). The children
//! (ACCESS-14..18) are files of their own, each mounted — `commits.rs`
//! (ACCESS-15, `tickets.commits.*`), `inputs.rs` (ACCESS-14,
//! `tickets.inputs.*`), `work.rs` (ACCESS-17, `tickets.work.*`), `nav.rs`
//! (ACCESS-16, `tickets.nav.*`) and `components.rs` (ACCESS-18,
//! `tickets.components.*`).
//!
//! `create` names one optional parameter per ticket field (AGS-19 added
//! `parent`) — that is the wire surface talking, here and in the wrapper
//! the activation macro generates, not a call signature asking to become
//! a struct.
#![allow(clippy::too_many_arguments)]

use crate::queue::Urgency;
use crate::types::{InputState, InputValue, Kind, Row, Severity, Status, SummaryRow, TicketsEvent};
// ACCESS-8: every parameter a type (MACRO-12's `typed_params` holds it).
use crate::vocab::{
    Body, CallerSource, Cursor, DeleteChildren, FilterText, FindOrder, SearchOrder, InputId, InputIds, Label, MengerPath, Message, Principal, Query, Question, Reason, SeverityChange, ShortcodeRef,
    ParentRef, SummaryField, TicketRef, Title, Zone,
};
use crate::address::OrgId;
// ACCESS-48: what `not_found` / `ambiguous` echo.
#[cfg(feature = "server")]
use crate::vocab::Asked;
#[cfg(feature = "server")]
use crate::store::{
    BlockerRef, Change, Filtered, InputWrite, Lens, Membership, NewTicket, Page, PageQuery, Select, Step, Store, StoreError, Walk,
};
#[cfg(feature = "server")]
use crate::store::{TreePage, TreeQuery};
// MENGER-13: the transition log.
#[cfg(feature = "server")]
use crate::store::{Act, Clock};
#[cfg(feature = "server")]
use crate::types::TransitionSource;
// FILTER-15: the reads that take the lens.
#[cfg(feature = "server")]
use crate::store::{ready_and, MEMBER_MAX};
// SEARCH-2: search inside tickets.
#[cfg(feature = "server")]
use crate::store::{SearchPage, SEARCH_LIMIT, SEARCH_MAX};
#[cfg(feature = "server")]
use async_stream::stream;
#[cfg(feature = "server")]
use futures::{Stream, StreamExt};
#[cfg(feature = "server")]
use std::sync::Arc;
#[cfg(feature = "server")]
use crate::access::{Access, Editor, MengerRequest, VerifiedUser, ADMINISTER};
#[cfg(feature = "server")]
use plexus_rpc::core::plexus::Grant;

/// The activation. Server-only: it holds the store.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct TicketsActivation {
    store: Arc<Store>,
    /// IDENTITY-19: the rule every method asks first ([`crate::access`]).
    access: Access,
}

#[cfg(feature = "server")]
impl TicketsActivation {
    /// ACCESS-24: a test's, behind [`Access::for_tests`].
    #[cfg(any(test, feature = "test-support"))]
    pub fn new(store: Arc<Store>) -> Self {
        let access = Access::for_tests();
        access.attach(Arc::clone(&store));
        Self::with_access(store, access)
    }

    /// IDENTITY-19: behind [`Access`].
    pub fn with_access(store: Arc<Store>, access: Access) -> Self {
        Self { store, access }
    }

}

// MENGER-29: everything but the methods lives beside this file —
// `events` (store answers and changes as wire events), `sight` (the
// caller's reach, clock and act) and the tests — so this file stays the
// activation's `impl` and inside its budget (tickets-api/tests/sizes.rs).
#[cfg(feature = "server")]
mod events;
#[cfg(feature = "server")]
mod sight;
#[cfg(feature = "server")]
mod update;
// V2-31: a write held against the author's allowance (the quota service's meter).
#[cfg(feature = "server")]
mod metered;
// ACCESS-14: inputs, filled and mounted (`tickets.inputs.<method>`). The
// module is not gated: its attribute emits `InputsClient` in the client build.
mod inputs;
pub use inputs::InputsClient;
#[cfg(feature = "server")]
pub use inputs::{who_of, InputsActivation};
#[cfg(feature = "server")]
use events::*;
/// PERF-15: what one `rows` event carries at most.
#[cfg(feature = "server")]
pub use events::ROWS_BUDGET;
#[cfg(feature = "server")]
use sight::*;
#[cfg(feature = "server")]
use update::*;
#[cfg(feature = "server")]
mod waves;
#[cfg(feature = "server")]
use waves::*;
#[cfg(feature = "server")]
mod overview;
#[cfg(feature = "server")]
use overview::*;
#[cfg(feature = "server")]
mod archive;
#[cfg(feature = "server")]
use archive::*;
#[cfg(feature = "server")]
mod delete;
#[cfg(feature = "server")]
use delete::*;
#[cfg(feature = "server")]
mod await_reply;
#[cfg(feature = "server")]
use await_reply::await_reply_stream;
#[cfg(feature = "server")]
mod queue;
#[cfg(feature = "server")]
use queue::*;
#[cfg(feature = "server")]
mod reads;
#[cfg(feature = "server")]
use reads::*;
// COMP-16: a body's frame — `frame_reach`, and the reader `frame` names.
#[cfg(feature = "server")]
mod frames;
#[cfg(feature = "server")]
use frames::*;
#[cfg(feature = "server")]
mod orgs;
#[cfg(feature = "server")]
mod writes;
#[cfg(feature = "server")]
use writes::*;
#[cfg(feature = "server")]
use orgs::*;
// ACCESS-12: `watch` as its stream — the caller followed, every change cut.
#[cfg(feature = "server")]
mod watch;
#[cfg(feature = "server")]
use watch::{watch_stream, WatchAsk};
#[cfg(all(test, feature = "server"))]
mod tests;

// ACCESS-13: the children, each in a file of its own (ACCESS-14..18).
// ACCESS-15: `commits` filled and mounted (`Tickets::commits`); not gated,
// so the client-only build has its `CommitsClient` too.
mod commits;
pub use commits::CommitsClient;
#[cfg(feature = "server")]
pub use commits::CommitsActivation;
// ACCESS-16: mounted — `tickets.nav.<method>`, its client `client.nav()`.
// Not server-gated: its client half is the app's.
mod nav;
pub use nav::NavClient;
#[cfg(feature = "server")]
pub use nav::NavActivation;
// FILTER-46: `tickets filters` — the saved filters; its client half is the app's.
mod filters;
pub use filters::FiltersClient;
#[cfg(feature = "server")]
pub use filters::FiltersActivation;
// ACCESS-17: `tickets work`, filled and mounted — not `cfg`-gated, since its
// attribute emits `WorkClient` for the client-only build too.
mod work;
#[cfg(feature = "server")]
pub use work::WorkActivation;
pub use work::WorkClient;
// TICKETS-28: `tickets subtasks` — create the next `<parent>.N` (hidden), list. Not gated:
// its attribute emits `SubtasksClient` for the client-only build too.
mod subtasks;
#[cfg(feature = "server")]
pub use subtasks::SubtasksActivation;
pub use subtasks::SubtasksClient;
// TICKETS-7: `tickets revisions` — list, get, diff, restore. Not gated: its
// attribute emits `RevisionsClient` for the client-only build too.
mod revisions;
#[cfg(feature = "server")]
pub use revisions::Revisions;
pub use revisions::RevisionsClient;

// The attribute is NOT `#[cfg]`-gated: it has to run in the client-only
// build too, or there would be no client. The crate's `server` feature
// gates the server half — this impl block included (MACRO-13's default).
// AUTH-7: the default roles, explicit lists of grants (AUTH-1) — what
// IDENTITY-21's three roles meant, method by method: `viewer` reads,
// `editor` reads and writes; `admin`, built in, holds every grant. An
// admin's `auth.role_set` edit wins over these (kept in the store).
// ACCESS-13: the frame — `auth = "required"`, every method's caller a
// `VerifiedUser` the dispatch resolves (`#[from_auth(self.access.verify)]`)
// before its body runs and before its parameters are read; typed params;
// every description a doc comment.
menger_tickets_client::declare_tickets!(r#"feature = "server""#);

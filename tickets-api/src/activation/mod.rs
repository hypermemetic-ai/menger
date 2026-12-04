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
//! sit behind the same `cfg`. There is no second declaration anywhere: a
//! changed parameter here fails the browser build.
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
/// Plans as data — create, query, and watch the work DAG.
#[plexus_macros::activation(
    auth = "required",
    request = MengerRequest,
    typed_params,
    roles(
        viewer = [
            "health", "get", "components", "list", "find", "search", "watch", "history",
            "queued", "await_reply", "may", "frame_reach"
        ],
        editor = [
            viewer, "create", "set_status", "set_kind", "set_parent", "amend", "label", "update", "update_many",
            "queue", "unqueue", "snooze", "request_changes", "reshortcode", "rename", "archive", "restore"
        ],
    )
)]
impl TicketsActivation {
    /// Heartbeat — version, unix time, ticket count.
    ///
    /// Returns the binary version, the server's unix time, and
    /// how many tickets the store holds.
    #[plexus_macros::method(group = "read")]
    pub async fn health(&self, #[from_auth(self.access.verify)] user: VerifiedUser) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // IDENTITY-21: what this caller can see.
        let (ticket_count, archived) = (self.store.count(&user) as u64, self.store.archived_count(&user));
        futures::stream::once(async move { TicketsEvent::Health { version: env!("CARGO_PKG_VERSION").to_string(), unix_now: chrono::Utc::now().timestamp(), ticket_count, archived } })
    }

    /// Create a ticket; allocates the next EPIC-N id, status starts Draft (TICKETS-13; a doc's: Doc, for good); the first ticket of a prefix must be a scope or a doc.
    ///
    /// Creates a ticket in an epic. The store allocates the next `EPIC-N`
    /// id; status starts at `Pending` (only a human promotes to `Ready`);
    /// `kind` defaults to `build`, and one outside the six yields the
    /// in-band error naming them. SDLC-11: a `doc` starts — and stays — in
    /// `Doc`; it may be a shortcode's first ticket, as a scope may; a doc
    /// with a `blocked_by`, a `blocked_by` naming a doc, and a doc born as
    /// an id some `blocked_by` already names are in-band errors (a doc never
    /// completes, so nothing may wait on one). `parent` (AGS-19) files the ticket as an
    /// output of an existing ticket in any epic; one that names no ticket,
    /// or that would make the newborn its own ancestor, is an in-band error
    /// naming the reason. MNG-14: omitted, `parent` defaults to the
    /// shortcode's scope root; given, it must be inside the same shortcode
    /// — except for the scope root itself, whose parent is the shortcode
    /// it hangs under. Every shortcode starts with a scope (MNG-12) or a
    /// doc (SDLC-11): the first ticket of a prefix must be `kind: scope` or
    /// `kind: doc`, and anything else is an in-band error naming the rule,
    /// with nothing allocated. WAVE-10: `path` gives the ticket a path
    /// address in its shortcode (`<SHORTCODE>/<path>`, which `get` resolves)
    /// — accepted only when it starts with `_MENGER/` and names something
    /// after it, `kind` is `doc`, and `parent` is the shortcode's scope root
    /// (or omitted, which defaults to it); a path another ticket of the
    /// shortcode already holds is an in-band error naming that ticket.
    /// The body is text, kept as written; nothing in it refuses the write.
    /// Yields exactly one event: `Created` or `Error`.
    #[plexus_macros::method(
        group = "write",
        values(kind = ["scope", "execution", "build", "gap", "spike", "doc"], severity = ["Critical", "High", "Medium", "Low"]),
        example(note = "a build ticket under MENGER-2", params = r#"{"epic": "MENGER", "title": "Wrap long titles on the board", "kind": "build", "parent": "MENGER-2"}"#),
        example(note = "a gap, blocked on another ticket", params = r#"{"epic": "MENGER", "title": "Board loses focus on reload", "kind": "gap", "severity": "High", "blocked_by": ["MENGER-40"]}"#)
    )]
    pub async fn create(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Epic prefix, e.g. MNG (case-insensitive, stored uppercase).
        epic: ShortcodeRef,
        /// Short description.
        title: Title,
        /// scope | execution | build | gap | spike | doc (default: build; the first ticket of a prefix must be scope or doc; a doc has no lifecycle and takes no blocked_by).
        kind: Option<Kind>,
        /// Critical | High | Medium | Low (optional).
        severity: Option<Severity>,
        /// Ticket ids that must complete first (optional; never a doc, and not for a doc).
        blocked_by: Option<Vec<TicketRef>>,
        /// Markdown body (optional).
        body: Option<Body>,
        /// Id of the ticket this one is an output of; must exist and be in the same shortcode (default: the shortcode's scope root). The shortcode's own scope root may name a ticket in another shortcode: the one it hangs under.
        parent: Option<TicketRef>,
        /// Path address inside the shortcode, e.g. _MENGER/board — then `get` finds it as SHORTCODE/_MENGER/board (optional; only _MENGER/… on a doc directly under the shortcode's scope root, unique in the shortcode).
        path: Option<MengerPath>,
        /// ORG-4: the organization, e.g. acme (optional: your only one; refused, naming them, when you hold roles in several and the epic is new).
        org: Option<OrgId>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // ORG-4: the organization first (activation/orgs.rs); ACCESS-11:
        // the proofs a birth takes (activation/writes.rs); MENGER-13: its
        // first status is a transition, the caller's. ARCHIVE-2: under an
        // archived parent, its chain comes back after. V2-31: the birth held
        // against the author's allowance first (metered::born).
        let access = self.access.clone();
        answered_then!(store = self.store.clone(), user, None, then => {
            let epic = epic_in(&store, &user, epic.into_string(), org, parent.as_deref())?;
            let at = filing(&store, &user, &epic, parent.as_deref(), blocked_by.as_deref())?;
            let (act, chain) = (act_of(&user, None, None)?, chain_under(&store, &user, &epic, parent.as_deref())?);
            let new = metered::new_ticket(epic, title, kind, severity, blocked_by, parent, path, body);
            let ticket = metered::born(&access, &user, &store, at, new, act).await?;
            then = restore_chain(&store, &user, chain, format!("{} was filed under it", ticket.id)).await;
            Ok(TicketsEvent::Created { ticket })
        })
    }

    /// Get one ticket by id, or by path address SHORTCODE/path (e.g. PLEXUS/_MENGER/board).
    ///
    /// Yields exactly one event: `Ticket` if found, `NotFound` otherwise.
    /// WAVE-10: `id` may be a path address, `<SHORTCODE>/<path>` — the
    /// shortcode case-insensitive, the path exact — naming the one ticket of
    /// that shortcode that holds the path; `NotFound` carries the address.
    #[plexus_macros::method(
        group = "read",
        example(note = "one ticket", params = r#"{"id": "MENGER-40"}"#),
        example(note = "a doc by its path address", params = r#"{"id": "PLEXUS/_MENGER/board"}"#)
    )]
    pub async fn get(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MNG-2 — or a path address, e.g. PLEXUS/_MENGER/board.
        id: TicketRef,
        /// Read as the frame of this ticket's body reads, e.g. DESIGN-26: only what frame_reach answers for it, a ticket outside not found (optional; COMP-16).
        frame: Option<TicketRef>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let (access, frame) = (self.access.clone(), frame.map(TicketRef::into_string));
        dressing(self.store.clone(), crate::store::reading_as(user.principal_text(), get_stream(self.store.clone(), access, user, id.into_string(), frame)))
    }

    /// Resolve local and shared definitions for this ticket. Watch follows changes to definitions, ticket placement and the caller's access.
    #[plexus_macros::method(group = "read")]
    pub async fn components(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket containing the tag, by ID, address or UID.
        id: TicketRef,
        /// Stream a replacement set whenever eligibility or source changes.
        watch: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        reads::component_stream(self.store.clone(), self.access.clone(), user, id.into_string(), watch.unwrap_or(false))
    }

    /// Whether you hold a role on one ticket — viewer | editor | admin — as the gate and the kept tree say now; yields may { id, role, held }, or not_found for a ticket you cannot see.
    ///
    /// V2-24: the question another service asks before it writes something
    /// of a ticket's — the one that keeps images, before it keeps one for a
    /// ticket — through the seam, as the caller: the tickets service decides, by
    /// the caller's grants (direct, its teams', the operator's), the kept
    /// tree (a role `under` an ancestor, on the shortcode, on `*`) and the
    /// session's ceiling, exactly as the write itself would (`Permit<R>`).
    /// Yields exactly one event: `may { id, role, held }` with `id` as the
    /// store keeps it, or `not_found` for a ticket that is none or out of
    /// your reach (ACCESS-10: one answer). Nothing is written.
    #[plexus_macros::method(
        group = "read",
        values(role = ["viewer", "editor", "admin"]),
        example(note = "may I edit MENGER-40?", params = r#"{"id": "MENGER-40", "role": "editor"}"#)
    )]
    pub async fn may(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-40.
        id: TicketRef,
        /// The role asked: viewer | editor | admin.
        role: crate::members::Role,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        crate::store::reading_as(user.principal_text(), may_stream(self.store.clone(), user, id.into_string(), role))
    }

    /// List tickets, optionally filtered by epic, status, parent and/or a filter; paged with after + limit, or at a position with at.
    ///
    /// Yields one row event per match, ordered by (epic, seq), then
    /// exactly one `page` event saying where the walk stands. The
    /// `parent` filter (AGS-19) yields exactly that ticket's children —
    /// since SCALE-4 the one way to read them (a row carries only their
    /// `child_count`), and a page of them costs the page.
    ///
    /// MNG-9 adds the page: `after` is the exclusive cursor (a ticket id
    /// — the order is total and unique, so an id is a position), `limit`
    /// caps the page, and `summary` swaps the `ticket` rows for `summary`
    /// rows that carry every field but the body. ACCESS-29: a page is 1,000
    /// rows unless `limit` says, and never past 10,000 ([`crate::limits`]).
    /// An `after` naming no ticket
    /// is one in-band `error` and nothing else. SCALE-14: the rows come
    /// from the cache and the bodies from the database, read a page at a
    /// time as the rows go out — the same events, never every body at
    /// once.
    ///
    /// FILTER-4: `filter` (the language's text, FILTER-10) narrows the
    /// matches further — ANDed with `epic`, `status` and `parent`, which are
    /// sugar beside it — answered from the cells, never by testing a
    /// ticket; and `at` starts the page at a position among the matches
    /// (0-based) instead of after a cursor. Given either, the page event
    /// carries `first`, the page's first row's position among the matches;
    /// `at` past the end is an empty page with `first = at` and `next:
    /// null`; `at` with `after` is an in-band `error`, and so is a filter
    /// the language does not take (every bad chunk named) or one that
    /// asks `under` or `text` (each named, with where it lives). Given
    /// neither, every event is what it was.
    ///
    /// FILTER-24: with a filter, `keep` (a ticket id: the nav's open ticket)
    /// is listed and counted as a match whatever the filter says of it — at
    /// its place, in `first` and `remaining` — when it is inside `epic`,
    /// `status` and `parent` and inside the caller's reach; otherwise, and
    /// without a filter, it changes nothing.
    #[plexus_macros::method(
        group = "read",
        values(status = ["Pending", "Ready", "Coding", "In Review", "Blocked", "Complete", "Draft", "Epic", "Superseded", "Canceled", "Doc"]),
        example(note = "a shortcode's tickets, summary rows, 20 at a time", params = r#"{"epic": "MENGER", "summary": true, "limit": 20}"#),
        example(note = "the ready build work in SCALE", params = r#"{"filter": "ready and kind build and in SCALE", "summary": true}"#),
        example(note = "in review, and got there in the last 12 hours", params = r#"{"filter": "status \"In Review\" and entered \"In Review\" within 12h", "summary": true}"#)
    )]
    pub async fn list(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Epic prefix filter (optional).
        epic: Option<ShortcodeRef>,
        /// Status filter: Pending | Ready | Coding | In Review | Blocked | Complete | Draft | Epic | Superseded | Canceled | Doc (optional).
        status: Option<Status>,
        /// Only this ticket's children, e.g. PERF-3 (optional).
        parent: Option<TicketRef>,
        /// Cursor: start strictly after this ticket id, e.g. MNG-9 (optional).
        after: Option<Cursor>,
        /// At most this many tickets (default 1000, at most 10000); the page event carries the next cursor (optional).
        limit: Option<u32>,
        /// Yield summary rows (every field but the body) instead of full tickets (optional).
        summary: Option<bool>,
        /// A filter, e.g. 'ready and kind build and in SCALE' (FILTER-3's language; optional): ANDed with epic, status and parent; the page event then carries first.
        filter: Option<FilterText>,
        /// Start at this position among the matches, 0-based, instead of after a cursor (optional; not with after); the page event carries first.
        at: Option<u64>,
        /// With a filter: this ticket id is listed and counted as a match whatever the filter says of it, e.g. the open ticket (optional; one inside epic, status and parent).
        keep: Option<TicketRef>,
        /// The time zone a history filter's days are read in (today, yesterday, this week, a date): an IANA name, e.g. Europe/Berlin, UTC, or an offset, e.g. +02:00 (optional; default UTC).
        tz: Option<Zone>,
        /// Only these summary-row fields, e.g. id,title,kind,status — each row then carries them and its id (optional; implies summary).
        fields: Option<Vec<SummaryField>>,
        /// Read as the frame of this ticket's body reads, e.g. DESIGN-26: only what frame_reach answers for it (optional; COMP-16).
        frame: Option<TicketRef>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let ask = ListAsk { epic, status, parent, after, limit, summary, filter, at, keep, tz, fields, frame };
        dressing(self.store.clone(), crate::store::reading_as(user.principal_text(), list_stream(self.store.clone(), self.access.clone(), user, ask)))
    }

    /// Set a ticket's status (not a doc's: a doc has no lifecycle); Canceled cancels its open descendants in the same write, and leaving Canceled may restore them (restore_children).
    ///
    /// Yields exactly one event: `StatusChanged`, `NotFound`, or `Error`.
    /// SDLC-7: the vocabulary is nine — the worker states `Coding` and
    /// `In Review` included — and the write is free: any status to any
    /// other, nothing gated (SDLC-4 owns transitions). SDLC-11: a doc has no
    /// lifecycle — `set_status` on one is an in-band `Error`, whatever the
    /// status — and `Doc` is a doc's own: setting it on any other kind is an
    /// in-band `Error` too. Neither writes anything.
    ///
    /// MENGER-13: the change is a transition — the caller's (always
    /// someone, ACCESS-24), from `source` (`api` unless the call says `app` or
    /// `pipeline`), with its `message` — kept in the log and said on `watch`
    /// right after the `StatusChanged`. Into `Canceled`, every descendant
    /// still open work is canceled in the same write, each a transition of
    /// `system`'s naming the cause. Out of `Canceled`, with
    /// `restore_children`, the descendants its cancel canceled (and nothing
    /// has moved since) come back, to the statuses they had.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        values(status = ["Pending", "Ready", "Coding", "In Review", "Blocked", "Complete", "Draft", "Epic", "Superseded", "Canceled"], source = ["app", "api", "pipeline"]),
        example(note = "start work on MENGER-40", params = r#"{"id": "MENGER-40", "status": "Coding"}"#),
        example(note = "hand it to review", params = r#"{"id": "MENGER-40", "status": "In Review"}"#),
        example(note = "cancel a scope and everything open under it", params = r#"{"id": "MENGER-7", "status": "Canceled", "message": "folded into MENGER-9"}"#),
        example(note = "undo it, children too", params = r#"{"id": "MENGER-7", "status": "Pending", "restore_children": true}"#)
    )]
    pub async fn set_status(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MNG-2.
        id: TicketRef,
        /// New status: Pending | Ready | Coding | In Review | Blocked | Complete | Draft | Epic | Superseded | Canceled (the canonical spelling; through -p, the app or REST any case, `active` is Coding; never Doc, a doc's own).
        status: Status,
        /// Leaving Canceled: also put back, to the statuses they had, the descendants its cancel canceled and nothing has moved since (optional, default false; history's history_end names them).
        restore_children: Option<bool>,
        /// Where the change comes from: app | api | pipeline (optional, default api) — kept in the transition.
        source: Option<CallerSource>,
        /// Why, kept in the transition (optional).
        message: Option<Message>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // ACCESS-11: the editor's permit for `id`; the store writes it.
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let on = permit::<Editor>(&store, &user, &id)?;
            let act = act_of(&user, source, message)?;
            Ok(change_event(store.set_status_by(on, status, act, restore_children.unwrap_or(false)).await?))
        })
    }

    /// Set a ticket's kind; everything kept by kind moves with it (to a doc: status Doc; from a doc: the status given, else Epic for a scope and Pending otherwise).
    ///
    /// SDLC-13: changes a ticket's kind — the one write that does — and
    /// everything kept by kind with it, in the one write. Yields exactly one
    /// event: `KindChanged { ticket, previous }`, `NotFound` if `id` names no
    /// ticket, or an in-band `Error` naming what it refuses. The status goes
    /// with the kind across the doc line: to a doc it becomes `Doc` (a
    /// `status` other than `Doc` is an `Error`); from a doc it becomes
    /// `status` when given (never `Doc`), else `Epic` for a scope and
    /// `Pending` for any other kind; between two other kinds it stays unless
    /// `status` is given (`Doc` an `Error`). Refused: a ticket that waits on
    /// a blocker, or that a ticket waits on, becoming a doc (both named); a
    /// shortcode's root becoming a kind that roots nothing (the shortcode
    /// named — doc ↔ scope on a root is allowed); a ticket holding a path
    /// address becoming work; an unknown kind or status. A lower-seq ticket
    /// that becomes a scope or a doc becomes its shortcode's root. The kind
    /// (and status) it already has writes and sends nothing: `KindChanged`
    /// with `previous` equal to its kind. `watch` carries `KindChanged`
    /// first, then the `GroupChanged`, `PlacementsChanged` and (filtered)
    /// `Entered` / `Left` it caused, as for a status change.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        values(kind = ["scope", "execution", "build", "gap", "spike", "doc"], status = ["Pending", "Ready", "Coding", "In Review", "Blocked", "Complete", "Draft", "Epic", "Superseded", "Canceled", "Doc"], source = ["app", "api", "pipeline"]),
        example(note = "make a ticket a scope", params = r#"{"id": "IDENTITY-1", "kind": "scope"}"#),
        example(note = "make it a gap, ready to start", params = r#"{"id": "MENGER-40", "kind": "gap", "status": "Ready"}"#)
    )]
    pub async fn set_kind(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. IDENTITY-1.
        id: TicketRef,
        /// New kind: scope | execution | build | gap | spike | doc (case-insensitive).
        kind: Kind,
        /// Its status with the new kind (optional): Pending | Ready | Coding | In Review | Blocked | Complete | Draft | Epic | Superseded | Canceled — or Doc, the only one a doc takes; omitted, a doc becomes Doc, a doc becoming work becomes Epic (a scope) or Pending, and work keeps its own.
        status: Option<Status>,
        /// Where the change comes from: app | api | pipeline (optional, default api) — kept in the transitions.
        source: Option<CallerSource>,
        /// Why, kept in the transitions (optional).
        message: Option<Message>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // MENGER-13: the kind's change (and the status's) is the caller's.
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let on = permit::<Editor>(&store, &user, &id)?;
            let act = act_of(&user, source, message)?;
            Ok(change_event(store.set_kind_by(on, kind, status, act).await?))
        })
    }

    /// Set a ticket's parent — the ticket it is an output of; adopts a parentless ticket or moves one.
    ///
    /// MNG-12: files an existing ticket as an output of `parent` — the
    /// verb AGS-19 left out. Adopts a ticket born parentless, or moves
    /// one. Yields exactly one event: `ParentChanged` (the child, with the
    /// parent it had before), `NotFound` if `id` names no ticket, or an
    /// in-band `Error` when the parent does not exist or the chain would
    /// make the ticket its own ancestor. `watch` also carries the parents'
    /// side: `ChildrenChanged` for the new parent and `ChildRemoved` for
    /// the old one — each the parent's id and new `child_count` (SCALE-4).
    /// TICKETS-40: `parent` `none` makes a shortcode's root a root of its
    /// organization (admin on the host it leaves and on the organization);
    /// any other ticket is refused.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        example(note = "make a shortcode's root a root of its organization", params = r#"{"id": "KAYOKEN-1", "parent": "none"}"#)
    )]
    pub async fn set_parent(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id to file, e.g. AGS-2.
        id: TicketRef,
        /// Id of the ticket to file it under; any epic, must exist — or none, to make a shortcode's root a root.
        parent: ParentRef,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // IDENTITY-37 / ACCESS-11: editor on the child, its parent and the new
        // one; a root re-hosts, so admin on both hosts (activation/writes.rs);
        // the store checks the parent it has under its lock. ARCHIVE-2: an
        // archived new parent's chain is restored after (`then`).
        answered_then!(store = self.store.clone(), user, Some(id.to_string()), then => {
            let child = permit::<Editor>(&store, &user, &id)?;
            let Some(to) = moving(&store, &user, child.id(), parent.ticket())? else {
                return Err(StoreError::ParentNotFound { id: child.id().to_string(), parent: parent.as_str().trim().to_ascii_uppercase() }.into());
            };
            let (chain, moved) = (chain_of(&store, &user, parent.ticket())?, child.id().to_string());
            let answer = change_event(store.set_parent(crate::store::Move::new(child, to)).await?);
            then = restore_chain(&store, &user, chain, format!("{moved} was moved under it")).await;
            Ok(answer)
        })
    }

    /// Replace a ticket's title and/or body (whole values); yields amended { ticket, changed }.
    ///
    /// MNG-16: replaces a ticket's title and/or body — the correction a
    /// DB-first store otherwise has no way to make (a worker's branch, a
    /// divergence note, a contract patched with its finding). Whole values,
    /// last writer wins. Yields exactly one event: `Amended { ticket,
    /// changed }` — `changed` names what moved, and is empty when nothing
    /// did (neither given, or the values already there), which writes and
    /// broadcasts nothing — `NotFound` if `id` names no ticket, or an
    /// in-band `Error` for a title that is empty after trimming. `watch`
    /// carries every `Amended` that changed something. A body is text:
    /// nothing in it refuses the write.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        example(note = "retitle a ticket", params = r#"{"id": "MENGER-40", "title": "Wrap long titles on the board and in the nav"}"#)
    )]
    pub async fn amend(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MNG-2.
        id: TicketRef,
        /// New title (optional; must not be blank).
        title: Option<Title>,
        /// New markdown body, the whole of it (optional).
        body: Option<Body>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // V2-31: a new body's bytes held against the author's allowance first; counted if it changed.
        let access = self.access.clone();
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let on = permit::<Editor>(&store, &user, &id)?;
            let body = body.map(String::from);
            let held = metered::rewrite(&access, &user, &store, &on.id().to_string(), body.as_deref()).await?;
            let moved = |c: &crate::store::Change| matches!(c, crate::store::Change::Amended { changed, .. } if changed.contains(&crate::vocab::AmendedField::Body));
            Ok(change_event(held.settle(&access, &store, store.amend(on, title.map(String::from), body).await, moved).await?))
        })
    }

    /// The commits that finished a ticket — `tickets.commits.link` / `unlink` (ACCESS-15).
    #[plexus_macros::child]
    fn commits(&self) -> commits::CommitsActivation {
        commits::CommitsActivation { store: Arc::clone(&self.store), access: self.access.clone() }
    }

    /// Add or remove a ticket's labels (e.g. needs-you), or many tickets' (ids; one write, all or none); yields labels_changed { ticket, added, removed } per ticket.
    ///
    /// MENGER-12: moves a ticket's labels — free-form tags such as
    /// `needs-you`, which puts the ticket on Home's "Needs you" panel.
    /// `add` and `remove` are label names (letters, digits and `-`, at most
    /// 32 characters, folded to lower case); a label in both is added. The
    /// ticket keeps its labels sorted, each once, at most 16. Yields exactly
    /// one event: `LabelsChanged { ticket, added, removed }` — both empty
    /// when nothing moved (every added label already held, every removed one
    /// not), which writes and broadcasts nothing — `NotFound` if `id` names
    /// no ticket, or an in-band `Error` naming every entry that is not a
    /// label, or a result past 16; an error writes nothing. Moves
    /// `updated_unix` and the ticket's filter cell (`label <name>`), nothing
    /// else. `watch` carries every `LabelsChanged` that moved something.
    /// ACT-2: `ids` instead of `id` moves each one's, in one write, all or
    /// none, one `LabelsChanged` per ticket (`cells_stream`).
    #[plexus_macros::method(
        group = "write",
        target = "id",
        example(note = "put a ticket in front of the owner", params = r#"{"id": "MENGER-40", "add": ["needs-you"]}"#),
        example(note = "and take it off once acted on", params = r#"{"id": "MENGER-40", "remove": ["needs-you"]}"#)
    )]
    pub async fn label(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-12 (or ids).
        id: Option<TicketRef>,
        /// Ticket ids, instead of id: every one's labels move, in one write, all or none.
        ids: Option<Vec<TicketRef>>,
        /// Labels to add — letters, digits and -, at most 32 characters, lower-cased (e.g. ["needs-you"]) (optional).
        add: Option<Vec<Label>>,
        /// Labels to remove (optional).
        remove: Option<Vec<Label>>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // AUTH-7: the gate held the grant on `id`; `ids` are asked there.
        let write = CellWrite::Labels(add.unwrap_or_default(), remove.unwrap_or_default());
        dressing(self.store.clone(), cells_stream(self.store.clone(), user, id, ids, write))
    }

    /// Freeze a scope (admin): no new children of it, no new numbers in the shortcode it roots, until it is unfrozen; yields frozen_changed { ticket }.
    ///
    /// TICKETS-6: the rules and the write are [`crate::store::Store::freeze`]'s
    /// module's. Only a scope freezes; one already frozen writes nothing.
    /// A refused birth or move answers `frozen { scope, message }`.
    #[plexus_macros::method(group = "write", target = "id", example(note = "stop a scope growing", params = r#"{"id": "THEME-1"}"#))]
    pub async fn freeze(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Scope id, e.g. THEME-1.
        id: TicketRef,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let on = permit::<crate::access::Admin>(&store, &user, &id)?;
            Ok(change_event(store.freeze(on, true).await?))
        })
    }

    /// Unfreeze a scope (admin): it and its shortcode grow again; yields frozen_changed { ticket }.
    ///
    /// TICKETS-6: [`Self::freeze`] undone; one not frozen writes nothing.
    #[plexus_macros::method(group = "write", target = "id", example(note = "let it grow again", params = r#"{"id": "THEME-1"}"#))]
    pub async fn unfreeze(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Scope id, e.g. THEME-1.
        id: TicketRef,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let on = permit::<crate::access::Admin>(&store, &user, &id)?;
            Ok(change_event(store.freeze(on, false).await?))
        })
    }

    /// Change any part of a ticket in one write — title, body, kind, status, parent, severity, blockers (block / unblock); all lands or none does; yields updated { ticket, changed }.
    ///
    /// MENGER-30: any part of a ticket in one write, all of it or none — the
    /// rules, the steps and the events are [`crate::store::Update`]'s
    /// module's. Yields exactly one event: `Updated { ticket, changed }`
    /// (`changed` empty: nothing written or sent), `NotFound`,
    /// `BodyTooLarge`, or one `Error` naming every refusal.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        values(kind = ["scope", "execution", "build", "gap", "spike", "doc"], status = ["Pending", "Ready", "Coding", "In Review", "Blocked", "Complete", "Draft", "Epic", "Superseded", "Canceled", "Doc"], severity = ["Critical", "High", "Medium", "Low", "none"], source = ["app", "api", "pipeline"]),
        example(note = "add a blocker after filing", params = r#"{"id": "THEME-4", "block": ["THEME-7"]}"#),
        example(note = "swap a blocker and set the severity", params = r#"{"id": "THEME-4", "unblock": ["THEME-3"], "severity": "High"}"#),
        example(note = "several aspects at once", params = r#"{"id": "MENGER-40", "title": "Board loses focus on reload", "kind": "gap", "status": "Ready", "parent": "MENGER-2"}"#)
    )]
    pub async fn update(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-40.
        id: TicketRef,
        /// New title (optional; must not be blank).
        title: Option<Title>,
        /// New markdown body, the whole of it (optional).
        body: Option<Body>,
        /// New kind: scope | execution | build | gap | spike | doc (optional; set_kind's rules — to a doc the status becomes Doc).
        kind: Option<Kind>,
        /// New status (optional; with a new kind, its status as set_kind takes it; alone, as set_status takes it — Canceled cascades).
        status: Option<Status>,
        /// Id of the ticket to file it under (optional; set_parent's rules) — or none, to make a shortcode's root a root.
        parent: Option<ParentRef>,
        /// Critical | High | Medium | Low — or none, to clear it (optional).
        severity: Option<SeverityChange>,
        /// Ticket ids it waits on from now on (optional; never itself, a cycle or a doc; an id not born yet is a forward reference).
        block: Option<Vec<TicketRef>>,
        /// Ticket ids it no longer waits on (optional; an id in both block and unblock is refused).
        unblock: Option<Vec<TicketRef>>,
        /// Hide the ticket from the nav's views (list, nav tree, counts, groups, the board) or show it again (optional; TICKETS-27: a filter naming `hidden`, or its parent's children, still reach it).
        hidden: Option<bool>,
        /// Where the change comes from: app | api | pipeline (optional, default api) — kept in its transitions.
        source: Option<CallerSource>,
        /// Why, kept in its transitions (optional).
        message: Option<Message>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // AUTH-7: the gate held the grant on the target; a parent or a
        // blocker beyond it is proved here (`updating`, ACCESS-11).
        let ask = crate::store::Update { hidden, ..update_of(title, body, kind, status, parent, severity, block, unblock) };
        // ARCHIVE-2: moved under an archived parent, its chain comes back after.
        // V2-31: a new body's bytes held against the author's allowance first; counted if it changed.
        let access = self.access.clone();
        answered_then!(store = self.store.clone(), user, Some(id.to_string()), then => {
            let at = updating(&store, &user, permit::<Editor>(&store, &user, &id)?, &ask)?;
            let (act, chain) = (act_of(&user, source, message)?, chain_of(&store, &user, ask.parent.as_deref())?);
            let held = metered::rewrite(&access, &user, &store, at.id(), ask.body.as_deref()).await?;
            let moved = |u: &crate::store::Updated| u.changed.iter().any(|c| c == "body");
            let crate::store::Updated { ticket, changed } = held.settle(&access, &store, store.update_by(at, ask, act).await, moved).await?;
            then = restore_chain(&store, &user, chain, format!("{} was moved under it", ticket.id)).await;
            Ok(TicketsEvent::Updated { ticket, changed })
        })
    }

    /// The same update to many tickets in one write — kind, status, parent, severity, blockers, labels; by ids or a filter; all lands or none does; yields updated_many { ids, changed, tickets, unchanged }.
    ///
    /// ACT-2: `update`'s change to many tickets in one write, all or none —
    /// the selection, the rules, the steps and the events are
    /// [`crate::store::UpdatedMany`]'s module's. Yields exactly one event:
    /// `UpdatedMany { ids, changed, tickets, unchanged }`, or one `Error`
    /// naming every refused ticket and why.
    #[plexus_macros::method(
        group = "write",
        target = "ids",
        values(kind = ["scope", "execution", "build", "gap", "spike", "doc"], status = ["Pending", "Ready", "Coding", "In Review", "Blocked", "Complete", "Draft", "Epic", "Superseded", "Canceled", "Doc"], severity = ["Critical", "High", "Medium", "Low", "none"], source = ["app", "api", "pipeline"]),
        example(note = "promote three tickets", params = r#"{"ids": ["THEME-9", "THEME-10", "THEME-11"], "status": "Ready"}"#),
        example(note = "sweep by a filter", params = r#"{"filter": "label stale and not category done", "status": "Canceled", "message": "swept"}"#)
    )]
    pub async fn update_many(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket ids, e.g. ["THEME-9", "THEME-10"] (or filter).
        ids: Option<Vec<TicketRef>>,
        /// Instead of ids: the tickets this filter admits at the write, e.g. 'label stale and not category done' (FILTER-3's language).
        filter: Option<FilterText>,
        /// With a filter: the most tickets it may change (default 500); more is refused, naming the count.
        max: Option<u32>,
        /// The time zone a history filter's days are read in (optional; default UTC).
        tz: Option<Zone>,
        /// New kind (optional; set_kind's rules).
        kind: Option<Kind>,
        /// New status (optional; set_status's rules — Canceled cascades).
        status: Option<Status>,
        /// Id of the ticket to file every one under (optional; set_parent's rules — a cycle among them refused).
        parent: Option<TicketRef>,
        /// Critical | High | Medium | Low — or none, to clear it (optional).
        severity: Option<SeverityChange>,
        /// Ticket ids every one waits on from now on (optional).
        block: Option<Vec<TicketRef>>,
        /// Ticket ids none waits on any more (optional).
        unblock: Option<Vec<TicketRef>>,
        /// Labels to add to every one (optional; label's rules).
        label: Option<Vec<Label>>,
        /// Labels to take off every one (optional).
        unlabel: Option<Vec<Label>>,
        /// app | api | pipeline (optional, default api) — kept in its transitions.
        source: Option<CallerSource>,
        /// Why, kept in every transition the write makes (optional).
        message: Option<Message>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // AUTH-7: the gate held the grant on each of `ids`; a filter's
        // tickets, and a parent or blocker beyond them, are asked there.
        let mut ask = update_of(None, None, kind, status, parent.map(ParentRef::from), severity, block, unblock);
        (ask.label, ask.unlabel) = (label.unwrap_or_default(), unlabel.unwrap_or_default());
        dressing(self.store.clone(), update_many_stream(self.store.clone(), user, ids, filter, max, tz, ask, source, message))
    }

    /// Delete tickets for good (admin): refused while one has children, is among another's blockers, or roots a shortcode that holds others, unless children reparent|delete and unblock say what moves; a tombstone kept (get answers deleted), the body 30 days for undelete; yields deleted { ids, tombstones }.
    ///
    /// ACT-5: tickets gone for good — refused while something points at
    /// them unless told what moves; a tombstone kept, the body 30 days. The
    /// rules, the write and the events are [`crate::store::Deleted`]'s
    /// module's. Admin only. Yields `Deleted { ids, tombstones }`, or one
    /// `Error` naming every refused ticket and why.
    #[plexus_macros::method(
        group = "write",
        target = "ids",
        values(children = ["reparent", "delete"]),
        example(note = "filed twice", params = r#"{"ids": ["MENGER-40"], "message": "filed twice"}"#),
        example(note = "its children move to its parent", params = r#"{"ids": ["THEME-12"], "children": "reparent"}"#)
    )]
    pub async fn delete(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket ids, e.g. ["MENGER-40"] (or filter).
        ids: Option<Vec<TicketRef>>,
        /// Instead of ids: the tickets this filter admits at the write (FILTER-3's language).
        filter: Option<FilterText>,
        /// With a filter: the most tickets it may delete (default 500).
        max: Option<u32>,
        /// The time zone a history filter's days are read in (optional; default UTC).
        tz: Option<Zone>,
        /// reparent (they move to its parent) | delete (they go too) — required when one has children.
        children: Option<DeleteChildren>,
        /// Drop the blocks of the tickets that wait on one (optional; default false: refused).
        unblock: Option<bool>,
        /// Why — kept in the tombstone (optional).
        message: Option<Message>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        delete_stream(self.store.clone(), user, ids, filter, max, tz, children, unblock, message)
    }

    /// Bring deleted tickets back (admin) within 30 days of the delete, whole, children and blocks put back; yields undeleted { ids, tickets }.
    ///
    /// ACT-5: deleted tickets brought back while their tombstones keep the
    /// body — each child its delete moved and each block it dropped put back
    /// where nothing has moved them since. Admin only. Yields `Undeleted {
    /// ids, tickets }`, or one `Error` naming every refused ticket and why.
    #[plexus_macros::method(
        group = "write",
        target = "ids",
        example(note = "undo a delete", params = r#"{"ids": ["MENGER-40"]}"#)
    )]
    pub async fn undelete(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Deleted ticket ids, e.g. ["MENGER-40"].
        ids: Vec<TicketRef>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        dressing(self.store.clone(), undelete_stream(self.store.clone(), user, texts(ids)))
    }

    /// Archive tickets — each named (or a filter's) with its whole subtree, live work included and named (live); out of every view unless a filter says archived; status unchanged; yields archived { ids, live, mark, dry_run }.
    ///
    /// ARCHIVE-2 ([`crate::store::ArchiveAnswer`]'s module): a mark apart from status — status, kind, place and blockers stay; one already archived is a no-op. dry_run: the answer, nothing written.
    #[plexus_macros::method(
        group = "write",
        target = "ids",
        example(note = "two finished tickets", params = r#"{"ids": ["KILN-3", "KILN-4"], "message": "landed and deployed"}"#),
        example(note = "what would go, and what is live", params = r#"{"ids": ["KILN-1"], "dry_run": true}"#),
        example(note = "a season, tagged", params = r#"{"ids": ["KILN-1"], "tags": ["season-1", "kiln"], "message": "first season fired"}"#)
    )]
    pub async fn archive(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket ids, e.g. ["KILN-1"] — each with its whole subtree (or filter).
        ids: Option<Vec<TicketRef>>,
        /// Instead of ids: the tickets this filter admits at the write, e.g. 'category done and under KILN' (FILTER-3's language).
        filter: Option<FilterText>,
        /// With a filter: the most tickets it may name (default 500); more is refused, naming the count.
        max: Option<u32>,
        /// The time zone a history filter's days are read in (optional; default UTC).
        tz: Option<Zone>,
        /// Why — kept on the mark and in each transition (optional).
        message: Option<Message>,
        /// Tags kept on every mark it sets — each a label: letters, digits and -, lower-cased (e.g. ["season-1"]); found again by 'archived tag season-1' (optional; none: an untagged archive).
        tags: Option<Vec<Label>>,
        /// Answer what the write would do and write nothing (optional; default false).
        dry_run: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let act = act_of(&user, None, message);
        archive_stream(self.store.clone(), user, Picked { ids, filter, max, tz }, tags.unwrap_or_default(), act, dry_run.unwrap_or(false))
    }

    /// Restore archived tickets — each named (or a filter's archived ones) back in every view with its archived ancestors; with_children, the subtree archived with it; yields restored { ids, ancestors, still_archived, by, dry_run }.
    ///
    /// ARCHIVE-2: the ancestor chain comes back, never its other children (ARCHIVE-1); what stays archived below is named (still_archived). dry_run: the answer, nothing written.
    #[plexus_macros::method(
        group = "write",
        target = "ids",
        example(note = "a project back, everything archived with it", params = r#"{"ids": ["KILN-1"], "with_children": true}"#),
        example(note = "one ticket, and the parents it needs", params = r#"{"ids": ["KILN-4"], "dry_run": true}"#)
    )]
    pub async fn restore(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Archived ticket ids, e.g. ["KILN-4"] (or filter).
        ids: Option<Vec<TicketRef>>,
        /// Instead of ids: the archived tickets this filter admits, e.g. 'archived within 7d by me'.
        filter: Option<FilterText>,
        /// With a filter: the most tickets it may name (default 500).
        max: Option<u32>,
        /// The time zone a history filter's days are read in (optional; default UTC).
        tz: Option<Zone>,
        /// Bring back the descendants archived in the same write as each (optional; default false: they stay, named).
        with_children: Option<bool>,
        /// Why — kept in each transition (optional).
        message: Option<Message>,
        /// Answer what the write would do and write nothing (optional; default false).
        dry_run: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let act = act_of(&user, None, message);
        restore_stream(self.store.clone(), user, Picked { ids, filter, max, tz }, with_children.unwrap_or(false), act, dry_run.unwrap_or(false))
    }

    /// Move tickets into another shortcode, renumbered there in the order given (a scope moved into a new code becomes its root; --new-scope makes the shortcode first; a root moves with --with-children as a rename); old ids keep resolving (get says moved_from); all or none; yields reshortcoded { moves, tickets }.
    ///
    /// ACT-6: tickets moved into another shortcode ([`crate::store::Reshortcoded`]'s module).
    #[plexus_macros::method(
        group = "write",
        target = "ids",
        example(note = "two tickets into LOOK", params = r#"{"ids": ["THEME-9", "THEME-10"], "to": "LOOK"}"#),
        example(note = "a scope out into a shortcode of its own", params = r#"{"ids": ["MENGER-2"], "to": "APP", "with_children": true}"#)
    )]
    pub async fn reshortcode(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket ids, in the order they take their new numbers, e.g. ["THEME-9", "THEME-10"].
        ids: Vec<TicketRef>,
        /// The shortcode they move into, e.g. LOOK (any short form of its address).
        to: ShortcodeRef,
        /// Make the shortcode first: its root a new scope of this title under parent (optional).
        new_scope: Option<Title>,
        /// Where the moved tickets hang, inside the target (optional; default its root) — with new_scope, where the new scope hangs.
        parent: Option<TicketRef>,
        /// Each one's descendants in its own shortcode move with it (optional; default false: they stay, under the nearest ancestor that stays).
        with_children: Option<bool>,
        /// Why (optional).
        message: Option<Message>,
        /// Answer the moves it would make (old id → new key, in order; no tickets) and write nothing (optional; default false).
        dry_run: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let (ids, to, new_scope, parent) = (texts(ids), to.into_string(), new_scope.map(String::from), parent.map(String::from));
        let (with_children, dry_run) = (with_children.unwrap_or(false), dry_run.unwrap_or(false));
        let ask = crate::store::Reshortcode { ids, to, new_scope, parent, with_children, orgs: None, dry_run };
        dressing(self.store.clone(), reshortcode_stream(self.store.clone(), user, ask, message))
    }

    /// Rename a ticket into a subtask id, `<parent>.N` (TICKETS-10.1), only under its own parent; its old id keeps resolving (get says moved_from); refused in band, naming the rule, anywhere else; yields reshortcoded { moves, tickets }.
    ///
    /// TICKETS-26: the same write as a reshortcode (its key rewritten wherever
    /// a row names it, the old id pinned), the number kept.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        example(note = "TICKETS-26, a child of TICKETS-10, becomes its first subtask", params = r#"{"id": "TICKETS-26", "to": "TICKETS-10.1"}"#)
    )]
    pub async fn rename(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The ticket to rename, e.g. TICKETS-26.
        id: TicketRef,
        /// Its new id: its parent's id, a dot and a number, e.g. TICKETS-10.1.
        to: TicketRef,
        /// Why (optional).
        message: Option<Message>,
        /// Answer the move it would make and write nothing (optional; default false).
        dry_run: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let ask = crate::store::Rename { id: id.into(), to: to.into(), orgs: None, dry_run: dry_run.unwrap_or(false) };
        dressing(self.store.clone(), rename_stream(self.store.clone(), user, ask, message))
    }

    /// Find tickets whose id or title contains the query (case-insensitive), optionally under a filter; summary rows, paged with after + limit.
    ///
    /// SCALE-6: the jump palette's question, answered where the rows are
    /// — so a client that does not hold every row (SCALE-7) can still
    /// find one. Yields one `summary` row per ticket whose id or title
    /// contains `query`, case-insensitively with ASCII folding (AGS-18's
    /// rule, the palette's own), in (epic, seq) order — at most `limit`,
    /// default 50, what the palette shows — then exactly one `page`
    /// event: `remaining` plus the rows is the palette's total. `query`
    /// is trimmed; empty or blank matches every ticket, so the palette
    /// opens on the head of the store. `after` pages it exactly as
    /// `list` (MNG-9) — a position, not a match — and one naming no
    /// ticket is one in-band `error`. Ids and titles only: a jump aid,
    /// not search over bodies.
    ///
    /// FILTER-15: `filter` (the language's text, FILTER-10) keeps the text
    /// matches the filter admits, in the same order, paged and counted as
    /// without it — the needle tested only on the candidates the filter's
    /// cells admit, never on the rest of the store. A filter not taken, or
    /// one that asks `under` or `text`, is one in-band `error`; one that
    /// narrows nothing (empty, a display part alone) is no filter.
    ///
    /// SHELL.176-6: `order: recent` ranks the same matches — the ticket
    /// whose id the query is (`ui 20` names UI-20 too), then, for a query
    /// of digits, the tickets of that number, then the rest; each group
    /// the most recently changed first — the first `limit` and how many
    /// more, with no cursor: `after` with it is one in-band `error`.
    #[plexus_macros::method(
        group = "read",
        example(note = "jump to a ticket by part of its title", params = r#"{"query": "watch", "filter": "not category done"}"#)
    )]
    pub async fn find(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Substring of the ticket id or title, case-insensitive (ASCII), trimmed; empty matches every ticket.
        query: Query,
        /// Cursor: start strictly after this ticket id, e.g. MNG-9 (optional).
        after: Option<Cursor>,
        /// At most this many tickets (default 50); the page event carries the next cursor (optional).
        limit: Option<u32>,
        /// A filter, e.g. 'not category done' (FILTER-3's language; optional): only the matches it admits.
        filter: Option<FilterText>,
        /// The time zone a history filter's days are read in: an IANA name, UTC, or an offset (optional; default UTC).
        tz: Option<Zone>,
        /// Only these summary-row fields, e.g. id,title,kind,status — each row then carries them and its id (optional).
        fields: Option<Vec<SummaryField>>,
        /// The order: id (the store's, paged by after; the default) or recent (the ticket named, then its number, then the rest, newest first; no cursor) (optional).
        order: Option<FindOrder>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let ask = (limit, filter, tz, order.unwrap_or_default());
        dressing(self.store.clone(), find_stream(self.store.clone(), user, query, after, ask, fields))
    }

    /// Search inside tickets: the tickets whose title or body holds every word of the query (prefixes and typos too), best first, each with the passage that matched; optionally under a filter, paged with offset + limit.
    ///
    /// SEARCH-2: search inside tickets — the tickets whose title or body's
    /// text holds every word of `query`, best first, from the search index
    /// in the database (the store's `search`): a word matches itself and as
    /// a prefix; one of four letters or more that the index does not know,
    /// or holds in only a few tickets, also matches the index's words one
    /// edit away (two from eight letters); a word joined by `-` `_` `.` `/`, or a `"quoted phrase"`,
    /// is a phrase. Tickets matched without a correction come first, then
    /// the rest; BM25 within each, a title weighing 4 to the text's 1.
    ///
    /// Yields one `hit { summary, title, snippet, corrected }` per ticket of
    /// the page, then one `searched { matched, next, words }`. `filter` (the
    /// language's text, FILTER-10) keeps the matches it admits (`under`
    /// too); one not taken, or one that asks `text`, is one in-band `error`
    /// and nothing else. `limit` is [`SEARCH_LIMIT`] unless given, at most
    /// [`SEARCH_MAX`]; `offset` skips that many matches.
    ///
    /// SHELL.176-6: `order: recent` orders the same matches by when each
    /// was last changed, newest first — the uncorrected still first.
    #[plexus_macros::method(
        group = "read",
        example(note = "tickets that mention placement waves (typos too)", params = r#"{"query": "plcement wave"}"#),
        example(note = "the five best open matches", params = r#"{"query": "set_status", "filter": "not category done", "limit": 5}"#)
    )]
    pub async fn search(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Words to find, e.g. 'plcement wave' — each also as a prefix; a misspelt one also as the words a typo away; FILTER-23 or "a phrase" as a phrase.
        query: Query,
        /// A filter, e.g. 'not category done' (FILTER-3's language; optional): only the matches it admits.
        filter: Option<FilterText>,
        /// At most this many hits (default 20, at most 100) (optional).
        limit: Option<u32>,
        /// Skip this many matches — the searched event's next (optional).
        offset: Option<u32>,
        /// The time zone a history filter's days are read in: an IANA name, UTC, or an offset (optional; default UTC).
        tz: Option<Zone>,
        /// Read as the frame of this ticket's body reads, e.g. DESIGN-26: only what frame_reach answers for it (optional; COMP-16).
        frame: Option<TicketRef>,
        /// The order: best (the best match first; the default) or recent (the most recently changed first) (optional).
        order: Option<SearchOrder>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let ask = (filter, limit, offset, order.unwrap_or_default());
        dressing(self.store.clone(), search_stream(self.store.clone(), self.access.clone(), user, query, ask, tz, frame))
    }

    /// What a frame of a ticket's body may read for you: your reach ∩ the reach of who last wrote the body ∩ what the body asks (reach-read:); yields frame_reach { reach }.
    ///
    /// COMP-16: a body's frame runs code its author wrote with its reader's
    /// eyes, so it reads no more than both could: the caller's reach, ANDed
    /// with the reach of the principal who last wrote the body (a create, an
    /// amend, an update, a restored revision — by that principal's grants),
    /// ANDed with what the body's frontmatter asks — `reach-read:` in
    /// FILTER-3's language, `all` for as wide as allowed, and without it the
    /// body's own shortcode with those hosted under it. A body nobody known
    /// wrote, or one whose ask the language does not take, reads the ticket
    /// alone (`alone` says why); an author who holds nothing reads nothing.
    /// Yields `frame_reach { reach: { ticket, author, asked, alone,
    /// shortcodes, tickets } }`, read afresh each call (an amend by another
    /// author moves it), or `not_found` for a ticket you cannot see. `get`,
    /// `list` and `search` given `frame` read under exactly this bound.
    #[plexus_macros::method(group = "read", example(note = "what DESIGN-26's frame may read", params = r#"{"id": "DESIGN-26"}"#))]
    pub async fn frame_reach(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id whose body is framed, e.g. DESIGN-26.
        id: TicketRef,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let access = self.access.clone();
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            frame_reach_of(&store, &access, &user, &id).await
        })
    }

    /// What the nav and the menus ask — `tickets.nav.<method>`: groups, extents, tree, counts, facets, member (ACCESS-16).
    #[plexus_macros::child]
    fn nav(&self) -> NavActivation {
        NavActivation::new(self.store.clone(), self.access.clone())
    }

    /// Saved filters — `tickets.filters.list | get | save | rename | delete | check` (FILTER-46).
    #[plexus_macros::child]
    fn filters(&self) -> FiltersActivation {
        FiltersActivation::new(self.store.clone(), self.access.clone())
    }

    /// A ticket's subtasks — `tickets.subtasks.create` / `list` (TICKETS-28).
    #[plexus_macros::child]
    pub fn subtasks(&self) -> SubtasksActivation {
        SubtasksActivation { store: Arc::clone(&self.store), access: self.access.clone() }
    }

    /// A ticket's inputs — `tickets.inputs.<method>`: list, answer, clear, close, reopen (INPUT-3, ACCESS-14).
    #[plexus_macros::child]
    pub fn inputs(&self) -> InputsActivation {
        InputsActivation { store: self.store.clone(), access: self.access.clone() }
    }

    /// A ticket's history: each status and kind transition (from, to, when, who, source, message, cause), oldest first, then those it caused in other tickets, then history_end (when the log began; what a restore would put back; since when it has held its status).
    ///
    /// MENGER-13: a ticket's history — every change of its status and its
    /// kind since the log began, as the store keeps them. Yields one
    /// `Transition` per transition of the ticket's, oldest first — `from` →
    /// `to`, when, who (`actor`: a principal, `system`, or `anonymous` on one
    /// kept before ACCESS-24, when login could be off; `name`), from where (`source`: app, api, pipeline,
    /// cascade), why (`message`) and what caused it (`cause`, a transition
    /// id) — then one per transition those caused in other tickets (a
    /// cancel's cascade, a restore's), in the order written, then exactly one
    /// `HistoryEnd { began_unix, restorable }`: when the log began (nothing
    /// before it has a history), and for a canceled ticket the descendants
    /// `set_status { restore_children: true }` would put back. `NotFound` for
    /// an id that names no ticket (or one out of the caller's reach). From
    /// the cache; `watch` carries each new `Transition`.
    #[plexus_macros::method(
        group = "read",
        example(note = "who moved MENGER-7, and what its cancel canceled", params = r#"{"id": "MENGER-7"}"#)
    )]
    pub async fn history(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-7.
        id: TicketRef,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        crate::store::reading_as(user.principal_text(), history_stream(self.store.clone(), user, id.into_string()))
    }

    /// Queue a ticket for the owner — urgency whenever | today | now | blocking (blocking names the input that answers it), and why, with the inputs it asks (repeat --input; --blocking the one you are idle on); queued again it is raised, never lowered, and its inputs added; yields queued { entry, ticket, action }.
    ///
    /// MENGER-39: puts a ticket in front of the owner — at an urgency, for a
    /// reason; `blocking` names the input that answers it. Queued again: the
    /// urgency raised, never lowered. APP-86: several inputs, in order, and
    /// the one the caller is idle on. Yields one `queued`, or an `error`.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        values(urgency = ["whenever", "today", "now", "blocking"], source = ["app", "api", "pipeline"]),
        example(note = "an agent idle until a decision is answered", params = r#"{"id": "RETURNS-13", "urgency": "blocking", "reason": "the import waits on this", "input": ["format", "naming"], "blocking": "naming"}"#)
    )]
    pub async fn queue(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-39.
        id: TicketRef,
        /// whenever | today | now | blocking.
        urgency: Urgency,
        /// Why the owner should look (required).
        reason: Reason,
        /// The inputs on the ticket whose answers are asked, in order — repeat the flag (required for blocking); closing every one unqueues the ticket.
        input: Option<InputIds>,
        /// The one input the caller is idle on — among them; required with urgency blocking when there are several (optional).
        blocking: Option<InputId>,
        /// app | api | pipeline (optional, default api).
        source: Option<CallerSource>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let (inputs, blocking) = (input.map(InputIds::into_strings).unwrap_or_default(), blocking.map(InputId::into_string));
        let ask = Ask::Queue { urgency, reason, inputs, blocking };
        dressing(self.store.clone(), queue_stream(self.store.clone(), user, id.into_string(), ask, source))
    }

    /// Take a ticket out of the owner's queue (done with it, or withdrawn); yields unqueued { id, entry, action, by, at_unix }, or not_queued.
    ///
    /// MENGER-39: takes a ticket out of the queue. Yields one `unqueued`,
    /// `not_queued` (nothing written), or an `error`.
    #[plexus_macros::method(group = "write", target = "id", values(source = ["app", "api", "pipeline"]))]
    pub async fn unqueue(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-39.
        id: TicketRef,
        /// app | api | pipeline (optional, default api).
        source: Option<CallerSource>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        dressing(self.store.clone(), queue_stream(self.store.clone(), user, id.into_string(), Ask::Unqueue, source))
    }

    /// Snooze a queued ticket for some minutes (1 to a week): off the alerting surfaces, still queued; yields snoozed { entry, ticket }.
    ///
    /// MENGER-39: a queued ticket off the alerting surfaces for a while; it
    /// stays queued. Yields one `snoozed`, or an `error`.
    #[plexus_macros::method(group = "write", target = "id", values(source = ["app", "api", "pipeline"]))]
    pub async fn snooze(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MENGER-39.
        id: TicketRef,
        /// How long, in minutes.
        minutes: u32,
        /// app | api | pipeline (optional, default api).
        source: Option<CallerSource>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        dressing(self.store.clone(), queue_stream(self.store.clone(), user, id.into_string(), Ask::Snooze { minutes }, source))
    }

    /// Request changes on a queued ticket: the body kept on the queue's log and the ticket unqueued (action changes_requested), in one write; its input stays open; yields changes_requested { id, body, entry, by, at_unix }.
    ///
    /// APP-23: hands a queued ticket back — what to change on the queue's log and the entry unqueued, one write.
    #[plexus_macros::method(group = "write", target = "id", values(source = ["app", "api", "pipeline"]))]
    pub async fn request_changes(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The queued ticket, e.g. APP-21.
        id: TicketRef,
        /// What to change (markdown).
        body: Body,
        /// app | api | pipeline (optional, default api).
        source: Option<CallerSource>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        dressing(self.store.clone(), request_changes_stream(self.store.clone(), user, id.into_string(), body.into_string(), source))
    }

    /// Wait for the owner's response on a ticket: waiting { ticket, queued } at once, then one replied { ticket, reply } — an input answered, changes requested, an unqueue by another, the ticket canceled, archived or deleted — and the end; timed_out after timeout_minutes.
    ///
    /// APP-24: after queueing, an agent waits here — `waiting`, then one `replied` (or `timed_out`), then the end.
    #[plexus_macros::method(group = "read")]
    pub async fn await_reply(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The ticket, e.g. APP-21.
        id: TicketRef,
        /// Responses from this unix time, so a reconnect loses nothing (optional; default now).
        since: Option<i64>,
        /// Only this input's answer counts as answered (optional).
        input: Option<InputId>,
        /// Give up after this many minutes with timed_out (optional; default never).
        timeout_minutes: Option<u32>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let (id, input) = (id.into_string(), input.map(String::from));
        await_reply_stream(self.store.clone(), self.access.clone(), user, await_reply::Ask { id, since, input, timeout_minutes })
    }

    /// A page of the owner's queue, most urgent first, then oldest: rows of queue_row { entry, ticket }, then page { next, remaining }, then queue_end { count, snoozed, now_unix }.
    ///
    /// MENGER-39: the owner's queue, most urgent first, then the oldest.
    /// V2-20: a page cut from the kept order; `limit` 200 unless asked, at
    /// most 1,000; `after` the `next` a page answered.
    #[plexus_macros::method(group = "read")]
    pub async fn queued(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only this ticket's entry, e.g. MENGER-39 (optional): what a ticket's page reads.
        id: Option<TicketRef>,
        /// Include the snoozed ones (optional; default true — each marked by its snoozed_until_unix).
        snoozed: Option<bool>,
        /// How many rows (optional; default 200, at most 1000).
        limit: Option<u32>,
        /// Start after this — the `next` a page answered (optional).
        after: Option<Cursor>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let ask = crate::store::QueuedAsk { id: id.map(TicketRef::into_string), snoozed: snoozed.unwrap_or(true), limit: limit.map(|n| n as usize), after: after.map(String::from) };
        dressing(self.store.clone(), crate::store::reading_as(user.principal_text(), queued_stream(self.store.clone(), user, ask)))
    }

    /// Subscribe to ticket changes (Created / StatusChanged / KindChanged / Amended / CommitsLinked / CommitsUnlinked / LabelsChanged / FrozenChanged / HiddenChanged / UnlocksChanged / UnlocksRemoved / BlockersChanged / SeverityChanged / ChildrenChanged / ParentChanged / ChildRemoved / GroupChanged / PlacementsChanged / UpdatedMany / Deleted / Undeleted / Archived / Restored / Reshortcoded), until disconnect; Lagged { missed } where a slow subscriber lost changes; with a filter, Entered / Left / Recount as each write's last events; Entered / Left / Recount when the caller's grants move what it sees; WatchClosed { reason } when they end it.
    ///
    /// The reactive primitive: an open-ended stream of every mutation, as
    /// `Created` / `StatusChanged` / `UnlocksChanged` / `ChildrenChanged`
    /// events. Runs until the client disconnects. Every event carries the
    /// full affected ticket, so a client that listed once and then only
    /// watches can compute the ready set — and the parent tree — itself.
    ///
    /// SCALE-5: the stream is fed from the store's bounded broadcast, and
    /// a consumer that falls more than it holds behind loses the oldest
    /// changes. That used to be silent — the stream went on as if whole and
    /// the client's copy was stale with nothing to say so. Now the gap is
    /// one `Lagged { missed }` where the lost changes were, then the oldest
    /// change still held, in order, no change twice. Delivered past the
    /// `epic` filter: whether a lost change was in the epic is exactly what
    /// cannot be known. Raising the capacity instead would move the cliff
    /// and keep the silence.
    ///
    /// MNG-10: a mutation that moves a roll-up is followed, after its
    /// ticket events, by one `GroupChanged` per group whose row moved,
    /// innermost first — the whole group, so applying it is one upsert.
    /// The `epic` filter applies to a group by the group's own shortcode.
    /// AGS-23: a group's row includes its root's (`root_row`), so a status
    /// change of a shortcode's root moves its group whether or not it
    /// crosses `Complete`.
    ///
    /// MNG-16: an `amend` that changed something is one `Amended`, and
    /// moves no group — AGS-23: but a new title on a shortcode's root, which
    /// is followed by its group's `GroupChanged`.
    ///
    /// SDLC-9: so is a `commits.link` or `commits.unlink` that changed
    /// something — one `CommitsLinked` or `CommitsUnlinked`, the whole
    /// ticket, no group.
    ///
    /// SDLC-13: a `set_kind` that changed something is one `KindChanged`
    /// — the whole ticket — then what it moved, as a status change's: a
    /// `GroupChanged` per row (a root's whenever its kind or status
    /// changed; every row a re-rooted shortcode moved), the
    /// `PlacementsChanged`, and with a filter the `Entered` / `Left`.
    ///
    /// SCALE-4: a parent's side of a birth or a move is the exception to
    /// "the full ticket": `ChildrenChanged` / `ChildRemoved` carry the
    /// parent's id, the child, and the parent's new `child_count` — the
    /// child's own `Created` / `ParentChanged` already says where it
    /// hangs. The `epic` filter applies to them by the parent's shortcode.
    ///
    /// FILTER-4: with a `filter`, the same stream plus, as each write's
    /// last events, one `Entered { id, epic, seq }` or `Left { id, epic,
    /// seq }` per ticket the write moved into or out of the filter — a
    /// birth, a status change, every ticket its blocker crossing moved, a
    /// first commit or a last — in the store's order; a write that moves
    /// more than 256 sends instead one `Recount { epic, held }` per
    /// shortcode it moved, the filter's count there as the write left it.
    /// `epic` filters them by their own shortcode. `membership` sends only
    /// those three and `Lagged` — for a client whose rows already ride an
    /// unfiltered `watch`. Without a filter or `membership`, the stream is
    /// exactly what it was. A filter not taken, or one that asks `under` or
    /// `text`, is one in-band `error` and the stream ends.
    ///
    /// ACCESS-12: it hears only what the caller's reach admits, each row
    /// redacted as a read's is, and follows the caller's grants: when they
    /// move it says what entered and left (`entered` / `left`, past 256
    /// `recount`) and hears through the new reach; refused — signed out,
    /// expired, held nowhere — it ends with `watch_closed { reason, message }`.
    ///
    /// TICKETS-39: with `actor`, only the events of writes that principal
    /// made (the principal the server verified for the call that wrote),
    /// each as `wrote { actor, name, event }`; nothing of another's write —
    /// its rows, entered / left, roll-ups — and nothing no write made.
    #[plexus_macros::method(
        group = "read",
        example(note = "follow active and in-review work", params = r#"{"filter": "category in (active, review)"}"#),
        example(note = "one person's writes, each naming who made it", params = r#"{"actor": "key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28"}"#),
        example(note = "what entered Coding in the last hour — and what ages out of it", params = r#"{"filter": "entered Coding within 1h", "membership": true}"#)
    )]
    pub async fn watch(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only changes in this epic (optional; a GroupChanged by its group's shortcode).
        epic: Option<ShortcodeRef>,
        /// A filter, e.g. 'category in (active, review)' (optional): adds Entered / Left for each ticket a write moves into or out of it, or Recount past 256.
        filter: Option<FilterText>,
        /// Send only Entered, Left, Recount and Lagged (optional; default false).
        membership: Option<bool>,
        /// The time zone a history filter's days are read in: an IANA name, UTC, or an offset (optional; default UTC).
        tz: Option<Zone>,
        /// Also send revised { ticket, rev, fields } for every revision a write keeps, after its other events (optional; default false; TICKETS-7).
        revisions: Option<bool>,
        /// Only the writes this principal made, each sent as wrote { actor, name, event } — decided by the server from who each write was verified as; within your reach alone (optional; TICKETS-39).
        actor: Option<Principal>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // ACCESS-12: the caller followed as the grants move, every change
        // cut to its reach (activation/watch.rs).
        let ask = WatchAsk { epic, filter, membership: membership.unwrap_or(false), tz, revisions: revisions.unwrap_or(false), actor };
        dressing(self.store.clone(), watch_stream(Arc::clone(&self.store), self.access.clone(), user, ask))
    }

    /// The order of work — `tickets work ready | waves | waves_under | waves_to | blockers` (ACCESS-17, activation/work.rs).
    #[plexus_macros::child]
    pub fn work(&self) -> WorkActivation {
        WorkActivation { store: Arc::clone(&self.store), access: self.access.clone() }
    }

    /// A ticket's revisions — `tickets revisions list | get | diff | restore` (TICKETS-7, activation/revisions.rs).
    #[plexus_macros::child]
    pub fn revisions(&self) -> Revisions {
        Revisions { store: Arc::clone(&self.store), access: self.access.clone() }
    }
}

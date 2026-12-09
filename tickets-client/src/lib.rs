//! Menger’s ticket wire types and generated clients. The store is compiled separately.
pub mod types;
/// TICKETS-7: line and word diffs, and a body's visible text. Wasm-safe.
pub mod diff;
/// TICKETS-7: a ticket's revisions — the vocabulary. Wasm-safe.
pub mod revisions;
pub use revisions::{FieldChange, Revision, RevisionDiff, RevisionSource};
/// ACCESS-8: the vocabulary — every domain value a method takes, as a type
/// validated once at the wire ([`vocab::TicketRef`], [`vocab::Principal`],
/// [`vocab::FilterText`], …). Wasm-safe.
#[macro_use]
pub mod vocab;
/// V2-20: a body's marked elements, read as the app renders it: v1's reader,
/// bounded. Wasm-safe, like [`inputs`].
pub mod marks;
/// INPUT-3: a body's inputs — `<m-decision id>` and `<m-input id kind>` with
/// their options, question and recommendation — and an answer's value
/// checked against them. Wasm-safe.
pub mod inputs;
/// ORG-3: what names a shortcode and a ticket — [`OrgId`], [`Code`],
/// [`ShortcodeId`], [`Namespace`], [`Shortcode`], [`TicketId`] — and
/// [`Address::parse`], the one parser from text to an address. Wasm-safe.
pub mod address;
pub use address::{Address, At, Code, EpicName, Namespace, OrgId, Shortcode, ShortcodeId, TicketId, TicketName};
/// FILTER-10: the filter language — manifest's view syntax with menger's
/// fields: parse, format, the lens's `and`, contradiction, and the
/// reference evaluator. Wasm-safe, with no feature gate: the server
/// compiles it against its cells, the app parses what a reader types.
pub mod filter;
/// TETHER-11: a machine key's pairing code — what `tether pair` prints and
/// `#/pair` shows, so a person checks one against the other. Wasm-safe.
pub mod pairing;
/// FILTER-36: where a saved filter lives (FILTER-6) and how a name is
/// matched — the slug the app paths its docs by and the server resolves
/// `saved "Name"` by. Wasm-safe: one rule for both.
pub mod saved_filters;
/// ACCESS-29: the sizes a request is held to — a title, a filter's text,
/// `list`'s and `comments.list`'s pages. Wasm-safe.
pub mod limits;
/// MENGER-12: a ticket's labels — what a label is, and how `label` moves a
/// ticket's set. Wasm-safe: the app checks what a reader types with it.
pub mod labels;
/// MENGER-39: the queue — a ticket put in front of the owner with an
/// urgency. Wasm-safe: the store keeps it, the queue view draws it.
pub mod queue;
pub use queue::{Ending, QueueAction, QueueEntry, QueueRecord, Reply, Urgency};
pub use types::{
    Answer, AnswerSource, Input, InputAction, InputHistoryEntry, InputKind, InputOption, InputState, InputValue,
    is_menger_doc, is_menger_path, path_address, Group, Kind, Marked, Placement, PlacementChange, RootRow, SearchWord, Severity, Status, Ticket,
    TicketSummary, TicketsEvent, MENGER_PATH_PREFIX,
};
// MENGER-13: the transition log's vocabulary.
pub use types::{ShortcodeMove, Tombstone, WatchEnd, Transition, TransitionField, TransitionSource, ANONYMOUS_ACTOR, SYSTEM_ACTOR};
// TICKETS-35: what `ambiguous` says of each ticket a name fits.
pub use types::{Choice, ChoiceParent};
pub use vocab::Uid;


pub mod members;
pub use members::{Grant, MembersEvent, Role};
pub mod orgs;
pub use orgs::{Org, OrgsEvent};
pub mod epics;
pub use epics::{Epic, EpicArchived, EpicChange, EpicMove, EpicsEvent};
pub mod session;
pub use session::{ProviderKind, ProviderOffer, SessionEvent};
// ACCESS-77: the record of each view as a member.
pub mod views;
pub use views::{AuditEvent, CallRecord, GateRecord, Named, ViewRecord, ViewsEvent};

mod declarations;
pub mod clients;
pub use clients::{TicketsClient, OrgsClient};

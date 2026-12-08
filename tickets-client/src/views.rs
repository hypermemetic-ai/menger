//! ACCESS-77: the vocabulary of the record of every call (`audit`) and of
//! the views as a member read from it (`views`). Principals are not in it:
//! a caller is said by the users page's opaque member id and the name they
//! go by. Wasm-safe: the app reads both through the generated clients.

use serde::{Deserialize, Serialize};

/// What the `audit` activation's methods yield.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuditEvent {
    /// One call, in the order asked.
    Call { call: CallRecord },
    /// The page's end: `next` (the last call's id) asks for the page after.
    Page { next: Option<u64> },
    /// A refusal, naming the problem.
    Error { message: String },
}

/// One call as the record keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CallRecord {
    /// Its place in the record.
    pub id: u64,
    /// When it was made, unix milliseconds.
    pub at_ms: i64,
    /// Who called, by the users page's opaque id (empty: no one signed in).
    pub member: String,
    /// Who called, by name.
    pub name: String,
    /// In a view as a member: the admin who was acting, by name.
    pub acting: Option<String>,
    /// In a view as a member: the view's id.
    pub view: Option<String>,
    /// The door it came in by: `socket` or `mcp`.
    pub door: String,
    /// The method, as called (`tickets.get`).
    pub method: String,
    /// What it named — a ticket, a note, an organization, a filter — each
    /// parameter that identifies, never a body, an answer or a secret.
    pub named: Vec<Named>,
    /// A write (a method a viewer does not hold).
    pub write: bool,
    /// `answered`, `refused`, `failed`, or `open` (an open-ended call still running).
    pub outcome: String,
    /// Why it was refused or failed (`forbidden`, `unauthenticated`, …).
    pub error_kind: Option<String>,
    /// When it ended, unix milliseconds.
    pub ended_ms: Option<i64>,
    /// What the gate's record of the call says (plexus-auth-core's
    /// `AuditRecord`, the record a Plexus service's `AuditSink` is given).
    pub gate: GateRecord,
}

/// plexus's record of one gate decision, as kept: the fields of
/// plexus-auth-core's `AuditRecord` a reader can use, the people in it by
/// member id and the session by a digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GateRecord {
    /// The call's correlation id (a UUID): the same on the `plexus::audit`
    /// trace and in this record.
    pub correlation_id: String,
    /// `scope_check` (a call decided), `duplex_refused`, `forward_policy_applied`.
    pub kind: String,
    /// `allow` or `deny`.
    pub decision: String,
    /// A denial's layer: `unauthenticated`, `missing_scope`, `not_accepted`, `rate_limited`, …
    pub deny_reason: Option<String>,
    /// The session the call came in on, by a digest of its id (never the id).
    pub session: Option<String>,
    /// The callers between the person and this call, by member id (empty: direct).
    pub chain: Vec<String>,
    /// The roles the caller's session carried.
    pub roles: Vec<String>,
    /// What the method needed: its grant, `@*` when held on everything.
    pub scope_required: Vec<String>,
    /// How long the decision took, microseconds.
    pub latency_us: u64,
    /// Where the call came from, when known.
    pub client_ip: Option<String>,
}

/// One identifying parameter of a call: its name and its value as text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Named {
    pub name: String,
    pub value: String,
}

/// What the `views` activation's methods yield.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ViewsEvent {
    /// One view: `calls` its whole trail from `get`, empty from a list.
    View { view: ViewRecord },
    /// `watch`: a view of the caller began just now.
    Began { view: ViewRecord },
    /// The person viewed has seen the notice of `id` (from `acknowledge`, and on `watch`).
    Acknowledged { id: String, at: i64 },
    /// A refusal, naming the problem; nothing was changed.
    Error { message: String },
}

/// A view as it is read back: the viewer by the name they go by, the member
/// by the users page's id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ViewRecord {
    /// The view's id (32 hex digits).
    pub id: String,
    /// Who viewed: the admin's name.
    pub viewer: String,
    /// Whom: the users page's opaque member id.
    pub member: String,
    /// Whom, by the name the users page heads them with.
    pub member_name: String,
    /// When it began, and when it ends or ended at the latest (unix seconds).
    pub began: i64,
    pub expires_at: i64,
    /// When it ended — by Exit, or at `expires_at` — once it has.
    pub ended_at: Option<i64>,
    /// How it ended: `exited` or `expired`; none while it runs.
    pub ended: Option<String>,
    /// When the person viewed acknowledged the notice of it (unix seconds).
    pub acknowledged_at: Option<i64>,
    /// Every call the view made, in order (from `get`).
    #[serde(default)]
    pub calls: Vec<CallRecord>,
}

/// MACRO-21: a client failure is the in-band error, the last item.
impl plexus_client::FromClientError for ViewsEvent {
    fn from_client_error(error: plexus_client::ClientError) -> Self {
        ViewsEvent::Error { message: error.to_string() }
    }
}

/// MACRO-21: a client failure is the in-band error, the last item.
impl plexus_client::FromClientError for AuditEvent {
    fn from_client_error(error: plexus_client::ClientError) -> Self {
        AuditEvent::Error { message: error.to_string() }
    }
}

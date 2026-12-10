//! ACCESS-77: the record of every call — plexus's audit stream
//! ([`menger_tickets_api::audit::AuditStream`], the service's `AuditSink`),
//! with what the doors that dispatch a call add to each gate record.
//!
//! **The gate record.** plexus-core 0.11's grant gate decides each call and
//! writes no `AuditRecord` of it (only its R-5 scope gate and its duplex
//! refusals do, and menger runs neither the one nor, today, a duplex call
//! whose refusal it would not see here). Nor does it hand a dispatcher the
//! correlation id of a record it writes. So each door builds the record of
//! its call's decision in plexus's own shape — the caller, their session and
//! roles, the method, the scope it needs, the decision and its layer, the
//! client's address, a fresh correlation id — and hands it to the service's
//! sink together with what it adds ([`AuditStream::call`]), as one row keyed
//! by that correlation id. Its decision is the gate's own, asked of the gate
//! ([`Judge::refusal`]) before the call runs. There is no one point every
//! call passes that menger can hook: plexus-core routes a call for each
//! transport itself. So each door menger serves records its own calls:
//!
//! - the socket's `menger.call` ([`crate::calls`]) — the app, synapse, and
//!   `menger mcp` (stdio), which reaches the local menger over its socket;
//! - `/mcp` on the shell ([`RecordedUpstream`]), plexus-transport's MCP
//!   bridge, which calls the service in memory.
//!
//! menger serves no REST bridge. A service's call to another on a caller's
//! behalf (the ui, media, notes, logs, shares and quota seams' `HubTransport`)
//! is made inside a call already recorded, and is not recorded again.
//!
//! **What is kept**: when, who (and, in a view as a member, the admin), the
//! door, the method, what it named ([`menger_tickets_api::audit::named`]),
//! whether it writes (a method a viewer does not hold), and how it ended. A
//! refusal is known before the call runs: the gate's own decision is asked
//! of it ([`Judge::refusal`]) with the method's grant and target as the
//! service's schemas declare them, and its kind kept. Over the socket the
//! answer itself is piped by plexus-core straight to the peer, so a call
//! that was not refused is kept as `answered` when its stream ends (or
//! `failed` when the pipe failed); over `/mcp` its items pass through here,
//! and an error item is kept as `failed` with its kind.
//!
//! **What is recorded** (owner, 2026-12-08, "shortest path first"): every
//! write, every refused call, and every call of a view as a member; an
//! ordinary read the gate lets through is not — nothing is built for it.
//!
//! **When it cannot be kept**: a view's call is written before it runs, and
//! refused when it cannot be (a view does nothing unrecorded). A write's or
//! a refusal's record is queued and the call goes on; a full queue drops it,
//! counted and logged at error ([`menger_tickets_api::audit::Audit::begin`]).

use menger_tickets_api::access::{view_as_refuses, view_id, VIEW_AS_KEY, VIEW_AS_SIGNED_IN};
use menger_tickets_api::audit::{self, outcome, AuditStream, Entry};
use plexus_rpc::auth_core::{AuditDecision, AuditDenyReason, AuditRecord, AuditRecordKind, MethodPath, RoleName, Scope, SessionId, UserId};
use plexus_rpc::core::plexus::{AuthContext, DynamicHub, PlexusError};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// What ends a view as a member, by its id, when its session signs out
/// through a door rather than `session.logout` (`auth.logout`).
pub type EndView = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Clone)]
struct Kept {
    stream: Weak<AuditStream>,
    end_view: Option<EndView>,
}

/// Each service's audit stream, by the service's address (set by the builder).
fn records() -> &'static Mutex<HashMap<usize, Kept>> {
    static RECORDS: OnceLock<Mutex<HashMap<usize, Kept>>> = OnceLock::new();
    RECORDS.get_or_init(Default::default)
}

/// `service`'s calls go to `stream` (the sink it was built with); a view
/// signed out by `auth.logout` is ended by `end_view`.
pub fn keep(service: &Arc<DynamicHub>, stream: &Arc<AuditStream>, end_view: Option<EndView>) {
    records().lock().expect("records lock").insert(Arc::as_ptr(service) as usize, Kept { stream: Arc::downgrade(stream), end_view });
}

fn kept(service: &DynamicHub) -> Option<(Arc<AuditStream>, Option<EndView>)> {
    let k = records().lock().expect("records lock").get(&(service as *const DynamicHub as usize)).cloned()?;
    Some((k.stream.upgrade()?, k.end_view))
}

/// The audit stream `service`'s calls go to, if any.
pub fn of(service: &DynamicHub) -> Option<Arc<AuditStream>> {
    kept(service).map(|(s, _)| s)
}

/// The signed-in reads a view as a member may not make (so not among
/// `VIEW_AS_SIGNED_IN`), which write nothing: your own calls and the views
/// of you. An activation's own `schema` is a read too.
const OWN_READS: &[&str] = &["audit.mine", "views.mine", "views.get", "views.watch"];

/// What the record needs of a method: how the gate decides it, and whether it writes.
#[derive(Debug, Clone, Default)]
struct Rule {
    public: bool,
    everywhere: bool,
    target: Option<String>,
    write: bool,
}

/// The service's methods as the gate decides them, read once from its schemas.
pub struct Judge {
    rules: HashMap<String, Rule>,
    signed_in: HashSet<&'static str>,
}

impl Judge {
    pub fn of(service: &DynamicHub) -> Self {
        let roles = service.declared_roles();
        let viewer: HashSet<String> = roles.get("viewer").map(|v| v.iter().cloned().collect()).unwrap_or_default();
        let signed_in: HashSet<&'static str> = crate::builder::SIGNED_IN_GRANTS.iter().copied().chain(["auth.whoami", "auth.logout", "auth.requires"]).collect();
        let mut rules = HashMap::new();
        for schema in service.list_plugin_schemas() {
            for m in &schema.methods {
                let path = format!("{}.{}", schema.namespace, m.name);
                let grant = m.grant.clone().unwrap_or_else(|| path.clone());
                let reads = m.public || m.name == "schema" || viewer.contains(&grant) || VIEW_AS_SIGNED_IN.contains(&grant.as_str()) || OWN_READS.contains(&grant.as_str());
                rules.insert(path, Rule { public: m.public, everywhere: m.everywhere, target: m.target.clone(), write: !reads });
            }
        }
        // MACRO-20: a static child's grants are in the roles under their path.
        for grants in roles.values() {
            for g in grants {
                rules.entry(g.clone()).or_insert_with(|| Rule { write: !viewer.contains(g), ..Default::default() });
            }
        }
        Self { rules, signed_in }
    }

    /// What `method` needs, as the gate record says it: its grant, `@*`
    /// when it is held on everything; nothing for a public method.
    pub fn scope_required(&self, method: &str) -> Vec<String> {
        match self.rules.get(method) {
            Some(r) if r.public => Vec::new(),
            Some(r) if r.everywhere => vec![format!("{method}@*")],
            _ => vec![method.to_string()],
        }
    }

    /// Whether `method` writes: a method a viewer does not hold (a schema,
    /// a hash and an unknown method are reads).
    pub fn writes(&self, method: &str) -> bool {
        self.rules.get(method).is_some_and(|r| r.write)
    }

    /// Why the gate refuses `caller` `method` with `params`, as the kind a
    /// client reads (`forbidden`, `unauthenticated`); none when it admits.
    pub fn refusal(&self, service: &DynamicHub, caller: Option<&AuthContext>, method: &str, params: &Value) -> Option<String> {
        let gate = service.gate()?;
        let (_, name) = method.split_once('.').unwrap_or((method, ""));
        if name == "schema" || name.ends_with(".schema") || method.starts_with('_') {
            return None;
        }
        let rule = self.rules.get(method).cloned().unwrap_or_default();
        let grant = plexus_rpc::auth_core::grants::Grant::new(method);
        let refused = if rule.public {
            None
        } else if rule.everywhere {
            gate.check_everywhere(caller, &grant).err()
        } else if self.signed_in.contains(method) {
            return caller.and_then(|c| c.principal()).is_none().then(|| "unauthenticated".to_string());
        } else {
            let targets: Vec<String> = rule.target.as_deref().and_then(|t| params.get(t)).map(|v| match v {
                Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
                Value::String(s) => vec![s.clone()],
                _ => Vec::new(),
            }).unwrap_or_default();
            if targets.is_empty() {
                gate.check(caller, &grant, None).err()
            } else {
                targets.iter().find_map(|t| gate.check(caller, &grant, Some(t)).err())
            }
        };
        refused.map(|r| kind_of(&PlexusError::from(r)))
    }
}

/// The kind a client reads for `e` (its error item's `error_kind`, else its `code`).
fn kind_of(e: &PlexusError) -> String {
    let item = plexus_rpc::core::plexus::error_item("menger", e);
    item.get("error_kind").or_else(|| item.get("code")).and_then(Value::as_str).unwrap_or("refused").to_string()
}

/// A call begun on the record: its correlation id, and whether it is still to end.
pub struct Begun {
    stream: Arc<AuditStream>,
    correlation: Option<String>,
    open: bool,
    /// A view's `auth.logout`: the view it ends once answered.
    ends_view: Option<(String, EndView)>,
}

impl Begun {
    /// Says how the call ended (once; a call refused at its start already said).
    pub fn end(self, outcome: &str, kind: Option<String>) {
        if let (true, Some(c)) = (self.open, self.correlation.as_deref()) {
            self.stream.audit().end(c, outcome, kind);
        }
        if let (Some((view, end_view)), true) = (self.ends_view, outcome == outcome::ANSWERED) {
            end_view(view);
        }
    }
}

/// The layer a refusal's kind is, as plexus's record names it.
fn layer(kind: &str) -> AuditDenyReason {
    match kind {
        "unauthenticated" => AuditDenyReason::Unauthenticated,
        "forbidden" => AuditDenyReason::MissingScope,
        _ => AuditDenyReason::Other,
    }
}

/// plexus's record of `caller`'s call of `method`, decided `refused` (with
/// its layer) or allowed, in `latency_us`.
fn gate_record(judge: &Judge, caller: Option<&AuthContext>, method: &str, refused: Option<AuditDenyReason>, latency_us: u64, client_ip: Option<IpAddr>) -> AuditRecord {
    let signed_in = caller.filter(|a| a.is_authenticated());
    AuditRecord {
        timestamp: chrono::Utc::now(),
        kind: AuditRecordKind::ScopeCheck,
        originator: signed_in.map(|a| UserId::new(a.user_id.clone())),
        session_id: signed_in.filter(|a| !a.session_id.is_empty()).map(|a| SessionId::new(a.session_id.clone())),
        invocation_chain: Vec::new(),
        roles: caller.map(|a| a.roles.iter().map(RoleName::new).collect()).unwrap_or_default(),
        method: MethodPath::try_new(method).unwrap_or_else(|_| MethodPath::try_new("unknown.method").expect("a valid path")),
        scope_required: judge.scope_required(method).into_iter().map(Scope::new).collect(),
        decision: match refused {
            Some(reason) => AuditDecision::Deny { reason },
            None => AuditDecision::Allow,
        },
        latency_us,
        origin: None,
        client_ip,
        correlation_id: uuid::Uuid::new_v4(),
        policy_name: None,
        derivation: None,
        caller_ns: None,
    }
}

/// Puts a call on the record as it begins. `Ok(None)`: no record is kept
/// here (a menger built without one), and the call goes on. `Err`: it must
/// be kept and could not be, and the call is refused with this message.
pub async fn begin(service: &DynamicHub, judge: &Judge, door: &str, caller: Option<&AuthContext>, client_ip: Option<IpAddr>, method: &str, params: &Value) -> Result<Option<Begun>, String> {
    let view = caller.and_then(view_id);
    let Some((stream, end_view)) = kept(service) else {
        return match view {
            Some(_) => Err(format!("{method}: a view as a member is recorded, and this menger keeps no record — nothing was done")),
            None => Ok(None),
        };
    };
    let write = judge.writes(method);
    let started = std::time::Instant::now();
    let viewing = caller.is_some_and(|a| view_as_refuses(a, method, &crate::builder::SIGNED_IN_GRANTS));
    let refused = if viewing { Some("forbidden".to_string()) } else { judge.refusal(service, caller, method, params) };
    // Owner, 2026-12-08 ("shortest path first"): an ordinary read the gate
    // lets through is not recorded — no record built, nothing queued.
    if view.is_none() && !write && refused.is_none() {
        return Ok(None);
    }
    // A view's refused write is the call layer's own rule, not a missing scope.
    let deny = refused.as_deref().map(|k| if viewing { AuditDenyReason::NotAccepted } else { layer(k) });
    let record = gate_record(judge, caller, method, deny, started.elapsed().as_micros() as u64, client_ip);
    let entry = Entry {
        at_ms: record.timestamp.timestamp_millis(),
        principal: caller.and_then(|c| c.principal()).map(|p| p.to_string()).unwrap_or_default(),
        acting: caller.filter(|_| view.is_some()).and_then(|c| c.get_metadata_string(VIEW_AS_KEY)),
        view: view.clone(),
        door: door.into(),
        method: method.into(),
        named: audit::named(params),
        write,
        outcome: refused.as_ref().map_or(outcome::OPEN, |_| outcome::REFUSED).into(),
        error_kind: refused.clone(),
        ..Default::default()
    };
    let open = refused.is_none();
    let ends_view = match (method, &view, end_view) {
        ("auth.logout", Some(v), Some(end)) => Some((v.clone(), end)),
        _ => None,
    };
    // A view's every call is written before it runs, or refused; anything
    // else (a write, a refusal) is queued and never waited for.
    let sure = view.is_some();
    match stream.call(record, entry, sure).await {
        Ok(correlation) => Ok(Some(Begun { stream, correlation, open, ends_view })),
        Err(e) => Err(format!("{method}: the call could not be recorded, so it was not run — {e}")),
    }
}

/// The error item a call that could not be recorded gets: `audit_unavailable`.
pub fn unrecorded(ns: &str, message: String) -> Value {
    let e = PlexusError::ExecutionError(message);
    let mut item = plexus_rpc::core::plexus::error_item(ns, &e);
    if let Some(o) = item.as_object_mut() {
        o.insert("error_kind".into(), "audit_unavailable".into());
        o.insert("code".into(), "audit_unavailable".into());
    }
    item
}

/// ACCESS-77: `/mcp`'s upstream — plexus-transport's `ServiceUpstream`
/// (a Bearer validated as the socket's upgrade validates one; none, the
/// anonymous caller, or `open`: the local admin of a menger built without
/// login), its every call put on the record as the socket's are.
pub struct RecordedUpstream {
    service: Arc<DynamicHub>,
    validator: Option<Arc<dyn plexus_rpc::core::plexus::SessionValidator>>,
    open: Option<AuthContext>,
    judge: Arc<OnceLock<Judge>>,
}

impl RecordedUpstream {
    pub fn new(service: Arc<DynamicHub>, validator: Option<Arc<dyn plexus_rpc::core::plexus::SessionValidator>>, open: Option<AuthContext>) -> Self {
        Self { service, validator, open, judge: Arc::new(OnceLock::new()) }
    }
}

use plexus_rpc::transport::plexus_transport_mcp::upstream::BoxFuture;
use plexus_rpc::transport::plexus_transport_mcp::{Credential, DynTransport, Upstream, UpstreamError};

impl Upstream for RecordedUpstream {
    fn service(&self) -> &str {
        self.service.runtime_namespace()
    }

    fn transport_for(&self, credential: &Credential) -> BoxFuture<'_, Result<DynTransport, UpstreamError>> {
        let credential = credential.clone();
        Box::pin(async move {
            let caller = match credential {
                Credential::Anonymous => self.open.clone(),
                Credential::Bearer(token) => {
                    let Some(validator) = &self.validator else { return Err(UpstreamError::Unauthorized) };
                    // A view as a member opens no `/mcp`: its calls are the socket's, in its own tab.
                    match validator.validate(&token).await.filter(|c| view_id(c).is_none()) {
                        Some(ctx) => Some(ctx),
                        None => return Err(UpstreamError::Unauthorized),
                    }
                }
            };
            let inner = match &caller {
                Some(ctx) => plexus_rpc::core::plexus::HubTransport::as_(self.service.clone(), ctx.clone()),
                None => plexus_rpc::core::plexus::HubTransport::anonymous(self.service.clone()),
            };
            Ok(Arc::new(RecordedTransport { inner, service: self.service.clone(), caller, judge: self.judge.clone() }) as DynTransport)
        })
    }
}

/// One `/mcp` caller's transport: each call recorded, then the service's.
struct RecordedTransport {
    inner: plexus_rpc::core::plexus::HubTransport,
    service: Arc<DynamicHub>,
    caller: Option<AuthContext>,
    judge: Arc<OnceLock<Judge>>,
}

use futures::StreamExt;
use plexus_rpc::client::{MethodRef, StreamItem, Transport, TransportError};

impl Transport for RecordedTransport {
    fn call(&self, method: MethodRef, params: Value) -> plexus_rpc::client::ItemStream<'_> {
        let name = method.to_string();
        let name = name.strip_prefix(&format!("{}.", self.service.runtime_namespace())).map(str::to_string).unwrap_or(name);
        Box::pin(async_stream::stream! {
            let judge = self.judge.get_or_init(|| Judge::of(&self.service));
            let begun = match begin(&self.service, judge, "mcp", self.caller.as_ref(), None, &name, &params).await {
                Ok(b) => b,
                Err(message) => {
                    yield Err(TransportError::protocol(message));
                    return;
                }
            };
            let mut failed: Option<Option<String>> = None;
            let mut items = self.inner.call(method, params);
            while let Some(item) = items.next().await {
                match &item {
                    Err(_) => failed = Some(None),
                    Ok(StreamItem::Error { code, fields, .. }) => {
                        failed = Some(fields.get("error_kind").and_then(Value::as_str).map(str::to_string).or_else(|| code.clone()));
                    }
                    Ok(StreamItem::Data { content, .. }) if content.get("type").and_then(Value::as_str) == Some("error") => failed = Some(Some("error".into())),
                    _ => {}
                }
                yield item;
            }
            if let Some(b) = begun {
                match failed {
                    Some(kind) => b.end(outcome::FAILED, kind),
                    None => b.end(outcome::ANSWERED, None),
                }
            }
        })
    }
}

//! ACCESS-77: the record of every call, written at the doors that dispatch
//! one ([`menger_tickets_api::audit`] keeps it).
//!
//! **The doors.** There is no one point every call passes that menger can
//! hook: plexus-core routes a call (`DynamicHub::route`) for each transport
//! itself, and its audit sink is told only of some refusals, best-effort.
//! So each door menger serves records its own calls:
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
//! **When it cannot be kept**: a write's record, and any call of a view as
//! a member, are written before the call runs, and the call is refused when
//! they cannot be (owner, 2026-12-08: a view writes nothing unrecorded). A
//! read's record is queued and the read goes on; a full queue drops it,
//! counted and logged at error ([`Audit::begin`]).

use menger_tickets_api::access::{view_as_refuses, view_id, VIEW_AS_KEY, VIEW_AS_SIGNED_IN};
use menger_tickets_api::audit::{self, outcome, Audit, Entry};
use plexus_rpc::core::plexus::{AuthContext, DynamicHub, PlexusError};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// Each service's record, by the service's address (set by the builder).
fn records() -> &'static Mutex<HashMap<usize, Weak<Audit>>> {
    static RECORDS: OnceLock<Mutex<HashMap<usize, Weak<Audit>>>> = OnceLock::new();
    RECORDS.get_or_init(Default::default)
}

/// `service`'s calls are kept in `audit`.
pub fn keep(service: &Arc<DynamicHub>, audit: &Arc<Audit>) {
    records().lock().expect("records lock").insert(Arc::as_ptr(service) as usize, Arc::downgrade(audit));
}

/// The record `service`'s calls are kept in, if any.
pub fn of(service: &DynamicHub) -> Option<Arc<Audit>> {
    records().lock().expect("records lock").get(&(service as *const DynamicHub as usize)).and_then(Weak::upgrade)
}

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
                let reads = m.public || viewer.contains(&grant) || VIEW_AS_SIGNED_IN.contains(&grant.as_str());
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

/// A call begun on the record: its id, and whether it is still to end.
pub struct Begun {
    audit: Arc<Audit>,
    id: Option<u64>,
    open: bool,
}

impl Begun {
    /// Says how the call ended (once; a call refused at its start already said).
    pub fn end(self, outcome: &str, kind: Option<String>) {
        if let (true, Some(id)) = (self.open, self.id) {
            self.audit.end(id, outcome, kind);
        }
    }
}

/// Puts a call on the record as it begins. `Ok(None)`: no record is kept
/// here (a menger built without one), and the call goes on. `Err`: it must
/// be kept and could not be, and the call is refused with this message.
pub async fn begin(service: &DynamicHub, judge: &Judge, door: &str, caller: Option<&AuthContext>, method: &str, params: &Value) -> Result<Option<Begun>, String> {
    let view = caller.and_then(view_id);
    let Some(audit) = of(service) else {
        return match view {
            Some(_) => Err(format!("{method}: a view as a member is recorded, and this menger keeps no record — nothing was done")),
            None => Ok(None),
        };
    };
    let write = judge.writes(method);
    let viewing = caller.is_some_and(|a| view_as_refuses(a, method, &crate::builder::SIGNED_IN_GRANTS));
    let refused = if viewing { Some("forbidden".to_string()) } else { judge.refusal(service, caller, method, params) };
    let entry = Entry {
        at_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64),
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
    if view.is_some() || write {
        match audit.begin_sure(entry).await {
            Ok(id) => Ok(Some(Begun { audit, id: Some(id), open })),
            Err(e) => Err(format!("{method}: the call could not be recorded, so it was not run — {e}")),
        }
    } else {
        let id = audit.begin(entry);
        Ok(Some(Begun { audit, id, open }))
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
            let begun = match begin(&self.service, judge, "mcp", self.caller.as_ref(), &name, &params).await {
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

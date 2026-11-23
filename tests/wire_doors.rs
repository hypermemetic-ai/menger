//! KEEL-48: the three doors plexus-core 0.11 shuts, shown shut on a
//! throwaway — the built binary on its own port and database, behind its
//! key provider (ACCESS-24), reached over the real socket as synapse
//! reaches it:
//!
//! 1. **The schema door** (KEEL-32, KEEL-28's own example): an anonymous
//!    `menger.tickets.commits.schema` is answered not found from the
//!    caller's view, with no lookup — word for word what a path that does
//!    not exist is answered — while the operator reads the schema.
//! 2. **The listing door** (KEEL-33): `<ns>.list_children` and
//!    `<ns>.search_children` are not served on a gated service — not as a
//!    JSON-RPC method, not through `menger.call` — even to the operator.
//! 3. **`everywhere`** (KEEL-31, KEEL-40 row 2): every method of menger's
//!    that acts on the whole service is marked `everywhere` in its schema,
//!    exactly those; an admin of one ticket (`under DOOR-1`) and an admin of
//!    one shortcode (`DOOR`) are refused each by the gate before it runs —
//!    `forbidden`, the grant, scope `*`, where they hold it — and the
//!    operator (admin on `*`) is admitted to each.
//!
//! LCLIENT-10: the four `agent` methods are an organization's, not the whole
//! service's — admitted for a role held on an organization or on `*`,
//! refused for one held on a shortcode or a ticket, naming the organization.

mod support;

use jsonrpsee::core::client::{ClientT, Subscription, SubscriptionClientT};
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::rpc_params;
use jsonrpsee::ws_client::{WsClient, WsClientBuilder};
use serde_json::{json, Value};
use std::time::Duration;
use support::{call, connect, connect_as, principal_of, spawn_menger, Spawned};

/// An admin of one ticket's subtree.
const TICKET_ADMIN: [u8; 32] = [0xd1; 32];
/// An admin of one shortcode.
const SHORTCODE_ADMIN: [u8; 32] = [0xd2; 32];

/// The binary on a throwaway database and a free port.
async fn throwaway() -> (Spawned, tempfile::TempDir, u16) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let port = support::free_port().await;
    // The socket alone: three in parallel would race for the shell's default port.
    let server = spawn_menger(port, &dir.path().join("tickets.db"), &["--no-shell".to_string()]).await;
    (server, dir, port)
}

/// A client with no credential: the anonymous view.
async fn anonymous(port: u16) -> WsClient {
    WsClientBuilder::default().build(format!("ws://127.0.0.1:{port}")).await.expect("an anonymous connection is admitted to the door")
}

/// Every item of `menger.call { method, params }`, whole (data and error
/// items alike), until the stream ends.
async fn items(c: &WsClient, method: &str, params: Value) -> Vec<Value> {
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    let mut s: Subscription<Value> = c.subscribe("menger.call", p, "menger.call_unsub").await.unwrap();
    let mut out = Vec::new();
    while let Ok(Some(Ok(item))) = tokio::time::timeout(Duration::from_secs(5), s.next()).await {
        let end = item["type"] != "data";
        out.push(item);
        if end {
            break;
        }
    }
    out
}

/// An answer with the parts that name the path asked taken out, so two
/// refusals of two paths compare.
fn shape(items: &[Value]) -> Vec<Value> {
    items
        .iter()
        .map(|i| {
            let mut i = i.clone();
            if let Some(o) = i.as_object_mut() {
                o.remove("metadata");
                o.remove("message");
                o.remove("method");
                o.remove("path");
            }
            i
        })
        .collect()
}

#[tokio::test]
async fn an_anonymous_schema_below_a_path_is_not_found_with_no_lookup() {
    let (_server, _dir, port) = throwaway().await;
    let admin = connect(port).await;
    let anon = anonymous(port).await;

    // The operator reads it: the path is there.
    let schema = items(&admin, "menger.tickets.commits.schema", json!({})).await;
    assert!(schema.iter().any(|i| i["type"] == "data" && i["content"]["namespace"] == "commits"), "the operator reads tickets.commits' schema: {schema:?}");

    // Anonymous: not found, and no different from a path that is not there.
    let there = items(&anon, "menger.tickets.commits.schema", json!({})).await;
    assert!(!there.iter().any(|i| i["type"] == "data"), "nothing of the schema to an anonymous caller: {there:?}");
    assert_eq!(there.len(), 1, "one refusal: {there:?}");
    let e = &there[0];
    assert_eq!(e["type"], "error", "{e}");
    let words = e.to_string().to_ascii_lowercase();
    assert!(words.contains("not_found") || words.contains("not found"), "answered not found: {e}");
    let nowhere = items(&anon, "menger.tickets.nosuch.schema", json!({})).await;
    println!("anonymous menger.tickets.commits.schema: {}\nanonymous menger.tickets.nosuch.schema:  {}", there[0], nowhere[0]);
    assert_eq!(shape(&there), shape(&nowhere), "the same answer as a path that does not exist — nothing looked up:\n{there:?}\n{nowhere:?}");

    // The bare path, without the service's name, is the same door.
    let bare = items(&anon, "tickets.commits.schema", json!({})).await;
    assert!(!bare.iter().any(|i| i["type"] == "data"), "{bare:?}");
}

#[tokio::test]
async fn list_children_is_not_served() {
    let (_server, _dir, port) = throwaway().await;
    let admin = connect(port).await;
    for ns in ["tickets", "members", "ui", "media", "notes", "quota", "code", "logs"] {
        for door in ["list_children", "search_children"] {
            let method = format!("{ns}.{door}");
            // Not a JSON-RPC method of the socket.
            let direct: Result<Value, _> = admin.request(&method, rpc_params![]).await;
            let not_found = matches!(&direct, Err(jsonrpsee::core::client::Error::Call(e)) if e.code() == -32601);
            assert!(not_found, "{method} is no method (-32601): {direct:?}");
            // Nor a method `menger.call` routes, even for the operator.
            let routed = items(&admin, &method, json!({ "query": "a" })).await;
            assert!(!routed.iter().any(|i| i["type"] == "data"), "{method} answers nothing: {routed:?}");
            assert!(routed.first().is_some_and(|i| i["type"] == "error"), "{method} is refused: {routed:?}");
            println!("{method}: direct {direct:?}; through menger.call {}", routed[0]);
        }
    }
}

/// Every method of menger's own that acts on the whole service, and params
/// it would take.
fn everywhere() -> Vec<(&'static str, Value)> {
    let someone = principal_of(&[0x42; 32]);
    vec![
        ("members.requests", json!({})),
        ("members.pairing", json!({ "code": "AAAA-AAAA" })),
        ("orgs.create", json!({ "name": "acme" })),
        ("tickets.revisions.usage", json!({})),
        ("notes.usage", json!({ "everyone": true })),
        ("quota.reserve", json!({ "principal": someone, "source": "media.bytes", "amount": 1 })),
        ("quota.commit", json!({ "ticket": "h-1" })),
        ("quota.release", json!({ "ticket": "h-1" })),
        ("quota.credit", json!({ "principal": someone, "source": "media.bytes", "amount": 1 })),
        ("quota.table", json!({})),
        ("quota.set", json!({ "default": true, "source": "notes.bytes", "cap": "1 GB" })),
        ("quota.recount", json!({})),
    ]
}

/// The methods each activation's schema marks `everywhere`, as `ns.method`.
async fn marked(admin: &WsClient) -> Vec<String> {
    let paths = [
        "tickets", "tickets.commits", "tickets.filters", "tickets.inputs", "tickets.nav", "tickets.revisions", "tickets.subtasks", "tickets.work",
        "members", "members.teams", "members.access", "orgs", "session", "media", "notes", "quota", "code", "logs", "agent",
    ];
    let mut all = Vec::new();
    for path in paths {
        let schema = call(admin, &format!("{path}.schema"), json!({})).await;
        let methods = schema.first().and_then(|s| s["methods"].as_array()).cloned().unwrap_or_else(|| panic!("{path}.schema: {schema:?}"));
        all.extend(methods.iter().filter(|m| m["everywhere"] == true).filter_map(|m| m["name"].as_str().map(|n| format!("{path}.{n}"))));
    }
    all.sort();
    all
}

/// The gate's refusal of a whole-service method: one error item, out of
/// band, `forbidden` on `*`, naming the grant and where the caller holds it.
fn forbidden_on_star(evs: &[Value], grant: &str, held: &str) {
    assert_eq!(evs.len(), 1, "{grant}: the gate's refusal alone: {evs:?}");
    let e = &evs[0];
    assert_eq!((e["type"].as_str(), e["error_kind"].as_str()), (Some("error"), Some("forbidden")), "{grant}: refused by the gate: {e}");
    assert_eq!((e["grant"].as_str(), e["scope"].as_str()), (Some(grant), Some("*")), "{grant}: on `*`: {e}");
    let held_on = e["held_on"].as_array().cloned().unwrap_or_default();
    assert!(held_on.iter().any(|s| s.as_str().is_some_and(|s| s.contains(held))), "{grant}: it says where the caller holds it ({held}): {e}");
}

#[tokio::test]
async fn an_admin_of_one_ticket_or_shortcode_is_refused_each_whole_service_method() {
    let (_server, _dir, port) = throwaway().await;
    let admin = connect(port).await;

    let mut want: Vec<String> = everywhere().into_iter().map(|(m, _)| m.to_string()).collect();
    want.sort();
    assert_eq!(marked(&admin).await, want, "exactly menger's whole-service methods are marked everywhere");

    let made = call(&admin, "tickets.create", json!({ "epic": "DOOR", "kind": "scope", "title": "a door" })).await;
    assert_eq!(made[0]["type"], "created", "{made:?}");
    for (seed, scope) in [(&TICKET_ADMIN, "under DOOR-1"), (&SHORTCODE_ADMIN, "DOOR")] {
        let g = call(&admin, "members.grant", json!({ "principal": principal_of(seed), "scope": scope, "role": "admin" })).await;
        assert_eq!(g[0]["type"], "grant", "{scope}: {g:?}");
    }

    for (seed, held) in [(&TICKET_ADMIN, "DOOR-1"), (&SHORTCODE_ADMIN, "DOOR")] {
        let scoped = connect_as(seed, port).await;
        // It is an admin where it is: the gate admits its scoped admin's calls.
        let list = call(&scoped, "members.list", json!({})).await;
        assert!(list.iter().all(|e| e["type"] != "error"), "{held}: its own scope's members: {list:?}");
        for (method, params) in everywhere() {
            let r = call(&scoped, method, params).await;
            forbidden_on_star(&r, method, held);
            println!("admin of {held}, {method}: {}", r[0]);
        }
    }
    // Nothing moved: no organization was made.
    let orgs = call(&admin, "orgs.list", json!({})).await;
    assert!(!orgs.iter().any(|o| o["org"]["name"] == "acme"), "{orgs:?}");

    // The operator, admin on `*`, is admitted to each (the method answers in its own words).
    for (method, params) in everywhere() {
        let r = call(&admin, method, params).await;
        assert!(!r.iter().any(|e| e["error_kind"] == "forbidden"), "{method}: the operator is admitted: {r:?}");
    }
    let orgs = call(&admin, "orgs.list", json!({})).await;
    assert!(orgs.iter().any(|o| o["org"]["name"] == "acme"), "the operator made acme: {orgs:?}");
}

/// `agent_user` on one shortcode: narrower than its organization.
const SHORTCODE_AGENT: [u8; 32] = [0xd3; 32];
/// `agent_user` on the organization.
const ORG_AGENT: [u8; 32] = [0xd4; 32];
/// `editor` on `*` and `agent_user` on the organization: one role a scope, both kept.
const EDITOR_AND_ORG_AGENT: [u8; 32] = [0xd5; 32];
/// A viewer of the organization: no role that lists an agent method.
const ORG_VIEWER: [u8; 32] = [0xd6; 32];

/// LCLIENT-10 (owner, 2026-11-22: "agent user is bound to the org"): the
/// four `agent` methods are admitted where a role listing them is held on an
/// organization or on `*`; a role on a shortcode or a ticket in it — an
/// admin's too — is refused `forbidden`, the grant, the organization as the
/// scope, and where the caller holds it. (The two rendezvous methods wait
/// for a peer; v2_surface pairs them under an organization's grant.)
#[tokio::test]
async fn the_agent_methods_admit_a_role_on_an_organization_and_nothing_narrower() {
    let (_server, _dir, port) = throwaway().await;
    let admin = connect(port).await;
    let marked = marked(&admin).await;
    assert!(!marked.iter().any(|m| m.starts_with("agent.")), "no agent method acts on the whole service: {marked:?}");

    let made = call(&admin, "tickets.create", json!({ "epic": "DOOR", "kind": "scope", "title": "a door" })).await;
    assert_eq!(made[0]["type"], "created", "{made:?}");
    let orgs = call(&admin, "orgs.list", json!({})).await;
    let org = format!("{}:", orgs.iter().find_map(|o| o["org"]["name"].as_str()).unwrap_or_else(|| panic!("the ticket's organization: {orgs:?}")));
    for (seed, scope, role) in [
        (&TICKET_ADMIN, "under DOOR-1", "admin"),
        (&SHORTCODE_ADMIN, "DOOR", "admin"),
        (&SHORTCODE_AGENT, "DOOR", "agent_user"),
        (&ORG_AGENT, org.as_str(), "agent_user"),
        (&EDITOR_AND_ORG_AGENT, "*", "editor"),
        (&EDITOR_AND_ORG_AGENT, org.as_str(), "agent_user"),
        (&ORG_VIEWER, org.as_str(), "viewer"),
    ] {
        let g = call(&admin, "members.grant", json!({ "principal": principal_of(seed), "scope": scope, "role": role })).await;
        assert_eq!(g[0]["type"], "grant", "{role} on {scope}: {g:?}");
    }

    // Narrower than the organization: refused, naming the organization.
    for (seed, held) in [(&TICKET_ADMIN, "DOOR-1"), (&SHORTCODE_ADMIN, "DOOR"), (&SHORTCODE_AGENT, "DOOR")] {
        let scoped = connect_as(seed, port).await;
        for method in ["agent.whoami", "agent.available", "agent.attach", "agent.connect"] {
            let r = call(&scoped, method, json!({})).await;
            assert_eq!(r.len(), 1, "{method} for a role on {held}: the refusal alone: {r:?}");
            let e = &r[0];
            assert_eq!((e["type"].as_str(), e["error_kind"].as_str()), (Some("error"), Some("forbidden")), "{method} for a role on {held}: {e}");
            assert_eq!((e["grant"].as_str(), e["scope"].as_str()), (Some(method), Some(org.as_str())), "{method}: needed on the organization: {e}");
            let held_on = e["held_on"].as_array().cloned().unwrap_or_default();
            assert!(held_on.iter().any(|s| s.as_str().is_some_and(|s| s.contains(held))), "{method}: it says where the caller holds it ({held}): {e}");
            println!("a role on {held}, {method}: {e}");
        }
    }

    // On the organization, beside a role on `*`, and on `*` itself: admitted.
    for seed in [&ORG_AGENT, &EDITOR_AND_ORG_AGENT, &support::ADMIN] {
        let c = connect_as(seed, port).await;
        assert_eq!(call(&c, "agent.whoami", json!({})).await, [json!(principal_of(seed))], "whoami answers the caller");
        assert!(call(&c, "agent.available", json!({})).await.is_empty(), "nothing attached, and no refusal");
    }

    // A role in the organization that lists no agent method: the gate's refusal.
    let viewer = connect_as(&ORG_VIEWER, port).await;
    let r = call(&viewer, "agent.whoami", json!({})).await;
    assert_eq!((r.len(), r[0]["error_kind"].as_str()), (1, Some("forbidden")), "a viewer holds agent.whoami nowhere: {r:?}");
}

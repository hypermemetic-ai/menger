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
/// ACCESS-79: an admin of one organization and nothing else — what every
/// person is in their own.
const ORG_ADMIN: [u8; 32] = [0xd3; 32];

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
    for ns in ["tickets", "members", "ui", "media", "notes", "quota", "code", "logs", "shares"] {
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
        // ACCESS-77: a member's principal, a view as a member, the views of a member, everyone's calls.
        ("members.principal_of", json!({ "member": "0000000000000000000000000000000000000000000000000000000000000000" })),
        ("session.view_as", json!({ "member": "0000000000000000000000000000000000000000000000000000000000000000" })),
        ("views.of", json!({ "member": "0000000000000000000000000000000000000000000000000000000000000000" })),
        ("audit.list", json!({})),
        // ACCESS-79: the kept code is everyone's — an organization's admin drops none of it.
        ("code.forget", json!({ "repo": "hypermemetic-ai/menger", "commit": "b0c85cd" })),
    ]
}

/// The methods each activation's schema marks `everywhere`, as `ns.method`.
async fn marked(admin: &WsClient) -> Vec<String> {
    let paths = [
        "tickets", "tickets.commits", "tickets.filters", "tickets.inputs", "tickets.nav", "tickets.revisions", "tickets.subtasks", "tickets.work",
        "members", "members.teams", "members.access", "orgs", "session", "media", "notes", "quota", "code", "logs", "shares", "views", "audit",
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

    // ACCESS-79: and an admin of one organization alone, as a person is of their own.
    let yours = call(&admin, "orgs.create", json!({ "name": "yours" })).await;
    assert_eq!(yours[0]["type"], "created", "{yours:?}");
    let g = call(&admin, "members.grant", json!({ "principal": principal_of(&ORG_ADMIN), "scope": "yours:", "role": "admin" })).await;
    assert_eq!(g[0]["type"], "grant", "{g:?}");

    for (seed, held) in [(&TICKET_ADMIN, "DOOR-1"), (&SHORTCODE_ADMIN, "DOOR"), (&ORG_ADMIN, "yours:")] {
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

/// ACCESS-79 (owner, 2026-12-11: "make sure users have direct access to
/// their personal organizations as admin"): what admin of one organization
/// and nothing else — a person's reach by their own — admits and does not.
/// In it they do what its admin does: give a role, make a team. Outside it
/// they hold nothing: no grant on another organization, a shortcode in one
/// or `*`; another organization's tickets are not found, nor deleted or
/// frozen; another organization is not found to rename or delete; and
/// nobody else's upload or usage is theirs to read or cancel.
#[tokio::test]
async fn an_admin_of_one_organization_alone_is_admin_there_and_nowhere_else() {
    let (_server, _dir, port) = throwaway().await;
    let admin = connect(port).await;
    let made = call(&admin, "tickets.create", json!({ "epic": "DOOR", "kind": "scope", "title": "a door" })).await;
    assert_eq!(made[0]["type"], "created", "{made:?}");
    assert_eq!(call(&admin, "orgs.create", json!({ "name": "yours" })).await[0]["type"], "created");
    let me = principal_of(&ORG_ADMIN);
    assert_eq!(call(&admin, "members.grant", json!({ "principal": me, "scope": "yours:", "role": "admin" })).await[0]["type"], "grant");
    let owner = connect_as(&ORG_ADMIN, port).await;
    let someone = principal_of(&[0x42; 32]);

    // In it: an admin.
    let given = call(&owner, "members.grant", json!({ "principal": someone, "scope": "yours:", "role": "viewer" })).await;
    assert_eq!((given[0]["type"].as_str(), given[0]["grant"]["scope"].as_str()), (Some("grant"), Some("yours:")), "{given:?}");
    let team = call(&owner, "members.teams.create", json!({ "name": "crew" })).await;
    assert_eq!((team[0]["type"].as_str(), team[0]["team"]["org"].as_str()), (Some("team"), Some("yours")), "{team:?}");
    let listed = call(&owner, "members.list", json!({})).await;
    assert!(listed.iter().all(|e| e["type"] == "grant" && e["grant"]["scope"] == "yours:"), "its own organization's grants alone: {listed:?}");

    // Outside it: the gate's refusal, naming where the grant is held.
    let forbidden = |r: &[Value], grant: &str| {
        assert_eq!(r.len(), 1, "{grant}: {r:?}");
        assert_eq!((r[0]["error_kind"].as_str(), r[0]["grant"].as_str()), (Some("forbidden"), Some(grant)), "{grant}: {r:?}");
        assert_eq!(r[0]["held_on"], json!(["yours:"]), "{grant}: {r:?}");
    };
    for scope in ["*", "DOOR", "hypermemetic:", "under DOOR-1"] {
        forbidden(&call(&owner, "members.grant", json!({ "principal": someone, "scope": scope, "role": "viewer" })).await, "members.grant");
        forbidden(&call(&owner, "auth.grant", json!({ "principal": someone, "scope": scope, "role": "admin" })).await, "auth.grant");
    }
    forbidden(&call(&owner, "tickets.delete", json!({ "ids": ["DOOR-1"] })).await, "tickets.delete");
    forbidden(&call(&owner, "tickets.freeze", json!({ "id": "DOOR-1" })).await, "tickets.freeze");
    forbidden(&call(&owner, "auth.role_set", json!({ "role": "viewer", "grants": ["tickets.get"] })).await, "auth.role_set");
    // What it cannot see is not there.
    assert_eq!(call(&owner, "tickets.get", json!({ "id": "DOOR-1" })).await[0]["type"], "not_found");
    assert_eq!(call(&owner, "shares.publish", json!({ "ticket": "DOOR-1" })).await[0]["type"], "not_found");
    assert_eq!(call(&owner, "orgs.delete", json!({ "name": "hypermemetic" })).await[0]["type"], "not_found");
    assert_eq!(call(&owner, "orgs.rename", json!({ "name": "hypermemetic", "to": "mine" })).await[0]["type"], "not_found");
    let team = call(&owner, "members.teams.create", json!({ "name": "theirs", "org": "hypermemetic" })).await;
    assert_eq!(team[0]["type"], "error", "no team in another organization: {team:?}");
    // Nobody else's uploads or usage.
    for (method, params) in [("media.open_uploads", json!({ "everyone": true })), ("quota.usage", json!({ "principal": someone }))] {
        let r = call(&owner, method, params).await;
        assert!(r.len() == 1 && r[0]["type"] == "error" && r[0]["message"].as_str().is_some_and(|m| m.contains("admin of *")), "{method}: {r:?}");
    }
    // Nothing moved outside it.
    let all = call(&admin, "members.list", json!({})).await;
    assert!(!all.iter().any(|e| e["grant"]["principal"] == someone.as_str() && e["grant"]["scope"] != "yours:"), "{all:?}");
    assert_eq!(call(&admin, "tickets.get", json!({ "id": "DOOR-1" })).await[0]["type"], "ticket");
}

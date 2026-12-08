//! ACCESS-77: an admin of `*` views the app as a member, read-only, in one
//! tab — over the socket, as a page does it.
//!
//! The server is main's in process: the service behind the gate, its
//! upgrade's validator plexus-login's inside [`menger::view_as::ViewAsGate`].
//! The admin asks `session.view_as` for a member by the users page's opaque
//! id; the tab dials its own path (`/ws/as/<nonce>`) with the
//! `menger_view_as` cookie beside the admin's own credential, and is the
//! member, held to `viewer@*`: what the member reads is answered, every
//! write refused — the ceiling's and the signed-in ones alike — and the
//! admin's own connection is still the admin.

mod support;

use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use plexus_rpc::core::plexus::{DynamicHub, SessionValidator};
use plexus_rpc::transport::TransportServer;
use serde_json::{json, Value};
use sha2::Digest;
use std::sync::Arc;

/// The member: a key holding editor on DOCS and nothing else.
const MEMBER: [u8; 32] = [0x11; 32];
/// An admin of DOCS alone.
const SCOPED_ADMIN: [u8; 32] = [0x22; 32];

async fn start_server() -> u16 {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let db_path = dir.path().join("tickets.db");
    let port = support::free_port().await;
    let login = support::Login::new();
    let service = support::service(&db_path, &login).await;
    let gate: Arc<dyn SessionValidator> = Arc::new(menger::view_as::ViewAsGate::new(login.gate(port), login.sessions.clone()));
    let conv = |arc: Arc<DynamicHub>| menger::calls::rpc_module(arc, Default::default()).map_err(|e| anyhow::anyhow!("{e}"));
    tokio::spawn(async move {
        let _keep = dir;
        TransportServer::builder(service, conv).with_websocket(port).with_session_validator(gate).anonymous_view().credential_cookies(["access_token"]).build().await.expect("build server").serve().await.expect("serve");
    });
    port
}

/// The first item a call answers: its data, or the error item whole.
async fn one(c: &WsClient, method: &str, params: Value) -> Value {
    support::call(c, method, params).await.into_iter().next().unwrap_or_else(|| panic!("{method}: no answer"))
}

/// Whether an answer is a refusal: the gate's or the call layer's error
/// item, or an in-band `error`.
fn refused(v: &Value) -> bool {
    v["type"] == "error"
}

/// The users page's id of a principal (ACCESS-65: the directory's).
fn member_id(principal: &str) -> String {
    format!("{:x}", sha2::Sha256::digest(format!("menger/member/{principal}")))
}

/// A tab's socket: its own path, `cookie` as its `Cookie` header.
async fn tab(port: u16, path: &str, cookie: &str) -> Result<WsClient, String> {
    let mut h = HeaderMap::new();
    h.insert("cookie", HeaderValue::from_str(cookie).unwrap());
    WsClientBuilder::default().set_headers(h).build(format!("ws://127.0.0.1:{port}{path}")).await.map_err(|e| e.to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_admin_views_as_a_member_read_only_in_one_tab() {
    let port = start_server().await;
    let admin = support::connect(port).await;
    for (epic, title) in [("DOCS", "the docs"), ("SECRET", "the secret")] {
        let made = one(&admin, "tickets.create", json!({ "epic": epic, "title": title, "kind": "scope" })).await;
        assert_eq!(made["type"], "created", "{made}");
    }
    let member = support::principal_of(&MEMBER);
    for (who, role) in [(&member, "editor"), (&support::principal_of(&SCOPED_ADMIN), "admin")] {
        let g = one(&admin, "members.grant", json!({ "principal": who, "scope": "DOCS", "role": role })).await;
        assert!(!refused(&g), "{g}");
    }
    // The member can write DOCS as themselves: the view's refusal is the view's.
    let own = support::connect_as(&MEMBER, port).await;
    assert_eq!(one(&own, "tickets.create", json!({ "epic": "DOCS", "title": "mine" })).await["type"], "created");

    // A scoped admin is refused by the gate: `everywhere`.
    let scoped = support::connect_as(&SCOPED_ADMIN, port).await;
    let no = one(&scoped, "session.view_as", json!({ "member": member_id(&member) })).await;
    assert!(refused(&no), "an admin of DOCS alone views as no one: {no}");

    // The admin of `*` asks; a team or an unknown id is refused in band.
    let unknown = one(&admin, "session.view_as", json!({ "member": member_id("key:00") })).await;
    assert!(refused(&unknown), "{unknown}");
    let view = one(&admin, "session.view_as", json!({ "member": member_id(&member) })).await;
    assert_eq!(view["type"], "view_as", "{view}");
    let token = view["token"].as_str().unwrap().to_string();
    let until = view["expires_at"].as_i64().unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    assert!((until - now - 30 * 60).abs() < 60, "half an hour: {view}");

    // The tab: its own path, its cookie beside the admin's own credential.
    let admin_session = support::mint_session(port).await;
    let cookie = format!("access_token={admin_session}; menger_view_as={token}");
    let as_member = tab(port, "/ws/as/n0nce", &cookie).await.expect("the view's tab opens");
    let me = one(&as_member, "session.whoami", json!({})).await;
    assert_eq!((me["type"].as_str(), me["principal"].as_str()), (Some("identity"), Some(member.as_str())), "{me}");
    assert_eq!(me["view_as_until"].as_i64(), Some(until), "{me}");

    // It reads what the member reads, and nothing else.
    let rows = support::call(&as_member, "tickets.list", json!({ "summary": true })).await;
    let titles: Vec<&str> = rows.iter().filter_map(|r| r["summary"]["title"].as_str()).collect();
    assert!(titles.contains(&"the docs") && titles.contains(&"mine"), "{rows:?}");
    assert!(!titles.contains(&"the secret"), "the member reads no SECRET: {rows:?}");

    // Every write is refused, and nothing is written.
    for (method, params) in [
        ("tickets.create", json!({ "epic": "DOCS", "title": "as the member" })),
        ("tickets.set_status", json!({ "id": "DOCS-1", "status": "Ready" })),
        ("members.note", json!({ "note": "from the view" })),
        ("members.access.request", json!({ "org": "hypermemetic", "role": "viewer" })),
        ("session.login", json!({})),
        ("session.view_as", json!({ "member": member_id(&member) })),
    ] {
        let answer = one(&as_member, method, params).await;
        assert!(refused(&answer), "{method} from a view: {answer}");
        // The signed-in ones the gate admits whatever the ceiling: the call layer's.
        if ["members.note", "members.access.request", "session.login"].contains(&method) {
            assert!(answer["message"].as_str().is_some_and(|m| m.contains("read-only")), "{method}: {answer}");
        }
    }
    let after = support::call(&admin, "tickets.list", json!({ "summary": true, "filter": "under DOCS" })).await;
    assert!(!after.iter().any(|r| r.to_string().contains("as the member")), "nothing was written: {after:?}");

    // The view's token is no bearer and no access_token: only its tab's cookie opens it.
    let mut bearer = HeaderMap::new();
    bearer.insert("authorization", HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
    let by_bearer = WsClientBuilder::default().set_headers(bearer).build(format!("ws://127.0.0.1:{port}")).await;
    if let Ok(c) = by_bearer {
        let who = one(&c, "session.whoami", json!({})).await;
        assert_ne!(who["principal"].as_str(), Some(member.as_str()), "a bearer view: {who}");
    }
    if let Ok(c) = tab(port, "/", &format!("access_token={token}")).await {
        let who = one(&c, "session.whoami", json!({})).await;
        assert_ne!(who["principal"].as_str(), Some(member.as_str()), "an access_token view: {who}");
    }

    // The admin's own connection, and a tab with the admin's cookie alone, are the admin.
    let admin_me = one(&admin, "session.whoami", json!({})).await;
    assert_eq!(admin_me["principal"].as_str(), Some(support::admin().as_str()), "{admin_me}");
    assert!(admin_me.get("view_as_until").is_none(), "{admin_me}");
    let admin_tab = tab(port, "/ws", &format!("access_token={admin_session}")).await.expect("the admin's tab");
    assert_eq!(one(&admin_tab, "session.whoami", json!({})).await["principal"].as_str(), Some(support::admin().as_str()));

    // ACCESS-77: the person viewed is told — the view is theirs to read, not yet acknowledged.
    let mine = support::call(&own, "views.mine", json!({})).await;
    assert_eq!(mine.len(), 1, "{mine:?}");
    let view_id = mine[0]["view"]["id"].as_str().unwrap().to_string();
    assert!(mine[0]["view"]["viewer"].as_str().is_some_and(|n| !n.is_empty() && !n.contains("key:")), "the viewer by name, never a principal: {mine:?}");
    assert!(mine[0]["view"]["acknowledged_at"].is_null() && mine[0]["view"]["ended"].is_null(), "{mine:?}");
    // The view itself acknowledges nothing and reads no record.
    for (method, params) in [("views.acknowledge", json!({ "id": view_id })), ("views.mine", json!({})), ("audit.mine", json!({}))] {
        let answer = one(&as_member, method, params).await;
        assert!(refused(&answer), "{method} from a view: {answer}");
    }

    // Exit: the view ends, and its cookie opens no one after.
    assert_eq!(one(&as_member, "session.logout", json!({})).await["type"], "logged_out");
    if let Ok(c) = tab(port, "/ws/as/n0nce", &cookie).await {
        let who = one(&c, "session.whoami", json!({})).await;
        assert_ne!(who["type"], "identity", "an ended view is no one: {who}");
    }
    assert_eq!(one(&admin_tab, "session.whoami", json!({})).await["principal"].as_str(), Some(support::admin().as_str()), "the admin is still signed in");

    // ACCESS-77: the trail — every call the view made, in order, the writes refused.
    let trail = one(&own, "views.get", json!({ "id": view_id })).await;
    assert_eq!(trail["type"], "view", "{trail}");
    assert_eq!(trail["view"]["ended"], "exited", "{trail}");
    let calls = trail["view"]["calls"].as_array().unwrap();
    let methods: Vec<&str> = calls.iter().map(|c| c["method"].as_str().unwrap()).collect();
    assert_eq!(methods, [
        "session.whoami", "tickets.list", "tickets.create", "tickets.set_status", "members.note", "members.access.request",
        "session.login", "session.view_as", "views.acknowledge", "views.mine", "audit.mine", "session.logout",
    ], "{trail}");
    let outcome = |m: &str| calls.iter().find(|c| c["method"] == m).map(|c| c["outcome"].as_str().unwrap().to_string()).unwrap();
    for m in ["tickets.create", "tickets.set_status", "members.note", "session.login", "session.view_as", "views.acknowledge"] {
        assert_eq!(outcome(m), "refused", "{m}: {trail}");
    }
    assert_eq!(outcome("tickets.list"), "answered", "{trail}");
    let set = calls.iter().find(|c| c["method"] == "tickets.set_status").unwrap();
    assert_eq!((set["named"][0]["name"].as_str(), set["named"][0]["value"].as_str(), set["error_kind"].as_str()), (Some("id"), Some("DOCS-1"), Some("forbidden")), "{set}");
    assert!(set["acting"].as_str().is_some_and(|n| !n.contains("key:")), "the admin, by name: {set}");
    assert_eq!(set["member"].as_str(), Some(member_id(&member).as_str()), "the member, by the users page's id: {set}");
    assert!(!trail.to_string().contains(&member) && !trail.to_string().contains(&support::admin()), "no principal on the wire: {trail}");

    // Another person reads none of it; the admin of `*` reads it, and lists it by the member's id.
    let third = one(&scoped, "views.get", json!({ "id": view_id })).await;
    assert!(refused(&third), "{third}");
    assert!(refused(&one(&scoped, "views.of", json!({ "member": member_id(&member) })).await));
    assert_eq!(one(&admin, "views.get", json!({ "id": view_id })).await["view"]["calls"].as_array().map(Vec::len), Some(calls.len()));
    let of = support::call(&admin, "views.of", json!({ "member": member_id(&member) })).await;
    assert_eq!(of.len(), 1, "{of:?}");

    // The notice stays until the person acknowledges it, once.
    let ack = one(&own, "views.acknowledge", json!({ "id": view_id })).await;
    assert_eq!(ack["type"], "acknowledged", "{ack}");
    assert!(refused(&one(&admin, "views.acknowledge", json!({ "id": view_id })).await), "only the person viewed acknowledges");
    let after = support::call(&own, "views.mine", json!({})).await;
    assert_eq!(after[0]["view"]["acknowledged_at"], ack["at"], "{after:?}");

    // A view signed out by plexus's own `auth.logout` is exited as `session.logout` exits one.
    let again = one(&admin, "session.view_as", json!({ "member": member_id(&member) })).await;
    let cookie2 = format!("access_token={admin_session}; menger_view_as={}", again["token"].as_str().unwrap());
    let tab2 = tab(port, "/ws/as/n0nce2", &cookie2).await.expect("the second view's tab opens");
    let out = one(&tab2, "auth.logout", json!({})).await;
    assert!(!refused(&out), "{out}");
    let mut ended = Value::Null;
    for _ in 0..50 {
        let views = support::call(&own, "views.mine", json!({})).await;
        ended = views.iter().find(|v| v["view"]["id"] != view_id).map(|v| v["view"]["ended"].clone()).unwrap_or_default();
        if ended == "exited" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(ended, "exited", "auth.logout ends the view");

    // No method deletes or edits a view or a call.
    let schemas = format!("{} {}", one(&admin, "views.schema", json!({})).await, one(&admin, "audit.schema", json!({})).await);
    for word in ["\"delete\"", "\"remove\"", "\"edit\"", "\"update\"", "\"forget\"", "\"clear\""] {
        assert!(!schemas.contains(word), "a method {word}: {schemas}");
    }
}

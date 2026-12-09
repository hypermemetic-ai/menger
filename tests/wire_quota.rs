//! V2-31: `quota` over the real protocol — a real TransportServer, a real
//! WebSocket client, the `menger.call` envelope, the service as `main`
//! builds it (the quota service beside `tickets`, `ui` and `media`, its file
//! beside the tickets file, the built-in free tier): a person's usage with
//! the plan's caps; the tickets service's writes reserved against the
//! author's allowance through the seam — refused typed over it, with
//! nothing written; the effective cap own, else a team's, else the
//! default; the table of everyone, sorted, an admin's; the seam's four
//! methods the server's alone (KEEL-56: refused by each method to anyone short
//! of an admin of everything); parallel reserves near the cap passing what
//! fits; the recount through the stores' own methods; the box guard over a
//! fake disk.

use jsonrpsee::core::client::{Subscription, SubscriptionClientT};
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use menger_quota::{DiskUsage, FakeDisk};
use plexus_rpc::core::plexus::DynamicHub;
use plexus_rpc::transport::TransportServer;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

mod support;

/// An editor on `Q`.
const EDITOR: [u8; 32] = [0xe1; 32];
/// Another editor on `Q`.
const OTHER: [u8; 32] = [0xe2; 32];

/// A server on a throwaway database, as `main` builds it; the box guard
/// reading `disk` when given (else this machine's).
async fn start(disk: Option<Arc<FakeDisk>>) -> u16 {
    start_with(disk, Default::default()).await
}

/// [`start`], the call layer held to `limits`.
async fn start_with(disk: Option<Arc<FakeDisk>>, limits: menger::calls::CallLimits) -> u16 {
    start_full(disk, limits, Vec::new()).await
}

/// [`start_with`], and V2-69: links read from `allow` (a test's own server) although not public.
async fn start_full(disk: Option<Arc<FakeDisk>>, limits: menger::calls::CallLimits, allow: Vec<std::net::SocketAddr>) -> u16 {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let db_path = dir.path().join("tickets.db");
    let port = support::free_port().await;
    let login = support::Login::new();
    let service = match disk {
        None if allow.is_empty() => support::service(&db_path, &login).await,
        disk => {
            let access = login.access.clone();
            let backend = Arc::new(menger::auth_backend::MengerAuth::new(access.clone(), Vec::new(), None, "menger"));
            let ui = menger::UiSetup::beside(&db_path).unwrap();
            let media = menger::MediaSetup::beside(&db_path).unwrap().fetch_allow(allow);
            let quota = menger::QuotaSetup::beside(&db_path).unwrap();
            let quota = match disk {
                Some(disk) => quota.guarding(disk as Arc<dyn DiskUsage>),
                None => quota,
            };
            menger::build_rpc_services(&db_path, None, Default::default(), Vec::new(), access, backend, None, menger::store::BODY_MAX_DEFAULT, ui, media, menger::NotesSetup::beside(&db_path).unwrap(), quota, menger::CodeSetup::beside(&db_path).unwrap(), menger::LogsSetup::beside(&db_path).unwrap(), menger::SharesSetup::beside(&db_path).unwrap(), Vec::new(), |store, access| {
                menger::TicketsActivation::with_access(store, access)
            })
            .await
            .unwrap()
        }
    };
    let gate = login.gate(port);
    let conv = move |arc: Arc<DynamicHub>| menger::calls::rpc_module(arc, limits).map_err(|e| anyhow::anyhow!("{e}"));
    tokio::spawn(async move {
        let _keep = dir;
        TransportServer::builder(service, conv).with_websocket(port).with_session_validator(gate).anonymous_view().build().await.expect("build").serve().await.expect("serve");
    });
    port
}

async fn connect_key(seed: &[u8; 32], port: u16) -> WsClient {
    let url = format!("ws://127.0.0.1:{port}");
    for _ in 0..100 {
        let mut h = HeaderMap::new();
        h.insert("authorization", HeaderValue::from_str(&format!("Bearer {}", support::proof_of(seed, port))).unwrap());
        if let Ok(c) = WsClientBuilder::default().set_headers(h).build(&url).await {
            return c;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("server never came up on {url}");
}

async fn call(client: &WsClient, method: &str, params: Value) -> Subscription<Value> {
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    client.subscribe("menger.call", p, "menger.call_unsub").await.expect("subscribe")
}

/// Every event a call answers with (data items' contents; an error item whole, last).
async fn all(client: &WsClient, method: &str, params: Value) -> Vec<Value> {
    let mut sub = call(client, method, params).await;
    let mut out = Vec::new();
    while let Some(item) = tokio::time::timeout(Duration::from_secs(20), sub.next()).await.expect("an answer") {
        let item = item.unwrap();
        match item["type"].as_str() {
            Some("done") => break,
            Some("data") => out.push(item["content"].clone()),
            _ => {
                out.push(item);
                break;
            }
        }
    }
    out
}

async fn one(client: &WsClient, method: &str, params: Value) -> Value {
    let mut out = all(client, method, params).await;
    assert_eq!(out.len(), 1, "{method}: {out:?}");
    out.remove(0)
}

async fn grant(admin: &WsClient, seed: &[u8; 32], role: &str, scope: &str) {
    let g = one(admin, "auth.grant", json!({ "principal": support::principal_of(seed), "role": role, "scope": scope })).await;
    assert!(g.get("error_kind").is_none(), "{role} on {scope}: {g}");
}

/// One source of a `usage` event.
fn source<'a>(usage: &'a Value, name: &str) -> &'a Value {
    usage["sources"].as_array().unwrap().iter().find(|s| s["source"] == name).unwrap_or_else(|| panic!("{name} in {usage}"))
}

/// A server with `Q`, an editor on it, the admin's and the editor's clients.
async fn with_editor(disk: Option<Arc<FakeDisk>>) -> (WsClient, WsClient, u16) {
    let port = start(disk).await;
    let admin = support::connect(port).await;
    assert_eq!(one(&admin, "tickets.create", json!({"epic": "Q", "title": "q", "kind": "scope"})).await["type"], "created");
    grant(&admin, &EDITOR, "editor", "Q").await;
    let editor = connect_key(&EDITOR, port).await;
    (admin, editor, port)
}

#[tokio::test]
async fn a_person_sees_their_usage_with_the_free_tiers_caps() {
    let (admin, editor, _) = with_editor(None).await;
    let mine = one(&editor, "quota.usage", json!({})).await;
    assert_eq!((mine["type"].as_str(), mine["principal"].as_str(), mine["exempt"].as_bool()), (Some("usage"), Some(support::principal_of(&EDITOR).as_str()), Some(false)), "{mine}");
    assert_eq!(source(&mine, "media.bytes")["cap"], 2_000_000_000u64);
    assert_eq!(source(&mine, "notes.bytes")["cap"], 200_000_000u64);
    assert_eq!(source(&mine, "tickets.bytes")["cap"], 50_000_000u64);
    assert_eq!(source(&mine, "media.fetch.calls")["cap"], 300);
    assert_eq!(source(&mine, "media.fetch.calls")["window"], "day");
    assert_eq!(source(&mine, "media.egress.bytes")["cap"], 2_000_000_000u64);
    assert_eq!(source(&mine, "tickets.count")["cap"], Value::Null, "unlimited");
    assert_eq!(source(&mine, "tickets.bytes")["from"], "default");
    // The operator is exempt: counted, never capped.
    let theirs = one(&admin, "quota.usage", json!({})).await;
    assert_eq!((theirs["exempt"].as_bool(), source(&theirs, "media.bytes")["cap"].clone(), source(&theirs, "media.bytes")["from"].clone()), (Some(true), Value::Null, json!("exempt")));
    // Another's usage is an admin's to read.
    let other = one(&editor, "quota.usage", json!({"principal": support::admin()})).await;
    assert_eq!(other["type"], "error", "{other}");
    assert_eq!(one(&admin, "quota.usage", json!({"principal": support::principal_of(&EDITOR)})).await["type"], "usage");
}

/// `tickets.bytes` is what the store keeps (V2-31's follow-up): each body's
/// content the first time it is kept, and each ticket's current body, its
/// last writer's. A write reserves the delta; one that leaves the body as
/// it was counts nothing — an editor saving the same body all day costs
/// nothing more; over the cap a write is refused typed, nothing written.
#[tokio::test]
async fn a_tickets_write_counts_what_is_stored_and_is_refused_typed_over_the_cap() {
    let (admin, editor, port) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    let bytes = |u: &Value| (source(u, "tickets.bytes")["used"].as_u64().unwrap(), source(u, "tickets.bytes")["held"].as_u64().unwrap());
    let mine = || async { bytes(&one(&editor, "quota.usage", json!({})).await) };
    one(&admin, "quota.set", json!({"principal": me, "source": "tickets.bytes", "cap": "1000"})).await;

    // Born: its content kept once, and it is the current body: 2 × 60.
    let made = one(&editor, "tickets.create", json!({"epic": "Q", "title": "fits", "body": "x".repeat(60)})).await;
    assert_eq!(made["type"], "created", "{made}");
    let id = made["ticket"]["id"].as_str().unwrap().to_string();
    assert_eq!(mine().await, (120, 0));
    assert_eq!(source(&one(&editor, "quota.usage", json!({})).await, "tickets.count")["used"], 1);
    // A shorter body: its content (10) kept, the current body 60 → 10.
    assert_eq!(one(&editor, "tickets.amend", json!({"id": id, "body": "x".repeat(10)})).await["type"], "amended");
    assert_eq!(mine().await, (80, 0), "70 kept + 10 current");
    // The autosave: the same body written again and again counts nothing.
    for _ in 0..25 {
        assert_eq!(one(&editor, "tickets.amend", json!({"id": id, "body": "x".repeat(10)})).await["type"], "amended");
    }
    assert_eq!(mine().await, (80, 0), "an unchanged write keeps nothing");
    // Back to a body kept already, in the same sitting (V2-37): it replaces
    // the revision that alone held the 10, which is let go and credited.
    one(&editor, "tickets.amend", json!({"id": id, "body": "x".repeat(60)})).await;
    assert_eq!(mine().await, (120, 0), "60 kept + 60 current");
    // update's body likewise; a title alone keeps no body.
    assert_eq!(one(&editor, "tickets.update", json!({"id": id, "title": "renamed"})).await["type"], "updated");
    assert_eq!(mine().await, (120, 0));

    // Over the cap: typed, the numbers said, nothing written, nothing held.
    one(&admin, "quota.set", json!({"principal": me, "source": "tickets.bytes", "cap": "140"})).await;
    let over = one(&editor, "tickets.amend", json!({"id": id, "body": "z".repeat(41)})).await;
    assert_eq!((over["type"].as_str(), over["source"].as_str(), over["used"].as_u64(), over["cap"].as_u64(), over["asked"].as_u64()), (Some("over_allowance"), Some("tickets.bytes"), Some(120), Some(140), Some(41)), "{over}");
    assert!(over["message"].as_str().unwrap().contains("nothing was written"));
    assert_eq!(one(&editor, "tickets.get", json!({"id": id})).await["ticket"]["body"], "x".repeat(60));
    let born = one(&editor, "tickets.create", json!({"epic": "Q", "title": "too much", "body": "y".repeat(20)})).await;
    assert_eq!(born["type"], "over_allowance", "{born}");
    assert_eq!(all(&editor, "tickets.find", json!({"query": "too much"})).await[0]["items"], json!([]), "no ticket was made");
    assert_eq!(mine().await, (120, 0));
    let upd = one(&editor, "tickets.update", json!({"id": id, "body": "w".repeat(31)})).await;
    assert_eq!(upd["type"], "over_allowance", "{upd}");

    // Another writer takes the body over: theirs now, its old size credited back.
    one(&admin, "quota.set", json!({"principal": me, "source": "tickets.bytes", "cap": "unlimited"})).await;
    grant(&admin, &OTHER, "editor", "Q").await;
    let other = connect_key(&OTHER, port).await;
    assert_eq!(one(&other, "tickets.amend", json!({"id": id, "body": "o".repeat(20)})).await["type"], "amended");
    assert_eq!(mine().await, (60, 0), "the current body is no longer theirs");
    assert_eq!(bytes(&one(&other, "quota.usage", json!({})).await), (40, 0), "20 kept + 20 current");

    // The store's own count says the same: the recount finds no drift.
    let counted = all(&admin, "tickets.revisions.usage", json!({})).await;
    assert!(counted.contains(&json!({"type": "usage", "principal": me, "count": 1, "bytes": 60})), "{counted:?}");
    assert!(counted.contains(&json!({"type": "usage", "principal": support::principal_of(&OTHER), "count": 0, "bytes": 40})), "{counted:?}");
    let r = all(&admin, "quota.recount", json!({})).await;
    assert!(!r.iter().any(|e| e["type"] == "drift" && e["source"] == "tickets.bytes"), "{r:?}");
}

/// V2-37: an editor autosaving a ticket — 25 different bodies within a
/// minute — keeps one revision for the sitting, not 25 copies, and its
/// allowance counts what is kept: the store's recount agrees.
#[tokio::test]
async fn autosaves_in_one_sitting_keep_one_revision_and_count_what_is_kept() {
    let (admin, editor, _) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    let made = one(&editor, "tickets.create", json!({"epic": "Q", "title": "long", "body": "a".repeat(1000)})).await;
    let id = made["ticket"]["id"].as_str().unwrap().to_string();
    for i in 0..25 {
        let body = format!("{}{i:02}", "a".repeat(1000));
        assert_eq!(one(&editor, "tickets.amend", json!({"id": id, "body": body})).await["type"], "amended");
    }
    let page = all(&editor, "tickets.revisions.list", json!({"id": id})).await;
    let end = page.iter().find(|e| e["type"] == "revisions_end").expect("the end");
    assert_eq!(end["count"], 2, "the birth and the sitting: {page:?}");
    let used = source(&one(&editor, "quota.usage", json!({})).await, "tickets.bytes")["used"].as_u64().unwrap();
    assert_eq!(used, 1000 + 1002 + 1002, "the birth's body, the last save's, the current one");
    let counted = all(&admin, "tickets.revisions.usage", json!({"principal": me})).await;
    assert_eq!(counted, vec![json!({"type": "usage", "principal": me, "count": 1, "bytes": used})]);
    let r = all(&admin, "quota.recount", json!({"principal": me})).await;
    assert_eq!(r.last().unwrap()["drifted"], 0, "{r:?}");
}

#[tokio::test]
async fn the_effective_cap_is_own_else_the_teams_largest_else_the_default() {
    let (admin, editor, _) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    for t in ["crew", "big-crew"] {
        assert_eq!(one(&admin, "members.teams.create", json!({"name": t})).await["type"], "team");
        assert_eq!(one(&admin, "members.teams.add", json!({"team": t, "principal": me})).await["type"], "team_member");
    }
    one(&admin, "quota.set", json!({"team": "crew", "source": "notes.bytes", "cap": "1 GB"})).await;
    one(&admin, "quota.set", json!({"team": "big-crew", "source": "notes.bytes", "cap": "5 GB"})).await;
    let u = one(&editor, "quota.usage", json!({})).await;
    assert_eq!((source(&u, "notes.bytes")["cap"].as_u64(), source(&u, "notes.bytes")["from"].as_str()), (Some(5_000_000_000), Some("team:big-crew")));
    one(&admin, "quota.set", json!({"principal": me, "source": "notes.bytes", "cap": "10 MB"})).await;
    let u = one(&editor, "quota.usage", json!({})).await;
    assert_eq!((source(&u, "notes.bytes")["cap"].as_u64(), source(&u, "notes.bytes")["from"].as_str()), (Some(10_000_000), Some("own")));
    assert_eq!(one(&admin, "quota.set", json!({"principal": me, "source": "notes.bytes", "cap": "clear"})).await["cleared"], true);
    one(&admin, "quota.set", json!({"default": true, "source": "media.bytes", "cap": "7 GB"})).await;
    let u = one(&editor, "quota.usage", json!({})).await;
    assert_eq!(source(&u, "notes.bytes")["from"], "team:big-crew", "cleared: back to the team's");
    assert_eq!((source(&u, "media.bytes")["cap"].as_u64(), source(&u, "media.bytes")["from"].as_str()), (Some(7_000_000_000), Some("default")));
    // Exactly one holder; an unknown source is the parameter's refusal.
    assert_eq!(one(&admin, "quota.set", json!({"principal": me, "team": "crew", "source": "notes.bytes", "cap": "1"})).await["type"], "error");
    let bad = one(&admin, "quota.set", json!({"default": true, "source": "media.nothing", "cap": "1"})).await;
    assert!(bad.to_string().contains("media.nothing"), "{bad}");
    // set is an admin's.
    let refused = one(&editor, "quota.set", json!({"default": true, "source": "media.bytes", "cap": "unlimited"})).await;
    assert!(refused["type"] == "error" || refused.get("error_kind").is_some(), "{refused}");
}

#[tokio::test]
async fn the_table_is_everyone_sorted_with_the_box_first_and_the_total_last() {
    let (admin, editor, port) = with_editor(None).await;
    grant(&admin, &OTHER, "editor", "Q").await;
    let other = connect_key(&OTHER, port).await;
    one(&editor, "tickets.create", json!({"epic": "Q", "title": "small", "body": "a".repeat(10)})).await;
    one(&other, "tickets.create", json!({"epic": "Q", "title": "big", "body": "b".repeat(500)})).await;
    let t = all(&admin, "quota.table", json!({})).await;
    assert_eq!(t[0]["type"], "box", "{t:?}");
    assert!(["ok", "warn", "full", "unknown"].contains(&t[0]["state"].as_str().unwrap()));
    assert_eq!((t[0]["warn_percent"].as_f64(), t[0]["full_percent"].as_f64()), (Some(70.0), Some(85.0)));
    let rows: Vec<&Value> = t.iter().filter(|e| e["type"] == "usage").collect();
    let names: Vec<&str> = rows.iter().map(|r| r["principal"].as_str().unwrap()).collect();
    let (e, o) = (support::principal_of(&EDITOR), support::principal_of(&OTHER));
    let (pe, po) = (names.iter().position(|n| *n == e).unwrap(), names.iter().position(|n| *n == o).unwrap());
    assert!(po < pe, "the most stored first: {names:?}");
    let last = t.last().unwrap();
    assert_eq!(last["type"], "total");
    assert_eq!(last["principals"].as_u64(), Some(rows.len() as u64));
    assert!(last["bytes"].as_u64().unwrap() >= 510);
    let by_name = all(&admin, "quota.table", json!({"sort": "principal"})).await;
    let names: Vec<&str> = by_name.iter().filter(|e| e["type"] == "usage").map(|r| r["principal"].as_str().unwrap()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    // Only principals in an organization.
    let orgs = all(&admin, "orgs.list", json!({})).await;
    let org = orgs.iter().find_map(|o| o["org"]["name"].as_str()).expect("an organization").to_string();
    let t = all(&admin, "quota.table", json!({"org": org})).await;
    assert!(t.iter().any(|r| r["principal"] == e) && t.iter().any(|r| r["principal"] == o), "{t:?}");
    let t = all(&admin, "quota.table", json!({"org": "nowhere"})).await;
    assert_eq!(t.last().unwrap()["principals"], 0, "{t:?}");
    // An editor is refused.
    let refused = all(&editor, "quota.table", json!({})).await;
    assert!(refused[0]["type"] == "error" || refused[0].get("error_kind").is_some(), "{refused:?}");
}

#[tokio::test]
async fn the_seams_methods_are_the_servers_alone_and_parallel_reserves_pass_what_fits() {
    let (admin, editor, _) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    let refused = one(&editor, "quota.reserve", json!({"principal": me, "source": "media.bytes", "amount": 1})).await;
    assert_eq!(refused["error_kind"], "forbidden", "{refused}");
    one(&admin, "quota.set", json!({"principal": me, "source": "tickets.count", "cap": "10"})).await;
    // 30 at once over the wire, 10 fit.
    let asks = (0..30).map(|_| one(&admin, "quota.reserve", json!({"principal": me, "source": "tickets.count", "amount": 1})));
    let answers = futures::future::join_all(asks).await;
    let held: Vec<&Value> = answers.iter().filter(|a| a["type"] == "reserved").collect();
    assert_eq!(held.len(), 10, "{answers:?}");
    assert!(answers.iter().filter(|a| a["type"] != "reserved").all(|a| a["type"] == "over_allowance" && a["cap"] == 10));
    // Commit half, release half: used counts the committed once.
    for (i, h) in held.iter().enumerate() {
        let t = h["ticket"].as_str().unwrap();
        let (m, ty) = if i % 2 == 0 { ("quota.commit", "committed") } else { ("quota.release", "released") };
        assert_eq!(one(&admin, m, json!({"ticket": t})).await["type"], ty);
        assert_eq!(one(&admin, m, json!({"ticket": t})).await["type"], "error", "once");
    }
    let u = one(&admin, "quota.usage", json!({"principal": me})).await;
    assert_eq!((source(&u, "tickets.count")["used"].as_u64(), source(&u, "tickets.count")["held"].as_u64()), (Some(5), Some(0)));
    let c = one(&admin, "quota.credit", json!({"principal": me, "source": "tickets.count", "amount": 2})).await;
    assert_eq!(c, json!({"type": "credited", "principal": me, "source": "tickets.count", "used": 3}));
    // An unknown source is refused.
    let bad = one(&admin, "quota.reserve", json!({"principal": me, "source": "lasers", "amount": 1})).await;
    assert!(bad.to_string().contains("lasers"), "{bad}");
}

/// KEEL-56: an admin of one shortcode.
const SCOPED: [u8; 32] = [0xa1; 32];
/// KEEL-56: an organization's admin.
const ORG_ADMIN: [u8; 32] = [0xa2; 32];
/// KEEL-56: an admin of everything, signing in with a session capped to one shortcode.
const CAPPED: [u8; 32] = [0xa3; 32];

/// A client carrying a minted session's token.
async fn connect_session(token: &str, port: u16) -> WsClient {
    let mut h = HeaderMap::new();
    h.insert("authorization", HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
    WsClientBuilder::default().set_headers(h).build(format!("ws://127.0.0.1:{port}")).await.expect("a session's socket")
}

/// KEEL-56: the seam's four move anyone's allowance — a hold against it, a
/// count, a hold let go, usage given back — so each is refused to everyone
/// short of an admin of everything: an editor, an admin of one shortcode, an
/// organization's admin, and a session capped to one shortcode. KEEL-48:
/// refused by the gate (`everywhere`), `forbidden` on `*`, before the method
/// runs. Nothing moves; an editor's own write is still counted through the
/// seam, which asks as the server.
#[tokio::test]
async fn the_seams_four_are_refused_to_all_but_an_admin_of_everything() {
    let (admin, editor, port) = with_editor(None).await;
    grant(&admin, &SCOPED, "admin", "Q").await;
    let org = one(&admin, "orgs.create", json!({"name": "acme", "admin": support::principal_of(&ORG_ADMIN)})).await;
    assert!(org.get("error_kind").is_none() && org["type"] != "error", "{org}");
    grant(&admin, &CAPPED, "admin", "*").await;
    let token = support::mint_session_with(&CAPPED, port, json!({"ceiling": ["admin@Q"]})).await;
    let callers = [
        ("an editor", editor),
        ("an admin of Q", connect_key(&SCOPED, port).await),
        ("an organization's admin", connect_key(&ORG_ADMIN, port).await),
        ("a session capped to Q", connect_session(&token, port).await),
    ];
    let me = support::principal_of(&EDITOR);
    let hold = one(&admin, "quota.reserve", json!({"principal": me, "source": "media.bytes", "amount": 10})).await;
    let ticket = hold["ticket"].as_str().unwrap_or_else(|| panic!("{hold}")).to_string();
    let before = one(&admin, "quota.usage", json!({"principal": me})).await;
    for (who, c) in &callers {
        for (m, params) in [
            ("quota.reserve", json!({"principal": me, "source": "media.bytes", "amount": 1})),
            ("quota.commit", json!({"ticket": ticket})),
            ("quota.release", json!({"ticket": ticket})),
            ("quota.credit", json!({"principal": me, "source": "tickets.count", "amount": 1})),
        ] {
            let refused = one(c, m, params).await;
            assert_eq!(refused["type"], "error", "{who}, {m}: {refused}");
            assert_eq!(refused["error_kind"], "forbidden", "{who}, {m}: refused by the gate: {refused}");
            if *who != "an editor" {
                // KEEL-48: admin somewhere is not admin on `*` — the gate says where it is needed.
                assert_eq!(refused["scope"], "*", "{who}, {m}: on `*`: {refused}");
            }
        }
    }
    assert_eq!(one(&admin, "quota.usage", json!({"principal": me})).await, before, "nothing moved");
    assert_eq!(one(&admin, "quota.commit", json!({"ticket": ticket})).await["type"], "committed", "the hold is the admin's to count");
    // The seam still counts an editor's own write: it asks as the server.
    let editor = connect_key(&EDITOR, port).await;
    let was = source(&one(&editor, "quota.usage", json!({})).await, "tickets.count")["used"].as_u64().unwrap();
    assert_eq!(one(&editor, "tickets.create", json!({"epic": "Q", "title": "counted", "kind": "build", "parent": "Q-1"})).await["type"], "created");
    let now = source(&one(&editor, "quota.usage", json!({})).await, "tickets.count")["used"].as_u64().unwrap();
    assert_eq!(now, was + 1, "an editor's ticket is counted through the seam");
}

#[tokio::test]
async fn recount_rebuilds_from_the_stores_and_reports_drift() {
    let (admin, editor, _) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    let made = one(&editor, "tickets.create", json!({"epic": "Q", "title": "one", "body": "a".repeat(100)})).await;
    one(&editor, "tickets.amend", json!({"id": made["ticket"]["id"], "body": "b".repeat(40)})).await;
    // The store's own count, over the wire.
    let counted = all(&admin, "tickets.revisions.usage", json!({"principal": me})).await;
    assert_eq!(counted, vec![json!({"type": "usage", "principal": me, "count": 1, "bytes": 180})], "100 and 40 kept, 40 current");
    assert_eq!(all(&editor, "tickets.revisions.usage", json!({})).await[0]["error_kind"], "forbidden", "an admin's");
    // In step: no drift.
    let r = all(&admin, "quota.recount", json!({"principal": me})).await;
    let done = r.last().unwrap();
    assert_eq!((done["type"].as_str(), done["drifted"].as_u64()), (Some("recounted"), Some(0)), "{r:?}");
    assert!(done["sources"].as_array().unwrap().contains(&json!("tickets.bytes")));
    assert_eq!(done["not_counted"], json!([]), "every store answers: {done}");
    // Drift (a credit the stores never saw), found and set back.
    one(&admin, "quota.credit", json!({"principal": me, "source": "tickets.bytes", "amount": 40})).await;
    let r = all(&admin, "quota.recount", json!({})).await;
    assert!(r.contains(&json!({"type": "drift", "principal": me, "source": "tickets.bytes", "was": 140, "counted": 180})), "{r:?}");
    let u = one(&editor, "quota.usage", json!({})).await;
    assert_eq!(source(&u, "tickets.bytes")["used"].as_u64(), Some(180));
    assert_eq!(all(&editor, "quota.recount", json!({})).await[0]["type"], "error", "an admin's");
}

#[tokio::test]
async fn the_box_guard_refuses_the_capped_past_the_full_line_never_an_admin() {
    let disk = Arc::new(FakeDisk::at(50.0));
    let (admin, editor, _) = with_editor(Some(disk.clone())).await;
    assert_eq!(all(&admin, "quota.table", json!({})).await[0]["state"], "ok");
    disk.set(72.0);
    assert_eq!(all(&admin, "quota.table", json!({})).await[0]["state"], "warn", "admins warned from 70%");
    assert_eq!(one(&editor, "tickets.create", json!({"epic": "Q", "title": "still", "body": "ok"})).await["type"], "created", "a warning refuses nothing");
    disk.set(86.0);
    let full = one(&editor, "tickets.create", json!({"epic": "Q", "title": "no room", "body": "x"})).await;
    assert_eq!((full["type"].as_str(), full["used_percent"].as_f64(), full["full_percent"].as_f64()), (Some("box_full"), Some(86.0), Some(85.0)), "{full}");
    let t = all(&admin, "quota.table", json!({})).await;
    assert_eq!((t[0]["state"].as_str(), t[0]["used_percent"].as_f64()), (Some("full"), Some(86.0)));
    assert_eq!(one(&admin, "tickets.create", json!({"epic": "Q", "title": "the admin", "body": "x"})).await["type"], "created", "an admin of * still writes");
    disk.set(60.0);
    assert_eq!(one(&editor, "tickets.create", json!({"epic": "Q", "title": "room again", "body": "x"})).await["type"], "created");
}

/// The write rate (the call layer's bucket, per principal): past it a
/// write is answered `too_many_writes` with how long to wait, unrun; reads
/// are never held; another principal has its own bucket.
#[tokio::test]
async fn writes_past_the_rate_are_answered_too_many_writes_and_not_run() {
    let port = start_with(None, menger::calls::CallLimits { writes_per_second: 2, ..Default::default() }).await;
    let admin = support::connect(port).await;
    assert_eq!(one(&admin, "tickets.create", json!({"epic": "R", "title": "r", "kind": "scope"})).await["type"], "created");
    grant(&admin, &EDITOR, "editor", "R").await;
    grant(&admin, &OTHER, "editor", "R").await;
    let (editor, other) = (connect_key(&EDITOR, port).await, connect_key(&OTHER, port).await);
    // Eight at once: the burst (twice the rate) passes, the rest wait.
    let answers = futures::future::join_all((0..8).map(|i| one(&editor, "tickets.create", json!({"epic": "R", "title": format!("r{i}")})))).await;
    let made = answers.iter().filter(|a| a["type"] == "created").count();
    let held: Vec<&Value> = answers.iter().filter(|a| a["error_kind"] == "too_many_writes").collect();
    assert!((4..=5).contains(&made), "a burst of twice the rate passes: {answers:?}");
    assert_eq!(made + held.len(), 8, "{answers:?}");
    assert!(held.iter().all(|h| h["retry_after_ms"].as_u64().is_some_and(|ms| ms > 0 && ms <= 500) && h["recoverable"] == true), "{held:?}");
    // Nothing held was written.
    let listed = all(&editor, "tickets.list", json!({"epic": "R", "summary": true})).await;
    let rows: usize = listed.iter().filter(|e| e["type"] == "rows").map(|e| e["items"].as_array().map_or(0, Vec::len)).sum();
    assert_eq!(rows, made + 1, "{listed:?}");
    // Reads are never held.
    for _ in 0..20 {
        assert_eq!(one(&editor, "tickets.health", json!({})).await["type"], "health");
    }
    // Another principal has a bucket of its own; an admin of * none.
    assert_eq!(one(&other, "tickets.create", json!({"epic": "R", "title": "mine"})).await["type"], "created");
    // Cancel spends the uploader's write token, even when the id names nothing.
    let missing = "0".repeat(32);
    let cancels = futures::future::join_all((0..8).map(|_| one(&other, "media.cancel", json!({"upload":missing})))).await;
    let passed = cancels.iter().filter(|e| **e == json!({"type":"not_found", "upload":missing})).count();
    let limited = cancels.iter().filter(|e| e["error_kind"] == "too_many_writes").count();
    assert!(passed > 0 && limited > 0, "{cancels:?}");
    assert_eq!(passed + limited, 8);
    let reads = futures::future::join_all((0..8).map(|_| one(&other, "media.open_uploads", json!({})))).await;
    assert!(reads.iter().all(|r| *r == json!({"type":"end", "uploads":0, "held":0})), "{reads:?}");
    let admins = futures::future::join_all((0..12).map(|i| one(&admin, "tickets.create", json!({"epic": "R", "title": format!("a{i}")})))).await;
    assert!(admins.iter().all(|a| a["type"] == "created"), "{admins:?}");
    // And it fills again with time.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    assert_eq!(one(&editor, "tickets.create", json!({"epic": "R", "title": "later"})).await["type"], "created");
}

/// The media service's allowance is the quota service (EDITOR-10's call
/// site): a put counts its bytes against the uploader, the same file again nothing,
/// a put past the cap is refused with the numbers and nothing kept; the
/// recount reads media's own count (`media.usage { everyone }`).
#[tokio::test]
async fn an_upload_is_counted_against_the_uploader_and_refused_past_the_cap() {
    use base64::Engine;
    let (admin, editor, _) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let (a, b) = (vec![1u8; 600], vec![2u8; 600]);
    one(&admin, "quota.set", json!({"principal": me, "source": "media.bytes", "cap": "2000"})).await;
    let kept = one(&editor, "media.put", json!({"data": b64(&a), "name": "a.bin"})).await;
    assert_eq!(kept["type"], "stored", "{kept}");
    let u = one(&editor, "quota.usage", json!({})).await;
    assert_eq!((source(&u, "media.bytes")["used"].as_u64(), source(&u, "media.bytes")["held"].as_u64()), (Some(600), Some(0)));
    // The same bytes again: a duplicate, nothing more counted.
    assert_eq!(one(&editor, "media.put", json!({"data": b64(&a)})).await["duplicate"], true);
    assert_eq!(source(&one(&editor, "quota.usage", json!({})).await, "media.bytes")["used"].as_u64(), Some(600));
    // Past the cap: refused, its numbers said, nothing kept.
    one(&admin, "quota.set", json!({"principal": me, "source": "media.bytes", "cap": "1000"})).await;
    let over = one(&editor, "media.put", json!({"data": b64(&b), "name": "b.bin"})).await;
    assert_eq!((over["type"].as_str(), over["reason"].as_str(), over["max"].as_u64()), (Some("refused"), Some("over_allowance"), Some(400)), "{over}");
    let m = over["message"].as_str().unwrap();
    assert!(m.contains("600 B used of 1 KB") && m.contains("603 B more") && m.contains("nothing was kept"), "{m}");
    assert_eq!(one(&editor, "media.usage", json!({})).await["bytes"], 600);
    // Every uploader's charge is an admin's to read; the recount reads it.
    assert_eq!(one(&editor, "media.usage", json!({"everyone": true})).await["type"], "error");
    assert_eq!(
        all(&admin, "media.usage", json!({"everyone": true})).await,
        vec![json!({"type": "usage", "principal": me, "files": 1, "bytes": 600}), json!({"type": "unattributed", "files": 0, "bytes": 0})]
    );
    one(&admin, "quota.credit", json!({"principal": me, "source": "media.bytes", "amount": 600})).await;
    let r = all(&admin, "quota.recount", json!({"principal": me})).await;
    assert!(r.contains(&json!({"type": "drift", "principal": me, "source": "media.bytes", "was": 0, "counted": 600})), "{r:?}");
    let done = r.last().unwrap();
    assert!(done["sources"].as_array().unwrap().contains(&json!("media.bytes")), "{done}");
    assert!(done["not_counted"].as_array().unwrap().iter().all(|n| !n.as_str().unwrap().starts_with("media.")), "{done}");
}

/// A file served at `http://<addr>/<anything>` — `body` as `mime` — for a
/// fetch or an unfurl to read.
async fn serve_file(mime: &'static str, body: Vec<u8>) -> std::net::SocketAddr {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = l.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut c, _)) = l.accept().await {
            let body = body.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let _ = c.read(&mut buf).await;
                let head = format!("HTTP/1.1 200 OK\r\ncontent-type: {mime}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", body.len());
                let _ = c.write_all(head.as_bytes()).await;
                let _ = c.write_all(&body).await;
            });
        }
    });
    at
}

/// A PNG's first bytes, and `pad` more — what the media service sniffs as an image.
fn png(pad: usize) -> Vec<u8> {
    let mut b = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&1u32.to_be_bytes());
    b.extend_from_slice(&1u32.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0]);
    b.extend(std::iter::repeat_n(7u8, pad));
    b
}

/// V2-69: the owner's paths, as an admin of `*` (exempt: counted, never
/// capped) — a put; a fetch (what the editor's paste of a page's images and
/// a drag from another tab call), which kept a file and charged no one's
/// storage before; a duplicate of a file another kept, which charged the
/// second keeper nothing — each now charged to whoever keeps it, so
/// `quota.usage`, `media.usage` and the recount agree (no drift); a link's
/// preview is no one's, and the recount says so.
#[tokio::test]
async fn every_file_kept_is_charged_to_whoever_keeps_it() {
    use base64::Engine;
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let image = png(1000);
    let at = serve_file("image/png", image.clone()).await;
    let preview = serve_file("image/png", png(2000)).await;
    let port = start_full(None, Default::default(), vec![at, preview]).await;
    let admin = support::connect(port).await;
    assert_eq!(one(&admin, "tickets.create", json!({"epic": "Q", "title": "q", "kind": "scope"})).await["type"], "created");
    grant(&admin, &EDITOR, "editor", "Q").await;
    let editor = connect_key(&EDITOR, port).await;
    let used = |u: &Value| source(u, "media.bytes")["used"].as_u64().unwrap();
    let mine = || async { used(&one(&admin, "quota.usage", json!({})).await) };
    let put = one(&admin, "media.put", json!({"data": b64(&png(600)), "ticket": "Q-1"})).await;
    assert_eq!(put["type"], "stored", "{put}");
    let mut want = put["bytes"].as_u64().unwrap();
    assert_eq!(mine().await, want, "a put");
    let fetched = one(&admin, "media.fetch", json!({"url": format!("http://{at}/a.png"), "ticket": "Q-1"})).await;
    assert_eq!((fetched["type"].as_str(), fetched["bytes"].as_u64()), (Some("stored"), Some(image.len() as u64)), "{fetched}");
    want += image.len() as u64;
    assert_eq!(mine().await, want, "a fetch: its file is the fetcher's storage");
    let day = one(&admin, "quota.usage", json!({})).await;
    assert_eq!((source(&day, "media.fetch.calls")["used"].as_u64(), source(&day, "media.fetch.bytes")["used"].as_u64()), (Some(1), Some(image.len() as u64)));
    // The same file again: not twice.
    one(&admin, "media.fetch", json!({"url": format!("http://{at}/a.png")})).await;
    assert_eq!(mine().await, want, "kept already: not charged twice");
    // A file the editor kept first, put by the owner too: charged to both.
    let x = png(800);
    let theirs = one(&editor, "media.put", json!({"data": b64(&x)})).await;
    let n = theirs["bytes"].as_u64().unwrap();
    let dup = one(&admin, "media.put", json!({"data": b64(&x)})).await;
    assert_eq!(dup["duplicate"], true, "{dup}");
    want += n;
    assert_eq!(mine().await, want, "a duplicate: the owner keeps it too");
    assert_eq!(used(&one(&editor, "quota.usage", json!({})).await), n);
    // The media service's own reads say the same, and the recount moves nothing.
    assert_eq!(one(&admin, "media.usage", json!({})).await["bytes"].as_u64(), Some(want));
    let r = all(&admin, "quota.recount", json!({})).await;
    assert!(!r.iter().any(|e| e["type"] == "drift" && e["source"] == "media.bytes"), "no drift: {r:?}");
    // A link's preview: kept as anyone's, charged to no one, and said.
    let card = one(&admin, "media.unfurl", json!({"url": format!("http://{preview}/b.png")})).await;
    assert!(card["image"].is_string(), "{card}");
    assert_eq!(mine().await, want, "a preview is no one's storage");
    let done = all(&admin, "quota.recount", json!({})).await.pop().unwrap();
    let said = done["not_counted"].as_array().unwrap().iter().filter_map(Value::as_str).find(|n| n.starts_with("media.usage")).map(str::to_string);
    assert!(said.as_deref().is_some_and(|s| s.contains("1 file(s)") && s.contains("no one to charge")), "{done}");
}

/// The notes service's meter is the quota service (V2-29's call site): a
/// note made counts one `notes.count` and its body's bytes, every change
/// its bytes; past the cap the write is `refused { reason: quota }` with the
/// numbers, nothing written; the recount reads `notes.usage { everyone }`.
#[tokio::test]
async fn a_note_is_counted_against_its_writer_and_refused_past_the_cap() {
    let port = start(None).await;
    let admin = support::connect(port).await;
    grant(&admin, &OTHER, "editor", "*").await;
    let writer = connect_key(&OTHER, port).await;
    let me = support::principal_of(&OTHER);
    let made = one(&writer, "notes.create", json!({"title": "kiln notes", "body": "a".repeat(300)})).await;
    assert_eq!(made["type"], "created", "{made}");
    let u = one(&writer, "quota.usage", json!({})).await;
    let first = source(&u, "notes.bytes")["used"].as_u64().unwrap();
    assert_eq!((source(&u, "notes.count")["used"].as_u64(), source(&u, "notes.bytes")["held"].as_u64()), (Some(1), Some(0)));
    assert!((300..400).contains(&first), "the body's change, as kept: {first}");
    let id = made["note"]["id"].as_str().unwrap().to_string();
    let body = format!("{}{}", "a".repeat(300), "b".repeat(50));
    let saved = one(&writer, "notes.save", json!({"id": id, "body": body})).await;
    assert_eq!(saved["type"], "saved", "{saved}");
    let grown = source(&one(&writer, "quota.usage", json!({})).await, "notes.bytes")["used"].as_u64().unwrap();
    assert!(grown > first, "a change counts its bytes: {grown}");
    // Capped where it stands: the next change is refused, said with the numbers.
    one(&admin, "quota.set", json!({"principal": me, "source": "notes.bytes", "cap": grown.to_string()})).await;
    let over = one(&writer, "notes.save", json!({"id": id, "body": "c".repeat(400)})).await;
    assert_eq!((over["type"].as_str(), over["reason"].as_str()), (Some("refused"), Some("quota")), "{over}");
    assert!(over["message"].as_str().unwrap().contains(&format!("used of {grown} B")) || over["message"].as_str().unwrap().contains("used of"), "{over}");
    assert_eq!(one(&writer, "notes.get", json!({"id": id})).await["note"]["body"], body, "nothing written");
    one(&admin, "quota.set", json!({"principal": me, "source": "notes.count", "cap": "1"})).await;
    let second = one(&writer, "notes.create", json!({"title": "another"})).await;
    assert_eq!(second["reason"], "quota", "{second}");
    // The store's own count, and the recount by it.
    let counted = all(&admin, "notes.usage", json!({"everyone": true})).await;
    assert_eq!(counted, vec![json!({"type": "usage", "principal": me, "count": 1, "bytes": grown})]);
    assert_eq!(all(&writer, "notes.usage", json!({"everyone": true})).await[0]["type"], "error", "an admin's");
    one(&admin, "quota.credit", json!({"principal": me, "source": "notes.bytes", "amount": 100})).await;
    let r = all(&admin, "quota.recount", json!({"principal": me})).await;
    assert!(r.contains(&json!({"type": "drift", "principal": me, "source": "notes.bytes", "was": grown - 100, "counted": grown})), "{r:?}");
    assert_eq!(r.last().unwrap()["not_counted"], json!([]), "every store answers now");
}

/// V2-39: `questions.count` counts — `notes.ask` reserves one for the asker
/// before the question is kept and commits it after; a refused ask (a range
/// not in the text) releases it; past the cap the ask is `refused {
/// over_allowance }` with the numbers and no thread is kept.
#[tokio::test]
async fn a_question_is_counted_against_its_asker_and_refused_past_the_cap() {
    let port = start(None).await;
    let admin = support::connect(port).await;
    grant(&admin, &OTHER, "editor", "*").await;
    let asker = connect_key(&OTHER, port).await;
    let me = support::principal_of(&OTHER);
    one(&admin, "quota.set", json!({"principal": me, "source": "questions.count", "cap": "1"})).await;
    let made = one(&asker, "notes.create", json!({"title": "kiln notes", "body": "Fire twice a week."})).await;
    let id = made["note"]["id"].as_str().unwrap().to_string();
    let questions = || async { let u = one(&asker, "quota.usage", json!({})).await; (source(&u, "questions.count")["used"].as_u64(), source(&u, "questions.count")["held"].as_u64()) };
    // A refused ask holds nothing.
    let bad = one(&asker, "notes.ask", json!({"id": id, "from": 10, "to": 2, "text": "backwards?"})).await;
    assert_eq!(bad["type"], "error", "{bad}");
    assert_eq!(questions().await, (Some(0), Some(0)), "released");
    // The first: kept and counted.
    let asked = one(&asker, "notes.ask", json!({"id": id, "from": 0, "to": 4, "text": "Twice?"})).await;
    assert_eq!(asked["type"], "asked", "{asked}");
    assert_eq!(questions().await, (Some(1), Some(0)));
    // The second: over the cap, typed, nothing kept.
    let over = one(&asker, "notes.ask", json!({"id": id, "from": 5, "to": 10, "text": "Which days?"})).await;
    assert_eq!((over["type"].as_str(), over["reason"].as_str()), (Some("refused"), Some("over_allowance")), "{over}");
    assert!(over["message"].as_str().unwrap().contains("nothing was written"), "{over}");
    let threads = all(&asker, "notes.threads", json!({"id": id})).await;
    assert_eq!(threads.iter().filter(|t| t["type"] == "thread").count(), 1, "{threads:?}");
    assert_eq!(questions().await, (Some(1), Some(0)));
}

/// `notes.bytes` is the update log as stored: a squash folds changes into a
/// snapshot, shares its bytes among the authors by what each wrote, and
/// credits back what the log shrank by; the recount agrees.
#[tokio::test]
async fn a_squash_gives_back_what_the_log_shrank_by() {
    let port = start(None).await;
    let admin = support::connect(port).await;
    grant(&admin, &OTHER, "editor", "*").await;
    grant(&admin, &EDITOR, "editor", "*").await;
    let (a, b) = (connect_key(&OTHER, port).await, connect_key(&EDITOR, port).await);
    let (pa, pb) = (support::principal_of(&OTHER), support::principal_of(&EDITOR));
    let notes = |u: &Value| source(u, "notes.bytes")["used"].as_u64().unwrap();
    let made = one(&a, "notes.create", json!({"title": "kiln", "body": "a".repeat(200)})).await;
    let id = made["note"]["id"].as_str().unwrap().to_string();
    let mut body = "a".repeat(200);
    for i in 0..12 {
        body = format!("{body} {i}{}", "b".repeat(30));
        let w = if i % 2 == 0 { &a } else { &b };
        assert_eq!(one(w, "notes.save", json!({"id": id, "body": body})).await["type"], "saved");
    }
    let before = (notes(&one(&a, "quota.usage", json!({})).await), notes(&one(&b, "quota.usage", json!({})).await));
    let history = all(&admin, "notes.history", json!({"id": id, "limit": 100})).await;
    let last = history.iter().filter_map(|h| h["change"]["seq"].as_u64()).max().unwrap();
    let squashed = one(&admin, "notes.squash", json!({"id": id, "until": last})).await;
    assert_eq!(squashed["type"], "squashed", "{squashed}");
    let after = (notes(&one(&a, "quota.usage", json!({})).await), notes(&one(&b, "quota.usage", json!({})).await));
    assert!(after.0 < before.0 && after.1 < before.1, "the log shrank, and each author got bytes back: {before:?} → {after:?}");
    let counted = all(&admin, "notes.usage", json!({"everyone": true})).await;
    let of = |p: &str| counted.iter().find(|c| c["principal"] == p).map(|c| (c["count"].as_u64().unwrap(), c["bytes"].as_u64().unwrap()));
    assert_eq!(of(&pa), Some((1, after.0)), "the creator keeps its count through the squash: {counted:?}");
    assert_eq!(of(&pb), Some((0, after.1)), "{counted:?}");
    let r = all(&admin, "quota.recount", json!({})).await;
    assert!(!r.iter().any(|e| e["type"] == "drift" && e["source"].as_str().unwrap().starts_with("notes.")), "{r:?}");
}

/// The connections a principal holds (V2-31's follow-up): a person's limit,
/// an agent key's (`key:`) its own, an admin of `*` none — made by menger's
/// call layer at a connection's first call, the one past it answered
/// `too_many_connections` and closed.
#[tokio::test]
async fn an_agents_key_has_its_own_connection_limit_and_an_admin_none() {
    let limits = menger::calls::CallLimits { per_principal: 1, per_agent: 3, ..Default::default() };
    let port = start_with(None, limits).await;
    let admin = support::connect(port).await;
    grant(&admin, &EDITOR, "editor", "*").await;
    let mut agents = Vec::new();
    for i in 0..3 {
        let c = connect_key(&EDITOR, port).await;
        assert_eq!(one(&c, "tickets.health", json!({})).await["type"], "health", "agent connection {i}");
        agents.push(c);
    }
    let fourth = connect_key(&EDITOR, port).await;
    let refused = one(&fourth, "tickets.health", json!({})).await;
    assert_eq!((refused["error_kind"].as_str(), refused["max"].as_u64()), (Some("too_many_connections"), Some(3)), "a key's own limit, not a person's 1: {refused}");
    // Its seat came back when one closed.
    drop(agents.pop());
    tokio::time::sleep(Duration::from_millis(300)).await;
    let again = connect_key(&EDITOR, port).await;
    assert_eq!(one(&again, "tickets.health", json!({})).await["type"], "health", "a closed connection gives its seat back");
    // An admin of * holds as many as it opens.
    let mut admins = Vec::new();
    for _ in 0..6 {
        let c = support::connect(port).await;
        assert_eq!(one(&c, "tickets.health", json!({})).await["type"], "health");
        admins.push(c);
    }
}

/// V2-70: `quota.history` — a point per source per day, then `end`: today's
/// is what `usage` says now, the days before nothing; another's, or
/// everyone's, an admin's of `*` (the system's sum per day); `days` typed
/// (1 to 730). Each store answers by day (`daily: true`), what the recount
/// backfills the past from — summed, what it answers whole.
#[tokio::test]
async fn history_is_a_point_a_day_yours_and_the_systems_an_admins() {
    use base64::Engine;
    let (admin, editor, _) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    let body = "y".repeat(1000);
    assert_eq!(one(&editor, "tickets.create", json!({"epic": "Q", "title": "kept", "body": body})).await["type"], "created");
    let png = png(500);
    one(&admin, "media.put", json!({"data": base64::engine::general_purpose::STANDARD.encode(&png)})).await;
    let h = all(&editor, "quota.history", json!({"days": 3})).await;
    let end = h.last().unwrap();
    assert_eq!((end["type"].as_str(), end["principal"].as_str(), end["everyone"].as_bool(), end["days"].as_u64()), (Some("end"), Some(me.as_str()), Some(false), Some(3)), "{end}");
    let points: Vec<&Value> = h.iter().filter(|e| e["type"] == "point").collect();
    assert_eq!(points.len(), 3 * 11, "every historical source, every day");
    let tb: Vec<&Value> = points.iter().copied().filter(|p| p["source"] == "tickets.bytes").collect();
    let used = source(&one(&editor, "quota.usage", json!({})).await, "tickets.bytes")["used"].as_u64().unwrap();
    assert_eq!(tb.iter().map(|p| p["used"].as_u64().unwrap()).collect::<Vec<_>>(), vec![0, 0, used], "today's is now; before, nothing");
    assert_eq!((tb[2]["day"].as_str(), end["to"].as_str()), (end["to"].as_str(), tb[2]["day"].as_str()));
    assert!(tb[2]["day"].as_str().unwrap().len() == 10 && !tb[2]["estimate"].as_bool().unwrap());
    // One source alone.
    let one_src = all(&editor, "quota.history", json!({"days": 2, "source": "tickets.count"})).await;
    assert_eq!(one_src.iter().filter(|e| e["type"] == "point").map(|e| e["used"].as_u64().unwrap()).collect::<Vec<_>>(), vec![0, 1]);
    // Another's, or everyone's: an admin's.
    for asked in [json!({"principal": support::admin()}), json!({"everyone": true})] {
        let r = one(&editor, "quota.history", asked.clone()).await;
        assert_eq!(r["type"], "error", "{asked}: {r}");
    }
    let sys = all(&admin, "quota.history", json!({"everyone": true, "days": 1, "source": "media.bytes"})).await;
    assert_eq!(sys[0]["used"].as_u64(), Some(png.len() as u64), "{sys:?}");
    assert_eq!((sys[1]["everyone"].as_bool(), sys[1]["principal"].clone()), (Some(true), Value::Null));
    let theirs = all(&admin, "quota.history", json!({"principal": me, "days": 1, "source": "tickets.bytes"})).await;
    assert_eq!(theirs[0]["used"].as_u64(), Some(used));
    // days is typed: past 730, refused before the method runs.
    let bad = all(&editor, "quota.history", json!({"days": 731})).await;
    assert!(bad.last().unwrap().to_string().contains("730"), "{bad:?}");
    // The stores by day: summed, what they answer whole.
    let today = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() / 86_400) as i64;
    for (method, params) in [("tickets.revisions.usage", json!({})), ("media.usage", json!({"everyone": true})), ("notes.usage", json!({"everyone": true}))] {
        let whole = all(&admin, method, params.clone()).await;
        let mut daily_params = params.clone();
        daily_params["daily"] = json!(true);
        let by_day = all(&admin, method, daily_params).await;
        for w in whole.iter().filter(|e| e["type"] == "usage") {
            let days: Vec<&Value> = by_day.iter().filter(|d| d["type"] == "usage_day" && d["principal"] == w["principal"]).collect();
            assert!(days.iter().all(|d| d["day"].as_i64() == Some(today)), "{method}: written today: {days:?}");
            assert_eq!(days.iter().map(|d| d["bytes"].as_u64().unwrap()).sum::<u64>(), w["bytes"].as_u64().unwrap(), "{method}: {w}");
        }
    }
    // The recount backfills nothing written today (only days before the first counted one).
    let done = all(&admin, "quota.recount", json!({})).await.pop().unwrap();
    assert_eq!(done["backfilled"].as_u64(), Some(0), "{done}");
}

/// ACCESS-77: the users page reads a member's usage by the member id it
/// knows them by. `quota.usage` and `quota.history` take `member`, resolve
/// it through the seam (`members.principal_of`, asked as the caller) and
/// answer naming the member, never the principal; an admin of `*`'s alone —
/// an editor and an admin of one organization are refused.
#[tokio::test]
async fn an_admin_of_everything_reads_a_members_usage_by_member_id() {
    let (admin, editor, port) = with_editor(None).await;
    let me = support::principal_of(&EDITOR);
    assert_eq!(one(&editor, "tickets.create", json!({"epic": "Q", "title": "kept", "body": "z".repeat(300)})).await["type"], "created");
    let rows = all(&admin, "members.directory", json!({})).await;
    let member = rows.iter().find(|r| r["type"] == "entry" && r["role"] == "editor" && r["scope"].as_str().is_some_and(|s| s.ends_with("Q"))).expect("the editor's entry")["member"].clone();
    let by_member = one(&admin, "quota.usage", json!({"member": member})).await;
    let by_principal = one(&admin, "quota.usage", json!({"principal": me})).await;
    assert_eq!((by_member["type"].as_str(), &by_member["member"], by_member.get("principal")), (Some("usage"), &member, None), "{by_member}");
    assert_eq!((&by_member["sources"], &by_member["bytes"]), (&by_principal["sources"], &by_principal["bytes"]), "the same usage");
    assert!(!by_member.to_string().contains(&me), "no principal: {by_member}");
    let h = all(&admin, "quota.history", json!({"member": member, "days": 1, "source": "tickets.bytes"})).await;
    let end = h.last().unwrap();
    assert_eq!((end["type"].as_str(), &end["member"], &end["principal"]), (Some("end"), &member, &Value::Null), "{end}");
    assert_eq!(h[0]["used"], source(&by_principal, "tickets.bytes")["used"]);
    assert!(!json!(h).to_string().contains(&me), "no principal: {h:?}");
    // Not both; and a member id is typed.
    assert_eq!(one(&admin, "quota.usage", json!({"member": member, "principal": me})).await["type"], "error");
    assert_eq!(one(&admin, "quota.history", json!({"member": member, "everyone": true})).await["type"], "error");
    let bad = all(&admin, "quota.usage", json!({"member": "key:4b"})).await;
    assert!(bad.last().unwrap().to_string().contains("member id"), "{bad:?}");
    // An editor, and an admin of one organization, are refused; members.principal_of too.
    assert_eq!(one(&admin, "orgs.create", json!({"name": "acme", "admin": support::principal_of(&ORG_ADMIN)})).await["type"], "created");
    let org_admin = connect_key(&ORG_ADMIN, port).await;
    for c in [&editor, &org_admin] {
        assert_eq!(one(c, "quota.usage", json!({"member": member})).await["type"], "error");
        assert_eq!(one(c, "quota.history", json!({"member": member})).await["type"], "error");
        let asked = one(c, "members.principal_of", json!({"member": member})).await;
        assert!(asked["type"] == "error" || asked["error_kind"] == "forbidden", "{asked}");
    }
}

#[tokio::test]
async fn upload_limits_are_set_by_the_admin_of_everything_and_take_counts_only() {
    let port = start(None).await;
    let admin = support::connect(port).await;
    let who = support::principal_of(&EDITOR);
    grant(&admin, &EDITOR, "editor", "*").await;
    assert_eq!(one(&admin, "orgs.create", json!({"name":"acme", "admin":support::principal_of(&ORG_ADMIN)})).await["type"], "created");
    let org_admin = connect_key(&ORG_ADMIN, port).await;
    assert_eq!(one(&org_admin, "members.grant", json!({"principal":who, "scope":"acme:", "role":"viewer"})).await["type"], "grant");
    let editor = connect_key(&EDITOR, port).await;
    for c in [&editor, &org_admin] {
        let r = one(c, "quota.set", json!({"principal":who,"source":"media.uploads","cap":"8"})).await;
        assert_eq!(r["error_kind"], "forbidden", "{r}");
    }
    let before = one(&editor, "quota.usage", json!({})).await;
    assert_eq!(source(&before, "media.uploads")["cap"], 2);
    for (field, value) in [("principal", json!(who)), ("team", json!("crew")), ("default", json!(true))] {
        for bad in ["17", "1 B", "unlimited"] {
            let r = one(&admin, "quota.set", json!({(field):value,"source":"media.uploads","cap":bad})).await;
            assert_eq!(r["type"], "error", "{r}");
            assert!(r["message"].as_str().unwrap().contains("0 to 16"), "{field} {bad}: {r}");
        }
    }
    assert_eq!(one(&editor, "quota.usage", json!({})).await, before);
    assert_eq!(one(&admin, "quota.set", json!({"principal":who,"source":"media.bytes","cap":"unlimited"})).await["type"], "allowance");
    for (team, limit) in [("small", 4u64), ("crew", 8)] {
        assert_eq!(one(&admin, "members.teams.create", json!({"name":team})).await["type"], "team");
        assert_eq!(one(&admin, "members.teams.add", json!({"team":team,"principal":who})).await["type"], "team_member");
        let r = one(&admin, "quota.set", json!({"team":team,"source":"media.uploads","cap":limit.to_string()})).await;
        assert_eq!(r, json!({"type":"allowance","holder":format!("team:{team}"),"source":"media.uploads","cap":limit,"cleared":false}));
    }
    assert_eq!(one(&editor, "media.begin", json!({"size":1})).await["type"], "upload");
    // Expiries have second precision. Give the first reservation a distinct expiry.
    tokio::time::sleep(Duration::from_secs(1)).await;
    for _ in 1..8 {
        assert_eq!(one(&editor, "media.begin", json!({"size":1})).await["type"], "upload");
    }
    let r = one(&admin, "quota.reserve", json!({"principal":who,"source":"media.bytes","amount":1})).await;
    let rows = support::call(&editor, "media.open_uploads", json!({})).await;
    let earliest = rows.iter().filter_map(|e| e["held_until"].as_i64()).min().unwrap();
    assert_eq!(r["type"], "too_many_at_once", "{r}");
    assert_eq!(r["open"], 8);
    assert_eq!(r["max"], 8);
    assert_eq!(r["from"], "team:crew");
    assert_eq!(r["expires"], earliest);
    let u = one(&editor, "quota.usage", json!({})).await;
    assert_eq!(source(&u, "media.uploads"), &json!({"source":"media.uploads","unit":"count","window":"open","used":8,"held":0,"cap":8,"from":"team:crew"}));
    assert_eq!(u["bytes"], 0);
    assert_eq!(one(&admin, "quota.set", json!({"principal":who,"source":"media.uploads","cap":"3"})).await["cap"], 3);
    let r = one(&admin, "quota.reserve", json!({"principal":who,"source":"media.bytes","amount":1})).await;
    assert_eq!((r["open"].as_u64(), r["max"].as_u64(), r["from"].as_str()), (Some(8), Some(3), Some("own")));
    for e in &rows[..8] {
        assert_eq!(one(&editor, "media.cancel", json!({"upload":e["upload"]})).await["type"], "canceled");
    }
    assert_eq!(one(&admin, "quota.set", json!({"principal":who,"source":"media.uploads","cap":"8"})).await["cap"], 8);
    assert_eq!(one(&editor, "media.begin", json!({"size":1})).await["type"], "upload");
    let mine = one(&editor, "quota.usage", json!({})).await;
    assert_eq!(source(&mine, "media.uploads"), &json!({"source":"media.uploads","unit":"count","window":"open","used":1,"held":0,"cap":8,"from":"own"}));
    assert_eq!(one(&admin, "quota.usage", json!({"principal":who})).await, mine);
    let recount = all(&admin, "quota.recount", json!({})).await;
    assert!(!recount.iter().any(|e| e["source"] == "media.uploads"));
    assert!(!recount.last().unwrap()["sources"].as_array().unwrap().contains(&json!("media.uploads")));
    assert_eq!(one(&editor, "quota.usage", json!({})).await, mine);
    assert!(!all(&editor, "quota.history", json!({"days":1})).await.iter().any(|e| e["source"] == "media.uploads"));

    let recipient = support::principal_of(&OTHER);
    assert_eq!(one(&admin, "quota.set", json!({"principal":recipient,"source":"media.uploads","cap":"6"})).await["cap"], 6);
    let role = one(&admin, "auth.role_set", json!({"role":"editor","grants":["quota.set","quota.usage","media.cancel"]})).await;
    assert_eq!(role["type"], "role", "{role}");
    assert_eq!(one(&editor, "quota.set", json!({"principal":who,"source":"media.bytes","cap":"2 GB"})).await["type"], "allowance");
    let denied = one(&editor, "quota.set", json!({"principal":recipient,"source":"media.uploads","cap":"16"})).await;
    assert_eq!(denied["type"], "error");
    assert!(denied["message"].as_str().unwrap().contains("admin of *"), "{denied}");
    assert_eq!(source(&one(&admin, "quota.usage", json!({"principal":recipient})).await, "media.uploads")["cap"], 6);
}

#[tokio::test]
async fn upload_limits_guard_put_and_fetch_and_the_disk_still_guards_begin() {
    let file = serve_file("image/png", png(9)).await;
    let disk = Arc::new(FakeDisk::at(50.0));
    let port = start_full(Some(disk.clone()), Default::default(), vec![file]).await;
    let admin = support::connect(port).await;
    grant(&admin, &EDITOR, "editor", "*").await;
    let editor = connect_key(&EDITOR, port).await;
    let who = support::principal_of(&EDITOR);
    let held = one(&editor, "media.begin", json!({"size":2})).await;
    assert_eq!(held["type"], "upload");
    assert_eq!(one(&admin, "quota.set", json!({"default":true,"source":"media.uploads","cap":"1"})).await["cap"], 1);
    for (method, params) in [("media.put", json!({"data":"YQ=="})), ("media.fetch", json!({"url":format!("http://{file}/one.png")}))] {
        let r = one(&editor, method, params).await;
        assert_eq!(r["reason"], "too_many_at_once", "{method}: {r}");
    }
    assert_eq!(one(&editor, "media.cancel", json!({"upload":held["upload"]})).await["type"], "canceled");
    assert_eq!(one(&admin, "quota.set", json!({"principal":who,"source":"media.uploads","cap":"16"})).await["cap"], 16);
    disk.set(86.0);
    let r = one(&editor, "media.begin", json!({"size":1})).await;
    assert_eq!(r["reason"], "box_full", "{r}");
    assert_eq!(source(&one(&editor, "quota.usage", json!({})).await, "media.uploads")["used"], 0);
}

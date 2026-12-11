//! IDENTITY-21: members and roles per shortcode, over the real socket.
//!
//! Ada is the operator's admin (`--admin`). Alice is granted editor on
//! IDENTITY (hosted under PLEXUS-1) and viewer on OUGHT; Bob starts with
//! nothing. Every read is scoped, every write checked, every comment signed.
//! Tokens come from a fixture plexus-idp-shaped issuer on loopback.

#[path = "support/ports.rs"]
mod ports;
use axum::{routing::get, Json, Router};
use jsonrpsee::core::client::{Subscription, SubscriptionClientT};
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use menger::build_rpc_offering;
use menger::login::{self, Provider};
use menger::sessions::{Gate, Sessions};
use menger_tickets_api::access::Access;
use plexus_rpc::core::plexus::DynamicHub;
use plexus_rpc::transport::TransportServer;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

const KEY_2_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC/iZM3Lp2jX5h6
T5hf/XtB9Vw2qSyEHXgvDMh7djnhOJnBm7g0375g+xtv1T2MuJgomsaU5WPnOUq1
8imYFlQPjstvWSU8Kw7JKYmdkMhjlyOQJFfH/Cj2BvoQE3HE67juVOKsybX0FamA
PPg4/e8RDMz5EvKVNNnfH/Eo71rqb0fX57BCxTcQscZUOmayi9XjyMq35dUeGFhT
GAbITVrfI+57TuADpXbotljeJI8E0knAgz/hzGgucl03sA19UEk+k5tHVBauNcFG
/7HH7C3DUsWDxnRMrTZ5m18DsFwkE7s+TT/r9fcZh32kt1rQ5CwWCf4uyZVOJOsM
RJLX6UaBAgMBAAECggEAMqU9AP1Zf2Z6mfTL9K3A1rr7DBUFiVWFfuNha4viWBQw
S8pSFeEHpPsg0RxQbxIsYagzVBGnre8vOxbyOp3E0mxOjH3E47j66uQJ2Fj9M6A2
Lhn+AApEBnHn0zJhBdHSj2pwmYGolAbaT+dPNzql6Rs6Y63H6P4VkfMPQGSx5ITc
6B+//A3LiZAPWbe4QDu4dN3PAykzjTEvs2O+qXSG2Bj+bv4d5zG6Lr4YQrfVNUO1
edH40uDwgt41TEwdNPH0cDwdaW3fLS7xw8Htmyy2QKK1ABxq36qoJaNIu7jaym1I
+JAIPLnCtoQFilTCDSz2B8F80nR5ZcqyjZczuwPVlQKBgQDrN6s9ov7IUlikhCY2
hjcnrzCxOKzYT7s3Jrr4kcBt7ulQgolo6c07F3rTSh2RVe5TCczU+nQ3ajIZ9+Z0
ntILTpnSp9+EIfpt+k0NzKiGOKzDq00bGIDlt0gTNvJ0vnHH40x1jQuZrepzXEJu
zfRY7z889AyP5/tWXKMyGeBV+wKBgQDQdeqxWlSzrvm61YOmfX5fz8egOfqPt47q
ebU7/c4OEJlNvX6G9mUlot74KOhPBX2XWMAKPyS7C0TEF1VIT71vUguEM5CDjW0z
FZHea/KLd8i21NVtpfYK4PkK9hjpjLh8+3dvUGTL42Gm9Z7bShzR8b/jXtqRsY/g
0kqRRKb4swKBgEUHXFDFYeImEG+PfKtprgwOZMrNqCP/GiEwU5SZKZDZmU0QUgUh
ACLEXD5ftNevETb7XEpwieStXLC0SMSWy2uYEJp6u6TKV/UojK5tDlP9k+4Eeqdm
BIXlyNgiuvq53ShdM1YYI3xhRrm+LJzaAkiLRdK8iGc/HEqW+ym74FM7AoGAavbW
gkJzi++QvMmqT9e87LTVHeYiJ3RspOvmju3guV7TCwzcy6vKotE7z+JNsZ6DnxEv
GRLlagSSOHwwinZAIcrble5PjPEYw0miG5sQTXgdSZNUIHs0EMj3gSReDBjk4Vy3
ICsETYpTJTSLWsJgn2mIqMaXKIMP7LB7CqdLdfkCgYEAmj473lfYT1iLmEocy/+C
b/5rWyUCu4XxBmLVdJcJVezQpXg3Xyr9v84jqHg8PFEpIAEqE1uykJ+i3GaSYJae
y76z91PE0xvQex21id3PvJoJo5w4FUsVWAx0HorzOILaLYohoYvLfEe9xEvlHFrd
h+pCFWMecrkGFQZJTLoU4FY=
-----END PRIVATE KEY-----";

const JWK_2: &str = r#"{"kty": "RSA", "use": "sig", "alg": "RS256", "kid": "idp-1", "n": "v4mTNy6do1-Yek-YX_17QfVcNqkshB14LwzIe3Y54TiZwZu4NN--YPsbb9U9jLiYKJrGlOVj5zlKtfIpmBZUD47Lb1klPCsOySmJnZDIY5cjkCRXx_wo9gb6EBNxxOu47lTirMm19BWpgDz4OP3vEQzM-RLylTTZ3x_xKO9a6m9H1-ewQsU3ELHGVDpmsovV48jKt-XVHhhYUxgGyE1a3yPue07gA6V26LZY3iSPBNJJwIM_4cxoLnJdN7ANfVBJPpObR1QWrjXBRv-xx-wtw1LFg8Z0TK02eZtfA7BcJBO7Pk0_6_X3GYd9pLda0OQsFgn-LsmVTiTrDESS1-lGgQ", "e": "AQAB"}"#;


const ADA: &str = "a0000000-0000-4000-8000-00000000000a";
const ALICE: &str = "a0000000-0000-4000-8000-0000000000a1";
const BOB: &str = "b0000000-0000-4000-8000-0000000000b0";

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}

async fn free_port() -> u16 {
    ports::free_port()
}

struct World {
    port: u16,
    iss: String,
}

async fn start() -> World {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let iss = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let discovery = json!({ "issuer": iss, "jwks_uri": format!("{iss}/jwks.json") });
    let jwks = json!({ "keys": [serde_json::from_str::<Value>(JWK_2).unwrap()] });
    let app = Router::new()
        .route("/.well-known/openid-configuration", get(move || async move { Json(discovery) }))
        .route("/jwks.json", get(move || async move { Json(jwks) }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let port = free_port().await;
    let providers: Vec<Provider> = vec![format!("idp={iss},plexus:menger").parse().unwrap()];
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let sessions = Arc::new(Sessions::new(3600, &menger::login_names()));
    // MACRO-20: minting, so a member can take a ceilinged session (auth.login).
    let access = Access::with_login(menger::session_table(&sessions), vec![format!("idp:{ADA}")]).minting(menger::session_table(&sessions));
    let offers = providers.iter().map(menger::offer).collect();
    let service = build_rpc_offering(&dir.path().join("t.db"), None, Default::default(), offers, access.clone()).await.unwrap();
    // AUTH-7: as main wires it, the upgrade notices who signs in holding nothing.
    let gate = Arc::new(Gate::new(sessions, login::boundary(&providers).unwrap()).noticing(menger::MengerAccess(access)));
    let conv = |arc: Arc<DynamicHub>| DynamicHub::arc_into_rpc_module(arc).map_err(|e| anyhow::anyhow!("{e}"));
    tokio::spawn(async move {
        let _keep = dir;
        TransportServer::builder(service, conv)
            .with_websocket(port)
            .with_session_validator(gate)
            .reject_upgrade_on_auth_failure()
            .build().await.unwrap().serve().await.unwrap();
    });
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    World { port, iss }
}

async fn as_(w: &World, sub: &str, name: &str) -> WsClient {
    let mut h = Header::new(Algorithm::RS256);
    h.kid = Some("idp-1".into());
    let token = encode(&h, &json!({ "iss": w.iss, "aud": "plexus:menger", "sub": sub, "exp": now() + 600,
        "iat": now() - 5, "username": name }), &EncodingKey::from_rsa_pem(KEY_2_PEM.as_bytes()).unwrap()).unwrap();
    let mut headers = HeaderMap::new();
    headers.insert("authorization", HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
    WsClientBuilder::default().set_headers(headers).build(format!("ws://127.0.0.1:{}", w.port)).await.unwrap()
}

async fn sub(c: &WsClient, method: &str, params: Value) -> Subscription<Value> {
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    c.subscribe("menger.call", p, "menger.call_unsub").await.unwrap()
}

async fn call(c: &WsClient, method: &str, params: Value) -> Vec<Value> {
    let mut s = sub(c, method, params).await;
    let mut out = Vec::new();
    while let Some(Ok(item)) = s.next().await {
        match item["type"].as_str() {
            // PERF-15: a page's `rows` read as the per-row events it carries.
            Some("data") => match item["content"].clone() {
                c if c["type"] == "rows" => out.extend(c["items"].as_array().cloned().unwrap_or_default()),
                c => out.push(c),
            },
            // AUTH-7: the gate's refusal, typed, is the stream's error item.
            Some("error") => {
                out.push(item);
                break;
            }
            _ => break,
        }
    }
    out
}

/// AUTH-7: the gate's typed refusal: `(grant, scope)`.
fn refused(evs: &[Value]) -> (String, String) {
    let e = &evs[0];
    assert_eq!(e["error_kind"], "forbidden", "{evs:?}");
    (e["grant"].as_str().unwrap().to_string(), e["scope"].as_str().unwrap().to_string())
}

fn ids(evs: &[Value]) -> BTreeSet<String> {
    evs.iter().filter_map(|e| e["ticket"]["id"].as_str().or(e["summary"]["id"].as_str()).map(str::to_string)).collect()
}

fn set(xs: &[&str]) -> BTreeSet<String> {
    xs.iter().map(|s| s.to_string()).collect()
}

/// PLEXUS-1 · PLEXUS-2; IDENTITY-1 (hosted under PLEXUS-1) · IDENTITY-2;
/// OUGHT-1 · OUGHT-2 — made by Ada.
async fn tickets(ada: &WsClient) {
    for (epic, parent) in [("PLEXUS", None), ("IDENTITY", Some("PLEXUS-1")), ("OUGHT", None)] {
        let made = call(ada, "tickets.create", json!({ "epic": epic, "title": format!("{epic} root"), "kind": "scope", "parent": parent })).await;
        assert_eq!(made[0]["type"], "created", "{made:?}");
        let made = call(ada, "tickets.create", json!({ "epic": epic, "title": format!("{epic} work"), "parent": format!("{epic}-1") })).await;
        assert_eq!(made[0]["type"], "created", "{made:?}");
    }
}

fn grant(principal: &str, scope: &str, role: &str) -> Value {
    json!({ "principal": format!("idp:{principal}"), "scope": scope, "role": role })
}

#[tokio::test]
async fn a_member_sees_and_changes_only_what_their_roles_cover() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let alice = as_(&w, ALICE, "alice").await;

    // No grant yet: nothing to see, and Alice waits for an admin. AUTH-7:
    // the gate's typed refusal — tickets.list, held nowhere.
    let none = call(&alice, "tickets.list", json!({})).await;
    assert_eq!(none[0]["type"], "error");
    assert_eq!(call(&alice, "tickets.search", json!({ "query": "root" })).await[0]["type"], "error", "SEARCH-2: nor search");
    assert_eq!(refused(&none), ("tickets.list".to_string(), "*".to_string()));
    assert_eq!((none[0]["roles"].clone(), none[0]["held_on"].clone()), (json!(["editor", "viewer", "admin"]), json!([])), "{none:?}");
    let waiting = call(&ada, "members.requests", json!({})).await;
    assert_eq!(waiting[0]["principal"], format!("idp:{ALICE}"));

    // Ada grants; Alice's next calls see IDENTITY and OUGHT, not PLEXUS.
    assert_eq!(call(&ada, "members.grant", grant(ALICE, "IDENTITY", "editor")).await[0]["type"], "grant");
    assert_eq!(call(&ada, "members.grant", grant(ALICE, "ought", "viewer")).await[0]["grant"]["scope"], "hypermemetic:OUGHT");
    let seen = ids(&call(&alice, "tickets.list", json!({})).await);
    assert_eq!(seen, set(&["IDENTITY-1", "IDENTITY-2", "OUGHT-1", "OUGHT-2"]));
    let ready = ids(&call(&alice, "tickets.list", json!({ "filter": "kind build" })).await);
    assert_eq!(ready, set(&["IDENTITY-2", "OUGHT-2"]), "her filter, within her reach");
    // SEARCH-2: a search inside tickets sees her reach too — hits and count.
    let found = call(&alice, "tickets.search", json!({ "query": "root" })).await;
    assert_eq!(ids(&found), set(&["IDENTITY-1", "OUGHT-1"]), "{found:?}");
    assert_eq!(found.last().unwrap()["matched"], 2, "PLEXUS-1 is not counted either");
    assert_eq!(call(&alice, "tickets.get", json!({ "id": "PLEXUS-2" })).await[0]["type"], "not_found", "no leak of existence");
    let groups = call(&alice, "tickets.nav.groups", json!({})).await;
    let epics: BTreeSet<String> = groups.iter().map(|g| g["group"]["epic"].as_str().unwrap().to_string()).collect();
    assert_eq!(epics, set(&["IDENTITY", "OUGHT"]));
    let identity = groups.iter().find(|g| g["group"]["epic"] == "IDENTITY").unwrap();
    assert_eq!(identity["group"]["host"], Value::Null, "its host, PLEXUS-1, is out of reach: IDENTITY stands at the top");

    // Writes: editor on IDENTITY only.
    let ok = call(&alice, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "renamed" })).await;
    assert_eq!(ok[0]["type"], "amended", "{ok:?}");
    let no = call(&alice, "tickets.amend", json!({ "id": "OUGHT-2", "title": "no" })).await;
    // ORG-4: refused by the ticket as written — the same words for one out
    // of reach as for none; held on IDENTITY in its organization.
    assert_eq!(refused(&no), ("tickets.amend".to_string(), "OUGHT-2".to_string()), "AUTH-7: was \"needs editor on OUGHT\"");
    // V2-41: and in her own organization, made with her first grant.
    let home = menger_tickets_api::store::personal_name(&format!("idp:{ALICE}"), 10);
    assert_eq!(no[0]["held_on"], json!(["hypermemetic:IDENTITY", format!("{home}:")]), "{no:?}");
    assert_eq!(call(&alice, "tickets.set_status", json!({ "id": "PLEXUS-2", "status": "Ready" })).await[0]["type"], "error");
    assert_eq!(call(&alice, "tickets.create", json!({ "epic": "IDENTITY", "title": "new", "parent": "IDENTITY-1" })).await[0]["type"], "created");
    assert_eq!(call(&alice, "tickets.create", json!({ "epic": "OUGHT", "title": "no" })).await[0]["type"], "error");
    assert_eq!(call(&alice, "members.grant", grant(BOB, "IDENTITY", "viewer")).await[0]["type"], "error", "not an admin");

    // A grant on PLEXUS reaches PLEXUS; a revoke takes OUGHT away.
    call(&ada, "members.grant", grant(ALICE, "PLEXUS", "viewer")).await;
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{ALICE}"), "scope": "OUGHT" })).await;
    let seen = ids(&call(&alice, "tickets.list", json!({})).await);
    assert_eq!(seen, set(&["PLEXUS-1", "PLEXUS-2", "IDENTITY-1", "IDENTITY-2", "IDENTITY-3"]));
    let mine = call(&alice, "members.mine", json!({})).await;
    assert_eq!(mine[0]["type"], "me");
    assert_eq!(mine.len(), 4, "me, then IDENTITY editor, PLEXUS viewer and (V2-41) editor in her own: {mine:?}");
}

/// NOTE-2 under login: a note is on no shortcode, so any member's — added,
/// listed and read with a role held anywhere, signed and named by its
/// writer; nobody's without one. An upgrade makes a ticket, so it needs
/// what tickets.create needs where the ticket lands.
/// MACRO-20: an idp principal reaching a child (`tickets.commits.link`) is
/// gated by the child's whole path on its target, and its session's ceiling
/// holds there — before MACRO-20 the child saw no metadata, so an idp
/// caller got through on its user id alone, with no ceiling.
#[tokio::test]
async fn an_idp_member_reaches_a_child_by_its_path_and_its_ceiling_holds() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "editor")).await;
    call(&ada, "members.grant", grant(ALICE, "OUGHT", "viewer")).await;
    let alice = as_(&w, ALICE, "alice").await;

    let linked = call(&alice, "tickets.commits.link", json!({ "id": "IDENTITY-2", "commits": ["77df9a0"] })).await;
    assert_eq!((linked[0]["type"].as_str(), linked[0]["added"].clone()), (Some("commits_linked"), json!(["77df9a0"])), "{linked:?}");
    // A viewer on OUGHT: refused, naming the full grant and the target.
    let no = call(&alice, "tickets.commits.link", json!({ "id": "OUGHT-2", "commits": ["77df9a0"] })).await;
    assert_eq!(refused(&no), ("tickets.commits.link".to_string(), "OUGHT-2".to_string()));
    // Bob holds nothing.
    let bob = as_(&w, BOB, "bob").await;
    let no = call(&bob, "tickets.commits.link", json!({ "id": "IDENTITY-2", "commits": ["77df9a0"] })).await;
    assert_eq!(refused(&no).0, "tickets.commits.link");

    // Alice's session within viewer@IDENTITY: the write is refused there.
    let session = call(&alice, "auth.login", json!({ "flow": { "session": { "ceiling": ["viewer@IDENTITY"] } } })).await;
    let token = session[0]["token"].as_str().unwrap_or_else(|| panic!("{session:?}")).to_string();
    let mut headers = HeaderMap::new();
    headers.insert("authorization", HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
    let scoped = WsClientBuilder::default().set_headers(headers).build(format!("ws://127.0.0.1:{}", w.port)).await.unwrap();
    let no = call(&scoped, "tickets.commits.link", json!({ "id": "IDENTITY-2", "commits": ["1a2b3c4"] })).await;
    assert_eq!(refused(&no).0, "tickets.commits.link");
    let got = call(&ada, "tickets.get", json!({ "id": "IDENTITY-2" })).await;
    assert_eq!(got[0]["ticket"]["commits"], json!(["77df9a0"]), "the ceilinged session wrote nothing");
}

#[tokio::test]
async fn a_watch_hears_only_what_the_watcher_can_see() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({})).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    call(&ada, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "unseen" })).await;
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "seen" })).await;
    let mut heard = Vec::new();
    while let Ok(Some(Ok(item))) = tokio::time::timeout(Duration::from_millis(800), watch.next()).await {
        if item["type"] == "data" && item["content"]["type"] == "amended" {
            heard.push(item["content"]["ticket"]["id"].as_str().unwrap().to_string());
        }
    }
    assert_eq!(heard, vec!["OUGHT-2".to_string()], "IDENTITY-2's change is not Bob's to hear");
}

// ── IDENTITY-37: every read and every stream within the grants as they stand ──

/// A watch's data items until `quiet` passes with nothing; whether it ended.
async fn drain(watch: &mut Subscription<Value>, quiet: Duration) -> (Vec<Value>, bool) {
    let mut heard = Vec::new();
    loop {
        match tokio::time::timeout(quiet, watch.next()).await {
            Ok(Some(Ok(item))) if item["type"] == "data" => heard.push(item["content"].clone()),
            Ok(Some(Ok(_))) | Ok(None) | Ok(Some(Err(_))) => return (heard, true),
            Err(_) => return (heard, false),
        }
    }
}

fn amended(heard: &[Value]) -> Vec<String> {
    heard.iter().filter(|e| e["type"] == "amended").map(|e| e["ticket"]["id"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn blockers_answer_only_what_the_caller_can_view_and_blocked_by_names_only_that() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let made = call(&ada, "tickets.create", json!({ "epic": "IDENTITY", "title": "waits", "parent": "IDENTITY-1", "blocked_by": ["OUGHT-2", "IDENTITY-2"] })).await;
    assert_eq!(made[0]["ticket"]["id"], "IDENTITY-3", "{made:?}");
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "editor")).await;
    let alice = as_(&w, ALICE, "alice").await;

    // ACCESS-10: a hidden blocker is not answered, nor named — the ticket
    // counts it (`hidden_blocked_by`), and ACCESS-17: so does the answer.
    let b = call(&alice, "tickets.work.blockers", json!({ "id": "IDENTITY-3" })).await;
    assert_eq!(b.len(), 2, "{b:?}");
    assert_eq!((b[0]["type"].as_str(), b[0]["ticket"]["id"].as_str()), (Some("blocker"), Some("IDENTITY-2")));
    assert_eq!((b[1]["type"].as_str(), b[1]["count"].as_u64()), (Some("hidden_blockers"), Some(1)), "{b:?}");
    assert!(!format!("{b:?}").contains("OUGHT"), "nothing of OUGHT-2, not even its id: {b:?}");
    let t = call(&alice, "tickets.get", json!({ "id": "IDENTITY-3" })).await;
    assert_eq!((t[0]["ticket"]["blocked_by"].clone(), t[0]["ticket"]["hidden_blocked_by"].clone()), (json!(["IDENTITY-2"]), json!(1)), "{t:?}");
    // Ada sees both.
    let b = call(&ada, "tickets.work.blockers", json!({ "id": "IDENTITY-3" })).await;
    assert_eq!(b.iter().filter(|e| e["type"] == "blocker").count(), 2, "{b:?}");

    // blocked_by: a hidden ticket, one naming none in a hidden shortcode, and
    // a shortcode that does not exist get the same answer, by shortcode.
    let refused = |id: &str| json!({ "epic": "IDENTITY", "title": "x", "parent": "IDENTITY-1", "blocked_by": [id] });
    let hidden = call(&alice, "tickets.create", refused("OUGHT-2")).await;
    let none = call(&alice, "tickets.create", refused("OUGHT-99")).await;
    assert_eq!(hidden[0]["type"], "error", "{hidden:?}");
    assert_eq!(
        hidden[0]["message"].as_str().unwrap().replace("OUGHT-2", "#"),
        none[0]["message"].as_str().unwrap().replace("OUGHT-99", "#"),
        "an existing hidden ticket and a missing one are told apart by nothing"
    );
    assert!(hidden[0]["message"].as_str().unwrap().contains("needs tickets.get on OUGHT"), "{hidden:?}");
    let nowhere = call(&alice, "tickets.create", refused("NOWHERE-1")).await;
    assert!(nowhere[0]["message"].as_str().unwrap().contains("needs tickets.get on NOWHERE"), "{nowhere:?}");
    // In her own shortcode, a forward reference stands as it always did.
    assert_eq!(call(&alice, "tickets.create", refused("IDENTITY-99")).await[0]["type"], "created");
}

#[tokio::test]
async fn a_watch_follows_the_grants_as_they_stand_and_ends_when_nothing_is_left() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({})).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "seen" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(500)).await;
    assert_eq!((amended(&heard), ended), (vec!["OUGHT-2".to_string()], false));

    // IDENTITY granted, OUGHT revoked: the open watch follows (ACCESS-12:
    // at once — revoked first, Bob would hold nothing for a moment, and
    // the watch would end then).
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "viewer")).await;
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{BOB}"), "scope": "OUGHT" })).await;
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "no longer Bob's", "body": "secret" })).await;
    call(&ada, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "now Bob's" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(500)).await;
    assert_eq!((amended(&heard), ended), (vec!["IDENTITY-2".to_string()], false), "{heard:?}");
    assert!(!heard.iter().any(|e| e.to_string().contains("secret")), "{heard:?}");

    // Nothing left but his own organization (V2-41: a person accepted keeps
    // it): IDENTITY leaves, the watch stays, nothing of it is heard. An
    // agent left with nothing is ended typed (access::tests, as a key).
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{BOB}"), "scope": "IDENTITY" })).await;
    call(&ada, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "gone" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(800)).await;
    assert!(!ended, "his own organization is still his: {heard:?}");
    assert!(amended(&heard).is_empty(), "{heard:?}");
    let left: Vec<&str> = heard.iter().filter(|e| e["type"] == "left").filter_map(|e| e["id"].as_str()).collect();
    assert_eq!(left, ["IDENTITY-1", "IDENTITY-2"], "{heard:?}");
}

/// ACCESS-12's acceptance: a viewer's watches (tickets, a filtered
/// membership one) hear a shortcode; its grant revoked, they hear
/// nothing of it from that moment — the tickets watch says what left, with
/// no write needed to wake it — and a re-grant resumes them, saying what
/// entered. Every grant revoked, each ends with a typed `watch_closed`.
#[tokio::test]
async fn a_revoke_stops_a_watch_at_once_and_a_regrant_resumes_it() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({})).await;
    let mut builds = sub(&bob, "tickets.watch", json!({ "filter": "kind build", "membership": true })).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let typed = |heard: &[Value], ty: &str| -> Vec<String> { heard.iter().filter(|e| e["type"] == ty).filter_map(|e| e["ticket"]["id"].as_str().or(e["id"].as_str()).map(str::to_string)).collect() };

    // Held: a birth in OUGHT is heard.
    call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "first", "parent": "OUGHT-1" })).await;
    let (heard, _) = drain(&mut watch, Duration::from_millis(400)).await;
    assert_eq!(typed(&heard, "created"), ["OUGHT-3"], "{heard:?}");
    let (heard, _) = drain(&mut builds, Duration::from_millis(200)).await;
    assert_eq!(typed(&heard, "entered"), ["OUGHT-3"], "{heard:?}");

    // Revoked: at once — no write wakes the watch — what left is said.
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{BOB}"), "scope": "OUGHT" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(400)).await;
    assert!(!ended, "IDENTITY is still Bob's: {heard:?}");
    assert_eq!(typed(&heard, "left"), ["OUGHT-1", "OUGHT-2", "OUGHT-3"], "{heard:?}");
    let (heard, _) = drain(&mut builds, Duration::from_millis(200)).await;
    assert_eq!(typed(&heard, "left"), ["OUGHT-2", "OUGHT-3"], "{heard:?}");
    // …and nothing of OUGHT reaches him from then on.
    call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "second", "parent": "OUGHT-1", "kind": "build" })).await;
    call(&ada, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "still Bob's" })).await;
    let (heard, _) = drain(&mut watch, Duration::from_millis(400)).await;
    assert!(!heard.iter().any(|e| e.to_string().contains("OUGHT-")), "{heard:?}");
    assert_eq!(amended(&heard), ["IDENTITY-2"], "{heard:?}");
    let (heard, _) = drain(&mut builds, Duration::from_millis(200)).await;
    assert!(!heard.iter().any(|e| e.to_string().contains("OUGHT-")), "{heard:?}");

    // Granted again: what entered is said, and OUGHT is heard again.
    call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await;
    let (heard, _) = drain(&mut watch, Duration::from_millis(400)).await;
    assert_eq!(typed(&heard, "entered"), ["OUGHT-1", "OUGHT-2", "OUGHT-3", "OUGHT-4"], "{heard:?}");
    let (heard, _) = drain(&mut builds, Duration::from_millis(200)).await;
    assert_eq!(typed(&heard, "entered"), ["OUGHT-2", "OUGHT-3", "OUGHT-4"], "{heard:?}");
    call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "third", "parent": "OUGHT-1" })).await;
    let (heard, _) = drain(&mut watch, Duration::from_millis(400)).await;
    assert_eq!(typed(&heard, "created"), ["OUGHT-5"], "{heard:?}");

    // Every grant revoked but his own organization's (V2-41): each watch
    // hears what left at once, and stays.
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{BOB}"), "scope": "OUGHT" })).await;
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{BOB}"), "scope": "IDENTITY" })).await;
    for w in [&mut watch, &mut builds] {
        let (heard, ended) = drain(w, Duration::from_millis(600)).await;
        assert!(!ended, "{heard:?}");
        assert!(!typed(&heard, "left").is_empty(), "{heard:?}");
    }
}

/// ACCESS-12: a row a narrow watcher hears names no ticket it cannot see —
/// a visible ticket blocked by a hidden one says how many it hides.
#[tokio::test]
async fn a_watched_row_blocked_by_a_hidden_ticket_is_redacted() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({})).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    call(&ada, "tickets.create", json!({ "epic": "IDENTITY", "title": "waits", "parent": "IDENTITY-1", "blocked_by": ["OUGHT-2", "IDENTITY-2"] })).await;
    call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "hidden waiter", "parent": "OUGHT-1", "blocked_by": ["IDENTITY-2"] })).await;
    let (heard, _) = drain(&mut watch, Duration::from_millis(500)).await;
    assert!(!heard.iter().any(|e| e.to_string().contains("OUGHT-")), "{heard:?}");
    let born = heard.iter().find(|e| e["type"] == "created").expect("IDENTITY-3's birth");
    assert_eq!((born["ticket"]["blocked_by"].clone(), born["ticket"]["hidden_blocked_by"].clone()), (json!(["IDENTITY-2"]), json!(1)), "{born:?}");
    // IDENTITY-2 now unlocks a hidden ticket: blanked, and counted.
    let hidden = heard.iter().filter(|e| e["type"] == "unlocks_changed").last().expect("IDENTITY-2's unlocks");
    assert_eq!((hidden["added"].as_str(), hidden["ticket"]["hidden_unlocks"].clone()), (Some(""), json!(1)), "{hidden:?}");
}

#[tokio::test]
async fn a_filtered_watch_is_refiltered_when_the_grants_move() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({ "filter": "kind build" })).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "viewer")).await;
    call(&ada, "members.revoke", json!({ "principal": format!("idp:{BOB}"), "scope": "OUGHT" })).await;
    // ACCESS-12: the grants moving re-filters the watch, at once.
    call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "hidden", "parent": "OUGHT-1" })).await;
    call(&ada, "tickets.create", json!({ "epic": "IDENTITY", "title": "seen", "parent": "IDENTITY-1" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(600)).await;
    assert!(!ended);
    // ACCESS-12: the reach moving is said first — IDENTITY-2 entered,
    // OUGHT-2 left — and OUGHT is named nowhere after that.
    assert_eq!((heard[0]["type"].as_str(), heard[0]["id"].as_str()), (Some("entered"), Some("IDENTITY-2")), "{heard:?}");
    assert_eq!((heard[1]["type"].as_str(), heard[1]["id"].as_str()), (Some("left"), Some("OUGHT-2")), "{heard:?}");
    let named: Vec<String> = heard[2..]
        .iter()
        .filter_map(|e| e["ticket"]["id"].as_str().or(e["id"].as_str()).map(str::to_string))
        .collect();
    assert!(!named.iter().any(|i| i.starts_with("OUGHT")), "{heard:?}");
    assert!(heard.iter().any(|e| e["type"] == "entered" && e["id"] == "IDENTITY-3"), "{heard:?}");
}

#[tokio::test]
async fn moving_a_shortcode_s_root_takes_admin_on_both_sides() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    // Editor on OUGHT, admin on PLEXUS: hosting OUGHT under PLEXUS would
    // make her its admin.
    call(&ada, "members.grant", grant(ALICE, "OUGHT", "editor")).await;
    call(&ada, "members.grant", grant(ALICE, "PLEXUS", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    let r = call(&alice, "tickets.set_parent", json!({ "id": "OUGHT-1", "parent": "PLEXUS-2" })).await;
    assert_eq!(r[0]["type"], "error", "{r:?}");
    assert!(r[0]["message"].as_str().unwrap().contains("takes admin"), "{r:?}");
    assert_eq!(call(&alice, "members.grant", grant(BOB, "OUGHT", "viewer")).await[0]["type"], "error", "still not OUGHT's admin");
    // A ticket inside its shortcode moves with editor, as before.
    call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "three", "parent": "OUGHT-1" })).await;
    assert_eq!(call(&alice, "tickets.set_parent", json!({ "id": "OUGHT-3", "parent": "OUGHT-2" })).await[0]["type"], "parent_changed");
    // Admin on both sides: it moves.
    call(&ada, "members.grant", grant(ALICE, "OUGHT", "admin")).await;
    let r = call(&alice, "tickets.set_parent", json!({ "id": "OUGHT-1", "parent": "PLEXUS-2" })).await;
    assert_eq!(r[0]["type"], "parent_changed", "{r:?}");
}

#[tokio::test]
async fn the_waiting_list_takes_admin_on_everything() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let bob = as_(&w, BOB, "bob").await;
    assert_eq!(call(&bob, "tickets.list", json!({})).await[0]["type"], "error");
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    // KEEL-48: `members.requests` is `everywhere` — the gate refuses an
    // admin of one shortcode, out of band, `forbidden` on `*`.
    let r = call(&alice, "members.requests", json!({})).await;
    assert_eq!((r[0]["error_kind"].as_str(), r[0]["scope"].as_str()), (Some("forbidden"), Some("*")), "{r:?}");
    let r = call(&ada, "members.requests", json!({})).await;
    assert_eq!(r[0]["principal"], format!("idp:{BOB}"), "{r:?}");
}

/// ORG-4: Ada (admin on `*`) makes the organization acme with Bob as its
/// admin. Bob files acme's own root MENGER without naming the org (his
/// only one), grants Alice viewer on acme, and can reach nothing of
/// hypermemetic — its tickets, counts and names are not found to him, and
/// a write there is refused naming only what he wrote.
#[tokio::test]
async fn org_4_a_reader_of_one_org_sees_nothing_of_the_other() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    for title in ["hypermemetic's menger", "a build in it"] {
        let kind = if title.starts_with("hyper") { "scope" } else { "build" };
        assert_eq!(call(&ada, "tickets.create", json!({ "epic": "MENGER", "title": title, "kind": kind })).await[0]["type"], "created");
    }
    let made = call(&ada, "orgs.create", json!({ "name": "acme", "admin": format!("idp:{BOB}") })).await;
    assert_eq!((made[0]["type"].as_str(), made[0]["admin"]["scope"].as_str()), (Some("created"), Some("acme:")), "{made:?}");
    assert_eq!(call(&ada, "orgs.create", json!({ "name": "acme" })).await[0]["type"], "error", "a name is unique");

    let bob = as_(&w, BOB, "bob").await;
    let orgs: Vec<String> = call(&bob, "orgs.list", json!({})).await.iter().filter_map(|e| e["org"]["name"].as_str().map(str::to_string)).collect();
    let home = menger_tickets_api::store::personal_name(&format!("idp:{BOB}"), 10).to_string();
    assert_eq!(orgs, ["acme".to_string(), home.clone()], "Bob holds a role in acme, and his own (V2-41)");
    // No --org: Bob's only shared organization — and acme has a root MENGER of its own.
    let root = call(&bob, "tickets.create", json!({ "epic": "MENGER", "title": "acme's menger", "kind": "scope" })).await;
    assert_eq!(root[0]["ticket"]["address"], "acme:MENGER-1", "{root:?}");
    let build = call(&bob, "tickets.create", json!({ "epic": "acme:MENGER", "title": "acme's build" })).await;
    assert_eq!(build[0]["ticket"]["address"], "acme:MENGER-2", "{build:?}");
    let acme_ids = ids(&call(&bob, "tickets.list", json!({})).await);
    assert_eq!(acme_ids.len(), 2, "{acme_ids:?}");
    assert!(acme_ids.iter().all(|id| id.starts_with("MENGER.")), "acme's MENGER is a namesake: {acme_ids:?}");
    assert_eq!(call(&bob, "tickets.get", json!({ "id": "PLEXUS-1" })).await[0]["type"], "not_found");
    assert_eq!(call(&bob, "tickets.get", json!({ "id": "hypermemetic:MENGER-1" })).await[0]["type"], "not_found");
    let counted: u64 = call(&bob, "tickets.nav.counts", json!({})).await.iter().filter_map(|e| e["count"].as_u64().or(e["held"].as_u64())).sum();
    assert_eq!(counted, 2, "counts: acme's alone");
    // The bare id fits both orgs: read in Bob's, it is acme's; Ada, of `*`,
    // is told both by their full addresses.
    let his = call(&bob, "tickets.get", json!({ "id": "MENGER-2" })).await;
    assert_eq!(his[0]["ticket"]["address"], "acme:MENGER-2", "{his:?}");
    let both = call(&ada, "tickets.get", json!({ "id": "MENGER-2" })).await;
    assert_eq!(both[0]["candidates"], json!(["hypermemetic:MENGER-2", "acme:MENGER-2"]), "{both:?}");
    // A write in hypermemetic is refused by what Bob wrote, nothing more.
    let refused_write = call(&bob, "tickets.set_status", json!({ "id": "PLEXUS-2", "status": "Ready" })).await;
    assert_eq!(refused(&refused_write), ("tickets.set_status".to_string(), "PLEXUS-2".to_string()));
    assert!(!refused_write[0].to_string().contains("hypermemetic:"), "{refused_write:?}");

    // Bob grants inside acme, and cannot reach hypermemetic.
    let g = call(&bob, "members.grant", grant(ALICE, "acme:", "viewer")).await;
    assert_eq!(g[0]["grant"]["scope"], "acme:", "{g:?}");
    assert_eq!(call(&bob, "members.grant", grant(ALICE, "hypermemetic:", "viewer")).await[0]["type"], "error");
    assert_eq!(call(&bob, "members.grant", grant(ALICE, "IDENTITY", "viewer")).await[0]["type"], "error");
    let listed: Vec<String> = call(&bob, "members.list", json!({})).await.iter().filter_map(|e| e["grant"]["scope"].as_str().map(str::to_string)).collect();
    // ACCESS-79: and his own organization's, where he is admin too — never hypermemetic's.
    assert!(listed.iter().all(|s| s.starts_with("acme:") || *s == format!("{home}:")), "Bob lists acme's grants and his own organization's: {listed:?}");
    assert!(listed.iter().any(|s| s.starts_with("acme:")), "{listed:?}");
    assert_eq!(call(&bob, "orgs.rename", json!({ "name": "hypermemetic", "to": "mine" })).await[0]["type"], "not_found");
    assert_eq!(call(&bob, "orgs.create", json!({ "name": "beta" })).await[0]["type"], "error", "a new org takes admin on *");
    assert!(call(&bob, "orgs.delete", json!({ "name": "acme" })).await[0]["message"].as_str().unwrap().contains("holds 1 shortcode"));

    let alice = as_(&w, ALICE, "alice").await;
    assert_eq!(ids(&call(&alice, "tickets.list", json!({})).await), acme_ids, "a viewer of acme sees acme");
    assert_eq!(call(&alice, "tickets.get", json!({ "id": "acme:MENGER-2" })).await[0]["ticket"]["title"], "acme's build");
    // Ada reads both, and a filter reads one org.
    assert_eq!(ids(&call(&ada, "tickets.list", json!({ "filter": "under acme:" })).await), acme_ids);
    let renamed = call(&ada, "orgs.rename", json!({ "name": "acme", "to": "acme-co" })).await;
    assert_eq!(renamed[0]["org"]["aliases"], json!(["acme"]), "{renamed:?}");
    assert_eq!(call(&alice, "tickets.get", json!({ "id": "acme:MENGER-2" })).await[0]["ticket"]["address"], "acme-co:MENGER-2");
}

/// ACCESS-72: the owner of a person's own organization renames it through
/// `orgs.rename` — an editor's grant the method narrows: to an email, its
/// tickets' addresses moving and the old name still resolving; never anyone
/// else's, nor a shared organization they only edit, nor to a taken name.
#[tokio::test]
async fn the_owner_renames_their_own_organization_and_no_other() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "hypermemetic:", "editor")).await;
    call(&ada, "members.grant", grant(ALICE, "hypermemetic:", "viewer")).await;
    let (his, hers) = (
        menger_tickets_api::store::personal_name(&format!("idp:{BOB}"), 10).to_string(),
        menger_tickets_api::store::personal_name(&format!("idp:{ALICE}"), 10).to_string(),
    );
    let bob = as_(&w, BOB, "bob").await;
    let made = call(&bob, "tickets.create", json!({ "epic": format!("{his}:NOTES"), "title": "notes", "kind": "scope" })).await;
    assert_eq!(made[0]["ticket"]["address"], format!("{his}:NOTES-1"), "{made:?}");
    // His own, to an email: renamed; the old name is an alias that still opens it.
    let renamed = call(&bob, "orgs.rename", json!({ "name": his, "to": "bob@example.com" })).await;
    assert_eq!((renamed[0]["type"].as_str(), renamed[0]["org"]["name"].as_str()), (Some("renamed"), Some("bob@example.com")), "{renamed:?}");
    assert_eq!(renamed[0]["org"]["aliases"], json!([his]));
    let old = call(&bob, "tickets.get", json!({ "id": format!("{his}:NOTES-1") })).await;
    assert_eq!(old[0]["ticket"]["address"], "bob@example.com:NOTES-1", "{old:?}");
    let listed = call(&bob, "tickets.list", json!({ "filter": "under bob@example.com:" })).await;
    assert_eq!(ids(&listed).len(), 1, "{listed:?}");
    let named: Vec<String> = call(&bob, "orgs.list", json!({})).await.iter().filter_map(|e| e["org"]["name"].as_str().map(str::to_string)).collect();
    assert!(named.contains(&"bob@example.com".to_string()), "{named:?}");
    // Someone else's: he holds no role there, so it is none he can see; nothing moved.
    assert_eq!(call(&bob, "orgs.rename", json!({ "name": hers, "to": "mine" })).await[0]["type"], "not_found");
    // A shared organization he edits: refused, in words.
    let shared = call(&bob, "orgs.rename", json!({ "name": "hypermemetic", "to": "mine" })).await;
    assert!(shared[0]["message"].as_str().is_some_and(|m| m.contains("needs admin")), "{shared:?}");
    // A taken name: refused, naming no one else's organization.
    let taken = call(&bob, "orgs.rename", json!({ "name": "bob@example.com", "to": "hypermemetic" })).await;
    assert!(taken[0]["message"].as_str().is_some_and(|m| m.contains("is taken")), "{taken:?}");
    let all: Vec<String> = call(&ada, "orgs.list", json!({})).await.iter().filter_map(|e| e["org"]["name"].as_str().map(str::to_string)).collect();
    for name in ["hypermemetic", "bob@example.com", hers.as_str()] {
        assert!(all.iter().any(|n| n == name), "{name} in {all:?}");
    }
    assert!(!all.iter().any(|n| n == "mine"), "{all:?}");
}

/// ACCESS-11 (ACCESS-3 #2): a shortcode's root leaves its host only with
/// admin on that host — admin on the shortcode and on where it goes is not
/// enough to take it from PLEXUS's admins; through `update` as through
/// `set_parent`.
#[tokio::test]
async fn a_root_leaves_its_host_only_with_admin_on_the_host() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    // IDENTITY is hosted under PLEXUS-1. Alice: admin on IDENTITY and OUGHT.
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "admin")).await;
    call(&ada, "members.grant", grant(ALICE, "OUGHT", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    for (method, params) in [
        ("tickets.set_parent", json!({ "id": "IDENTITY-1", "parent": "OUGHT-2" })),
        ("tickets.update", json!({ "id": "IDENTITY-1", "parent": "OUGHT-2" })),
    ] {
        let r = call(&alice, method, params).await;
        assert_eq!(r[0]["type"], "error", "{method}: {r:?}");
        assert!(r[0]["message"].as_str().unwrap().contains("takes admin"), "{method}: {r:?}");
        assert!(!format!("{r:?}").contains("PLEXUS"), "the host she cannot see, unnamed: {r:?}");
    }
    let still = call(&ada, "tickets.get", json!({ "id": "IDENTITY-1" })).await;
    assert_eq!(still[0]["ticket"]["parent"], "PLEXUS-1", "still PLEXUS's: {still:?}");
    // With admin on PLEXUS too, it moves.
    call(&ada, "members.grant", grant(ALICE, "PLEXUS", "admin")).await;
    let r = call(&alice, "tickets.update", json!({ "id": "IDENTITY-1", "parent": "OUGHT-2" })).await;
    assert_eq!(r[0]["type"], "updated", "{r:?}");
}

/// ACCESS-11 (ACCESS-3 #8): a write's refusal names no ticket out of the
/// caller's reach — a doc's place in the graph.
#[tokio::test]
async fn a_write_s_refusal_names_nothing_out_of_reach() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let made = call(&ada, "tickets.create", json!({ "epic": "IDENTITY", "title": "waits", "parent": "IDENTITY-1", "blocked_by": ["OUGHT-2"] })).await;
    assert_eq!(made[0]["ticket"]["id"], "IDENTITY-3", "{made:?}");
    let owner = call(&ada, "tickets.create", json!({ "epic": "OUGHT", "title": "defines", "parent": "OUGHT-1",
        "body": "```component m-secret\n<template>s</template>\n```\n" })).await;
    assert_eq!(owner[0]["ticket"]["id"], "OUGHT-3", "{owner:?}");
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "editor")).await;
    let alice = as_(&w, ALICE, "alice").await;
    let doc = call(&alice, "tickets.set_kind", json!({ "id": "IDENTITY-3", "kind": "doc" })).await;
    assert_eq!(doc[0]["type"], "error", "{doc:?}");
    assert!(!format!("{doc:?}").contains("OUGHT"), "the blocker it waits on, unnamed: {doc:?}");
    // Ada, who sees both, hears them named.
    let doc = call(&ada, "tickets.set_kind", json!({ "id": "IDENTITY-3", "kind": "doc" })).await;
    assert!(format!("{doc:?}").contains("OUGHT-2"), "{doc:?}");
}


/// ACCESS-1's second question, as proposed (ACCESS-3 #10): the waiting list
/// is every sign-in, so only an admin of `*` reads it — an admin of a
/// shortcode is refused; grants and revokes take admin on the scope as it
/// stands (ACCESS-11's `AdminOf`).
#[tokio::test]
async fn the_waiting_list_is_for_admins_of_star_only() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let _bob = as_(&w, BOB, "bob").await;
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    // KEEL-48: the gate's refusal (`everywhere`), not the method's in-band one.
    let refused = call(&alice, "members.requests", json!({})).await;
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!((refused[0]["error_kind"].as_str(), refused[0]["grant"].as_str(), refused[0]["scope"].as_str()), (Some("forbidden"), Some("members.requests"), Some("*")), "{refused:?}");
    let waiting = call(&ada, "members.requests", json!({})).await;
    assert!(waiting.iter().any(|e| e["type"] == "waiting" && e["principal"] == format!("idp:{BOB}")), "{waiting:?}");
    // Alice administers IDENTITY: she grants there, and nowhere else.
    assert_eq!(call(&alice, "members.grant", grant(BOB, "IDENTITY", "viewer")).await[0]["type"], "grant");
    assert_eq!(call(&alice, "members.grant", grant(BOB, "OUGHT", "viewer")).await[0]["type"], "error");
    let listed: Vec<Value> = call(&alice, "members.list", json!({})).await;
    // ACCESS-79: and her own organization, which she administers as its owner.
    assert!(listed.iter().all(|e| e["grant"]["scope"] == "hypermemetic:IDENTITY" || e["grant"]["granted_by"] == "personal-org"), "the grants on what she administers: {listed:?}");
    assert!(listed.iter().any(|e| e["grant"]["scope"] == "hypermemetic:IDENTITY"), "{listed:?}");
}

/// ACCESS-21's acceptance, over the real socket: IDENTITY-2 (under
/// IDENTITY-1) holds a body, and IDENTITY-3 sits under it.
async fn a_ticket_with_a_child(ada: &WsClient) {
    tickets(ada).await;
    let body = r#"<m-input id="notes" kind="text"><m-question data-field="question">Anything?</m-question></m-input>"#;
    assert_eq!(call(ada, "tickets.amend", json!({ "id": "IDENTITY-2", "body": body })).await[0]["type"], "amended");
    let made = call(ada, "tickets.create", json!({ "epic": "IDENTITY", "title": "below", "parent": "IDENTITY-2" })).await;
    assert_eq!(made[0]["ticket"]["id"], "IDENTITY-3", "{made:?}");
}

#[tokio::test]
async fn access_21_a_viewer_of_one_ticket_sees_it_alone_and_under_it_its_subtree() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    a_ticket_with_a_child(&ada).await;
    let kept = call(&ada, "members.grant", grant(ALICE, "identity-2", "viewer")).await;
    assert_eq!(kept[0]["grant"]["scope"], "IDENTITY-2", "{kept:?}");
    let alice = as_(&w, ALICE, "alice").await;

    // It, alone: not its parent, not its child.
    assert_eq!(ids(&call(&alice, "tickets.list", json!({})).await), set(&["IDENTITY-2"]));
    let it = call(&alice, "tickets.get", json!({ "id": "IDENTITY-2" })).await;
    assert_eq!((it[0]["type"].as_str(), it[0]["ticket"]["parent_hidden"].as_bool()), (Some("ticket"), Some(true)), "{it:?}");
    assert_eq!(it[0]["ticket"]["child_count"], 0, "its child is out of reach");
    for hidden in ["IDENTITY-1", "IDENTITY-3", "PLEXUS-1"] {
        assert_eq!(call(&alice, "tickets.get", json!({ "id": hidden })).await[0]["type"], "not_found", "{hidden}");
    }
    // The nav: at IDENTITY's top, alone.
    let top = call(&alice, "tickets.nav.tree", json!({ "epic": "IDENTITY", "filter": "not category done", "matches_only": true })).await;
    let nodes: Vec<&str> = top.iter().filter(|e| e["type"] == "node").filter_map(|e| e["summary"]["id"].as_str()).collect();
    assert_eq!(nodes, ["IDENTITY-2"], "{top:?}");
    let below = call(&alice, "tickets.nav.tree", json!({ "parent": "IDENTITY-2", "filter": "not category done" })).await;
    assert!(below.iter().all(|e| e["type"] != "node"), "{below:?}");
    // Its body.
    assert!(it[0]["ticket"]["body"].as_str().unwrap().contains("m-input"), "{it:?}");
    // `mine` shows the ticket's scope.
    let mine = call(&alice, "members.mine", json!({})).await;
    assert_eq!(mine[1]["grant"]["scope"], "IDENTITY-2", "{mine:?}");
    // A viewer, not an editor.
    assert_eq!(call(&alice, "tickets.set_status", json!({ "id": "IDENTITY-2", "status": "Ready" })).await[0]["type"], "error");

    // `under` it: it and its subtree, still not its parent.
    call(&ada, "members.grant", grant(ALICE, "under IDENTITY-2", "viewer")).await;
    assert_eq!(ids(&call(&alice, "tickets.list", json!({})).await), set(&["IDENTITY-2", "IDENTITY-3"]));
    assert_eq!(call(&alice, "tickets.get", json!({ "id": "IDENTITY-2" })).await[0]["ticket"]["child_count"], 1);
    assert_eq!(call(&alice, "tickets.get", json!({ "id": "IDENTITY-1" })).await[0]["type"], "not_found");
    let listed = call(&ada, "members.list", json!({ "scope": "under IDENTITY-2" })).await;
    assert_eq!(listed.iter().filter_map(|e| e["grant"]["scope"].as_str()).collect::<Vec<_>>(), ["under IDENTITY-2"], "{listed:?}");
}

#[tokio::test]
async fn access_21_an_editor_of_one_ticket_changes_it_and_files_nothing_under_it() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    a_ticket_with_a_child(&ada).await;
    call(&ada, "members.grant", grant(ALICE, "IDENTITY-2", "editor")).await;
    let alice = as_(&w, ALICE, "alice").await;
    let moved = call(&alice, "tickets.set_status", json!({ "id": "IDENTITY-2", "status": "Ready" })).await;
    assert_eq!(moved[0]["type"], "status_changed", "{moved:?}");
    let amended = call(&alice, "tickets.amend", json!({ "id": "IDENTITY-2", "body": "edited" })).await;
    assert_eq!(amended[0]["type"], "amended", "{amended:?}");
    for other in ["IDENTITY-1", "IDENTITY-3"] {
        assert_ne!(call(&alice, "tickets.set_status", json!({ "id": other, "status": "Ready" })).await[0]["type"], "status_changed", "{other}");
    }
    // The ticket alone is no parent's role.
    let under = call(&alice, "tickets.create", json!({ "epic": "IDENTITY", "title": "no", "parent": "IDENTITY-2" })).await;
    assert_eq!(under[0]["type"], "error", "{under:?}");
    call(&ada, "members.grant", grant(ALICE, "under IDENTITY-2", "editor")).await;
    let under = call(&alice, "tickets.create", json!({ "epic": "IDENTITY", "title": "yes", "parent": "IDENTITY-2" })).await;
    assert_eq!(under[0]["type"], "created", "{under:?}");
}

/// ACCESS-21: who may grant a ticket's scope — admin on a scope covering
/// it; admin on the ticket alone grants on it alone. A ticket that is not
/// there is refused, and a grant follows its ticket through a move.
#[tokio::test]
async fn access_21_a_ticket_scope_is_granted_by_an_admin_covering_it() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    a_ticket_with_a_child(&ada).await;
    call(&ada, "members.grant", grant(ALICE, "IDENTITY-2", "admin")).await;
    call(&ada, "members.grant", grant(BOB, "OUGHT", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    let bob = as_(&w, BOB, "bob").await;
    assert_eq!(call(&alice, "members.grant", grant(BOB, "IDENTITY-2", "viewer")).await[0]["type"], "grant");
    assert_eq!(call(&alice, "members.grant", grant(BOB, "under IDENTITY-2", "viewer")).await[0]["type"], "error");
    assert_eq!(call(&alice, "members.grant", grant(BOB, "IDENTITY-3", "viewer")).await[0]["type"], "error");
    assert_eq!(call(&bob, "members.grant", grant(ALICE, "IDENTITY-2", "editor")).await[0]["type"], "error", "admin of OUGHT only");
    assert_eq!(call(&ada, "members.grant", grant(BOB, "IDENTITY-99", "viewer")).await[0]["type"], "error", "no such ticket");
    // Moved, it keeps its grant.
    call(&ada, "tickets.set_parent", json!({ "id": "IDENTITY-2", "parent": "IDENTITY-1" })).await;
    let made = call(&ada, "tickets.create", json!({ "epic": "IDENTITY", "title": "a new parent", "parent": "IDENTITY-1" })).await;
    let to = made[0]["ticket"]["id"].as_str().unwrap().to_string();
    assert_eq!(call(&ada, "tickets.set_parent", json!({ "id": "IDENTITY-2", "parent": to })).await[0]["type"], "parent_changed");
    assert_eq!(ids(&call(&bob, "tickets.list", json!({ "filter": "in IDENTITY" })).await), set(&["IDENTITY-2"]));
}

/// ACCESS-22: a team's grant, as members.grant gives it.
fn to_team(team: &str, scope: &str, role: &str) -> Value {
    json!({ "team": team, "scope": scope, "role": role })
}

fn teamed(team: &str, principal: &str) -> Value {
    json!({ "team": team, "principal": format!("idp:{principal}") })
}

/// ACCESS-22 over the socket: a team holds grants and its members hold
/// them; `mine`, `list` and `show` say so; a team grant and a direct grant
/// on the same scope — the higher role wins, either way round.
#[tokio::test]
async fn access_22_a_team_s_members_hold_what_it_holds() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let made = call(&ada, "members.teams.create", json!({ "name": "crew" })).await;
    assert_eq!((made[0]["type"].as_str(), made[0]["team"]["org"].as_str()), (Some("team"), Some("hypermemetic")), "{made:?}");
    let g = call(&ada, "members.grant", to_team("crew", "OUGHT", "viewer")).await;
    assert_eq!(g[0]["grant"]["principal"], "team:crew", "{g:?}");
    assert_eq!(call(&ada, "members.grant", to_team("nobody", "OUGHT", "viewer")).await[0]["type"], "error", "no such team");
    assert_eq!(call(&ada, "members.grant", json!({ "scope": "OUGHT", "role": "viewer" })).await[0]["type"], "error", "a principal or a team");
    let alice = as_(&w, ALICE, "alice").await;
    assert_eq!(call(&alice, "tickets.list", json!({})).await[0]["type"], "error", "not in it yet");
    assert_eq!(call(&ada, "members.teams.add", teamed("crew", ALICE)).await[0]["type"], "team_member");
    assert_eq!(ids(&call(&alice, "tickets.list", json!({})).await), set(&["OUGHT-1", "OUGHT-2"]));
    let mine = call(&alice, "members.mine", json!({})).await;
    let kinds: Vec<&str> = mine.iter().filter_map(|e| e["type"].as_str()).collect();
    // V2-41: and her own organization's grant (ACCESS-79: admin), made as the team took her.
    assert_eq!(kinds, ["me", "team", "grant", "grant"], "{mine:?}");
    assert_eq!((mine[1]["team"]["name"].as_str(), mine[3]["grant"]["principal"].as_str()), (Some("crew"), Some("team:crew")));
    assert_eq!(mine[2]["grant"]["granted_by"], "personal-org", "{mine:?}");
    let shown = call(&ada, "members.teams.show", json!({ "team": "crew" })).await;
    let kinds: Vec<&str> = shown.iter().filter_map(|e| e["type"].as_str()).collect();
    assert_eq!(kinds, ["team", "team_member", "grant"], "{shown:?}");
    assert_eq!(shown[1]["member"]["principal"], format!("idp:{ALICE}"));
    let listed = call(&ada, "members.teams.list", json!({})).await;
    assert_eq!((listed.len(), listed[0]["team"]["members"].as_u64()), (1, Some(1)), "{listed:?}");
    // The higher role wins: a direct editor's beside the team's viewer …
    assert_eq!(call(&alice, "tickets.set_status", json!({ "id": "OUGHT-2", "status": "Ready" })).await[0]["type"], "error");
    call(&ada, "members.grant", grant(ALICE, "OUGHT", "editor")).await;
    assert_eq!(call(&alice, "tickets.set_status", json!({ "id": "OUGHT-2", "status": "Ready" })).await[0]["type"], "status_changed");
    // … and the team's editor beside a direct viewer's.
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "viewer")).await;
    call(&ada, "members.grant", to_team("crew", "IDENTITY", "editor")).await;
    assert_eq!(call(&alice, "tickets.set_status", json!({ "id": "IDENTITY-2", "status": "Ready" })).await[0]["type"], "status_changed");
    // Not an admin here: the teams are no business of Alice's. ACCESS-79:
    // she is admin of her own organization, so the gate admits the read —
    // which answers of none where she administers nothing, and of no team.
    assert_eq!(call(&alice, "members.teams.list", json!({})).await, Vec::<Value>::new(), "no team of hypermemetic's");
    let shown = call(&alice, "members.teams.show", json!({ "team": "crew" })).await;
    assert!(shown.len() == 1 && shown[0]["type"] == "error" && shown[0]["message"] == "no team crew", "as one there is not: {shown:?}");
    // Renamed, its grants go with it; deleted, they go.
    let renamed = call(&ada, "members.teams.rename", json!({ "team": "crew", "to": "release-crew" })).await;
    assert_eq!(renamed[0]["team"]["name"], "release-crew", "{renamed:?}");
    let mine = call(&alice, "members.mine", json!({})).await;
    assert!(mine.iter().any(|e| e["grant"]["principal"] == "team:release-crew"), "{mine:?}");
    let gone = call(&ada, "members.teams.delete", json!({ "team": "release-crew" })).await;
    assert_eq!((gone[0]["grants"].as_u64(), gone[0]["members"].as_u64()), (Some(2), Some(1)), "{gone:?}");
    let left = call(&alice, "members.mine", json!({})).await;
    assert!(left.iter().all(|e| e["type"] != "team" && !e["grant"]["principal"].as_str().is_some_and(|p| p.starts_with("team:"))), "{left:?}");
}

/// ACCESS-22's acceptance: an admin of IDENTITY only cannot add anyone to a
/// team holding a grant on OUGHT — nor rename it, nor delete it. KEEL-48:
/// nor make a team (its organization's admins do); on a team that holds
/// IDENTITY alone they change who is in it, grant it only what they
/// administer, and neither rename nor delete it.
#[tokio::test]
async fn access_22_an_admin_of_identity_only_cannot_change_a_team_holding_ought() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.teams.create", json!({ "name": "crew" })).await;
    call(&ada, "members.grant", to_team("crew", "OUGHT", "viewer")).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "admin")).await;
    let bob = as_(&w, BOB, "bob").await;
    let no = call(&bob, "members.teams.add", teamed("crew", ALICE)).await;
    assert_eq!(no[0]["type"], "error", "{no:?}");
    assert!(no[0]["message"].as_str().unwrap().contains("hypermemetic:OUGHT"), "the scope is named: {no:?}");
    assert_eq!(call(&bob, "members.teams.rename", json!({ "team": "crew", "to": "mine" })).await[0]["type"], "error");
    assert_eq!(call(&bob, "members.teams.delete", json!({ "team": "crew" })).await[0]["type"], "error");
    assert_eq!(call(&ada, "members.teams.show", json!({ "team": "crew" })).await.iter().filter(|e| e["type"] == "team_member").count(), 0, "nothing written");
    // KEEL-48: a team is made by an admin of its organization, not Bob.
    assert_eq!(call(&bob, "members.teams.create", json!({ "name": "bobs" })).await[0]["type"], "error");
    assert_eq!(call(&ada, "members.teams.create", json!({ "name": "bobs" })).await[0]["type"], "team");
    assert_eq!(call(&bob, "members.teams.add", teamed("bobs", ALICE)).await[0]["type"], "error", "it holds nothing yet");
    // Holding IDENTITY alone: Bob changes who is in it, grants it only what he administers.
    assert_eq!(call(&ada, "members.grant", to_team("bobs", "IDENTITY", "viewer")).await[0]["type"], "grant");
    assert_eq!(call(&bob, "members.teams.add", teamed("bobs", ALICE)).await[0]["type"], "team_member");
    assert_eq!(call(&bob, "members.grant", to_team("bobs", "IDENTITY", "editor")).await[0]["type"], "grant");
    assert_eq!(call(&bob, "members.grant", to_team("bobs", "OUGHT", "viewer")).await[0]["type"], "error");
    assert_eq!(call(&bob, "members.teams.rename", json!({ "team": "bobs", "to": "bobs-2" })).await[0]["type"], "error", "its name is its organization's");
    assert_eq!(call(&bob, "members.teams.delete", json!({ "team": "bobs" })).await[0]["type"], "error", "its end too");
    let alice = as_(&w, ALICE, "alice").await;
    assert_eq!(ids(&call(&alice, "tickets.list", json!({})).await), set(&["IDENTITY-1", "IDENTITY-2"]));
    // Once his team holds OUGHT too, Bob is admin on one of its two scopes: not enough.
    call(&ada, "members.grant", to_team("bobs", "OUGHT", "viewer")).await;
    assert_eq!(call(&bob, "members.teams.remove", teamed("bobs", ALICE)).await[0]["type"], "error", "bobs holds OUGHT now");
    assert_eq!(call(&ada, "members.teams.remove", teamed("bobs", ALICE)).await[0]["existed"], true);
}

/// KEEL-48 (the review's F1): a team is changed by an admin of its
/// organization. An admin of one ticket makes no team, and neither joins,
/// renames nor deletes another's empty one — the race it closes: a team
/// made to be granted `*` is not joined by a scoped admin before the grant.
/// An admin of the organization (not of `*`) does all of it.
#[tokio::test]
async fn keel_48_a_team_is_changed_by_an_admin_of_its_organization() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY-2", "admin")).await;
    let bob = as_(&w, BOB, "bob").await;
    let made = call(&bob, "members.teams.create", json!({ "name": "crew" })).await;
    assert_eq!(made[0]["type"], "error", "a scoped admin makes no team: {made:?}");
    assert!(made[0]["message"].as_str().unwrap().contains("hypermemetic"), "the organization is named: {made:?}");
    assert_eq!(call(&ada, "members.teams.create", json!({ "name": "crew" })).await[0]["type"], "team");
    let joined = call(&bob, "members.teams.add", teamed("crew", BOB)).await;
    assert_eq!(joined[0]["type"], "error", "nor joins an empty one: {joined:?}");
    assert_eq!(call(&bob, "members.teams.rename", json!({ "team": "crew", "to": "bobs" })).await[0]["type"], "error");
    assert_eq!(call(&bob, "members.teams.delete", json!({ "team": "crew" })).await[0]["type"], "error");
    let shown = call(&ada, "members.teams.show", json!({ "team": "crew" })).await;
    assert_eq!((shown[0]["team"]["name"].as_str(), shown.len()), (Some("crew"), 1), "nothing written: {shown:?}");
    // An admin of the organization: makes, joins, renames and deletes.
    call(&ada, "members.grant", grant(ALICE, "hypermemetic:", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    assert_eq!(call(&alice, "members.teams.create", json!({ "name": "alices" })).await[0]["type"], "team");
    assert_eq!(call(&alice, "members.teams.add", teamed("crew", BOB)).await[0]["type"], "team_member");
    assert_eq!(call(&alice, "members.teams.remove", teamed("crew", BOB)).await[0]["existed"], true);
    assert_eq!(call(&alice, "members.teams.rename", json!({ "team": "crew", "to": "crew-2" })).await[0]["type"], "team");
    assert_eq!(call(&alice, "members.teams.delete", json!({ "team": "crew-2" })).await[0]["type"], "team_deleted");
    assert_eq!(call(&alice, "members.teams.delete", json!({ "team": "alices" })).await[0]["type"], "team_deleted");
}

/// KEEL-56: a team that holds nothing is its organization's. An admin of
/// another organization is told there is no such team — to see it, join it,
/// rename it or delete it — and nothing changes; an admin of the team's own
/// organization still joins it, renames it and deletes it.
#[tokio::test]
async fn keel_56_an_admin_of_another_organization_cannot_touch_this_ones_empty_team() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    let made = call(&ada, "orgs.create", json!({ "name": "acme", "admin": format!("idp:{BOB}") })).await;
    assert_eq!(made[0]["type"], "created", "{made:?}");
    assert_eq!(call(&ada, "members.grant", grant(ALICE, "hypermemetic:", "admin")).await[0]["type"], "grant");
    let team = call(&ada, "members.teams.create", json!({ "name": "home", "org": "hypermemetic" })).await;
    assert_eq!(team[0]["type"], "team", "{team:?}");

    let bob = as_(&w, BOB, "bob").await;
    for (m, params) in [
        ("members.teams.show", json!({ "team": "home" })),
        ("members.teams.add", teamed("home", BOB)),
        ("members.teams.rename", json!({ "team": "home", "to": "bobs-now" })),
        ("members.teams.delete", json!({ "team": "home" })),
    ] {
        let no = call(&bob, m, params).await;
        assert_eq!((no[0]["type"].as_str(), no[0]["message"].as_str()), (Some("error"), Some("no team home")), "{m}: {no:?}");
    }
    let still = call(&ada, "members.teams.show", json!({ "team": "home" })).await;
    assert_eq!((still[0]["team"]["name"].as_str(), still.iter().filter(|e| e["type"] == "team_member").count()), (Some("home"), 0), "nothing changed: {still:?}");

    let alice = as_(&w, ALICE, "alice").await;
    assert_eq!(call(&alice, "members.teams.add", teamed("home", ALICE)).await[0]["type"], "team_member");
    assert_eq!(call(&alice, "members.teams.rename", json!({ "team": "home", "to": "hearth" })).await[0]["type"], "team");
    assert_eq!(call(&alice, "members.teams.delete", json!({ "team": "hearth" })).await[0]["type"], "team_deleted");
}

/// ACCESS-22's acceptance: removing someone from a team stops their open
/// watch's events for the team's scopes, at once (ACCESS-12).
#[tokio::test]
async fn access_22_removing_someone_from_a_team_stops_their_watch_for_its_scopes() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.teams.create", json!({ "name": "crew" })).await;
    call(&ada, "members.grant", to_team("crew", "OUGHT", "viewer")).await;
    call(&ada, "members.teams.add", teamed("crew", BOB)).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({})).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "the crew's" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(500)).await;
    assert_eq!((amended(&heard), ended), (vec!["OUGHT-2".to_string()], false), "{heard:?}");
    assert_eq!(call(&ada, "members.teams.remove", teamed("crew", BOB)).await[0]["existed"], true);
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "no longer Bob's", "body": "secret" })).await;
    call(&ada, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "still Bob's" })).await;
    let (heard, ended) = drain(&mut watch, Duration::from_millis(500)).await;
    assert_eq!((amended(&heard), ended), (vec!["IDENTITY-2".to_string()], false), "{heard:?}");
    assert!(!heard.iter().any(|e| e.to_string().contains("secret")), "{heard:?}");
}

/// ACCESS-57's acceptance, over the real socket: a grant to everyone signed
/// in. Bob holds nothing of his own; everyone's viewer on IDENTITY lets him
/// read IDENTITY and nothing else, `members.mine` says why, and he is still
/// on the waiting list. An anonymous socket reads nothing of it.
/// ACCESS-77 (owner, 2026-12-08: "Org on sign-up"): his sign-in made his own
/// organization, admin in it (ACCESS-79), which `mine` and `auth.whoami` name too — not
/// a grant given, so he still waits; it holds no ticket, so he reads none.
#[tokio::test]
async fn access_57_everyone_s_grant_reaches_a_principal_holding_nothing_of_their_own() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let bob = as_(&w, BOB, "bob").await;
    assert!(ids(&call(&bob, "tickets.list", json!({})).await).is_empty(), "nothing yet");

    let everyone = |scope: &str, role: &str| json!({ "everyone": true, "scope": scope, "role": role });
    let granted = call(&ada, "members.grant", everyone("IDENTITY", "viewer")).await;
    assert_eq!((granted[0]["type"].clone(), granted[0]["grant"]["principal"].clone()), (json!("grant"), json!("everyone")), "{granted:?}");
    let admin = call(&ada, "members.grant", everyone("OUGHT", "admin")).await;
    assert!(admin[0]["message"].as_str().unwrap().contains("never admin"), "{admin:?}");
    let both = call(&ada, "members.grant", json!({ "everyone": true, "principal": format!("idp:{BOB}"), "scope": "OUGHT", "role": "viewer" })).await;
    assert!(both[0]["message"].as_str().unwrap().contains("one of the three"), "{both:?}");
    // Alice administers OUGHT alone: everyone's grant on IDENTITY is not hers to give.
    call(&ada, "members.grant", grant(ALICE, "OUGHT", "admin")).await;
    let alice = as_(&w, ALICE, "alice").await;
    assert_eq!(call(&alice, "members.grant", everyone("IDENTITY", "editor")).await[0]["type"], "error", "admin on the scope, as any grant");

    // Bob reads IDENTITY, and nothing else; writes nothing.
    assert_eq!(ids(&call(&bob, "tickets.list", json!({})).await), set(&["IDENTITY-1", "IDENTITY-2"]));
    assert_eq!(call(&bob, "tickets.get", json!({ "id": "IDENTITY-2" })).await[0]["type"], "ticket");
    assert_eq!(call(&bob, "tickets.get", json!({ "id": "OUGHT-2" })).await[0]["type"], "not_found");
    assert_eq!(call(&bob, "tickets.set_status", json!({ "id": "IDENTITY-2", "status": "Ready" })).await[0]["type"], "error");
    // members.mine says why; auth.whoami too.
    let mine = call(&bob, "members.mine", json!({})).await;
    assert_eq!(mine.len(), 3, "{mine:?}");
    assert_eq!((mine[1]["grant"]["granted_by"].clone(), mine[1]["grant"]["role"].clone()), (json!("personal-org"), json!("admin")), "his own: {mine:?}");
    let own = mine[1]["grant"]["scope"].clone();
    assert_eq!((mine[2]["grant"]["principal"].clone(), mine[2]["grant"]["scope"].clone()), (json!("everyone"), json!("hypermemetic:IDENTITY")), "{mine:?}");
    let who = call(&bob, "auth.whoami", json!({})).await;
    assert_eq!(who[0]["memberships"], json!([{ "role": "admin", "scope": own }, { "role": "viewer", "scope": "hypermemetic:IDENTITY" }]), "{who:?}");
    // He holds nothing of his own: he still waits for an admin.
    let waiting = call(&ada, "members.requests", json!({})).await;
    assert!(waiting.iter().any(|e| e["type"] == "waiting" && e["principal"] == format!("idp:{BOB}")), "{waiting:?}");

    // An anonymous socket reads nothing of it.
    // (This harness refuses one at the upgrade; where one is let in, it
    // reaches the anonymous view: the gate never asks a grant of no one.)
    if let Ok(anon) = WsClientBuilder::default().build(format!("ws://127.0.0.1:{}", w.port)).await {
        let refused = call(&anon, "tickets.get", json!({ "id": "IDENTITY-2" })).await;
        assert_ne!(refused[0]["type"], "ticket", "{refused:?}");
    }

    // A revoke takes it back from everyone at once.
    let gone = call(&ada, "members.revoke", json!({ "everyone": true, "scope": "IDENTITY" })).await;
    assert_eq!((gone[0]["type"].clone(), gone[0]["existed"].clone()), (json!("revoked"), json!(true)), "{gone:?}");
    assert!(ids(&call(&bob, "tickets.list", json!({})).await).is_empty(), "nothing again");
}

/// V2-41: a person accepted has an organization of their own — made with
/// their first grant, named by their principal, theirs to file in as admin,
/// and theirs for good: their admin there (ACCESS-79) is not revoked, nor it
/// deleted.
#[tokio::test]
async fn an_accepted_person_has_an_organization_of_their_own() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    let bob = as_(&w, BOB, "bob").await;
    let me = format!("idp:{BOB}");
    let home = menger_tickets_api::store::personal_name(&me, 10).to_string();
    let named = |orgs: &[Value]| orgs.iter().find(|o| o["org"]["name"] == home.as_str()).cloned();
    assert!(named(&call(&ada, "orgs.list", json!({})).await).is_none(), "waiting: none yet");

    assert_eq!(call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await[0]["type"], "grant");
    let mine = named(&call(&bob, "orgs.list", json!({})).await).expect("his own, in his list");
    assert_eq!(mine["org"]["owner"], me.as_str());
    let made = call(&bob, "tickets.create", json!({ "epic": format!("{home}:NOTES"), "kind": "scope", "title": "notes" })).await;
    assert_eq!(made[0]["type"], "created", "admin in it roots a shortcode: {made:?}");

    let no = call(&ada, "members.revoke", json!({ "principal": me, "scope": format!("{home}:") })).await;
    assert!(no[0]["message"].as_str().is_some_and(|m| m.contains("always admin")), "{no:?}");
    let no = call(&ada, "orgs.delete", json!({ "name": home })).await;
    assert!(no[0]["message"].as_str().is_some_and(|m| m.contains("never deleted")), "{no:?}");
    // A second grant makes no second one.
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "viewer")).await;
    let owned = call(&ada, "orgs.list", json!({})).await.iter().filter(|o| o["org"]["owner"] == me.as_str()).count();
    assert_eq!(owned, 1);
}

// ── TICKETS-39: a watch of one actor's writes ─────────────────────────────

/// Every item an actor watch heard is a `wrote` naming that actor.
fn all_by(heard: &[Value], actor: &str) {
    for e in heard {
        assert_eq!((e["type"].as_str(), e["actor"].as_str()), (Some("wrote"), Some(actor)), "only the actor's writes, each said `wrote`: {heard:?}");
    }
}

/// The inner events of what an actor watch heard: `(type, ticket id)`.
fn inner(heard: &[Value]) -> Vec<(String, String)> {
    heard
        .iter()
        .map(|e| {
            let ev = &e["event"];
            let id = ev["ticket"]["id"].as_str().or(ev["id"].as_str()).unwrap_or("").to_string();
            (ev["type"].as_str().unwrap_or("").to_string(), id)
        })
        .collect()
}

#[tokio::test]
async fn an_actor_watch_hears_that_actor_s_writes_alone_each_naming_it() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(ALICE, "IDENTITY", "editor")).await;
    call(&ada, "members.grant", grant(BOB, "IDENTITY", "editor")).await;
    let (alice, bob) = (as_(&w, ALICE, "alice").await, as_(&w, BOB, "bob").await);
    let alice_p = format!("idp:{ALICE}");
    let mut of_alice = sub(&ada, "tickets.watch", json!({ "actor": alice_p })).await;
    let mut filtered = sub(&ada, "tickets.watch", json!({ "actor": alice_p, "filter": "label seen" })).await;
    let mut plain = sub(&ada, "tickets.watch", json!({})).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    // Bob writes first — a title, and a label that moves IDENTITY-2 into the filter.
    call(&bob, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "bob's" })).await;
    call(&bob, "tickets.label", json!({ "id": "IDENTITY-2", "add": ["seen"] })).await;
    // Then Alice: a title, the label off (out of the filter), and a queue write.
    call(&alice, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "alice's" })).await;
    call(&alice, "tickets.label", json!({ "id": "IDENTITY-2", "remove": ["seen"] })).await;
    let q = call(&alice, "tickets.queue", json!({ "id": "IDENTITY-2", "urgency": "today", "reason": "look" })).await;
    assert_eq!(q[0]["type"], "queued", "{q:?}");
    // And Ada, whom nobody here follows.
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "ada's" })).await;

    let (heard, _) = drain(&mut of_alice, Duration::from_millis(800)).await;
    all_by(&heard, &alice_p);
    assert_eq!(heard[0]["name"], "alice", "the display name beside the principal: {heard:?}");
    let evs = inner(&heard);
    assert!(evs.contains(&("amended".into(), "IDENTITY-2".into())), "{evs:?}");
    assert!(evs.contains(&("labels_changed".into(), "IDENTITY-2".into())), "{evs:?}");
    assert!(evs.iter().any(|(t, _)| t == "queued"), "a queue write is its caller's too: {evs:?}");
    assert!(!format!("{heard:?}").contains("bob's"), "nothing of Bob's write: {heard:?}");
    assert!(!format!("{heard:?}").contains("OUGHT-2"), "nothing of Ada's: {heard:?}");
    let titles: Vec<&str> = heard.iter().filter_map(|e| e["event"]["ticket"]["title"].as_str()).collect();
    assert!(titles.iter().all(|t| *t == "alice's"), "{titles:?}");

    // The filtered one: Bob's label moved IDENTITY-2 in — not said; Alice's moved it out — said.
    let (heard, _) = drain(&mut filtered, Duration::from_millis(300)).await;
    all_by(&heard, &alice_p);
    let evs = inner(&heard);
    assert!(!evs.iter().any(|(t, _)| t == "entered"), "Bob's write moved it in, and that is Bob's: {evs:?}");
    assert!(evs.contains(&("left".into(), "IDENTITY-2".into())), "{evs:?}");

    // Without `actor`, the stream is as it was: no `wrote`, every writer's.
    let (heard, _) = drain(&mut plain, Duration::from_millis(300)).await;
    assert!(heard.iter().all(|e| e["type"] != "wrote"), "{heard:?}");
    assert_eq!(amended(&heard), ["IDENTITY-2", "IDENTITY-2", "OUGHT-2"]);
}

#[tokio::test]
async fn an_actor_watch_never_widens_the_watcher_s_reach() {
    let w = start().await;
    let ada = as_(&w, ADA, "ada").await;
    tickets(&ada).await;
    call(&ada, "members.grant", grant(BOB, "OUGHT", "viewer")).await;
    let bob = as_(&w, BOB, "bob").await;
    let mut watch = sub(&bob, "tickets.watch", json!({ "actor": format!("idp:{ADA}") })).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    call(&ada, "tickets.amend", json!({ "id": "IDENTITY-2", "title": "unseen" })).await;
    call(&ada, "tickets.amend", json!({ "id": "OUGHT-2", "title": "seen" })).await;
    let (heard, _) = drain(&mut watch, Duration::from_millis(800)).await;
    all_by(&heard, &format!("idp:{ADA}"));
    let amended: Vec<String> = inner(&heard).into_iter().filter(|(t, _)| t == "amended").map(|(_, id)| id).collect();
    assert_eq!(amended, ["OUGHT-2"], "IDENTITY-2 is out of Bob's reach, whoever wrote it");
    assert!(!format!("{heard:?}").contains("unseen"), "{heard:?}");

    // An actor is a principal: a display name is refused before the watch opens.
    let named = call(&bob, "tickets.watch", json!({ "actor": "ada" })).await;
    assert!(format!("{named:?}").contains("principal"), "{named:?}");
}

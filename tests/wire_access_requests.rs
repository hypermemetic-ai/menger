//! ACCESS-66: a person asks an organization for a role, and its admins
//! decide — every scenario of the ticket over the real socket, on a
//! throwaway (the built binary on its own port and database, behind its key
//! provider, ACCESS-24), as synapse reaches it: `members.access.request`,
//! `mine` and `withdraw` for any signed-in principal; `list`, `approve` and
//! `decline` for an admin of the request's organization or of `*`, and to
//! anyone else a request that is not there.

mod support;

use serde_json::{json, Value};
use std::path::Path;
use support::{call, connect, connect_as, principal_of, spawn_menger, Spawned};

/// `editor` on `*`: sees every organization.
const EVERYWHERE_EDITOR: [u8; 32] = [0xa1; 32];
/// `admin` on `acme:`.
const ACME_ADMIN: [u8; 32] = [0xa2; 32];
/// `admin` on `other:` alone.
const OTHER_ADMIN: [u8; 32] = [0xa3; 32];
/// `admin` on `acme:DOCS` alone.
const DOCS_ADMIN: [u8; 32] = [0xa4; 32];
/// `viewer` on `acme:DOCS`: a role in acme, none in other.
const ACME_VIEWER: [u8; 32] = [0xa5; 32];
/// `editor` on `*`, who asks for many.
const ASKS_MUCH: [u8; 32] = [0xa6; 32];

async fn start(db: &Path) -> Spawned {
    let port = support::free_port().await;
    spawn_menger(port, db, &["--no-shell".to_string()]).await
}

/// The one event `method` answers.
async fn one(c: &jsonrpsee::ws_client::WsClient, method: &str, params: Value) -> Value {
    let got = call(c, method, params.clone()).await;
    assert_eq!(got.len(), 1, "{method} {params}: one event: {got:?}");
    got.into_iter().next().unwrap()
}

/// The rows of a `mine` or `list`, its page last.
fn rows(evs: &[Value]) -> Vec<Value> {
    assert_eq!(evs.last().map(|e| e["type"].clone()), Some(json!("page")), "a page ends it: {evs:?}");
    evs.iter().filter(|e| e["type"] == "request").map(|e| e["request"].clone()).collect()
}

/// A row its requester reads: its own principal, and no other — the decider
/// named by `decided_by_member` and `decided_by_name` alone.
fn names_no_other_principal(row: &Value, requester: &[u8; 32], decider: &[u8; 32]) {
    assert_eq!(row["principal"], json!(principal_of(requester)), "its own principal: {row}");
    assert!(!row.to_string().contains(&principal_of(decider)), "no decider's principal: {row}");
    assert!(row["decided_by"].is_null(), "decided_by is another's principal, so null: {row}");
    assert!(row["decided_by_member"].as_str().is_some_and(|m| m.len() == 64), "the decider's member id: {row}");
    assert!(row["decided_by_name"].as_str().is_some_and(|n| !n.is_empty()), "the decider's name: {row}");
}

fn in_band_error(e: &Value) -> String {
    assert_eq!(e["type"], "error", "an in-band error: {e}");
    assert!(e.get("error_kind").is_none(), "in band, not the gate's: {e}");
    e["message"].as_str().unwrap().to_string()
}

/// acme (with a DOCS shortcode), other, third and fourth; each fixture's grant.
async fn setup(admin: &jsonrpsee::ws_client::WsClient) {
    for name in ["acme", "other", "third", "fourth"] {
        assert_eq!(one(admin, "orgs.create", json!({ "name": name })).await["type"], "created", "{name}");
    }
    let made = call(admin, "tickets.create", json!({ "epic": "acme:DOCS", "kind": "scope", "title": "acme's docs" })).await;
    assert_eq!(made[0]["type"], "created", "{made:?}");
    for (seed, scope, role) in [
        (&EVERYWHERE_EDITOR, "*", "editor"),
        (&ACME_ADMIN, "acme:", "admin"),
        (&OTHER_ADMIN, "other:", "admin"),
        (&DOCS_ADMIN, "acme:DOCS", "admin"),
        (&ACME_VIEWER, "acme:DOCS", "viewer"),
        (&ASKS_MUCH, "*", "editor"),
    ] {
        let g = one(admin, "members.grant", json!({ "principal": principal_of(seed), "scope": scope, "role": role })).await;
        assert_eq!(g["type"], "grant", "{role} on {scope}: {g}");
    }
}

#[tokio::test]
async fn a_request_is_made_kept_and_followed_by_its_requester() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let db = dir.path().join("tickets.db");
    let server = start(&db).await;
    let admin = connect(server.port).await;
    setup(&admin).await;
    let editor = connect_as(&EVERYWHERE_EDITOR, server.port).await;

    // Scenario: made.
    let made = one(&editor, "members.access.request", json!({ "org": "acme", "role": "agent_user", "note": "to attach my laptop" })).await;
    assert_eq!(made["type"], "requested", "{made}");
    let r = &made["request"];
    for field in ["id", "principal", "name", "org", "role", "note", "state", "asked_at", "decided_at", "decided_by", "decided_by_name", "decision_note", "granted_scope"] {
        assert!(r.get(field).is_some(), "{field} is there (null when absent): {r}");
    }
    assert_eq!(
        (&r["principal"], &r["org"], &r["role"], &r["note"], &r["state"], &r["decided_at"], &r["granted_scope"]),
        (&json!(principal_of(&EVERYWHERE_EDITOR)), &json!("acme"), &json!("agent_user"), &json!("to attach my laptop"), &json!("open"), &Value::Null, &Value::Null),
        "{r}"
    );
    assert!(r["id"].as_u64().is_some_and(|n| n > 0) && r["asked_at"].as_i64().is_some(), "{r}");
    let id = r["id"].clone();

    // Scenario: made twice — the same id, the later note; mine lists one.
    let again = one(&editor, "members.access.request", json!({ "org": "acme", "role": "agent_user", "note": "still need it" })).await;
    assert_eq!((&again["request"]["id"], &again["request"]["note"]), (&id, &json!("still need it")), "{again}");
    let mine = rows(&call(&editor, "members.access.mine", json!({})).await);
    assert_eq!(mine.len(), 1, "{mine:?}");

    // …and after a restart.
    drop((editor, admin, server));
    let server = start(&db).await;
    let editor = connect_as(&EVERYWHERE_EDITOR, server.port).await;
    let mine = rows(&call(&editor, "members.access.mine", json!({})).await);
    assert_eq!(mine, [again["request"].clone()], "kept, as it was");

    // Scenario: the admin's role — never asked for.
    let e = in_band_error(&one(&editor, "members.access.request", json!({ "org": "acme", "role": "admin" })).await);
    assert!(e.contains("admin is given by an admin, never asked for"), "{e}");

    // Scenario: an organization out of sight — word for word a missing one's.
    let viewer = connect_as(&ACME_VIEWER, server.port).await;
    let other = in_band_error(&one(&viewer, "members.access.request", json!({ "org": "other", "role": "viewer" })).await);
    let none = in_band_error(&one(&viewer, "members.access.request", json!({ "org": "nosuchorg", "role": "viewer" })).await);
    println!("other: {other}\nnosuchorg: {none}");
    assert_eq!(other.replace("other", "ORG"), none.replace("nosuchorg", "ORG"), "out of sight is answered as none");
    assert!(one(&viewer, "members.access.request", json!({ "org": "acme", "role": "editor" })).await["type"] == "requested", "its own organization it may ask");

    // Scenario: another's request — withdrawn as one there is not.
    let theirs = in_band_error(&one(&viewer, "members.access.withdraw", json!({ "id": id })).await);
    let missing = in_band_error(&one(&viewer, "members.access.withdraw", json!({ "id": 999_999 })).await);
    assert_eq!(theirs.replace(&id.to_string(), "N"), missing.replace("999999", "N"), "{theirs} / {missing}");
    assert_eq!(rows(&call(&editor, "members.access.mine", json!({ "state": "open" })).await).len(), 1, "still open");

    // Its own: withdrawn, then decided once.
    let gone = one(&editor, "members.access.withdraw", json!({ "id": id })).await;
    assert_eq!((&gone["type"], &gone["request"]["state"]), (&json!("withdrawn"), &json!("withdrawn")), "{gone}");
    assert_eq!(gone["request"]["decided_by"], json!(principal_of(&EVERYWHERE_EDITOR)), "its own withdrawal: its own principal, kept");
    let e = in_band_error(&one(&editor, "members.access.withdraw", json!({ "id": id })).await);
    assert!(e.contains("is withdrawn"), "{e}");

    // A parameter its type refuses, before the method runs.
    let bad = one(&editor, "members.access.withdraw", json!({ "id": 0 })).await;
    assert_eq!(bad["type"], "error", "{bad}");
    assert!(bad.to_string().contains("invalid") || bad.to_string().contains("-32602"), "invalid_params: {bad}");
}

#[tokio::test]
async fn sixteen_open_requests_are_the_most() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let server = start(&dir.path().join("tickets.db")).await;
    let admin = connect(server.port).await;
    setup(&admin).await;
    let asker = connect_as(&ASKS_MUCH, server.port).await;
    let asks: Vec<(&str, &str)> = ["acme", "other", "third", "fourth"]
        .into_iter()
        .flat_map(|o| ["chatter", "agent_user", "viewer", "deployer", "editor"].map(|r| (o, r)))
        .collect();
    for (org, role) in &asks[..16] {
        assert_eq!(one(&asker, "members.access.request", json!({ "org": org, "role": role })).await["type"], "requested");
    }
    let e = in_band_error(&one(&asker, "members.access.request", json!({ "org": asks[16].0, "role": asks[16].1 })).await);
    assert!(e.contains("16 requests are open") && e.contains("withdraw"), "{e}");
    // Paged as the other lists: newest first, page.next reads on.
    let first = call(&asker, "members.access.mine", json!({ "limit": 10 })).await;
    let page = first.last().unwrap().clone();
    assert_eq!((rows(&first).len(), &page["remaining"]), (10, &json!(6)), "{page}");
    let rest = rows(&call(&asker, "members.access.mine", json!({ "after": page["next"] })).await);
    assert_eq!(rest.len(), 6);
}

#[tokio::test]
async fn an_organization_s_admins_decide_and_no_one_else() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let server = start(&dir.path().join("tickets.db")).await;
    let port = server.port;
    let admin = connect(port).await;
    setup(&admin).await;
    let (editor, acme_admin) = (connect_as(&EVERYWHERE_EDITOR, port).await, connect_as(&ACME_ADMIN, port).await);
    let ask = |role: &'static str| {
        let editor = &editor;
        async move { one(editor, "members.access.request", json!({ "org": "acme", "role": role })).await["request"]["id"].clone() }
    };
    let agent = ask("agent_user").await;

    // Scenario: another organization's admin, and an admin of one shortcode —
    // they see none of acme's, and approve it as one that is not there.
    for (seed, who) in [(&OTHER_ADMIN, "other's admin"), (&DOCS_ADMIN, "acme:DOCS's admin")] {
        let c = connect_as(seed, port).await;
        let listed = call(&c, "members.access.list", json!({})).await;
        assert!(rows(&listed).is_empty(), "{who} lists none of acme's: {listed:?}");
        assert!(rows(&call(&c, "members.access.list", json!({ "org": "acme" })).await).is_empty(), "{who}: nor by name");
        for method in ["members.access.approve", "members.access.decline"] {
            let e = in_band_error(&one(&c, method, json!({ "id": agent })).await);
            let none = in_band_error(&one(&c, method, json!({ "id": 999_999 })).await);
            assert_eq!(e.replace(&agent.to_string(), "N"), none.replace("999999", "N"), "{who}, {method}");
        }
    }
    // Not an admin anywhere: the gate's refusal.
    assert_eq!(one(&editor, "members.access.list", json!({})).await["error_kind"], "forbidden");

    // acme's admin lists it — with no principal in it (ACCESS-65's rule).
    let listed = rows(&call(&acme_admin, "members.access.list", json!({})).await);
    assert_eq!(listed.iter().map(|r| r["id"].clone()).collect::<Vec<_>>(), [agent.clone()], "{listed:?}");
    let row = &listed[0];
    assert!(row["principal"].is_null() && row["member"].as_str().is_some_and(|m| m.len() == 64), "a member id, no principal: {row}");
    let text = Value::Array(listed.clone()).to_string();
    for issuer in ["key:", "idp:", "oidc:"] {
        assert!(!text.contains(issuer), "a list row holds no {issuer} principal: {text}");
    }

    // Scenario: a scope outside the organization, or one it does not administer — refused, and open.
    let e = in_band_error(&one(&acme_admin, "members.access.approve", json!({ "id": agent, "scope": "other:" })).await);
    assert!(e.contains("needs admin on other:"), "{e}");
    let e = in_band_error(&one(&admin, "members.access.approve", json!({ "id": agent, "scope": "other:" })).await);
    assert!(e.contains("is not in acme"), "{e}");
    assert_eq!(rows(&call(&acme_admin, "members.access.list", json!({})).await).len(), 1, "still open");

    // Scenario: approved.
    let approved = one(&acme_admin, "members.access.approve", json!({ "id": agent })).await;
    assert_eq!(approved["type"], "approved", "{approved}");
    let (request, grant) = (&approved["request"], &approved["grant"]);
    assert_eq!((&request["state"], &request["granted_scope"]), (&json!("granted"), &json!("acme:")), "{request}");
    assert!(request["decided_by_member"].as_str().is_some() && request["principal"].is_null(), "an admin's answer names by member: {request}");
    assert_eq!((&grant["scope"], &grant["role"], &grant["principal"]), (&json!("acme:"), &json!("agent_user"), &json!(principal_of(&EVERYWHERE_EDITOR))), "{grant}");
    let theirs = rows(&call(&editor, "members.access.mine", json!({})).await);
    assert_eq!(theirs[0]["state"], "granted", "{theirs:?}");
    names_no_other_principal(&theirs[0], &EVERYWHERE_EDITOR, &ACME_ADMIN);
    assert_eq!(theirs[0]["decided_by_member"], request["decided_by_member"], "the same member id the admin's answer gave");
    let held = call(&editor, "members.mine", json!({})).await;
    assert!(held.iter().any(|e| e["type"] == "grant" && e["grant"]["scope"] == "acme:" && e["grant"]["role"] == "agent_user"), "members.mine lists it: {held:?}");

    // Scenario: decided once.
    for (method, params) in [("members.access.approve", json!({ "id": agent })), ("members.access.decline", json!({ "id": agent }))] {
        let e = in_band_error(&one(&acme_admin, method, params).await);
        assert!(e.contains("is granted"), "{method}: {e}");
    }
    let e = in_band_error(&one(&editor, "members.access.withdraw", json!({ "id": agent })).await);
    assert!(e.contains("is granted"), "{e}");

    // Scenario: a role already held there — held { request, role, scope }, nothing granted; replaced when asked.
    let editor_ask = ask("viewer").await;
    let held = one(&acme_admin, "members.access.approve", json!({ "id": editor_ask })).await;
    assert_eq!((&held["type"], &held["role"], &held["scope"], &held["request"]["state"]), (&json!("held"), &json!("agent_user"), &json!("acme:"), &json!("open")), "{held}");
    let still = call(&editor, "members.mine", json!({})).await;
    assert!(still.iter().any(|e| e["grant"]["scope"] == "acme:" && e["grant"]["role"] == "agent_user"), "nothing replaced: {still:?}");
    let replaced = one(&acme_admin, "members.access.approve", json!({ "id": editor_ask, "replace": true })).await;
    assert_eq!((&replaced["type"], &replaced["grant"]["role"]), (&json!("approved"), &json!("viewer")), "{replaced}");

    // Scenario: approved narrower.
    let docs = ask("deployer").await;
    let narrow = one(&acme_admin, "members.access.approve", json!({ "id": docs, "scope": "acme:DOCS" })).await;
    assert_eq!((&narrow["grant"]["scope"], &narrow["request"]["granted_scope"]), (&json!("acme:DOCS"), &json!("acme:DOCS")), "{narrow}");

    // Scenario: after a decision — declined with a note, read by the requester.
    let declined_id = ask("chatter").await;
    let declined = one(&acme_admin, "members.access.decline", json!({ "id": declined_id, "note": "not this quarter" })).await;
    assert_eq!(declined["type"], "declined", "{declined}");
    let mine = rows(&call(&editor, "members.access.mine", json!({ "state": "declined" })).await);
    let row = &mine[0];
    assert_eq!(
        (&row["id"], &row["state"], &row["decision_note"]),
        (&declined_id, &json!("declined"), &json!("not this quarter")),
        "{row}"
    );
    assert!(row["decided_at"].as_i64().is_some(), "{row}");
    names_no_other_principal(row, &EVERYWHERE_EDITOR, &ACME_ADMIN);
    // An admin of `*` reads it too, by state.
    let all = rows(&call(&admin, "members.access.list", json!({ "state": "declined" })).await);
    assert_eq!(all.iter().map(|r| r["id"].clone()).collect::<Vec<_>>(), [declined_id], "{all:?}");
    assert!(!Value::Array(all).to_string().contains("key:"), "no principal in the operator's rows either");
}

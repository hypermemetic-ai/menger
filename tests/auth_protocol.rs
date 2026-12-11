//! AUTH-7: menger adopts the AUTH protocol — black-box over the built
//! binary, as `main` wires it (`--auth-provider key --admin key:<boss>`),
//! and once without any provider (login off, as prod runs today).
//!
//! - every method's grant is the role IDENTITY-21 asked of it
//!   ([`the_roles_are_what_identity_21_asked_method_by_method`], in process);
//! - an anonymous connection is admitted and sees only the door
//!   (`auth.providers`, `auth.login`, `auth.signup`), and can call nothing
//!   else;
//! - a signed-in caller's view lists only what it holds, with `held_on`, and
//!   its hash differs by holdings;
//! - a refusal is typed (`error_kind`, `grant`, `scope`, `roles`,
//!   `held_on`); `auth.whoami` and `auth.requires` say who and what;
//! - an admin's `auth.role_set` changes a caller's view and calls, and is
//!   kept in the store across a restart;
//! - login off: no gate — every method's params as they were, `_info` as it
//!   was, anonymous calls answered.
//!
//! Every server has its own throwaway database and free ports; prod and test
//! are never touched. The keys are fixtures.

#![cfg(unix)]

#[path = "support/ports.rs"]
mod ports;
use ed25519_dalek::SigningKey;
use jsonrpsee::core::client::{Subscription, SubscriptionClientT};
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use plexus_rpc::auth_core::adapters::{key_principal, sign_key_proof};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The operator's key (`--admin`): admin on `*`.
const BOSS: [u8; 32] = [0xb0; 32];
/// Agents' keys.
const AGENT: [u8; 32] = [0xa9; 32];
const OTHER: [u8; 32] = [0xa7; 32];

fn principal(seed: &[u8; 32]) -> String {
    key_principal(SigningKey::from_bytes(seed).verifying_key().as_bytes()).to_string()
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}

fn nonce() -> [u8; 32] {
    static N: AtomicU8 = AtomicU8::new(1);
    let mut n = [0u8; 32];
    n[0] = N.fetch_add(1, Ordering::Relaxed);
    n[1] = std::process::id() as u8;
    n[2..10].copy_from_slice(&std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos().to_le_bytes()[..8]);
    n
}

async fn free_port() -> u16 {
    ports::free_port()
}

/// A spawned `menger`. Dropping SIGKILLs.
struct Server {
    child: Child,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The binary on `db`, its socket on a free port, with `--auth-provider key
/// --admin key:<boss>` (ACCESS-24: there is no start without a provider).
async fn spawn(db: &Path) -> Server {
    for _ in 0..3 {
        let port = free_port().await;
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_menger"));
        cmd.args(["start", "--foreground"]).arg("--port")
            .arg(port.to_string())
            .arg("--no-shell")
            .arg("--no-rest")
            .arg("--db-path")
            .arg(db)
            .env("PLEXUS_NO_REGISTRY", "1")
            .env_remove("MENGER_DB_PATH")
            .env_remove("MENGER_AUTH_PROVIDERS")
            .env_remove("MENGER_ADMINS")
            .env_remove("MENGER_REQUIRE_LOGIN")
            .env_remove("RUST_LOG")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        cmd.arg("--auth-provider").arg("key").arg("--admin").arg(principal(&BOSS));
        let mut server = Server { child: cmd.spawn().expect("spawn menger"), port };
        for _ in 0..200 {
            if server.child.try_wait().unwrap().is_some() {
                break;
            }
            if tokio::net::TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
                tokio::time::sleep(Duration::from_millis(50)).await;
                if server.child.try_wait().unwrap().is_none() {
                    return server;
                }
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        drop(server);
    }
    panic!("menger failed to start");
}

async fn connect(port: u16, bearer: Option<&str>) -> WsClient {
    let mut h = HeaderMap::new();
    if let Some(b) = bearer {
        h.insert("authorization", HeaderValue::from_str(&format!("Bearer {b}")).unwrap());
    }
    WsClientBuilder::default().set_headers(h).build(format!("ws://127.0.0.1:{port}")).await.expect("admitted")
}

/// A connection as the key `seed`, by its proof at the upgrade.
async fn as_key(port: u16, seed: &[u8; 32], agent: &str) -> WsClient {
    connect(port, Some(&sign_key_proof(seed, &format!("ws://127.0.0.1:{port}"), agent, &nonce(), now()))).await
}

/// A call's items: each data item's content; an error item whole (and the
/// stream ends there).
async fn call(c: &WsClient, method: &str, params: Value) -> Vec<Value> {
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    let mut s: Subscription<Value> = c.subscribe("menger.call", p, "menger.call_unsub").await.unwrap();
    let mut out = Vec::new();
    while let Ok(Some(Ok(item))) = tokio::time::timeout(Duration::from_secs(5), s.next()).await {
        match item["type"].as_str() {
            // PERF-15: a page's `rows` read as the per-row events it carries.
            Some("data") => match item["content"].clone() {
                c if c["type"] == "rows" => out.extend(c["items"].as_array().cloned().unwrap_or_default()),
                c => out.push(c),
            },
            Some("error") => {
                out.push(item);
                break;
            }
            _ => break,
        }
    }
    out
}

async fn one(c: &WsClient, method: &str, params: Value) -> Value {
    let mut evs = call(c, method, params).await;
    assert_eq!(evs.len(), 1, "{method}: {evs:?}");
    evs.remove(0)
}

async fn info(c: &WsClient) -> Value {
    let mut s: Subscription<Value> = c.subscribe("_info", ObjectParams::new(), "_info_unsub").await.unwrap();
    let item = tokio::time::timeout(Duration::from_secs(5), s.next()).await.unwrap().unwrap().unwrap();
    item["content"].clone()
}

/// Each activation the caller's `menger.schema` shows, with its methods.
async fn view(c: &WsClient) -> BTreeMap<String, BTreeSet<String>> {
    let service = one(c, "menger.schema", json!({})).await;
    let mut out = BTreeMap::new();
    for child in service["children"].as_array().cloned().unwrap_or_default() {
        let ns = child["namespace"].as_str().unwrap().to_string();
        let schema = one(c, &format!("{ns}.schema"), json!({})).await;
        let methods = schema["methods"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_string()).filter(|m| m != "schema").collect();
        out.insert(ns, methods);
    }
    out
}

fn names(xs: &[&str]) -> BTreeSet<String> {
    xs.iter().map(|s| s.to_string()).collect()
}

/// A, B and C, each a scope with one build under it (C hosted under A-1).
async fn tickets(boss: &WsClient) {
    for (epic, parent) in [("A", None), ("B", None), ("C", Some("A-1"))] {
        let made = call(boss, "tickets.create", json!({ "epic": epic, "title": format!("{epic} root"), "kind": "scope", "parent": parent })).await;
        assert_eq!(made[0]["type"], "created", "{made:?}");
        let made = call(boss, "tickets.create", json!({ "epic": epic, "title": format!("{epic} work"), "parent": format!("{epic}-1") })).await;
        assert_eq!(made[0]["type"], "created", "{made:?}");
    }
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}

// ── In process: the method → grant mapping ───────────────────────────────

/// What IDENTITY-21/IDENTITY-37 asked of a caller, method by method, before
/// AUTH-7 (`Access::verify_call` + `VerifiedUser::require`; ACCESS-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Today {
    /// Any connection admitted at all (anonymous ones included when login
    /// was on but not required).
    Anyone,
    /// Any signed-in caller, whatever it held.
    SignedIn,
    Viewer,
    Editor,
    Admin,
}

/// Every method of menger's four activations, with what it asked before
/// AUTH-7, and its target now. Reads asked viewer on what they answered
/// (scoped, never refused but for holding nothing); writes editor on the
/// ticket they touch (`create`: on its parent or shortcode root;
/// `set_parent`: on both sides, admin on both for a shortcode's root);
/// members' admin methods admin on the scope.
const TODAY: &[(&str, Today, Option<&str>)] = &[
    ("tickets.health", Today::Anyone, None),
    ("tickets.get", Today::Viewer, None),
    ("tickets.list", Today::Viewer, None),
    ("tickets.find", Today::Viewer, None),
    ("tickets.search", Today::Viewer, None),
    ("tickets.nav.member", Today::Viewer, None),
    ("tickets.nav.groups", Today::Viewer, None),
    ("tickets.nav.extents", Today::Viewer, None),
    ("tickets.nav.counts", Today::Viewer, None),
    ("tickets.nav.facets", Today::Viewer, None),
    ("tickets.nav.tree", Today::Viewer, None),
    // ACCESS-17: `tickets work` — the order of work, reads, a viewer's
    // (was `tickets.ready_set`, `waves`, …). MENGER-31: a ticket's boards.
    ("tickets.work.ready", Today::Viewer, None),
    ("tickets.work.waves", Today::Viewer, None),
    ("tickets.work.waves_under", Today::Viewer, None),
    ("tickets.work.waves_to", Today::Viewer, None),
    ("tickets.work.blockers", Today::Viewer, None),
    ("tickets.watch", Today::Viewer, None),
    // MENGER-13: a ticket's history is a read.
    ("tickets.history", Today::Viewer, None),
    // V2-24: the permit question another service asks through the seam.
    ("tickets.may", Today::Viewer, None),
    ("tickets.components", Today::Viewer, None),
    // COMP-16: what a body's frame may read (its row came with KEEL-48's run of the suite).
    ("tickets.frame_reach", Today::Viewer, None),
    ("tickets.create", Today::Editor, None),
    ("tickets.set_status", Today::Editor, Some("id")),
    ("tickets.set_kind", Today::Editor, Some("id")),
    ("tickets.set_parent", Today::Editor, Some("id")),
    ("tickets.amend", Today::Editor, Some("id")),
    ("tickets.commits.link", Today::Editor, Some("id")),
    ("tickets.commits.unlink", Today::Editor, Some("id")),
    // TICKETS-28: a parent's subtasks — read as its children are; made like `create`, under it.
    ("tickets.subtasks.list", Today::Viewer, None),
    ("tickets.subtasks.create", Today::Editor, None),
    // ACCESS-14: tickets' inputs child, gated by its whole path.
    ("tickets.inputs.list", Today::Viewer, None),
    // APP-90: a question filed as a text input — an editor's, on the ticket.
    ("tickets.inputs.ask", Today::Editor, Some("ticket")),
    ("tickets.inputs.answer", Today::Editor, Some("ticket")),
    ("tickets.inputs.clear", Today::Editor, Some("ticket")),
    ("tickets.inputs.close", Today::Editor, Some("ticket")),
    ("tickets.inputs.reopen", Today::Editor, Some("ticket")),
    // MENGER-39: the owner's queue — a write an editor's, on the ticket; the
    // queue itself a read.
    ("tickets.queue", Today::Editor, Some("id")),
    ("tickets.unqueue", Today::Editor, Some("id")),
    ("tickets.snooze", Today::Editor, Some("id")),
    // APP-23: a change request unqueues — an editor's, on the ticket.
    ("tickets.request_changes", Today::Editor, Some("id")),
    ("tickets.queued", Today::Viewer, None),
    // APP-24: waiting on a ticket is a read.
    ("tickets.await_reply", Today::Viewer, None),
    // TICKETS-7: a ticket's revisions — read as the ticket is; restored by an editor of it.
    ("tickets.revisions.list", Today::Viewer, None),
    ("tickets.revisions.get", Today::Viewer, None),
    ("tickets.revisions.diff", Today::Viewer, None),
    ("tickets.revisions.restore", Today::Editor, Some("id")),
    // FILTER-46: saved filters, the org's — read by a viewer, written by an editor.
    ("tickets.filters.list", Today::Viewer, None),
    ("tickets.filters.get", Today::Viewer, None),
    ("tickets.filters.check", Today::Viewer, None),
    ("tickets.filters.save", Today::Editor, None),
    ("tickets.filters.rename", Today::Editor, None),
    ("tickets.filters.delete", Today::Editor, None),
    // MENGER-12: an editor's, on the ticket it labels.
    ("tickets.label", Today::Editor, Some("id")),
    // TICKETS-9: an editor assigns.
    // MENGER-30: any part of a ticket in one write — an editor's, on it.
    ("tickets.update", Today::Editor, Some("id")),
    ("tickets.update_many", Today::Editor, Some("ids")),
    // ACT-6: moved into another shortcode — an editor's, on every one moved.
    ("tickets.reshortcode", Today::Editor, Some("ids")),
    // TICKETS-26: a subtask id.
    ("tickets.rename", Today::Editor, Some("id")),
    // ARCHIVE-2: editor writes, a permit per ticket, descendants included.
    ("tickets.archive", Today::Editor, Some("ids")),
    ("tickets.restore", Today::Editor, Some("ids")),
    // ACT-5: gone for good, and back — admin's alone.
    ("tickets.delete", Today::Admin, Some("ids")),
    ("tickets.freeze", Today::Admin, Some("id")),
    ("tickets.unfreeze", Today::Admin, Some("id")),
    ("tickets.undelete", Today::Admin, Some("ids")),
    ("members.mine", Today::Anyone, None),
    ("members.list", Today::Admin, None),
    ("members.directory", Today::Admin, None),
    ("members.public_key", Today::Admin, None),
    ("members.set_access", Today::Admin, Some("scope")),
    // ACCESS-77: the principal a member id stands for — an admin of `*`'s, for quota's seam.
    ("members.principal_of", Today::Admin, None),
    ("members.grant", Today::Admin, Some("scope")),
    ("members.revoke", Today::Admin, Some("scope")),
    ("members.requests", Today::Admin, None),
    ("members.pairing", Today::Admin, None),
    // ACCESS-73: the note someone who holds nothing leaves for the admins.
    ("members.note", Today::SignedIn, None),
    // ACCESS-80: a key asks to be connected, and reads its pairing code.
    ("members.pair", Today::SignedIn, None),
    ("session.whoami", Today::Anyone, None),
    ("session.login", Today::SignedIn, None),
    ("session.logout", Today::SignedIn, None),
    ("session.providers", Today::Anyone, None),
    // ACCESS-77: a view as a member — an admin of `*`'s alone (`everywhere`).
    ("session.view_as", Today::Admin, None),
    // ACCESS-77: the record of every call — your own a signed-in caller's,
    // everyone's the admin's; the views of you read and acknowledged by you,
    // a member's listed by the admin.
    ("audit.mine", Today::SignedIn, None),
    ("audit.list", Today::Admin, None),
    ("views.mine", Today::SignedIn, None),
    ("views.get", Today::SignedIn, None),
    ("views.acknowledge", Today::SignedIn, None),
    ("views.watch", Today::SignedIn, None),
    ("views.of", Today::Admin, None),
    // V2-24: the media service — a viewer reads an image, an editor puts
    // one; no target: whose a ticket is, is the tickets service's word
    // (`tickets.may` over the seam), so a stranger's put is `not_found`.
    ("media.get", Today::Viewer, None),
    ("media.put", Today::Editor, None),
    ("media.attach", Today::Editor, None),
    // EDITOR-10: what a file is, your usage and a link's card are reads;
    // an upload in chunks and a remote file kept are an editor's.
    ("media.info", Today::Viewer, None),
    // EDITOR-32: every kept file the caller may see — a read.
    ("media.list", Today::Viewer, None),
    ("media.usage", Today::Viewer, None),
    ("media.unfurl", Today::Viewer, None),
    ("media.begin", Today::Editor, None),
    ("media.chunk", Today::Editor, None),
    ("media.finish", Today::Editor, None),
    ("media.cancel", Today::SignedIn, None), // owner and admin grants checked inside
    ("media.open_uploads", Today::SignedIn, None),
    ("media.fetch", Today::Editor, None),
    // V2-29: the notes service — a viewer reads, follows and is present, an
    // editor writes (live updates and whole bodies), an admin deletes and
    // squashes (`notes.squash`, grantable to a role by the role table); no
    // target: the method asks the gate again on the note's organization.
    ("notes.get", Today::Viewer, None),
    ("notes.list", Today::Viewer, None),
    ("notes.search", Today::Viewer, None),
    ("notes.state", Today::Viewer, None),
    ("notes.history", Today::Viewer, None),
    ("notes.replay", Today::Viewer, None),
    ("notes.present", Today::Viewer, None),
    ("notes.here", Today::Viewer, None),
    ("notes.watch", Today::Viewer, None),
    ("notes.may", Today::Viewer, None),
    ("notes.create", Today::Editor, None),
    ("notes.update", Today::Editor, None),
    ("notes.save", Today::Editor, None),
    ("notes.rename", Today::Editor, None),
    ("notes.restore", Today::Editor, None),
    ("notes.delete", Today::Admin, None),
    ("notes.squash", Today::Admin, None),
    // V2-31: the quota service — the seam's four are the server's own (an
    // admin's of `*`: no role holds them); a person's own usage anyone
    // signed in reads; the tabulation, the allowances and the recount an
    // admin's. And the tickets store's own count, which the recount reads.
    ("quota.reserve", Today::Admin, None),
    ("quota.commit", Today::Admin, None),
    ("quota.release", Today::Admin, None),
    ("quota.credit", Today::Admin, None),
    ("quota.usage", Today::SignedIn, None),
    ("quota.history", Today::SignedIn, None),
    ("quota.table", Today::Admin, None),
    ("quota.set", Today::Admin, None),
    ("quota.recount", Today::Admin, None),
    ("tickets.revisions.usage", Today::Admin, None),
    // CODE-2: the code service — a viewer opens, lists and reads what is
    // kept, an editor fetches, the admin forgets; each held anywhere.
    ("code.open", Today::Viewer, None),
    ("code.refs", Today::Viewer, None),
    ("code.tree", Today::Viewer, None),
    ("code.read", Today::Viewer, None),
    ("code.kept", Today::Viewer, None),
    ("code.fetch", Today::Editor, None),
    ("code.forget", Today::Admin, None),
    // LOGS-2: the logs service — at the gate a viewer describes and lists,
    // an editor appends, the admin defines, extends and deprecates; each
    // held anywhere, then the log's ticket decides (asked of `tickets`).
    ("logs.describe", Today::Viewer, None),
    ("logs.list", Today::Viewer, None),
    // LOGS-3: and a viewer reads and watches.
    ("logs.read", Today::Viewer, None),
    ("logs.watch", Today::Viewer, None),
    ("logs.append", Today::Editor, None),
    ("logs.define", Today::Admin, None),
    ("logs.extend", Today::Admin, None),
    ("logs.deprecate", Today::Admin, None),
    // NOTES-22: shares — a viewer asks; an admin shares; then the thing itself decides.
    ("shares.get", Today::Viewer, None),
    ("shares.publish", Today::Admin, None),
    ("shares.unpublish", Today::Admin, None),
    // V2-31: and the notes store's own count, which the recount reads.
    ("notes.usage", Today::Admin, None),
    // V2-30: questions on a range — a viewer reads them and an agent's
    // queue, an editor asks, answers and resolves.
    ("notes.threads", Today::Viewer, None),
    ("notes.waiting", Today::Viewer, None),
    ("notes.ask", Today::Editor, None),
    ("notes.reply", Today::Editor, None),
    ("notes.resolve", Today::Editor, None),
    // NOTES-4: a note's slot — a viewer reads it, an editor fills, empties,
    // says a build and patches its props.
    ("notes.slot", Today::Viewer, None),
    ("notes.fill", Today::Editor, None),
    ("notes.empty", Today::Editor, None),
    ("notes.building", Today::Editor, None),
    ("notes.props", Today::Editor, None),
    // NOTES-5: marks on a range — a viewer reads them, an editor marks and
    // takes one off (never writing the text).
    ("notes.marks", Today::Viewer, None),
    ("notes.mark", Today::Editor, None),
    ("notes.unmark", Today::Editor, None),
    // NOTES-5: and a mark's component's props, patched — an editor's.
    ("notes.mark_props", Today::Editor, None),
];

/// AUTH-7's one deliberate narrowing of the table: what an anonymous or
/// grantless caller reached before now needs a grant (or a sign-in).
fn now_needs(today: Today, method: &str) -> Today {
    match (today, method) {
        // A heartbeat that answered a grantless caller "0 tickets" is a
        // viewer's read now.
        (Today::Anyone, "tickets.health") => Today::Viewer,
        // Who am I, my grants, the providers: a signed-in caller's; an
        // anonymous one asks auth.providers / auth.login.
        (Today::Anyone, _) => Today::SignedIn,
        (t, _) => t,
    }
}

#[tokio::test]
async fn the_roles_are_what_identity_21_asked_method_by_method() {
    let dir = tmp();
    let sessions = Arc::new(menger::sessions::Sessions::new(3600, &menger::login_names()));
    let access = menger_tickets_api::access::Access::with_login(menger::session_table(&sessions), Vec::new()).minting(menger::session_table(&sessions));
    let service = menger::build_rpc_offering(&dir.path().join("t.db"), None, Default::default(), Vec::new(), access).await.unwrap();
    // MACRO-20: the children's roles are in it, each grant under its path.
    let declared = service.declared_roles();
    let viewer: BTreeSet<String> = declared["viewer"].iter().cloned().collect();
    let editor: BTreeSet<String> = declared["editor"].iter().cloned().collect();
    assert!(viewer.is_subset(&editor), "an editor holds every viewer grant");
    let signed_in: BTreeSet<&str> = menger::SIGNED_IN_GRANTS.into_iter().collect();

    // Every method of menger's activations is in the table, once.
    // ACCESS-15: a child's methods are `tickets.<child>.<method>` on the
    // wire and in the table; its schema says `<child>.<method>`.
    let mut seen = BTreeSet::new();
    // MACRO-20: the service lists them by path (`tickets.commits`), each schema
    // its own (namespace and grants as the macro wrote them).
    let children = plexus_rpc::core::plexus::Activation::static_child_schemas(&menger_tickets_api::TicketsActivation::with_access(Arc::new(menger_tickets_api::store::Store::new()), menger_tickets_api::access::Access::with_login(menger::session_table(&sessions), Vec::new())))
        .into_iter()
        .map(|(path, s)| (format!("tickets.{path}"), s));
    let top = service.list_plugin_schemas().into_iter().map(|s| (s.namespace.clone(), s));
    for (path, schema) in top.chain(children) {
        if !["tickets", "members", "session", "media", "notes", "quota", "code", "logs", "shares", "audit", "views"].contains(&schema.namespace.as_str()) && !path.starts_with("tickets.") {
            continue;
        }
        for m in &schema.methods {
            if m.name == "schema" || matches!(m.role, plexus_rpc::core::plexus::MethodRole::StaticChild) {
                continue;
            }
            let own = format!("{}.{}", schema.namespace, m.name);
            assert_eq!(m.grant.as_deref(), Some(own.as_str()), "the grant is the method");
            let grant = format!("{path}.{}", m.name);
            let (_, today, target) = TODAY.iter().find(|(g, _, _)| *g == grant).unwrap_or_else(|| panic!("{grant} is not in the table"));
            assert_eq!(m.target.as_deref(), *target, "{grant}'s target");
            let now = if signed_in.contains(grant.as_str()) {
                Today::SignedIn
            } else if viewer.contains(&grant) {
                Today::Viewer
            } else if editor.contains(&grant) {
                Today::Editor
            } else {
                Today::Admin
            };
            assert_eq!(now, now_needs(*today, &grant), "{grant}: asked {today:?} before AUTH-7");
            seen.insert(grant);
        }
    }
    assert_eq!(seen.len(), TODAY.len(), "every row is a method: {seen:?}");
    // admin is built in, never declared; nothing else is. V2-4: CHAT-16's
    // `chatter` went with chats; DEPLOY-11's `deployer` went with deployments
    // and came back for one method, V2-7's `ui.push` — a deploy pushes the
    // bundle as a deployer, never as an admin. UI-15: and `ui.promote` — a
    // release to prod is a pointer move the pipeline key makes. PKG-7: and
    // the two writes of `ui.packages` — a package's code is added by who
    // may push code, never by an editor.
    assert_eq!(declared.keys().cloned().collect::<BTreeSet<_>>(), names(&["deployer", "editor", "member", "viewer"]));
    assert_eq!(declared["deployer"].iter().cloned().collect::<BTreeSet<_>>(), names(&["ui.packages.add", "ui.packages.remove", "ui.promote", "ui.push"]), "a deployer holds the push, the promote and the two package writes, nothing else");
}

// ── Over the wire, login on ──────────────────────────────────────────────

#[tokio::test]
async fn an_anonymous_connection_sees_only_the_door_and_can_call_nothing_else() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let anon = connect(s.port, None).await;

    let i = info(&anon).await;
    assert_eq!(i["view"], "anonymous", "{i}");
    // ACCESS-19: and `session.providers`, the login page's need — public.
    assert_eq!(i["auth"]["methods"], json!(["auth.providers", "auth.login", "auth.signup", "session.providers"]), "{i}");
    let metadata = format!("http://127.0.0.1:{}/.well-known/oauth-protected-resource", s.port);
    assert_eq!(i["auth"]["resource_metadata"], metadata, "{i}");
    assert!(i["view_hash"].as_str().unwrap().starts_with("v-anon-"), "{i}");
    assert_eq!(
        view(&anon).await,
        BTreeMap::from([("auth".to_string(), names(&["providers", "login", "signup"])), ("session".to_string(), names(&["providers"]))])
    );

    // RFC 9728's document, on the socket's port.
    let doc: Value = reqwest::get(&metadata).await.unwrap().json().await.unwrap();
    assert_eq!(doc["resource"], format!("http://127.0.0.1:{}", s.port), "{doc}");

    assert_eq!(one(&anon, "auth.providers", json!({})).await, json!({ "type": "provider", "name": "key", "kind": "key" }));
    let offered = call(&anon, "session.providers", json!({})).await;
    assert!(offered.iter().all(|e| e["type"] == "provider"), "public: answered to anyone: {offered:?}");
    for (method, params) in [
        ("tickets.list", json!({})),
        ("tickets.health", json!({})),
        ("tickets.set_status", json!({ "id": "A-1", "status": "Ready" })),
        ("members.mine", json!({})),
        ("session.whoami", json!({})),
        ("auth.whoami", json!({})),
        ("auth.requires", json!({ "method": "tickets.list" })),
        ("auth.roles", json!({})),
    ] {
        let e = one(&anon, method, params).await;
        assert_eq!((e["type"].as_str(), e["error_kind"].as_str()), (Some("error"), Some("unauthenticated")), "{method}: {e}");
    }
    // A schema it may not see is not there.
    assert_eq!(one(&anon, "tickets.schema", json!({})).await["type"], "error");
    // A credential presented and refused is still a 401 at the upgrade.
    let mut h = HeaderMap::new();
    h.insert("authorization", HeaderValue::from_static("Bearer mgs_forged"));
    let bad = WsClientBuilder::default()
        .set_headers(h)
        .build(format!("ws://127.0.0.1:{}", s.port))
        .await
        .unwrap_err()
        .to_string();
    assert!(bad.contains("401"), "{bad}");
}

#[tokio::test]
async fn a_caller_s_view_lists_only_what_it_holds_and_refusals_are_typed() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;

    // Nothing held: the signed-in door — whoami, its own grants, sessions;
    // V2-31: and its own usage; V2-70: and its history; ACCESS-66: and its
    // requests for a role (`members.access`, its three of six).
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    assert_eq!(
        view(&agent).await,
        BTreeMap::from([
            ("auth".to_string(), names(&["providers", "login", "signup", "whoami", "logout", "requires"])),
            // Anyone signed in can list their uploads. Cancel conceals other owners’ IDs.
            ("media".to_string(), names(&["cancel", "open_uploads"])),
            ("members".to_string(), names(&["mine", "access", "note", "pair"])),
            ("quota".to_string(), names(&["usage", "history"])),
            ("session".to_string(), names(&["whoami", "login", "logout", "providers"])),
            // ACCESS-77: your own calls, and the views of you.
            ("audit".to_string(), names(&["mine"])),
            ("views".to_string(), names(&["mine", "get", "acknowledge", "watch"])),
        ])
    );
    let asks = one(&agent, "members.access.schema", json!({})).await;
    let asks: BTreeSet<String> = asks["methods"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_string()).filter(|m| m != "schema").collect();
    let teams = one(&agent, "members.teams.schema", json!({})).await;
    println!("a child's schema to a caller holding nothing — members.access: {asks:?}; members.teams: {:?}", teams["methods"].as_array().map(|m| m.iter().map(|m| m["name"].clone()).collect::<Vec<_>>()));
    assert!(names(&["request", "mine", "withdraw"]).is_subset(&asks), "ACCESS-66: a requester's three: {asks:?}");
    // The three are held; an admin's is the gate's to refuse.
    assert_eq!(call(&agent, "members.access.mine", json!({})).await.last().map(|e| e["type"].clone()), Some(json!("page")));
    assert_eq!(one(&agent, "members.access.list", json!({})).await["error_kind"], "forbidden", "an admin's method");
    let no = one(&agent, "tickets.list", json!({})).await;
    assert_eq!(
        (no["error_kind"].as_str(), no["grant"].as_str(), no["scope"].as_str(), no["roles"].clone(), no["held_on"].clone()),
        (Some("forbidden"), Some("tickets.list"), Some("*"), json!(["editor", "viewer", "admin"]), json!([])),
        "{no}"
    );
    // It asked by signing in: it waits for an admin.
    let waiting = call(&boss, "auth.waiting", json!({})).await;
    assert!(waiting.iter().any(|w| w["principal"] == principal(&AGENT)), "{waiting:?}");

    // Viewer on A: the reads, held on A — each with its grant; no write.
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    let v = view(&agent).await;
    assert!(v["tickets"].contains("list") && v["tickets"].contains("watch") && !v["tickets"].contains("set_status"), "{v:?}");
    assert_eq!(v["members"], names(&["mine", "access", "note", "pair"]), "no admin method");
    let schema = one(&agent, "tickets.schema", json!({})).await;
    let get = schema["methods"].as_array().unwrap().iter().find(|m| m["name"] == "list").unwrap();
    assert_eq!((get["grant"].as_str(), get["held_on"].clone()), (Some("tickets.list"), json!(["hypermemetic:A"])), "{get}");
    assert!(schema.get("roles").is_none(), "declared roles are not shown in a view");
    let listed: BTreeSet<String> = call(&agent, "tickets.list", json!({ "summary": true })).await.iter().filter_map(|e| e["summary"]["id"].as_str().map(str::to_string)).collect();
    assert_eq!(listed, names(&["A-1", "A-2", "C-1", "C-2"]), "answered from where it is held (C is hosted under A)");
    let no = one(&agent, "tickets.set_status", json!({ "id": "A-2", "status": "Ready" })).await;
    assert_eq!(
        (no["error_kind"].as_str(), no["grant"].as_str(), no["scope"].as_str(), no["roles"].clone(), no["held_on"].clone()),
        (Some("forbidden"), Some("tickets.set_status"), Some("A-2"), json!(["editor", "admin"]), json!([])),
        "{no}"
    );
    assert_eq!(no["message"], "needs tickets.set_status on A-2");

    // Editor on A: the writes there, typed refusals elsewhere, held_on said.
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "editor" })).await;
    assert_eq!(one(&agent, "tickets.set_status", json!({ "id": "C-2", "status": "Ready" })).await["type"], "status_changed");
    let no = one(&agent, "tickets.set_status", json!({ "id": "B-2", "status": "Ready" })).await;
    assert_eq!((no["scope"].as_str(), no["held_on"].clone()), (Some("B-2"), json!(["hypermemetic:A"])), "{no}");

    // View hashes: by holdings — another key holding the same shares it.
    let other = as_key(s.port, &OTHER, "worker-2").await;
    let (h_agent, h_boss, h_other) = (info(&agent).await["view_hash"].clone(), info(&boss).await["view_hash"].clone(), info(&other).await["view_hash"].clone());
    assert_ne!(h_agent, h_boss);
    assert_ne!(h_agent, h_other);
    one(&boss, "members.grant", json!({ "principal": principal(&OTHER), "scope": "A", "role": "editor" })).await;
    assert_eq!(info(&other).await["view_hash"], h_agent, "equal holdings, one view");

    // auth.whoami and auth.requires.
    let me = one(&agent, "auth.whoami", json!({})).await;
    assert_eq!(
        (me["principal"].as_str(), me["agent"].as_str(), me["memberships"].clone(), me["ceiling"].clone()),
        (Some(principal(&AGENT).as_str()), Some("worker-1"), json!([{ "role": "editor", "scope": "hypermemetic:A" }]), json!([])),
        "{me}"
    );
    let req = one(&agent, "auth.requires", json!({ "method": "tickets.set_status" })).await;
    assert_eq!(req, json!({ "type": "requires", "method": "tickets.set_status", "grant": "tickets.set_status", "target": "id", "roles": ["editor", "admin"] }));
    let req = one(&agent, "auth.requires", json!({ "method": "members.grant" })).await;
    assert_eq!((req["target"].as_str(), req["roles"].clone()), (Some("scope"), json!(["admin"])));

    // A session's ceiling (IDENTITY-42's, minted by auth.login): the gate reads it.
    let session = one(&agent, "auth.login", json!({ "flow": { "session": { "ceiling": ["viewer@A"] } } })).await;
    assert_eq!((session["type"].as_str(), session["ceiling"].clone()), (Some("session"), json!(["viewer@hypermemetic:A"])), "{session}");
    let scoped = connect(s.port, Some(session["token"].as_str().unwrap())).await;
    let no = one(&scoped, "tickets.set_status", json!({ "id": "A-2", "status": "Pending" })).await;
    assert_eq!((no["error_kind"].as_str(), no["held_on"].clone()), (Some("forbidden"), json!([])), "editor on A, within viewer@A: {no}");
    assert!(!view(&scoped).await["tickets"].contains("set_status"), "the view follows the ceiling");
    assert_eq!(one(&scoped, "auth.whoami", json!({})).await["ceiling"], json!(["viewer@hypermemetic:A"]));
    // session.login (IDENTITY-42's, kept) mints the same way.
    let compat = one(&agent, "session.login", json!({ "scope": ["viewer@A"] })).await;
    assert_eq!((compat["type"].as_str(), compat["scope"].clone()), (Some("login"), json!(["viewer@hypermemetic:A"])));
}

/// ACCESS-15 / MACRO-20: a child's methods (`tickets.commits.link` /
/// `unlink`) are gated by their whole path — the grant the service checks, on
/// the method's own target, what the editor role holds — and reach the
/// child with the caller whole (principal, session, ceiling): an editor on
/// A links and unlinks there, is refused on B, a viewer is refused naming
/// the full grant, and a session's ceiling holds inside the child.
#[tokio::test]
async fn a_child_s_methods_are_held_by_their_path() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;

    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    let no = one(&agent, "tickets.commits.link", json!({ "id": "A-2", "commits": ["77df9a0"] })).await;
    assert_eq!(
        (no["error_kind"].as_str(), no["grant"].as_str(), no["scope"].as_str(), no["roles"].clone()),
        (Some("forbidden"), Some("tickets.commits.link"), Some("A-2"), json!(["editor", "admin"])),
        "{no}"
    );
    // A viewer holds nothing below `commits`: the entry is not in its view.
    assert!(!view(&agent).await["tickets"].contains("commits"), "a viewer is shown no commits");

    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "editor" })).await;
    let linked = one(&agent, "tickets.commits.link", json!({ "id": "A-2", "commits": ["77df9a0"] })).await;
    assert_eq!((linked["type"].as_str(), linked["added"].clone()), (Some("commits_linked"), json!(["77df9a0"])), "{linked}");
    let unlinked = one(&agent, "tickets.commits.unlink", json!({ "id": "A-2", "commits": ["77df9a0"] })).await;
    assert_eq!((unlinked["type"].as_str(), unlinked["removed"].clone()), (Some("commits_unlinked"), json!(["77df9a0"])), "{unlinked}");
    // Gated on the target: editor on A is not editor on B.
    let no = one(&agent, "tickets.commits.link", json!({ "id": "B-2", "commits": ["77df9a0"] })).await;
    assert_eq!(
        (no["error_kind"].as_str(), no["grant"].as_str(), no["scope"].as_str(), no["held_on"].clone()),
        (Some("forbidden"), Some("tickets.commits.link"), Some("B-2"), json!(["hypermemetic:A"])),
        "{no}"
    );
    let b = one(&boss, "tickets.get", json!({ "id": "B-2" })).await;
    assert_eq!(b["ticket"]["commits"], json!([]), "nothing written on B");
    // The editor's view keeps the child's entry; auth.requires knows the path.
    assert!(view(&agent).await["tickets"].contains("commits"), "an editor navigates to commits");
    let req = one(&agent, "auth.requires", json!({ "method": "tickets.commits.link" })).await;
    assert_eq!(
        (req["grant"].as_str(), req["target"].as_str(), req["roles"].clone()),
        (Some("tickets.commits.link"), Some("id"), json!(["editor", "admin"])),
        "{req}"
    );

    // A session's ceiling holds inside the child: within editor@A it links …
    let session = one(&agent, "auth.login", json!({ "flow": { "session": { "ceiling": ["editor@A"] } } })).await;
    let scoped = connect(s.port, Some(session["token"].as_str().unwrap())).await;
    let linked = one(&scoped, "tickets.commits.link", json!({ "id": "A-2", "commits": ["1a2b3c4"] })).await;
    assert_eq!(linked["type"], "commits_linked", "the session's principal reaches the child: {linked}");
    // … within viewer@A it is refused, though the key holds editor on A.
    let session = one(&agent, "auth.login", json!({ "flow": { "session": { "ceiling": ["viewer@A"] } } })).await;
    let scoped = connect(s.port, Some(session["token"].as_str().unwrap())).await;
    let no = one(&scoped, "tickets.commits.link", json!({ "id": "A-2", "commits": ["5d6e7f8"] })).await;
    assert_eq!((no["error_kind"].as_str(), no["grant"].as_str(), no["held_on"].clone()), (Some("forbidden"), Some("tickets.commits.link"), json!([])), "{no}");
    let a = one(&boss, "tickets.get", json!({ "id": "A-2" })).await;
    assert_eq!(a["ticket"]["commits"], json!(["1a2b3c4"]), "only the editor@A session wrote");

    // The old names are gone.
    let gone = one(&boss, "tickets.link_commits", json!({ "id": "A-2", "commits": ["77df9a0"] })).await;
    assert_eq!(gone["type"], "error", "{gone}");
}

/// ACCESS-17: `tickets work` under login — a viewer's view shows the child
/// (MACRO-20: the caller holds something below it)
/// and a grantless caller is refused naming the routed grant.
#[tokio::test]
async fn tickets_work_is_held_by_its_path() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let no = one(&agent, "tickets.work.blockers", json!({ "id": "A-2" })).await;
    assert_eq!((no["error_kind"].as_str(), no["grant"].as_str()), (Some("forbidden"), Some("tickets.work.blockers")), "{no}");
    assert_eq!(no["roles"], json!(["editor", "viewer", "admin"]), "{no}");
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    assert!(view(&agent).await["tickets"].contains("work"), "the child is in a viewer's view");
    let work = one(&agent, "tickets.work.schema", json!({})).await;
    let methods: BTreeSet<String> = work["methods"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str().map(str::to_string)).filter(|m| m != "schema").collect();
    assert_eq!(methods, names(&["ready", "waves", "waves_under", "waves_to", "blockers"]), "{work}");
}

/// ACCESS-17: a viewer calls `tickets work` and a blocker out of its reach
/// is counted, never named. Under login the child gets the
/// caller whole (MACRO-20: principal, session, ceiling).
#[tokio::test]
async fn tickets_work_answers_a_viewer_and_counts_what_it_hides() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    let made = one(&boss, "tickets.create", json!({ "epic": "A", "title": "waits on B", "parent": "A-1", "blocked_by": ["A-2", "B-2"] })).await;
    assert_eq!(made["ticket"]["id"], "A-3", "{made}");
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let blockers = call(&agent, "tickets.work.blockers", json!({ "id": "A-3" })).await;
    let types: Vec<&str> = blockers.iter().filter_map(|e| e["type"].as_str()).collect();
    assert_eq!(types, ["blocker", "hidden_blockers"], "{blockers:?}");
    assert_eq!((blockers[0]["ticket"]["id"].as_str(), blockers[1]["count"].as_u64()), (Some("A-2"), Some(1)), "{blockers:?}");
    assert!(!serde_json::to_string(&blockers).unwrap().contains("B-2"), "a hidden blocker is never named: {blockers:?}");
    let all = call(&boss, "tickets.work.blockers", json!({ "id": "A-3" })).await;
    assert_eq!(all.iter().filter_map(|e| e["ticket"]["id"].as_str()).collect::<Vec<_>>(), ["A-2", "B-2"], "the admin sees both: {all:?}");
    let waves = call(&agent, "tickets.work.waves", json!({ "epics": ["A"] })).await;
    assert_eq!(waves.last().map(|e| e["type"].clone()), Some(json!("wave_counts")), "{waves:?}");
    assert!(!serde_json::to_string(&waves).unwrap().contains("B-2"), "{waves:?}");
    let ready = call(&agent, "tickets.work.ready", json!({ "summary": true })).await;
    assert_eq!(ready.last().map(|e| e["type"].clone()), Some(json!("page")), "{ready:?}");
}

/// FILTER-24: `keep` never answers a ticket outside the caller's reach — a
/// viewer on A keeping B's work is answered as without it: `list`.
#[tokio::test]
async fn keep_lists_nothing_outside_the_reach() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let ids = |evs: Vec<Value>| evs.iter().filter_map(|e| e["summary"]["id"].as_str().map(str::to_string)).collect::<Vec<_>>();
    // Nothing is Ready: only what is kept is listed.
    let list = |keep: &str| json!({ "filter": "status Ready", "keep": keep, "summary": true });
    assert_eq!(ids(call(&agent, "tickets.list", list("A-2")).await), ["A-2"]);
    assert_eq!(ids(call(&agent, "tickets.list", list("B-2")).await), Vec::<String>::new(), "B is out of reach");
    assert_eq!(ids(call(&boss, "tickets.list", list("B-2")).await), ["B-2"], "the admin's reach covers it");
}

/// FILTER-24, the nav's half: `counts` and `tree` with `keep`.
///
/// ACCESS-16: they are `tickets.nav`'s now — a child, which under login
/// gets the caller whole (MACRO-20: principal, session, ceiling).
#[tokio::test]
async fn keep_answers_nothing_outside_the_reach() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let ids = |evs: Vec<Value>| evs.iter().filter_map(|e| e["summary"]["id"].as_str().map(str::to_string)).collect::<Vec<_>>();
    let held = |evs: Vec<Value>| evs.iter().filter_map(|e| Some((e["epic"].as_str()?.to_string(), e["held"].as_u64()?))).collect::<Vec<_>>();
    assert_eq!(held(call(&agent, "tickets.nav.counts", json!({ "filter": "status Ready", "keep": "A-2" })).await), [("A".to_string(), 1)]);
    assert_eq!(held(call(&agent, "tickets.nav.counts", json!({ "filter": "status Ready", "keep": "B-2" })).await), Vec::<(String, u64)>::new());
    let tree = |epic: &str, keep: &str| json!({ "epic": epic, "filter": "status Ready", "matches_only": true, "keep": keep });
    assert_eq!(ids(call(&agent, "tickets.nav.tree", tree("A", "A-2")).await), ["A-2", "C-1"], "and C's row, hosted at A's root");
    assert_eq!(ids(call(&agent, "tickets.nav.tree", tree("B", "B-2")).await), Vec::<String>::new());
}

#[tokio::test]
async fn an_admin_s_role_set_changes_a_caller_s_view_and_is_kept_across_a_restart() {
    let dir = tmp();
    let db: PathBuf = dir.path().join("t.db");
    let s = spawn(&db).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "*", "role": "viewer" })).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    assert!(view(&agent).await["tickets"].contains("list"));
    let before = info(&agent).await["view_hash"].clone();

    // A role no admin may set: a viewer is refused, typed.
    let no = one(&agent, "auth.role_set", json!({ "role": "viewer", "grants": ["tickets.get"] })).await;
    assert_eq!((no["error_kind"].as_str(), no["grant"].as_str()), (Some("forbidden"), Some("auth.role_set")), "{no}");

    let set = one(&boss, "auth.role_set", json!({ "role": "viewer", "grants": ["tickets.get", "tickets.history"] })).await;
    assert_eq!(set, json!({ "type": "role", "role": "viewer", "grants": ["tickets.get", "tickets.history"] }));
    let v = view(&agent).await;
    assert_eq!(v["tickets"], names(&["get", "history"]), "{v:?}");
    assert_ne!(info(&agent).await["view_hash"], before);
    assert_eq!(one(&agent, "tickets.list", json!({})).await["error_kind"], "forbidden");
    assert_eq!(one(&agent, "tickets.get", json!({ "id": "A-2" })).await["type"], "ticket");
    // A grant that names no method is refused.
    assert_eq!(one(&boss, "auth.role_set", json!({ "role": "viewer", "grants": ["tickets.nothing"] })).await["type"], "error");

    // Kept in the store: the next process reads it.
    drop((boss, agent));
    drop(s);
    let s = spawn(&db).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    let roles = call(&boss, "auth.roles", json!({})).await;
    let viewer = roles.iter().find(|r| r["role"] == "viewer").unwrap();
    assert_eq!(viewer["grants"], json!(["tickets.get", "tickets.history"]), "{roles:?}");
    let editor = roles.iter().find(|r| r["role"] == "editor").unwrap();
    assert!(editor["grants"].as_array().unwrap().iter().any(|g| g == "tickets.list"), "an edit of one role leaves the rest as declared");
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    assert_eq!(view(&agent).await["tickets"], names(&["get", "history"]));
}

#[tokio::test]
async fn an_agent_asks_for_access_with_auth_signup() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let w = one(&agent, "auth.signup", json!({})).await;
    assert_eq!((w["type"].as_str(), w["principal"].as_str()), (Some("waiting"), Some(principal(&AGENT).as_str())), "{w}");
    let listed = call(&boss, "members.requests", json!({})).await;
    assert!(listed.iter().any(|r| r["principal"] == principal(&AGENT)), "{listed:?}");
    one(&boss, "auth.grant", json!({ "principal": principal(&AGENT), "role": "viewer", "scope": "A" })).await;
    assert!(call(&boss, "auth.waiting", json!({})).await.is_empty(), "granted: it waits no longer");
    let mine = call(&agent, "members.mine", json!({})).await;
    assert_eq!((mine[1]["grant"]["scope"].as_str(), mine[1]["grant"]["role"].as_str()), (Some("hypermemetic:A"), Some("viewer")), "{mine:?}");
}

/// TETHER-12: a machine waiting is found by the code its terminal shows —
/// the code typed in any spelling, an unknown one answered with nothing.
/// ACCESS-80: the agent asks with `members.pair`, which answers that code and
/// keeps its ask as its note; whoever administers something finds it by the
/// code — the whole list stays `*`'s (`members.requests`), and a viewer
/// pairs nothing. Granted, the key waits no longer and `pair` says so.
#[tokio::test]
async fn a_machine_waiting_is_found_by_its_pairing_code() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    one(&boss, "members.grant", json!({ "principal": principal(&OTHER), "scope": "A", "role": "admin" })).await;
    let admin_of_a = as_key(s.port, &OTHER, "alice").await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    one(&agent, "auth.signup", json!({})).await;
    let code = menger_tickets_api::pairing::code(&principal(&AGENT)).unwrap();
    let asked = one(&agent, "members.pair", json!({ "note": "worker-1 on the laptop" })).await;
    assert_eq!((asked["type"].as_str(), asked["code"].as_str(), asked["waiting"].as_bool()), (Some("pair"), Some(code.as_str()), Some(true)), "{asked}");
    assert_eq!(one(&admin_of_a, "members.requests", json!({})).await["type"], "error", "the whole list is *'s");
    let scoped = one(&admin_of_a, "members.pairing", json!({ "code": code })).await;
    assert_eq!((scoped["type"].as_str(), scoped["principal"].as_str(), scoped["note"].as_str()), (Some("waiting"), Some(principal(&AGENT).as_str()), Some("worker-1 on the laptop")), "an admin of one scope finds it by its code: {scoped}");
    let typed = code.to_lowercase().replace('-', " ");
    let found = one(&boss, "members.pairing", json!({ "code": typed })).await;
    assert_eq!((found["type"].as_str(), found["principal"].as_str(), found["name"].as_str()), (Some("waiting"), Some(principal(&AGENT).as_str()), Some("worker-1")), "{found}");
    let other = if code == "AAAA-AAAA" { "BBBB-BBBB" } else { "AAAA-AAAA" };
    assert!(call(&boss, "members.pairing", json!({ "code": other })).await.is_empty(), "no machine shows that code");
    let bad = call(&boss, "members.pairing", json!({ "code": "K7QF-29X1" })).await;
    assert!(format!("{bad:?}").contains("pairing code"), "a code it cannot be is refused, naming why: {bad:?}");
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    assert!(call(&boss, "members.pairing", json!({ "code": code })).await.is_empty(), "granted: it waits no longer");
    assert_eq!(one(&agent, "members.pairing", json!({ "code": code })).await["error_kind"], "forbidden", "a viewer pairs nothing");
    let held = one(&agent, "members.pair", json!({})).await;
    assert_eq!((held["code"].as_str(), held["waiting"].as_bool()), (Some(code.as_str()), Some(false)), "connected: {held}");
}

/// ACCESS-58: `everyone`'s grant (ACCESS-57) is not the principal's own —
/// with one on A, a new principal still signs up onto the waiting list and
/// `auth.waiting` still lists it, as `members.requests` does; its own grant
/// takes it off.
#[tokio::test]
async fn everyone_s_grant_leaves_a_new_principal_waiting() {
    let dir = tmp();
    let s = spawn(&dir.path().join("t.db")).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    one(&boss, "members.grant", json!({ "everyone": true, "scope": "A", "role": "viewer" })).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let who = one(&agent, "auth.whoami", json!({})).await;
    assert_eq!(who["memberships"], json!([{ "role": "viewer", "scope": "hypermemetic:A" }]), "everyone's reaches it: {who}");
    let w = one(&agent, "auth.signup", json!({})).await;
    assert_eq!((w["type"].as_str(), w["principal"].as_str()), (Some("waiting"), Some(principal(&AGENT).as_str())), "{w}");
    let waiting = call(&boss, "auth.waiting", json!({})).await;
    assert!(waiting.iter().any(|w| w["principal"] == principal(&AGENT)), "{waiting:?}");
    let listed = call(&boss, "members.requests", json!({})).await;
    assert!(listed.iter().any(|r| r["principal"] == principal(&AGENT)), "{listed:?}");
    one(&boss, "auth.grant", json!({ "principal": principal(&AGENT), "role": "viewer", "scope": "B" })).await;
    assert!(call(&boss, "auth.waiting", json!({})).await.is_empty(), "its own grant: it waits no longer");
}

/// ACCESS-73: someone who signed in and holds nothing leaves the admins a
/// note; `members.requests` carries it, a restart keeps it (the waiting list
/// does not outlive one, the note does), one over 1 KiB is refused naming
/// the limit with the one before kept, and their first grant takes it away.
#[tokio::test]
async fn a_newcomer_leaves_a_note_the_admins_read_through_a_restart() {
    let dir = tmp();
    let db = dir.path().join("t.db");
    let s = spawn(&db).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    tickets(&boss).await;
    let agent = as_key(s.port, &AGENT, "worker-1").await;
    let said = "I'm on the kiln team, I need the KILN tickets";
    let kept = one(&agent, "members.note", json!({ "note": said })).await;
    assert_eq!((kept["type"].as_str(), kept["note"].as_str()), (Some("note"), Some(said)), "{kept}");
    let mine = call(&agent, "members.mine", json!({})).await;
    assert!(mine.iter().any(|e| e["type"] == "note" && e["note"] == said), "her own note, on mine: {mine:?}");
    let too_long = one(&agent, "members.note", json!({ "note": "n".repeat(2048) })).await;
    assert!(too_long.to_string().contains("1024"), "refused, naming the limit: {too_long}");
    let listed = call(&boss, "members.requests", json!({})).await;
    let row = listed.iter().find(|r| r["principal"] == principal(&AGENT)).unwrap_or_else(|| panic!("{listed:?}"));
    assert_eq!(row["note"], said, "the one before stands: {row}");
    assert!(row["noted_at"].as_i64().is_some(), "{row}");
    // Someone holding a role is refused in words.
    let held = one(&boss, "members.note", json!({ "note": "hello" })).await;
    assert_eq!(held["type"], "error", "{held}");

    // A restart: the list is emptied, the note is not.
    drop((agent, boss, s));
    let s = spawn(&db).await;
    let boss = as_key(s.port, &BOSS, "boss").await;
    let listed = call(&boss, "members.requests", json!({})).await;
    let row = listed.iter().find(|r| r["principal"] == principal(&AGENT)).unwrap_or_else(|| panic!("after a restart: {listed:?}"));
    assert_eq!(row["note"], said, "{row}");

    // Her first grant: no longer listed, and the note gone from the file too.
    one(&boss, "members.grant", json!({ "principal": principal(&AGENT), "scope": "A", "role": "viewer" })).await;
    assert!(call(&boss, "members.requests", json!({})).await.iter().all(|r| r["principal"] != principal(&AGENT)), "granted: not waiting");
    let gone = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let n: i64 = rusqlite::Connection::open(&db).unwrap().query_row("SELECT count(*) FROM waiting_notes", [], |r| r.get(0)).unwrap();
            if n == 0 { break; }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
    }).await;
    assert!(gone.is_ok(), "the note went with her first grant");
}

// ── No open mode (ACCESS-24) ──────────────────────────────────────────

/// The binary on `db` with `args` and no provider in the environment: how it
/// ended, and what it said.
fn refused(db: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_menger"))
        .args(["start", "--foreground", "--port", "0", "--no-shell", "--db-path"])
        .arg(db)
        .args(args)
        .env("PLEXUS_NO_REGISTRY", "1")
        .env_remove("MENGER_DB_PATH")
        .env_remove("MENGER_AUTH_PROVIDERS")
        .env_remove("MENGER_IDENTITY")
        .env_remove("MENGER_ADMINS")
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run menger");
    // A start that is not refused serves forever: give it ten seconds.
    let mut child = out;
    for _ in 0..200 {
        if child.try_wait().unwrap().is_some() {
            let out = child.wait_with_output().unwrap();
            return (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    (None, format!("still serving after 10 s — not refused: {}", String::from_utf8_lossy(&out.stderr)))
}

/// ACCESS-24: reached beyond this machine without a login provider, menger
/// refuses to start, and says which flag it needs; it opens no database and
/// serves nothing (DIST-14: on loopback it signs its local admin in by a
/// one-time link instead — tests/first_run.rs). `--stdio` (no credential
/// rides it) is refused with a provider too.
#[test]
fn without_a_provider_menger_refuses_to_start_naming_the_flag() {
    let dir = tmp();
    let db = dir.path().join("t.db");
    let (code, err) = refused(&db, &["--bind", "0.0.0.0"]);
    assert!(matches!(code, Some(c) if c != 0), "exited non-zero: {code:?} {err}");
    assert!(err.contains("without a way to sign in") && err.contains("--auth-provider"), "{err}");
    assert!(!db.exists(), "nothing opened before the refusal");
    let (code, err) = refused(&db, &["--auth-provider", "key", "--stdio"]);
    assert!(matches!(code, Some(c) if c != 0), "exited non-zero: {code:?} {err}");
    assert!(err.contains("--stdio"), "{err}");
}

#[tokio::test]
async fn member_directory_aliases_reveal_and_changes_are_scoped() {
    let dir = tmp();
    let db = dir.path().join("directory.db");
    let s = spawn(&db).await;
    let boss = as_key(s.port, &BOSS, "owner").await;
    tickets(&boss).await;
    let key = principal(&AGENT);
    assert_eq!(one(&boss,"members.set_access",json!({"scope":"B","role":"viewer","subject":{"new":key}})).await, json!({"type":"saved"}));
    for name in ["builder","builder-secondary"] {
        let agent = as_key(s.port, &AGENT, name).await;
        call(&agent, "members.mine", json!({})).await;
    }
    let entry = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let rows = call(&boss, "members.directory", json!({})).await;
            assert!(!json!(rows).to_string().contains(&key));
            if let Some(row) = rows.into_iter().find(|r| r["names"] == json!(["builder","builder-secondary"])) { break row; }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
    }).await.unwrap();
    let member = &entry["member"];
    assert_eq!(one(&boss,"members.public_key",json!({"member":member})).await["principal"],key);
    one(&boss,"members.grant",json!({"principal":principal(&OTHER),"scope":"A","role":"admin"})).await;
    let scoped=as_key(s.port,&OTHER,"builder").await;
    assert_eq!(one(&scoped,"members.public_key",json!({"member":member})).await["type"],"error");
    assert_eq!(one(&scoped,"members.set_access",json!({"subject":{"member":member},"scope":"A","role":"editor"})).await["type"],"error");
    // ACCESS-69: a person granted on B, and how they signed in as the store keeps it.
    let ada = "idp:7d9f2c7e-1f0a-4b6e-9a51-3c2d8e4f6a10";
    one(&boss,"members.grant",json!({"principal":ada,"scope":"B","role":"viewer"})).await;
    drop(s);
    rusqlite::Connection::open(&db).unwrap().execute(
        "INSERT INTO member_identities (principal,username,email,provider,method,signed_in_at) VALUES (?1,'ada','ada@example.com','workos','githuboauth',100)", [ada]).unwrap();
    let restarted=spawn(&db).await;
    let boss=as_key(restarted.port,&BOSS,"owner").await;
    let rows=call(&boss,"members.directory",json!({})).await;
    assert!(rows.iter().any(|r| r["member"] == *member && r["names"] == entry["names"]));
    // ACCESS-69: each of her entries (her grant on B, and V2-41's own organization) says how she
    // signs in; a key's entry is what it was, with no such field.
    let hers: Vec<&Value>=rows.iter().filter(|r| r.get("identity").is_some()).collect();
    assert!(hers.iter().any(|r| r["scope"].as_str().is_some_and(|s| s.ends_with(":B"))),"{rows:?}");
    for row in &hers {
        assert_eq!(row["identity"],json!({"username":"ada","email":"ada@example.com","provider":"workos","method":"githuboauth"}));
        assert_eq!((&row["has_key"],&row["member"]),(&json!(false),&hers[0]["member"]),"one member, no key: {rows:?}");
    }
    assert!(rows.iter().filter(|r| r["has_key"]==json!(true)).all(|r| r.get("identity").is_none()),"{rows:?}");
    assert!(!json!(rows).to_string().contains(ada),"the directory names no principal");
    // An admin of A alone is answered nothing of a member who holds a grant only on B.
    let scoped=as_key(restarted.port,&OTHER,"builder").await;
    assert!(!json!(call(&scoped,"members.directory",json!({})).await).to_string().contains("ada@example.com"));
    assert_eq!(one(&boss,"members.set_access",json!({"subject":{"member":member},"scope":"B"})).await,json!({"type":"removed","existed":true}));
}

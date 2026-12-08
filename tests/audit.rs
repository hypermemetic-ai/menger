//! ACCESS-77: every call is recorded — at the socket's `menger.call` and at
//! `/mcp`'s upstream — with who, the method, what it named and how it ended;
//! a person reads their own, an admin of `*` anyone's by member, method and
//! target; anyone else is refused, and no method deletes a record.

mod support;

use futures::StreamExt;
use plexus_rpc::client::{MethodRef, StreamItem, Transport};
use plexus_rpc::core::plexus::{DynamicHub, SessionValidator};
use plexus_rpc::transport::plexus_transport_mcp::{Credential, Upstream};
use plexus_rpc::transport::TransportServer;
use serde_json::{json, Value};
use sha2::Digest;
use std::sync::Arc;

/// An editor of DOCS.
const EDITOR: [u8; 32] = [0x31; 32];
/// A viewer of DOCS.
const VIEWER: [u8; 32] = [0x32; 32];

async fn start_server() -> (u16, Arc<DynamicHub>, Arc<dyn SessionValidator>) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let db_path = dir.path().join("tickets.db");
    let port = support::free_port().await;
    let login = support::Login::new();
    let service = support::service(&db_path, &login).await;
    let gate: Arc<dyn SessionValidator> = Arc::new(menger::view_as::ViewAsGate::new(login.gate(port), login.sessions.clone()));
    let conv = |arc: Arc<DynamicHub>| menger::calls::rpc_module(arc, Default::default()).map_err(|e| anyhow::anyhow!("{e}"));
    let (served, validator) = (service.clone(), gate.clone());
    tokio::spawn(async move {
        let _keep = dir;
        TransportServer::builder(served, conv).with_websocket(port).with_session_validator(gate).anonymous_view().credential_cookies(["access_token"]).build().await.expect("build server").serve().await.expect("serve");
    });
    (port, service, validator)
}

fn member_id(principal: &str) -> String {
    format!("{:x}", sha2::Sha256::digest(format!("menger/member/{principal}")))
}

/// Every call item of a read of the record (its `page` left off).
async fn calls(c: &jsonrpsee::ws_client::WsClient, method: &str, params: Value) -> Vec<Value> {
    let items = support::call(c, method, params).await;
    assert!(items.last().is_some_and(|i| i["type"] == "page"), "{method}: {items:?}");
    items.into_iter().filter(|i| i["type"] == "call").map(|i| i["call"].clone()).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_call_is_recorded_and_read_by_whom_it_may_be() {
    let (port, service, validator) = start_server().await;
    let admin = support::connect(port).await;
    let made = support::call(&admin, "tickets.create", json!({ "epic": "DOCS", "title": "the docs", "kind": "scope" })).await;
    assert_eq!(made[0]["type"], "created", "{made:?}");
    let (editor, viewer) = (support::principal_of(&EDITOR), support::principal_of(&VIEWER));
    for (who, role) in [(&editor, "editor"), (&viewer, "viewer")] {
        let g = support::call(&admin, "members.grant", json!({ "principal": who, "scope": "DOCS", "role": role })).await;
        assert_ne!(g[0]["type"], "error", "{g:?}");
    }

    // A write: who, when, the method, the ticket, answered.
    let ed = support::connect_as(&EDITOR, port).await;
    let set = support::call(&ed, "tickets.set_status", json!({ "id": "DOCS-1", "status": "Pending" })).await;
    assert_ne!(set[0]["type"], "error", "{set:?}");
    // A refusal by the gate: kept with its kind.
    let vw = support::connect_as(&VIEWER, port).await;
    let no = support::call(&vw, "tickets.set_status", json!({ "id": "DOCS-1", "status": "Ready" })).await;
    assert_eq!(no[0]["type"], "error", "{no:?}");
    support::call(&vw, "tickets.get", json!({ "id": "DOCS-1" })).await;

    // A call by another door: `/mcp`'s upstream, as the editor's session.
    let token = support::mint_session_for(&EDITOR, port).await;
    let upstream = menger::audit_calls::RecordedUpstream::new(service.clone(), Some(validator), None);
    let transport = upstream.transport_for(&Credential::Bearer(token)).await.expect("the editor's session opens /mcp");
    let items: Vec<_> = transport.call(MethodRef::new("tickets", "get"), json!({ "id": "DOCS-1" })).collect().await;
    assert!(items.iter().any(|i| matches!(i, Ok(StreamItem::Data { .. }))), "{items:?}");

    // The admin asks what was done to DOCS-1: every call that named it, in order, with who.
    let docs1 = calls(&admin, "audit.list", json!({ "target": "DOCS-1", "oldest_first": true })).await;
    let seen: Vec<(String, String, String, String)> = docs1.iter().map(|c| (
        c["method"].as_str().unwrap().into(), c["member"].as_str().unwrap().into(), c["outcome"].as_str().unwrap().into(), c["door"].as_str().unwrap().into(),
    )).collect();
    let (e, v) = (member_id(&editor), member_id(&viewer));
    assert_eq!(seen[..], [
        ("tickets.set_status".into(), e.clone(), "answered".into(), "socket".into()),
        ("tickets.set_status".into(), v.clone(), "refused".into(), "socket".into()),
        ("tickets.get".into(), v.clone(), "answered".into(), "socket".into()),
        ("tickets.get".into(), e.clone(), "answered".into(), "mcp".into()),
    ], "{docs1:?}");
    assert_eq!(docs1[0]["write"], true);
    assert_eq!(docs1[0]["named"], json!([{ "name": "id", "value": "DOCS-1" }, { "name": "status", "value": "Pending" }]));
    assert_eq!(docs1[1]["error_kind"], "forbidden", "{:?}", docs1[1]);
    assert!(!format!("{docs1:?}").contains(&editor) && !format!("{docs1:?}").contains(&viewer), "no principal on the wire");

    // By member and method.
    let by_viewer = calls(&admin, "audit.list", json!({ "member": v, "method": "tickets.get" })).await;
    assert_eq!(by_viewer.len(), 1, "{by_viewer:?}");

    // A person reads their own, and only that; anyone else's list is refused.
    let own = calls(&vw, "audit.mine", json!({})).await;
    assert!(!own.is_empty() && own.iter().all(|c| c["member"] == v), "{own:?}");
    let refused = support::call(&ed, "audit.list", json!({})).await;
    assert_eq!(refused[0]["type"], "error", "an editor reads no one else's calls: {refused:?}");

    // Paged: `next` asks for the page after.
    let page = support::call(&admin, "audit.list", json!({ "limit": 2, "oldest_first": true })).await;
    let next = page.last().unwrap()["next"].as_u64().expect("a full page names the next");
    let after = calls(&admin, "audit.list", json!({ "limit": 2, "oldest_first": true, "after": next })).await;
    assert!(after[0]["id"].as_u64().unwrap() > next, "{after:?}");

    // No method deletes or edits a record.
    let schema = support::call(&admin, "audit.schema", json!({})).await;
    let methods: Vec<String> = schema[0]["methods"].as_array().map(|m| m.iter().filter_map(|x| x["name"].as_str().map(String::from)).collect()).unwrap_or_default();
    assert!(methods.contains(&"list".to_string()) && methods.iter().all(|m| ["mine", "list", "schema"].contains(&m.as_str())), "{methods:?}");
}

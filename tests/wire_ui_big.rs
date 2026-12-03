//! FRAME-75: a bundle past the old limit of 16 MiB is pushed and goes live, and one past 32 MiB
//! (plexus-ui 0.4.6's `BUNDLE_MAX`) is refused by the ui service, saying the limit — menger's socket
//! (48 MiB by default) taking the one message that carries it either way.

mod support;

use jsonrpsee::core::client::{Subscription, SubscriptionClientT};
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use serde_json::Value;
use std::time::Duration;
use support::{free_port, index_html, json_manifest, proof_of, sha_hex, signed_params, spawn_menger, ui_args, ADMIN};

/// The admin's client, itself allowed messages of 64 MiB (jsonrpsee's own default is 10 MiB).
async fn client(port: u16) -> WsClient {
    let mut h = HeaderMap::new();
    h.insert("authorization", HeaderValue::from_str(&format!("Bearer {}", proof_of(&ADMIN, port))).unwrap());
    WsClientBuilder::default().set_headers(h).max_request_size(64 << 20).max_response_size(64 << 20).build(format!("ws://127.0.0.1:{port}")).await.expect("connect")
}

/// A bundle of `index.html` and one file of `pad` bytes.
fn padded(pad: usize) -> Vec<u8> {
    let mut b = tar::Builder::new(Vec::new());
    for (name, body) in [("index.html", index_html(1).into_bytes()), ("pad.bin", vec![b'x'; pad])] {
        let mut h = tar::Header::new_gnu();
        h.set_size(body.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        b.append_data(&mut h, name, body.as_slice()).unwrap();
    }
    b.into_inner().unwrap()
}

/// `ui.push` of `bytes`, and its first answer as it is on the wire (`content` holds the event): a large one
/// takes longer than `support::call` waits.
async fn push(c: &WsClient, bytes: &[u8]) -> Value {
    let mut p = ObjectParams::new();
    p.insert("method", "ui.push").unwrap();
    p.insert("params", signed_params(bytes, &json_manifest("c1", "a1"), 1)).unwrap();
    let mut s: Subscription<Value> = c.subscribe("menger.call", p, "menger.call_unsub").await.expect("the socket takes the message");
    tokio::time::timeout(Duration::from_secs(120), s.next()).await.expect("answered").expect("an answer").expect("read")
}

fn short(v: &Value) -> String {
    v.to_string().chars().take(300).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bundle_past_16_mib_goes_live_and_one_past_32_is_refused() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let mut extra = vec!["--no-shell".to_string()];
    extra.extend(ui_args(&dir.path().join("ui.db")));
    let s = spawn_menger(free_port().await, &dir.path().join("t.db"), &extra).await;
    let c = client(s.port).await;

    let big = padded(17 << 20);
    assert!(big.len() > 16 << 20 && big.len() < 32 << 20);
    let pushed = push(&c, &big).await;
    let p = &pushed["content"];
    assert_eq!(p["type"], "pushed", "17 MiB, over the old limit: {}", short(&pushed));
    assert_eq!((p["version"].as_str(), p["live"].as_bool()), (Some(sha_hex(&big).as_str()), Some(true)), "{}", short(&pushed));

    let over = padded(32 << 20);
    assert!(over.len() > 32 << 20);
    let refused = push(&c, &over).await;
    assert_ne!(refused["content"]["type"], "pushed", "{}", short(&refused));
    assert!(refused.to_string().contains("a bundle is at most 33554432 bytes"), "past the limit, saying it: {}", short(&refused));
}

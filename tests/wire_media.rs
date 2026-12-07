//! V2-24: `media` over the real protocol — a real TransportServer, a real
//! WebSocket client, the `menger.call` envelope (tests/wire.rs's), the
//! service as `main` builds it (the media service beside `tickets`, its
//! file beside the tickets file): v1's wire tests (tests/wire_media.rs at
//! v0.0.1), and the seam — an image put for a ticket and read back by its
//! hash, byte for byte; the same image twice one image; an SVG, a
//! non-image, a mismatch and an image past the cap refused in band naming
//! why; a hash that names nothing `not_found`; what the transport does with
//! an image too large for one message; and **whose a ticket is, asked of
//! the tickets service over the seam as the caller**: a stranger's put on a
//! ticket is `not_found`, an editor's succeeds, a put with no ticket is the
//! putter's and readable by them (and the admins of `*`), a viewer's put is
//! the gate's `forbidden`.

use base64::Engine;
use jsonrpsee::core::client::{Subscription, SubscriptionClientT};
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use plexus_rpc::core::plexus::DynamicHub;
use plexus_rpc::transport::TransportServer;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

mod support;

/// An editor on `A` (and nothing on `B`).
const EDITOR_A: [u8; 32] = [0xea; 32];
/// An editor on `B` — a stranger to `A`.
const STRANGER: [u8; 32] = [0x5b; 32];
/// A viewer on `A`.
const VIEWER_A: [u8; 32] = [0x4a; 32];

/// A server on an isolated, throwaway database — the service as `main`
/// builds it (`support::service`: `tickets`, `ui`, `media`, …), behind the
/// gate under the fixture operator.
async fn start_server() -> u16 {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let db_path = dir.path().join("tickets.db");
    let port = support::free_port().await;
    let login = support::Login::new();
    let service = support::service(&db_path, &login).await;
    let gate = login.gate(port);
    let conv = |arc: Arc<DynamicHub>| menger::calls::rpc_module(arc, Default::default()).map_err(|e| anyhow::anyhow!("{e}"));
    tokio::spawn(async move {
        let _keep = dir;
        TransportServer::builder(service, conv)
            .with_websocket(port)
            .with_session_validator(gate)
            .anonymous_view()
            .credential_cookies(["access_token"])
            .build()
            .await
            .expect("build server")
            .serve()
            .await
            .expect("serve");
    });
    port
}

/// A client as the key `seed` (the fixture operator by default), taking an
/// answer up to 16 MiB — an image is 7 MiB in base64 and more.
async fn connect_key(seed: &[u8; 32], port: u16) -> WsClient {
    let url = format!("ws://127.0.0.1:{port}");
    for _ in 0..100 {
        let mut h = HeaderMap::new();
        h.insert("authorization", HeaderValue::from_str(&format!("Bearer {}", support::proof_of(seed, port))).unwrap());
        if let Ok(c) = WsClientBuilder::default().set_headers(h).max_response_size(16 * 1024 * 1024).build(&url).await {
            return c;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("server never came up on {url}");
}

async fn connect(port: u16) -> WsClient {
    connect_key(&support::ADMIN, port).await
}

async fn call(client: &WsClient, method: &str, params: Value) -> Result<Subscription<Value>, jsonrpsee::core::ClientError> {
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    client.subscribe("menger.call", p, "menger.call_unsub").await
}

/// The one event a call answers with — a data item's content, or the
/// gate's error item whole.
async fn one(client: &WsClient, method: &str, params: Value) -> Value {
    let mut sub = call(client, method, params).await.expect("subscribe");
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
    assert_eq!(out.len(), 1, "{method}: {out:?}");
    out.remove(0)
}

fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(b)
}

/// A real 2×1 PNG (signature, IHDR, IDAT, IEND).
const PNG_2X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR42mP8z8DwnwEJMAIAKQgD/2zM2wkAAAAASUVORK5CYII=";
/// A real 1×1 GIF.
const GIF: &str = "R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

/// A PNG's header for `w`×`h`, then `len` bytes in all.
fn png_of(w: u32, h: u32, len: usize) -> Vec<u8> {
    let mut b = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.resize(len, 7);
    b
}

#[tokio::test]
async fn an_image_is_put_for_a_ticket_and_read_back_by_its_hash() {
    let port = start_server().await;
    let client = connect(port).await;
    assert_eq!(one(&client, "tickets.create", json!({"epic": "KILN", "title": "kiln", "kind": "scope"})).await["type"], "created");

    let stored = one(&client, "media.put", json!({"ticket": "kiln-1", "mime": "image/png", "data": PNG_2X1})).await;
    assert_eq!(stored["type"], "stored", "{stored}");
    let hash = stored["hash"].as_str().unwrap().to_string();
    assert_eq!(hash.len(), 64);
    assert_eq!((stored["mime"].as_str(), stored["width"].as_u64(), stored["height"].as_u64(), stored["duplicate"].as_bool()), (Some("image/png"), Some(2), Some(1), Some(false)));
    let bytes = base64::engine::general_purpose::STANDARD.decode(PNG_2X1).unwrap();
    assert_eq!(stored["bytes"].as_u64(), Some(bytes.len() as u64));

    let got = one(&client, "media.get", json!({"hash": hash})).await;
    assert_eq!(got["type"], "media", "{got}");
    assert_eq!(got["data"].as_str(), Some(PNG_2X1), "the bytes as put");
    assert_eq!((got["mime"].as_str(), got["width"].as_u64(), got["height"].as_u64(), got["bytes"].as_u64()), (Some("image/png"), Some(2), Some(1), Some(bytes.len() as u64)));
    assert_eq!(one(&client, "media.get", json!({"hash": format!("media:{}", hash.to_uppercase())})).await["hash"], hash, "media: and any case");

    // The same image twice: one image.
    let again = one(&client, "media.put", json!({"ticket": "KILN-1", "mime": "image/png", "data": PNG_2X1})).await;
    assert_eq!((again["hash"].as_str(), again["duplicate"].as_bool()), (Some(hash.as_str()), Some(true)));

    // Not there: not_found, naming the hash; a ticket that is none, naming it.
    let none = "0".repeat(64);
    assert_eq!(one(&client, "media.get", json!({"hash": none})).await, json!({"type": "not_found", "hash": none}));
    assert_eq!(one(&client, "media.put", json!({"ticket": "KILN-9", "mime": "image/png", "data": PNG_2X1})).await, json!({"type": "not_found", "ticket": "KILN-9"}));
    // A hash that is none is refused before the method runs, naming it.
    let bad = one(&client, "media.get", json!({"hash": "abc"})).await;
    assert!(bad.to_string().contains("hash"), "{bad}");
    // A key no parameter claims is refused (MACRO-31): v1's `get { ticket }` went.
    let unknown = one(&client, "media.get", json!({"hash": hash, "ticket": "KILN-1"})).await;
    assert!(unknown.to_string().contains("unknown field"), "{unknown}");
}

#[tokio::test]
async fn any_file_is_kept_by_its_bytes_and_too_much_for_one_message_is_refused_naming_why() {
    let port = start_server().await;
    let client = connect(port).await;
    one(&client, "tickets.create", json!({"epic": "KILN", "title": "kiln", "kind": "scope"})).await;
    let put = |mime: &str, data: String| json!({"ticket": "KILN-1", "mime": mime, "data": data});

    // EDITOR-10: an SVG is kept — as a file, never as itself.
    let svg = b64(br#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#);
    let r = one(&client, "media.put", json!({"ticket": "KILN-1", "mime": "image/svg+xml", "data": svg, "name": "x.svg"})).await;
    assert_eq!((r["type"].as_str(), r["mime"].as_str(), r["kind"].as_str(), r["name"].as_str()), (Some("stored"), Some("application/octet-stream"), Some("file"), Some("x.svg")), "{r}");
    let r = one(&client, "media.put", json!({"ticket": "KILN-1", "data": b64(b"%PDF-1.7 a document"), "name": "deck.pdf"})).await;
    assert_eq!((r["mime"].as_str(), r["kind"].as_str()), (Some("application/pdf"), Some("pdf")), "{r}");
    // The bytes decide: a PNG said to be a JPEG is a PNG.
    let r = one(&client, "media.put", put("image/jpeg", PNG_2X1.into())).await;
    assert_eq!((r["mime"].as_str(), r["kind"].as_str(), r["width"].as_u64()), (Some("image/png"), Some("image"), Some(2)), "{r}");

    // Past the cap of one message but within one (7 MiB + 1 KiB): refused in band, naming the cap.
    let over = crate_max() + 1024;
    let r = one(&client, "media.put", put("image/png", b64(&png_of(10, 10, over)))).await;
    assert_eq!((r["reason"].as_str(), r["bytes"].as_u64(), r["max"].as_u64()), (Some("too_large"), Some(over as u64), Some(crate_max() as u64)), "{r}");
    assert!(r["message"].as_str().unwrap().contains("at most 7.0 MB"), "{r}");

    // 9 MB is 12 MB as base64: more than one WebSocket message takes (10
    // MiB) — the transport refuses the call before menger sees it.
    let nine = b64(&png_of(10, 10, 9 * 1000 * 1000));
    let refused = match call(&client, "media.put", put("image/png", nine)).await {
        Err(e) => e.to_string(),
        Ok(mut sub) => match tokio::time::timeout(Duration::from_secs(20), sub.next()).await {
            Ok(Some(Ok(item))) => item.to_string(),
            Ok(Some(Err(e))) => e.to_string(),
            Ok(None) => "closed".into(),
            Err(_) => panic!("no answer to a 12 MB call"),
        },
    };
    // jsonrpsee closes the socket ("The message was too large"): so a client
    // sends such a file in chunks.
    assert!(refused.contains("too large"), "{refused}");
    let fresh = connect(port).await;
    let ok = one(&fresh, "media.put", put("image/png", b64(&png_of(3, 3, 64)))).await;
    assert_eq!(ok["type"], "stored", "the server goes on: {ok}");
}

/// A file of `n` bytes that is an MP4 by its first ones.
fn mp4(n: usize) -> Vec<u8> {
    let mut b = [&[0, 0, 0, 0x20][..], b"ftypisom"].concat();
    b.extend((0..n - 12).map(|i| (i * 7 % 253) as u8));
    b
}

/// EDITOR-10: a file larger than one message goes up in chunks, resumes on
/// a new connection from what it has, is kept by its hash and drawn as its
/// kind; `info` says what it is; `get` points past one message to the
/// route; another's upload is none; `usage` counts it once.
#[tokio::test]
async fn a_large_file_goes_up_in_chunks_resumes_and_is_kept() {
    let port = start_server().await;
    let client = connect(port).await;
    one(&client, "tickets.create", json!({"epic": "KILN", "title": "kiln", "kind": "scope"})).await;
    let file = mp4(9 * 1024 * 1024 + 5);
    let begun = one(&client, "media.begin", json!({"ticket": "KILN-1", "name": "walk.mp4", "mime": "video/mp4", "size": file.len()})).await;
    assert_eq!((begun["type"].as_str(), begun["received"].as_u64()), (Some("upload"), Some(0)), "{begun}");
    let upload = begun["upload"].as_str().unwrap().to_string();
    let step = begun["chunk"].as_u64().unwrap() as usize;
    assert_eq!(step, 4 * 1024 * 1024);
    let c = one(&client, "media.chunk", json!({"upload": upload, "offset": 0, "data": b64(&file[..step])})).await;
    assert_eq!((c["type"].as_str(), c["received"].as_u64(), c["duplicate"].as_bool()), (Some("chunked"), Some(step as u64), Some(false)), "{c}");
    let gap = one(&client, "media.chunk", json!({"upload": upload, "offset": 2 * step, "data": b64(&file[..10])})).await;
    assert_eq!(gap["reason"], "out_of_order", "{gap}");
    // The connection drops; a new one resumes from what the upload has.
    drop(client);
    let client = connect(port).await;
    let again = one(&client, "media.begin", json!({"upload": upload})).await;
    assert_eq!((again["received"].as_u64(), again["size"].as_u64()), (Some(step as u64), Some(file.len() as u64)), "{again}");
    let stranger = connect_key(&STRANGER, port).await;
    let theirs = one(&stranger, "media.begin", json!({"upload": upload})).await;
    assert!(theirs["type"] == "not_found" || theirs["error_kind"] == "forbidden", "not theirs: {theirs}");
    let early = one(&client, "media.finish", json!({"upload": upload})).await;
    assert_eq!(early["reason"], "incomplete", "{early}");
    let mut at = step;
    while at < file.len() {
        let end = (at + step).min(file.len());
        let c = one(&client, "media.chunk", json!({"upload": upload, "offset": at, "data": b64(&file[at..end])})).await;
        assert_eq!(c["type"], "chunked", "{c}");
        at = end;
    }
    let stored = one(&client, "media.finish", json!({"upload": upload})).await;
    assert_eq!(
        (stored["type"].as_str(), stored["mime"].as_str(), stored["kind"].as_str(), stored["name"].as_str(), stored["bytes"].as_u64()),
        (Some("stored"), Some("video/mp4"), Some("video"), Some("walk.mp4"), Some(file.len() as u64)),
        "{stored}"
    );
    let hash = stored["hash"].as_str().unwrap().to_string();
    let info = one(&client, "media.info", json!({"hash": hash})).await;
    assert_eq!((info["type"].as_str(), info["kind"].as_str(), info["bytes"].as_u64()), (Some("info"), Some("video"), Some(file.len() as u64)), "{info}");
    let got = one(&client, "media.get", json!({"hash": hash})).await;
    assert_eq!(got["reason"], "too_large", "past one message, read by range: {got}");
    assert!(got["message"].as_str().unwrap().contains(&format!("/media/{hash}")), "{got}");
    let usage = one(&client, "media.usage", json!({})).await;
    assert_eq!((usage["type"].as_str(), usage["files"].as_u64(), usage["bytes"].as_u64()), (Some("usage"), Some(1), Some(file.len() as u64)), "{usage}");
}

/// EDITOR-10: a link the server would read from a private address is
/// refused over the wire, naming why (the allowed case, against a local
/// server, is `media/tests/unfurl.rs`'s).
#[tokio::test]
async fn an_unfurl_or_fetch_of_a_private_address_is_refused_in_band() {
    let port = start_server().await;
    let client = connect(port).await;
    for url in ["http://127.0.0.1:1/", "http://169.254.169.254/latest/meta-data/", "http://[::1]/", "http://10.0.0.1/x.png", "http://localhost/"] {
        let r = one(&client, "media.unfurl", json!({"url": url})).await;
        assert_eq!((r["type"].as_str(), r["reason"].as_str()), (Some("refused"), Some("blocked_address")), "{url}: {r}");
        let r = one(&client, "media.fetch", json!({"url": url})).await;
        assert_eq!(r["reason"], "blocked_address", "{url}: {r}");
    }
    let bad = one(&client, "media.unfurl", json!({"url": "file:///etc/passwd"})).await;
    assert!(bad.to_string().contains("web address"), "refused before the method runs: {bad}");
}

fn crate_max() -> usize {
    menger_media::image::MAX_BYTES
}

/// A grant by the operator: `role` on `scope` for the key `seed`.
async fn grant(admin: &WsClient, seed: &[u8; 32], role: &str, scope: &str) {
    let g = one(admin, "auth.grant", json!({ "principal": support::principal_of(seed), "role": role, "scope": scope })).await;
    assert!(g.get("error_kind").is_none(), "{role} on {scope}: {g}");
}

/// The permit is asked of the tickets service over the seam, as the
/// caller: a stranger's put on a ticket is `not_found` (the tickets service
/// does not know them there), an editor's succeeds, a viewer's is the
/// gate's `forbidden` (`media.put` is an editor's grant); a put with no
/// ticket is the putter's, readable by them and the admins of `*`, by no
/// one else; `tickets.may` itself answers as the permit would.
#[tokio::test]
async fn whose_a_ticket_is_is_asked_of_the_tickets_service_over_the_seam() {
    let port = start_server().await;
    let admin = connect(port).await;
    for (epic, title, kind) in [("A", "a", "scope"), ("A", "a build", "build"), ("B", "b", "scope"), ("B", "b build", "build")] {
        let made = one(&admin, "tickets.create", json!({"epic": epic, "title": title, "kind": kind})).await;
        assert_eq!(made["type"], "created", "{made}");
    }
    grant(&admin, &EDITOR_A, "editor", "A").await;
    grant(&admin, &STRANGER, "editor", "B").await;
    grant(&admin, &VIEWER_A, "viewer", "A").await;
    let (editor, stranger, viewer) = (connect_key(&EDITOR_A, port).await, connect_key(&STRANGER, port).await, connect_key(&VIEWER_A, port).await);

    // The question itself, over the wire: the tickets service's word.
    async fn may(c: &WsClient, id: &str, role: &str) -> Value {
        one(c, "tickets.may", json!({"id": id, "role": role})).await
    }
    assert_eq!(may(&editor, "A-2", "editor").await, json!({"type": "may", "id": "A-2", "role": "editor", "held": true}));
    assert_eq!(may(&editor, "a-2", "viewer").await, json!({"type": "may", "id": "A-2", "role": "viewer", "held": true}), "any spelling; the id as the store keeps it");
    assert_eq!(may(&viewer, "A-2", "editor").await, json!({"type": "may", "id": "A-2", "role": "editor", "held": false}), "seen, not editable");
    assert_eq!(may(&stranger, "A-2", "editor").await, json!({"type": "not_found", "id": "A-2"}), "not theirs: not there");
    assert_eq!(may(&stranger, "A-9", "viewer").await, json!({"type": "not_found", "id": "A-9"}), "and the same for none");
    assert_eq!(may(&editor, "A-2", "admin").await["held"], false, "an editor is no admin");

    // A stranger's put on A-2: the tickets service does not know them there.
    let no = one(&stranger, "media.put", json!({"ticket": "A-2", "mime": "image/png", "data": PNG_2X1})).await;
    assert_eq!(no, json!({"type": "not_found", "ticket": "A-2"}), "{no}");
    // A viewer's: the gate's refusal — media.put is an editor's grant.
    let no = one(&viewer, "media.put", json!({"ticket": "A-2", "mime": "image/png", "data": PNG_2X1})).await;
    assert_eq!((no["type"].as_str(), no["error_kind"].as_str(), no["grant"].as_str()), (Some("error"), Some("forbidden"), Some("media.put")), "{no}");
    // The editor's succeeds.
    let mine = one(&editor, "media.put", json!({"ticket": "A-2", "mime": "image/png", "data": PNG_2X1})).await;
    assert_eq!((mine["type"].as_str(), mine["width"].as_u64()), (Some("stored"), Some(2)), "{mine}");
    let hash = mine["hash"].as_str().unwrap().to_string();
    // …and A's viewer reads it, the admin reads it, the stranger does not.
    assert_eq!(one(&viewer, "media.get", json!({"hash": hash})).await["data"], PNG_2X1, "A's viewer sees A-2's image");
    assert_eq!(one(&admin, "media.get", json!({"hash": hash})).await["type"], "media", "the admin's");
    assert_eq!(one(&stranger, "media.get", json!({"hash": hash})).await, json!({"type": "not_found", "hash": hash}), "B's editor does not see A-2: not found, as for none");
    // The same bytes, put by the stranger for its own ticket: one image, B-2's too — theirs to read now.
    let theirs = one(&stranger, "media.put", json!({"ticket": "B-2", "mime": "image/png", "data": PNG_2X1})).await;
    assert_eq!((theirs["hash"].as_str(), theirs["duplicate"].as_bool()), (Some(hash.as_str()), Some(true)), "{theirs}");
    assert_eq!(one(&stranger, "media.get", json!({"hash": hash})).await["type"], "media", "B-2's now");

    // A put with no ticket: the putter's, and the admins' of `*` — no one else's.
    let own = one(&editor, "media.put", json!({"mime": "image/gif", "data": GIF})).await;
    assert_eq!((own["type"].as_str(), own["mime"].as_str(), own["width"].as_u64()), (Some("stored"), Some("image/gif"), Some(1)), "{own}");
    let own = own["hash"].as_str().unwrap().to_string();
    assert_eq!(one(&editor, "media.get", json!({"hash": own})).await["data"], GIF, "the putter reads it");
    assert_eq!(one(&admin, "media.get", json!({"hash": own})).await["type"], "media", "and the admin of *");
    assert_eq!(one(&stranger, "media.get", json!({"hash": own})).await, json!({"type": "not_found", "hash": own}), "no one else");
    assert_eq!(one(&viewer, "media.get", json!({"hash": own})).await["type"], "not_found", "not even a viewer of the putter's shortcode");
}

/// Every event a call answers, the gate's error item whole.
async fn all(client: &WsClient, method: &str, params: Value) -> Vec<Value> {
    let mut sub = call(client, method, params).await.expect("subscribe");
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

/// `media.list`'s rows as `(hash, tickets, notes)`, and its `page { next }`.
async fn listed(client: &WsClient, params: Value) -> (Vec<(String, Value, Value)>, Value) {
    let mut events = all(client, "media.list", params).await;
    let page = events.pop().expect("a page");
    assert_eq!(page["type"], "page", "the last event: {page}");
    let rows = events
        .into_iter()
        .map(|e| {
            assert_eq!(e["type"], "listed", "{e}");
            (e["hash"].as_str().unwrap().to_string(), e["tickets"].clone(), e["notes"].clone())
        })
        .collect();
    (rows, page["next"].clone())
}

/// EDITOR-32: `media.list` answers the files each reader may see, newest
/// first, each with the tickets and notes it is kept for **among those
/// the reader reads** — asked of `tickets.may` and `notes.may` as the reader:
/// A's viewer sees the image A-2 and B-2 share with A-2 alone, and none of
/// B's own file or the admin's note; B's editor sees its own; the admin
/// all of it. By kind, paged by `after`; a viewer's read, a bad kind refused
/// naming the parameter.
#[tokio::test]
async fn media_list_answers_each_reader_what_it_may_see_and_where_it_is_used() {
    let port = start_server().await;
    let admin = connect(port).await;
    for (epic, title, kind) in [("A", "a", "scope"), ("A", "a build", "build"), ("B", "b", "scope"), ("B", "b build", "build")] {
        assert_eq!(one(&admin, "tickets.create", json!({"epic": epic, "title": title, "kind": kind})).await["type"], "created");
    }
    grant(&admin, &EDITOR_A, "editor", "A").await;
    grant(&admin, &STRANGER, "editor", "B").await;
    grant(&admin, &VIEWER_A, "viewer", "A").await;
    let (editor, stranger, viewer) = (connect_key(&EDITOR_A, port).await, connect_key(&STRANGER, port).await, connect_key(&VIEWER_A, port).await);

    // One PNG on A-2 and B-2; a GIF on B-2 alone; a PDF on the admin's note; one with no ticket.
    let png = one(&editor, "media.put", json!({"ticket": "A-2", "data": PNG_2X1, "name": "dot.png"})).await["hash"].as_str().unwrap().to_string();
    assert_eq!(one(&stranger, "media.put", json!({"ticket": "B-2", "data": PNG_2X1})).await["duplicate"], true);
    let gif = one(&stranger, "media.put", json!({"ticket": "B-2", "data": GIF})).await["hash"].as_str().unwrap().to_string();
    let made = one(&admin, "notes.create", json!({"title": "a deck"})).await;
    let doc = made["note"]["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string();
    let pdf = one(&admin, "media.put", json!({"note": doc, "data": b64(b"%PDF-1.4 deck"), "name": "deck.pdf"})).await;
    assert_eq!(pdf["kind"], "pdf", "{pdf}");
    let pdf = pdf["hash"].as_str().unwrap().to_string();
    assert_eq!(one(&editor, "media.put", json!({"data": GIF.replace("AQAB", "AgAC")})).await["type"], "stored", "the editor's own");

    // The admin: every file used somewhere, newest first, every owner.
    let (rows, next) = listed(&admin, json!({})).await;
    assert_eq!(rows, vec![(pdf.clone(), json!([]), json!([doc])), (gif.clone(), json!(["B-2"]), json!([])), (png.clone(), json!(["A-2", "B-2"]), json!([]))]);
    assert_eq!(next, Value::Null);
    let first = all(&admin, "media.list", json!({"kind": "image", "limit": 1})).await;
    assert_eq!(first[0]["name"], Value::Null, "the GIF came with no name");
    assert_eq!((first[0]["kind"].as_str(), first[0]["width"].as_u64(), first[0]["mime"].as_str()), (Some("image"), Some(1), Some("image/gif")), "{first:?}");
    assert!(first[0]["at"].as_i64().unwrap() > 0);

    // A's viewer: the shared PNG with A-2 alone — B-2 is out of its reach, so is the GIF and the note.
    let (rows, _) = listed(&viewer, json!({})).await;
    assert_eq!(rows, vec![(png.clone(), json!(["A-2"]), json!([]))], "a reader without reach sees none of B's or the note's");
    // B's editor: its GIF, and the PNG as B-2's.
    let (rows, _) = listed(&stranger, json!({})).await;
    assert_eq!(rows, vec![(gif.clone(), json!(["B-2"]), json!([])), (png.clone(), json!(["B-2"]), json!([]))]);

    // By kind, and paged.
    assert_eq!(listed(&admin, json!({"kind": "pdf"})).await.0.into_iter().map(|r| r.0).collect::<Vec<_>>(), vec![pdf.clone()]);
    assert!(listed(&admin, json!({"kind": "video"})).await.0.is_empty());
    let (rows, next) = listed(&admin, json!({"limit": 2})).await;
    assert_eq!((rows.len(), next.as_str()), (2, Some(gif.as_str())));
    let (rows, next) = listed(&admin, json!({"limit": 2, "after": next})).await;
    assert_eq!((rows.into_iter().map(|r| r.0).collect::<Vec<_>>(), next), (vec![png.clone()], Value::Null));
    assert_eq!(one(&admin, "media.list", json!({"after": "0".repeat(64)})).await, json!({"type": "not_found", "hash": "0".repeat(64)}));

    // A typed parameter: a kind that is none is refused before the method runs.
    let bad = one(&viewer, "media.list", json!({"kind": "movie"})).await;
    assert!(bad.to_string().contains("kind"), "{bad}");
}

async fn begin(client: &WsClient, name: &str, size: u64) -> String {
    let r = one(client, "media.begin", json!({"name": name, "size": size})).await;
    assert_eq!(r["type"], "upload", "{r}");
    r["upload"].as_str().unwrap().to_string()
}

async fn chunk(client: &WsClient, upload: &str, data: &[u8]) -> Value {
    one(client, "media.chunk", json!({"upload": upload, "offset": 0, "data": b64(data)})).await
}

async fn media_bytes(client: &WsClient) -> (u64, u64) {
    let usage = one(client, "quota.usage", json!({})).await;
    let line = usage["sources"].as_array().unwrap().iter().find(|s| s["source"] == "media.bytes").unwrap();
    (line["used"].as_u64().unwrap(), line["held"].as_u64().unwrap())
}

#[tokio::test]
async fn open_uploads_recover_lost_ids_and_cancel_gives_back_the_place_and_bytes() {
    let port = start_server().await;
    let admin = connect(port).await;
    for seed in [&EDITOR_A, &STRANGER] {
        grant(&admin, seed, "editor", "*").await;
    }
    grant(&admin, &VIEWER_A, "viewer", "*").await;
    let owner = connect_key(&EDITOR_A, port).await;
    let other = connect_key(&STRANGER, port).await;
    let viewer = connect_key(&VIEWER_A, port).await;
    let mine = support::principal_of(&EDITOR_A);
    let files = support::call(&owner, "media.list", json!({})).await;
    let usage = one(&owner, "media.usage", json!({})).await;
    let empty = json!({"type": "end", "uploads": 0, "held": 0});
    assert_eq!(one(&viewer, "media.open_uploads", json!({})).await, empty);

    let size = 300_000_000;
    // Both are partly sent, then recovered just from the listing.
    for name in ["first.mp4", "second.mp4"] {
        let id = begin(&owner, name, size).await;
        assert_eq!(chunk(&owner, &id, b"abc").await["type"], "chunked");
    }
    let third = one(&owner, "media.begin", json!({"size": size})).await;
    assert!(third["message"].as_str().unwrap().contains("too_many_at_once"), "{third}");
    assert_eq!(media_bytes(&owner).await, (0, size * 2));
    let their_id = begin(&other, "other.mp4", 10).await;

    let own = support::call(&owner, "media.open_uploads", json!({})).await;
    assert_eq!(own.len(), 3, "{own:?}");
    assert_eq!(own[2], json!({"type": "end", "uploads": 2, "held": 2}));
    for (row, name) in own[..2].iter().zip(["first.mp4", "second.mp4"]) {
        assert_eq!(row["type"], "open_upload");
        assert_eq!(row["name"], name);
        assert_eq!(row["principal"], mine);
        assert_eq!(row["size"], size);
        assert_eq!(row["received"], 3);
        assert!(row["ticket"].is_null() && row["note"].is_null(), "a personal upload: {row}");
        assert_eq!(row["held"], true);
        let began = row["began"].as_i64().unwrap();
        let touched = row["touched"].as_i64().unwrap();
        assert!(touched >= began && row["held_until"].as_i64().unwrap() > touched);
        assert_eq!(row["drops_at"], touched + 86400);
        assert!(row.as_object().unwrap().keys().all(|key| matches!(key.as_str(),
            "type" | "upload" | "principal" | "ticket" | "note" | "name" | "size" | "received" | "held" | "began" | "touched" | "held_until" | "drops_at")), "{row}");
    }
    assert_eq!(support::call(&admin, "media.open_uploads", json!({"principal": mine})).await, own);
    let all = support::call(&admin, "media.open_uploads", json!({"everyone": true})).await;
    assert_eq!(all.len(), 4);
    assert_eq!(all[3], json!({"type": "end", "uploads": 3, "held": 3, "principals": 2}));
    let mut expected = vec![own[0].clone(), own[1].clone(), support::call(&other, "media.open_uploads", json!({})).await[0].clone()];
    expected.sort_by(|a, b| a["principal"].as_str().cmp(&b["principal"].as_str()));
    assert_eq!(all[..3], expected);
    for params in [json!({"everyone": true}), json!({"principal": mine}), json!({"principal": support::principal_of(&STRANGER)})] {
        let r = one(&owner, "media.open_uploads", params).await;
        assert_eq!(r["type"], "error");
        assert!(r["message"].as_str().unwrap().contains("admin of *"), "{r}");
    }
    for c in [&admin, &owner] {
        assert_eq!(one(c, "media.cancel", json!({"upload": their_id})).await, json!({"type": "not_found", "upload": their_id}));
    }
    assert_eq!(one(&other, "media.begin", json!({"upload": their_id})).await["received"], 0);
    assert_eq!(media_bytes(&other).await, (0, 10));

    let first = &own[0]["upload"];
    let second = &own[1]["upload"];
    let id = json!({"upload": first});
    assert_eq!(one(&owner, "media.cancel", id.clone()).await, json!({"type": "canceled", "upload": first, "principal": mine, "received": 3, "released": size}));
    assert_eq!(one(&owner, "media.cancel", id).await, json!({"type": "not_found", "upload": first}));
    assert_eq!(media_bytes(&owner).await, (0, size));
    assert_eq!(one(&owner, "media.begin", json!({"upload": second})).await["received"], 3);
    begin(&owner, "replacement.mp4", size).await;
    assert_eq!(support::call(&owner, "media.list", json!({})).await, files);
    assert_eq!(one(&owner, "media.usage", json!({})).await, usage);
}

async fn media_process(dir: &std::path::Path) -> support::Spawned {
    let shell = support::free_port().await;
    support::spawn_menger(support::free_port().await, &dir.join("tickets.db"), &["--shell-port".into(), shell.to_string()]).await
}

#[tokio::test]
async fn a_signed_in_key_without_roles_can_list_its_uploads_but_cannot_cancel() {
    let port = start_server().await;
    let admin = connect(port).await;
    let foreign = begin(&admin, "another person's file", 17).await;
    let fresh = connect_key(&EDITOR_A, port).await;
    assert_eq!(one(&fresh, "auth.whoami", json!({})).await["memberships"], json!([]));
    let principal = support::principal_of(&EDITOR_A);
    let empty = json!({"type":"end","uploads":0,"held":0});
    assert_eq!(all(&fresh, "media.open_uploads", json!({})).await, vec![empty.clone()]);
    for params in [json!({"everyone": true}), json!({"principal": support::admin()})] {
        let events = all(&fresh, "media.open_uploads", params).await;
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0]["type"], "error");
        assert!(events[0]["message"].as_str().unwrap().contains("admin of *"));
    }
    let missing = "0".repeat(32);
    for id in [&foreign, &missing] {
        for params in [json!({"upload":id}), json!({"upload":id,"principal":support::admin()})] {
            assert_eq!(one(&fresh, "media.cancel", params).await, json!({"type":"not_found","upload":id}));
        }
    }
    assert_eq!(media_bytes(&admin).await, (0, 17));

    grant(&admin, &EDITOR_A, "editor", "*").await;
    let mine = begin(&fresh, "unfinished", 10).await;
    assert_eq!(chunk(&fresh, &mine, b"half!").await["type"], "chunked");
    let revoke = one(&admin, "auth.revoke", json!({"principal":principal,"role":"editor","scope":"*"})).await;
    assert!(revoke.get("error_kind").is_none() && revoke["type"] != "error", "{revoke}");
    let demoted = connect_key(&EDITOR_A, port).await;
    assert_eq!(one(&demoted, "auth.whoami", json!({})).await["memberships"], json!([]));
    for params in [json!({"upload":mine}), json!({"upload":mine,"principal":principal})] {
        assert_eq!(one(&demoted, "media.cancel", params).await, json!({"type":"not_found","upload":mine}));
    }
    let listed = all(&demoted, "media.open_uploads", json!({})).await;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["upload"], mine);
    assert_eq!(listed[0]["principal"], principal);
    assert_eq!(listed[0]["received"], 5);
    assert_eq!(listed[1], json!({"type":"end","uploads":1,"held":1}));
    grant(&admin, &EDITOR_A, "editor", "*").await;
    assert_eq!(one(&demoted, "media.cancel", json!({"upload":mine})).await,
        json!({"type":"canceled","upload":mine,"principal":principal,"received":5,"released":10}));
    assert_eq!(one(&demoted, "media.open_uploads", json!({})).await, empty);
}

#[tokio::test]
async fn only_the_global_admin_cancels_a_named_owners_upload_and_records_who_did_it() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let (ws, shell) = (support::free_port().await, support::free_port().await);
    let mut flags = support::login_args().to_vec();
    flags.extend(["--db-path".into(), dir.path().join("tickets.db").display().to_string()]);
    let (_server, _) = support::spawn_local(dir.path(), dir.path(), ws, shell, &flags);
    let admin = connect(ws).await;
    let principal = support::principal_of(&EDITOR_A);
    let other_principal = support::principal_of(&STRANGER);
    for seed in [&EDITOR_A, &STRANGER, &VIEWER_A] {
        grant(&admin, seed, "editor", "*").await;
    }
    let (owner, other) = (connect_key(&EDITOR_A, ws).await, connect_key(&STRANGER, ws).await);
    let org_admin = [0x91; 32];
    assert_eq!(one(&admin, "orgs.create", json!({"name":"acme","admin":support::principal_of(&org_admin)})).await["type"], "created");
    let scoped = connect_key(&org_admin, ws).await;
    assert_eq!(one(&scoped, "members.grant", json!({"principal":principal,"scope":"acme:","role":"viewer"})).await["type"], "grant");

    let viewer = connect_key(&VIEWER_A, ws).await;
    let their_own = begin(&viewer, "made while editor", 123).await;
    let v = support::principal_of(&VIEWER_A);
    assert!(one(&admin, "auth.revoke", json!({"principal":v,"role":"editor","scope":"*"})).await.get("error_kind").is_none());
    grant(&admin, &VIEWER_A, "viewer", "*").await;
    let viewer = connect_key(&VIEWER_A, ws).await;
    for params in [json!({"upload":their_own}), json!({"upload":their_own,"principal":v})] {
        let denied = one(&viewer, "media.cancel", params).await;
        assert_eq!(denied, json!({"type":"not_found","upload":their_own}));
    }
    assert_eq!(media_bytes(&viewer).await, (0, 123));
    let listed = all(&viewer, "media.open_uploads", json!({})).await;
    assert_eq!(listed[0]["upload"], their_own);

    let self_id = begin(&owner, "explicit self", 3).await;
    assert_eq!(one(&owner, "media.cancel", json!({"upload":self_id,"principal":principal})).await,
        json!({"type":"canceled","upload":self_id,"principal":principal,"received":0,"released":3}));
    let secret = b"private upload body: never in an audit line";
    let id = begin(&owner, "kiln-notes.txt", 62341).await;
    assert_eq!(chunk(&owner, &id, secret).await["type"], "chunked");
    begin(&owner, "other owner hold", 7).await;
    begin(&admin, "admin hold", 11).await;
    begin(&other, "third person's hold", 13).await;
    let named = json!({"upload":id,"principal":principal});
    let gone = json!({"type":"not_found","upload":id});
    for client in [&other, &scoped, &viewer] {
        assert_eq!(one(client, "media.cancel", named.clone()).await, gone);
        let missing = "0".repeat(32);
        assert_eq!(one(client, "media.cancel", json!({"upload":missing,"principal":principal})).await,
            json!({"type":"not_found","upload":missing}));
    }
    for params in [json!({"upload":id}), json!({"upload":id,"principal":support::admin()}), json!({"upload":id,"principal":other_principal})] {
        assert_eq!(one(&admin, "media.cancel", params).await, gone);
    }
    // A global editor can be delegated quota.set without becoming an admin.
    let roles = all(&admin, "auth.roles", json!({})).await;
    let original = roles.iter().find(|r| r["role"] == "editor").unwrap()["grants"].clone();
    let role = one(&admin, "auth.role_set", json!({"role":"editor","grants":["quota.set","quota.usage","media.cancel","media.begin","media.open_uploads"]})).await;
    assert_eq!(role["type"], "role", "{role}");
    assert_eq!(one(&other, "quota.set", json!({"principal":other_principal,"source":"media.fetch.calls","cap":"90"})).await["type"], "allowance");
    assert_eq!(one(&other, "media.cancel", named.clone()).await, gone);
    for params in [json!({"everyone":true}), json!({"principal":principal})] {
        let denied = one(&other, "media.open_uploads", params).await;
        assert_eq!(denied["type"], "error");
        assert!(denied["message"].as_str().unwrap().contains("admin of *"), "{denied}");
    }
    assert_eq!(one(&admin, "auth.role_set", json!({"role":"editor","grants":original})).await["type"], "role");
    let full = one(&owner, "media.begin", json!({"size":9})).await;
    assert!(full["message"].as_str().unwrap().contains("too_many_at_once"), "{full}");
    assert_eq!(media_bytes(&owner).await, (0, 62348));
    let part = dir.path().join("media/blobs/tmp").join(format!("{id}.part"));
    assert_eq!(std::fs::read(&part).unwrap(), secret);
    assert_eq!(one(&admin, "media.cancel", named.clone()).await,
        json!({"type":"canceled","upload":id,"principal":principal,"received":secret.len(),"released":62341}));
    assert_eq!(one(&admin, "media.cancel", named).await, gone);
    assert!(!part.exists());
    assert_eq!(media_bytes(&owner).await, (0, 7));
    assert_eq!(media_bytes(&admin).await, (0, 11));
    assert_eq!(media_bytes(&other).await, (0, 13));
    begin(&owner, "newly free place", 9).await;

    let log = std::fs::read_to_string(dir.path().join("menger.stderr")).unwrap();
    let lines: Vec<_> = log.lines().filter(|line| line.contains("canceled upload")).collect();
    assert_eq!(lines.len(), 2, "one audit entry per successful cancellation: {lines:?}");
    for (upload, actor, name, size) in [(&id, support::admin(), "kiln-notes.txt", "62341"), (&self_id, principal.clone(), "explicit self", "3")] {
        let audit = lines.iter().find(|line| line.contains(upload)).unwrap();
        for (field, expected) in [("actor", actor.as_str()), ("owner", principal.as_str()), ("upload", upload), ("size", size)] {
            let value = audit.rsplit_once(field).and_then(|(_, rest)| rest.split_whitespace().next()).unwrap();
            assert!(value.contains(expected), "{field} in {audit}");
        }
        assert!(audit.split_once("name").unwrap().1.contains(name), "{audit}");
        assert!(!audit.contains(std::str::from_utf8(secret).unwrap()) && !audit.contains(&b64(secret)), "{audit}");
    }
}

#[tokio::test]
async fn open_uploads_and_cancel_survive_restart_mid_finish_and_expiry() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let server = media_process(dir.path()).await;
    let admin = connect(server.port).await;
    for seed in [&EDITOR_A, &STRANGER] {
        grant(&admin, seed, "editor", "*").await;
    }
    let owner = connect_key(&EDITOR_A, server.port).await;
    let other = connect_key(&STRANGER, server.port).await;
    let partial = begin(&owner, "partial", 8).await;
    let expiring = begin(&owner, "expired", 8).await;
    let interrupted = begin(&other, "finishing", 4).await;
    for (client, id) in [(&owner, &partial), (&owner, &expiring), (&other, &interrupted)] {
        assert_eq!(chunk(client, id, b"abcd").await["type"], "chunked");
    }
    drop((admin, owner, other, server));

    let media = rusqlite::Connection::open(dir.path().join("media.db")).unwrap();
    let ledger = rusqlite::Connection::open(dir.path().join("quota.db")).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let hold: String = media.query_row("SELECT reservation FROM uploads WHERE id = ?1", [&expiring], |r| r.get(0)).unwrap();
    media.execute("UPDATE uploads SET began=?1, at=?2, held_until=?3 WHERE id=?4", rusqlite::params![now - 5400, now - 600, now - 1800, expiring]).unwrap();
    ledger.execute("UPDATE holds SET at=?1, expires=?2 WHERE ticket=?3", rusqlite::params![now - 5400, now - 1800, hold]).unwrap();
    // The durable mark the server leaves if stopped after it claims a complete upload.
    media.execute("UPDATE uploads SET finishing=1 WHERE id=?1", [&interrupted]).unwrap();

    let server = media_process(dir.path()).await;
    let owner = connect_key(&EDITOR_A, server.port).await;
    let other = connect_key(&STRANGER, server.port).await;
    let rows = support::call(&owner, "media.open_uploads", json!({})).await;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["upload"], expiring);
    assert_eq!(rows[0]["held"], false);
    assert_eq!(rows[0].get("held_until"), Some(&Value::Null));
    assert_eq!(rows[0]["drops_at"], now - 600 + 86400);
    assert_eq!(rows[1]["upload"], partial);
    assert_eq!(rows[2], json!({"type":"end", "uploads":2, "held":1}));
    for (client, id, principal, released) in [(&owner, partial, &EDITOR_A, 8), (&owner, expiring, &EDITOR_A, 0), (&other, interrupted, &STRANGER, 4)] {
        let part = dir.path().join("media/blobs/tmp").join(format!("{id}.part"));
        assert_eq!(std::fs::read(&part).unwrap(), b"abcd");
        let r = one(client, "media.cancel", json!({"upload":id})).await;
        assert_eq!(r, json!({"type":"canceled","upload":id,"principal":support::principal_of(principal),"received":4,"released":released}));
        assert!(!part.exists());
    }
    let count = |db: &rusqlite::Connection, sql| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(count(&media, "SELECT count(*) FROM uploads"), 0);
    assert_eq!(count(&ledger, "SELECT count(*) FROM holds WHERE source='media.bytes'"), 0);
}

#[tokio::test]
async fn cancel_racing_chunk_or_finish_leaves_one_outcome() {
    cancellation_races(false).await;
}

#[tokio::test]
async fn an_admin_cancel_racing_the_owners_chunk_finish_or_cancel_leaves_one_outcome() {
    cancellation_races(true).await;
}

async fn cancellation_races(as_admin: bool) {
    use sha2::{Digest, Sha256};
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("tempdir");
    let port = support::free_port().await;
    let flags = ["--shell-port".into(), support::free_port().await.to_string(), "--max-writes-per-second".into(), "0".into()];
    let _server = support::spawn_menger(port, &dir.path().join("tickets.db"), &flags).await;
    let admin = connect(port).await;
    grant(&admin, &EDITOR_A, "editor", "*").await;
    let a = connect_key(&EDITOR_A, port).await;
    let b = if as_admin { admin } else { connect_key(&EDITOR_A, port).await };
    let principal = support::principal_of(&EDITOR_A);
    let cancel = |id: &str| match as_admin {
        true => json!({"upload":id, "principal":principal}),
        false => json!({"upload":id}),
    };
    let root = dir.path().join("media/blobs");

    let upload = begin(&a, "one chunk", 4).await;
    let id = json!({"upload": upload});
    let gone = json!({"type": "not_found", "upload": upload});
    let (write, canceled) = tokio::join!(chunk(&a, &upload, b"part"), one(&b, "media.cancel", cancel(&upload)));
    let received = match write["type"].as_str() {
        Some("chunked") => 4,
        _ => { assert_eq!(write, gone); 0 }
    };
    assert_eq!(canceled, json!({"type":"canceled", "upload": upload, "principal": principal, "received":received, "released":4}));
    for _ in 0..3 {
        assert_eq!(chunk(&a, &upload, b"part").await, gone);
    }
    assert_eq!(one(&a, "media.begin", id.clone()).await, gone);
    assert_eq!(one(&a, "media.finish", id.clone()).await, gone);
    assert_eq!(media_bytes(&a).await, (0, 0));
    let upload = begin(&a, "complete", 4).await;
    assert_eq!(chunk(&a, &upload, b"full").await["type"], "chunked");
    assert_eq!(one(&b, "media.cancel", cancel(&upload)).await["type"], "canceled");
    for _ in 0..3 {
        assert_eq!(one(&a, "media.finish", json!({"upload":upload})).await, json!({"type":"not_found", "upload":upload}));
        assert_eq!(chunk(&a, &upload, b"full").await, json!({"type":"not_found", "upload":upload}));
    }
    assert_eq!(one(&a, "media.usage", json!({})).await["files"], 0);

    let upload = begin(&a, "kept", 8).await;
    assert_eq!(chunk(&a, &upload, b"finished").await["type"], "chunked");
    let stored = one(&a, "media.finish", json!({"upload":upload})).await;
    assert_eq!(stored["type"], "stored");
    assert_eq!(one(&b, "media.cancel", cancel(&upload)).await, json!({"type":"not_found","upload":upload}));
    assert_eq!(one(&a, "media.get", json!({"hash":stored["hash"]})).await["data"], b64(b"finished"));
    assert_eq!(media_bytes(&a).await, (8, 0));
    let missing = "0".repeat(32);
    assert_eq!(one(&b, "media.cancel", cancel(&missing)).await, json!({"type":"not_found","upload":missing}));

    let upload = begin(&a, "both cancel", 5).await;
    assert_eq!(chunk(&a, &upload, b"abc").await["type"], "chunked");
    let (first, second) = tokio::join!(one(&a, "media.cancel", json!({"upload":upload})), one(&b, "media.cancel", cancel(&upload)));
    let expected = [json!({"type":"canceled","upload":upload,"principal":principal,"received":3,"released":5}), json!({"type":"not_found","upload":upload})];
    assert!(expected.contains(&first) && expected.contains(&second) && first != second, "{first} {second}");
    assert_eq!(media_bytes(&a).await, (8, 0));

    let mut kept = 1;
    for round in 0..24u8 {
        let bytes = [round; 8];
        let hash = format!("{:x}", Sha256::digest(bytes));
        let upload = begin(&a, "race", bytes.len() as u64).await;
        assert_eq!(chunk(&a, &upload, &bytes).await["type"], "chunked");
        let id = json!({"upload":upload});
        let gone = json!({"type":"not_found","upload":upload});
        let (finish, canceled) = tokio::join!(one(&a, "media.finish", id.clone()), one(&b, "media.cancel", cancel(&upload)));
        let file = root.join(&hash);
        if finish["type"] == "stored" {
            assert_eq!(finish["hash"], hash);
            assert_eq!(canceled, gone);
            assert_eq!(std::fs::read(file).unwrap(), bytes);
            assert_eq!(one(&a, "media.get", json!({"hash":hash})).await["data"], b64(&bytes));
            kept += 1;
        } else {
            assert_eq!(finish, gone);
            assert_eq!(canceled, json!({"type":"canceled","upload":upload,"principal":principal,"received":8,"released":8}));
            assert!(!file.exists());
            assert_eq!(one(&a, "media.info", json!({"hash":hash})).await["type"], "not_found");
        }
        assert_eq!(std::fs::read_dir(root.join("tmp")).unwrap().count(), 0);
        assert_eq!(media_bytes(&a).await, (kept * 8, 0));
        if as_admin {
            assert_eq!(media_bytes(&b).await, (0, 0));
        }
        assert_eq!(one(&a, "media.usage", json!({})).await["files"], kept);
        assert_eq!(one(&a, "media.open_uploads", json!({})).await, json!({"type":"end","uploads":0,"held":0}));
    }
}

#[tokio::test]
async fn upload_limits_apply_at_once_and_lowering_them_keeps_every_upload() {
    let port = start_server().await;
    let admin = connect(port).await;
    for seed in [&EDITOR_A, &STRANGER] {
        grant(&admin, seed, "editor", "*").await;
    }
    let a = connect_key(&EDITOR_A, port).await;
    let b = connect_key(&STRANGER, port).await;
    let principal = support::principal_of(&EDITOR_A);
    let set_limit = |cap: &str| json!({"principal": principal, "source": "media.uploads", "cap": cap});
    let mut ids = Vec::new();
    for c in [&a, &b] {
        let first = begin(c, "first", 1).await;
        let second = begin(c, "second", 1).await;
        let resumed = one(c, "media.begin", json!({"upload":first})).await;
        assert_eq!(resumed["type"], "upload");
        assert_eq!(resumed["upload"], first);
        assert_eq!(resumed["received"], 0);
        let denied = one(c, "media.begin", json!({"size":1})).await;
        assert_eq!(denied["reason"], "too_many_at_once", "{denied}");
        let message = denied["message"].as_str().unwrap();
        for word in ["2 open", "at most 2", "default", "quota.set --source media.uploads", "60 minute", "media cancel"] {
            assert!(message.contains(word), "{message}");
        }
        if ids.is_empty() {
            ids.extend([first, second]);
        }
    }
    assert_eq!(one(&admin, "quota.set", set_limit("8")).await["cap"], 8);
    for _ in 0..3 {
        ids.push(begin(&a, "raised", 1).await);
    }
    assert_eq!(one(&b, "media.begin", json!({"size":1})).await["reason"], "too_many_at_once");
    assert_eq!(one(&admin, "quota.set", json!({"default":true, "source":"media.uploads", "cap":"3"})).await["cap"], 3);
    begin(&b, "third at the new default", 1).await;
    assert_eq!(one(&b, "media.begin", json!({"size":1})).await["reason"], "too_many_at_once");
    let refused = one(&admin, "quota.reserve", json!({"principal":support::principal_of(&STRANGER), "source":"media.bytes", "amount":1})).await;
    assert_eq!(refused["type"], "too_many_at_once");
    assert_eq!(refused["from"], "default");
    assert_eq!(refused["open"], 3);
    assert_eq!(refused["max"], 3);
    assert_eq!(one(&admin, "quota.set", set_limit("2")).await["cap"], 2);
    for (i, id) in ids.iter().enumerate() {
        if i < 4 {
            assert_eq!(one(&a, "media.begin", json!({"size":1})).await["reason"], "too_many_at_once");
        } else {
            let last = begin(&a, "now it fits", 1).await;
            assert_eq!(one(&a, "media.cancel", json!({"upload":last})).await["type"], "canceled");
        }
        assert_eq!(chunk(&a, id, &[i as u8]).await["type"], "chunked");
        assert_eq!(one(&a, "media.finish", json!({"upload": id})).await["type"], "stored");
    }
    assert_eq!(media_bytes(&a).await, (5, 0));
    assert_eq!(one(&admin, "quota.set", set_limit("16")).await["cap"], 16);
    assert_eq!(one(&admin, "quota.set", json!({"principal": principal, "source":"media.bytes", "cap":"13"})).await["cap"], 13);
    for _ in 0..8 {
        begin(&a, "one byte", 1).await;
    }
    assert_eq!(media_bytes(&a).await, (5, 8));
    assert_eq!(one(&a, "media.begin", json!({"size":1})).await["reason"], "over_allowance");
}

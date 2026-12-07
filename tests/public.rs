//! NOTES-21, NOTES-22, NOTES-23 over HTTP and the socket: a file attached
//! again, one note or ticket made public and private with its files, and the
//! tab icon — on a spawned `menger`.

mod support;

use serde_json::{json, Value};
use support::{call, connect, free_port, spawn_menger, ui_args};

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR42mP8z8DwnwEJMAIAKQgD/2zM2wkAAAAASUVORK5CYII=";

struct Served {
    _server: support::Spawned,
    _dir: tempfile::TempDir,
    ws: u16,
    shell: u16,
    http: reqwest::Client,
}

impl Served {
    async fn get(&self, path: &str, session: Option<&str>) -> reqwest::Response {
        let mut r = self.http.get(format!("http://127.0.0.1:{}{path}", self.shell));
        if let Some(t) = session {
            r = r.header("cookie", support::browser::cookie(self.shell, t));
        }
        r.send().await.unwrap()
    }
}

async fn start() -> Served {
    let (ws, shell) = (free_port().await, free_port().await);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let empty = dir.path().join("no-dist");
    std::fs::create_dir_all(&empty).unwrap();
    let mut extra = vec!["--shell-port".to_string(), shell.to_string(), "--app-dist".into(), empty.display().to_string()];
    extra.extend(support::browser::DevIdp::start().await.args(&["owner"]));
    extra.extend(ui_args(&dir.path().join("ui.db")));
    let server = spawn_menger(ws, &dir.path().join("t.db"), &extra).await;
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(("127.0.0.1", shell)).await.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    Served { _server: server, _dir: dir, ws, shell, http }
}

fn header(r: &reqwest::Response, name: &str) -> String {
    r.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string()
}

async fn one(client: &jsonrpsee::ws_client::WsClient, method: &str, params: Value) -> Value {
    call(client, method, params).await.into_iter().next().unwrap_or(Value::Null)
}

#[tokio::test]
async fn a_public_note_shows_its_words_and_files_until_it_is_private_again() {
    let m = start().await;
    let admin = connect(m.ws).await;
    let owner = support::browser::session(m.shell, "owner").await;
    // A file of one's own, listed to oneself, then attached to the note.
    let file = one(&admin, "media.put", json!({"data": PNG, "name": "a.png"})).await;
    let hash = file["hash"].as_str().unwrap_or_else(|| panic!("{file}")).to_string();
    let listed = call(&admin, "media.list", json!({})).await;
    assert!(listed.iter().any(|e| e["hash"] == hash.as_str()), "{listed:?}");
    let made = one(&admin, "notes.create", json!({"title": "A <note>", "body": format!("Opening words.\n\n![pic](media:{hash})\n\n<script>bad()</script>")})).await;
    let id = made["note"]["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string();
    let (page, pic) = (format!("/n/{id}"), format!("/n/{id}/media/{hash}"));

    // Private: the sign-in page, the same as for none; its file is nothing.
    for path in [page.as_str(), "/n/00000000"] {
        let r = m.get(path, None).await;
        assert_eq!((r.status().as_u16(), header(&r, "location")), (303, format!("/login?next={}", path.replace('/', "%2F"))));
    }
    assert_eq!(m.get(&pic, None).await.status(), 404);

    // Public, its file named but not yet attached: the words alone.
    let share = one(&admin, "shares.publish", json!({"note": id})).await;
    assert_eq!((&share["public"], &share["may"], share["path"].as_str()), (&json!(true), &json!(true), Some(page.as_str())), "{share}");
    assert_eq!(m.get(&pic, None).await.status(), 404, "not attached to the note");
    let attached = one(&admin, "media.attach", json!({"hash": hash, "note": id})).await;
    assert_eq!((attached["type"].as_str(), &attached["duplicate"]), (Some("stored"), &json!(true)), "{attached}");

    let r = m.get(&page, None).await;
    assert_eq!((r.status().as_u16(), header(&r, "cache-control")), (200, "no-store".into()));
    assert!(header(&r, "content-security-policy").starts_with("default-src 'none'"));
    let html = r.text().await.unwrap();
    for want in ["<h1>A &lt;note&gt;</h1>", "og:title", "content=\"Opening words.\"", &format!("src=\"{pic}\"")] {
        assert!(html.contains(want), "{want}: {html}");
    }
    assert!(!html.contains("bad()") && !html.contains("og:image"), "{html}");
    let r = m.get(&pic, None).await;
    assert_eq!((r.status().as_u16(), header(&r, "cache-control"), header(&r, "content-type")), (200, "private, no-cache".into(), "image/png".into()));
    let tag = header(&r, "etag");
    let kept = || m.http.get(format!("http://127.0.0.1:{}{pic}", m.shell)).header("if-none-match", &tag).send();
    assert_eq!(kept().await.unwrap().status(), 304);
    // NOTES-24: what the page reads: the note, its attached files, and no one's name.
    let data = format!("{page}/data");
    let r = m.get(&data, None).await;
    assert_eq!((r.status().as_u16(), header(&r, "cache-control"), header(&r, "x-robots-tag")), (200, "no-store".into(), "noindex".into()));
    let data_tag = header(&r, "etag");
    let got: Value = r.json().await.unwrap();
    assert_eq!((&got["id"], &got["title"], &got["files"][&hash]["kind"], &got["slot"]), (&json!(id), &json!("A <note>"), &json!("image"), &Value::Null), "{got}");
    let keys: Vec<&str> = got.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["at", "body", "files", "id", "kind", "slot", "status", "ticket_kind", "title"], "a closed list: no `by`, no history");
    assert_eq!(got["files"][&hash].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["bytes", "hash", "height", "kind", "mime", "name", "type", "width"]);
    let r = m.http.get(format!("http://127.0.0.1:{}{data}", m.shell)).header("if-none-match", &data_tag).send().await.unwrap();
    assert_eq!(r.status(), 304);
    // A visitor on the socket still holds nothing: every read of the note, the lists, the shares, is refused.
    let visitor = jsonrpsee::ws_client::WsClientBuilder::default().build(format!("ws://127.0.0.1:{}", m.ws)).await.unwrap();
    for (method, params) in [
        ("notes.get", json!({"id": id})), ("notes.state", json!({"id": id})), ("notes.slot", json!({"id": id})), ("notes.watch", json!({"id": id, "text": true})), ("notes.watch", json!({})),
        ("notes.list", json!({})), ("notes.search", json!({"query": "opening"})), ("notes.threads", json!({"id": id})), ("notes.marks", json!({"id": id})), ("notes.history", json!({"id": id})),
        ("notes.present", json!({"id": id})), ("notes.save", json!({"id": id, "body": "x"})), ("shares.get", json!({"note": id})), ("shares.publish", json!({"note": id})),
        ("media.info", json!({"hash": hash})), ("media.list", json!({})), ("tickets.list", json!({})), ("ui.watch", json!({})),
    ] {
        let said = call(&visitor, method, params).await;
        let text = serde_json::to_string(&said).unwrap();
        assert!(!text.contains("Opening words") && !text.contains(&hash) && !text.contains("watching") && !said.is_empty() && said.iter().all(|e| e["type"] == "error" || e["type"] == "refused"), "{method}: {text}");
    }
    // Nothing else opened: the file's own address, the app, the method.
    assert_eq!(m.get(&format!("/media/{hash}"), None).await.status(), 303);
    assert_eq!(m.get(&format!("/n/{id}/media/{}", "0".repeat(64)), None).await.status(), 404);
    // Its reader goes to the app, unless they ask for this page.
    let r = m.get(&page, Some(&owner)).await;
    assert_eq!((r.status().as_u16(), header(&r, "location")), (302, format!("/app/#/note/{id}")));
    assert_eq!(m.get(&format!("{page}?view=public"), Some(&owner)).await.status(), 200);

    // A word taken out takes its file with it.
    assert_eq!(one(&admin, "notes.save", json!({"id": id, "body": "Opening words."})).await["type"], "saved");
    assert_eq!(m.get(&pic, None).await.status(), 404);
    assert_eq!(one(&admin, "notes.save", json!({"id": id, "body": format!("![pic](media:{hash})")})).await["type"], "saved");
    assert_eq!(m.get(&pic, None).await.status(), 200);

    // Private again: both, at once, a kept copy too.
    assert_eq!(one(&admin, "shares.unpublish", json!({"note": id})).await["public"], json!(false));
    assert_eq!(m.get(&page, None).await.status(), 303);
    assert_eq!((m.get(&pic, None).await.status().as_u16(), kept().await.unwrap().status().as_u16()), (404, 404));
    let r = m.http.get(format!("http://127.0.0.1:{}{data}", m.shell)).header("if-none-match", &data_tag).send().await.unwrap();
    assert_eq!(r.status(), 404, "its data too, and a copy is not confirmed");
    let (private, none) = (m.get(&data, None).await, m.get("/n/00000000/data", None).await);
    assert_eq!((private.status(), private.text().await.unwrap()), (none.status(), none.text().await.unwrap()), "private and missing look alike");
}

#[tokio::test]
async fn a_public_ticket_shows_itself_alone_and_an_admin_alone_shares_it() {
    let m = start().await;
    let admin = connect(m.ws).await;
    let make = |p: Value| one(&admin, "tickets.create", p);
    let t = make(json!({"epic": "KILN", "title": "the kiln", "kind": "scope", "body": "Hot."})).await;
    assert_eq!(t["type"], "created", "{t}");
    let uid = one(&admin, "tickets.get", json!({"id": "KILN-1"})).await["ticket"]["uid"].as_str().unwrap().to_string();
    let child = make(json!({"epic": "KILN", "title": "secret child", "parent": "KILN-1"})).await;
    assert_eq!(child["type"], "created", "{child}");
    let kid = one(&admin, "tickets.get", json!({"id": "KILN-2"})).await["ticket"]["uid"].as_str().unwrap().to_string();
    assert_eq!(m.get(&format!("/t/{uid}"), None).await.status(), 303);
    assert_eq!(one(&admin, "shares.publish", json!({"ticket": "KILN-1"})).await["id"], uid.as_str());
    let html = m.get(&format!("/t/{uid}/KILN-1-the-kiln"), None).await.text().await.unwrap();
    assert!(html.contains("<h1>the kiln</h1>") && html.contains("Hot.") && !html.contains("secret child"), "{html}");
    assert_eq!(m.get(&format!("/t/{kid}"), None).await.status(), 303, "its child is private");
    let got: Value = m.get(&format!("/t/{uid}/data"), None).await.json().await.unwrap();
    assert_eq!((&got["kind"], &got["id"], &got["ticket_kind"], &got["body"]), (&json!("ticket"), &json!("KILN-1"), &json!("scope"), &json!("Hot.")), "{got}");
    assert_eq!(m.get(&format!("/t/{kid}/data"), None).await.status(), 404);
    let none = one(&admin, "shares.get", json!({"ticket": "KILN-99"})).await;
    assert_eq!(none["type"], "not_found", "{none}");
    let both = one(&admin, "shares.get", json!({})).await;
    assert_eq!(both["type"], "error", "{both}");
}

#[tokio::test]
async fn the_tab_icon_is_answered_signed_out() {
    let m = start().await;
    for (path, kind) in [("/favicon.svg", "image/svg+xml"), ("/favicon.ico", "image/x-icon")] {
        let r = m.get(path, None).await;
        assert_eq!((r.status().as_u16(), header(&r, "content-type")), (200, kind.to_string()));
    }
    let svg = m.get("/favicon.svg", None).await.text().await.unwrap();
    assert!(svg.contains("fill:#000") && svg.contains("fill:#fff") && !svg.contains("1a5fb4"));

    // A signed UI push changes the public icon on this same running process.
    let admin = connect(m.ws).await;
    let mut bundle = tar::Builder::new(Vec::new());
    for (name, body) in [("index.html", "<title>icons</title>"), ("icons/favicon.svg", "<svg/>"), ("icons/favicon.ico", "ico"),
                         ("icons/favicon-test.svg", "<svg>test</svg>"), ("icons/favicon-test.ico", "test ico")] {
        let mut entry = tar::Header::new_gnu();
        entry.set_size(body.len() as u64);
        entry.set_mode(0o644);
        entry.set_cksum();
        bundle.append_data(&mut entry, name, body.as_bytes()).unwrap();
    }
    let bundle = bundle.into_inner().unwrap();
    let params = support::signed_params(&bundle, &support::json_manifest("c1", "a1"), 1);
    let pushed = one(&admin, "ui.push", params).await;
    assert_eq!(pushed["type"], "pushed", "{pushed}");
    assert_eq!(pushed["live"], true, "{pushed}");
    for (path, expected) in [("/favicon.svg", "<svg>test</svg>"), ("/favicon.ico", "test ico")] {
        let r = m.get(path, None).await;
        assert_eq!(header(&r, "cache-control"), "public, no-cache");
        assert!(header(&r, "content-security-policy").contains("sandbox"));
        assert!(r.bytes().await.unwrap().as_ref() == expected.as_bytes(), "{path} should serve the pushed icon");
    }
    let old_bundle = support::push_params(2, &support::UI_SIGNER);
    assert_eq!(one(&admin, "ui.push", old_bundle).await["type"], "pushed");
    assert_eq!(m.get("/favicon.svg", None).await.text().await.unwrap(), svg);
}

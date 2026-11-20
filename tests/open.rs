//! DIST-26: **the default build has no login** — tested as itself. `cargo
//! test` builds this crate with `login` (the dev-dependency on itself), so
//! every server here is `menger-open`: the default build's program
//! (`menger::cli::main(Build::Open)`), as `cargo install menger` runs it, on
//! a temp HOME and ports of its own. And the build with login beside it
//! (`CARGO_BIN_EXE_menger` here) keeps every flag it had.
//!
//! - no flags: the app draws as the local admin, no sign-in page and no link;
//!   the banner says who reaches it and how an agent adds it by URL;
//! - the socket, `/mcp` and every page answer a request with no credential
//!   as the local admin; a credential presented and bad is refused 401;
//! - every flag that needs a login, or a reach beyond this machine, is
//!   refused at start, binding nothing, naming `--features login` — the
//!   image's flags too; none of them in `--help` or `--help-all`;
//! - another site's page and a proxy get 403 on every route of the shell.

#[path = "support/ports.rs"]
mod ports;
use jsonrpsee::core::client::SubscriptionClientT;
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::WsClientBuilder;
use rmcp::model::CallToolRequestParams;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::ServiceExt;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Everything the environment could set that names a flag — cleared, so the
/// machine's own settings never reach a test's server.
const ENV: &[&str] = &[
    "MENGER_DB_PATH",
    "MENGER_DATA_DIR",
    "MENGER_AUTH_PROVIDERS",
    "MENGER_ADMINS",
    "MENGER_IDENTITY",
    "MENGER_BIND",
    "MENGER_PUBLIC_URL",
    "MENGER_ENV",
    "MENGER_TRUSTED_PROXIES",
    "MENGER_ALLOWED_HOSTS",
    "MENGER_ALLOWED_ORIGINS",
    "XDG_DATA_HOME",
    "RUST_LOG",
];

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    ports::free_port()
}

/// The default build's binary on `home`.
fn open(home: &Path) -> Command {
    command(env!("CARGO_BIN_EXE_menger-open"), home)
}

/// The build with login (the tests' `menger`).
fn with_login(home: &Path) -> Command {
    command(env!("CARGO_BIN_EXE_menger"), home)
}

fn command(bin: &str, home: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env("HOME", home).env("PLEXUS_NO_REGISTRY", "1").stdin(Stdio::null());
    for v in ENV {
        cmd.env_remove(v);
    }
    cmd
}

/// The default build with no flags but its ports, on `home`: the server and
/// what it printed up to and including `stop:`.
fn start(home: &Path, ws: u16, shell: u16) -> (Server, Vec<String>) {
    let mut child = open(home)
        .args(["start", "--foreground", "--port", &ws.to_string(), "--shell-port", &shell.to_string()])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn menger-open");
    let out = child.stdout.take().unwrap();
    let server = Server(child);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let mut lines = Vec::new();
    while let Ok(l) = rx.recv_timeout(Duration::from_secs(60)) {
        let done = l.trim_start().starts_with("stop:");
        lines.push(l);
        if done {
            return (server, lines);
        }
    }
    panic!("menger-open printed no banner: {lines:?}");
}

/// One request on `port`, written by hand (`HTTP/1.0`, so the answer ends
/// with the connection): the whole answer. `Host` is the port's own unless
/// `headers` names one.
async fn request(port: u16, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> String {
    let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.expect("the listener accepts");
    let mut req = format!("{method} {path} HTTP/1.0\r\n");
    if !headers.iter().any(|(h, _)| h.eq_ignore_ascii_case("host")) {
        req.push_str(&format!("Host: 127.0.0.1:{port}\r\n"));
    }
    for (h, v) in headers {
        req.push_str(&format!("{h}: {v}\r\n"));
    }
    if !body.is_empty() {
        req.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    req.push_str("\r\n");
    req.push_str(body);
    s.write_all(req.as_bytes()).await.unwrap();
    // To its end — or, for a stream (`/mcp`'s answer is one), its head.
    let mut resp = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match tokio::time::timeout(Duration::from_secs(10), s.read(&mut buf)).await {
            Ok(Ok(n)) if n > 0 => resp.extend_from_slice(&buf[..n]),
            _ => break,
        }
        let text = String::from_utf8_lossy(&resp);
        if text.contains("\r\n\r\n") && text.to_ascii_lowercase().contains("content-type: text/event-stream") {
            break;
        }
    }
    String::from_utf8_lossy(&resp).into_owned()
}

async fn get(port: u16, path: &str, headers: &[(&str, &str)]) -> String {
    request(port, "GET", path, headers, "").await
}

/// A WebSocket upgrade on `port` carrying `headers`: the answer's head.
async fn upgrade(port: u16, headers: &[(&str, &str)]) -> String {
    let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.expect("the socket accepts");
    let mut req = format!(
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n"
    );
    for (h, v) in headers {
        req.push_str(&format!("{h}: {v}\r\n"));
    }
    req.push_str("\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = vec![0u8; 4096];
    let n = tokio::time::timeout(Duration::from_secs(10), s.read(&mut buf)).await.expect("an answer").unwrap();
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

fn status(resp: &str) -> u16 {
    resp.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0)
}

fn header<'a>(resp: &'a str, name: &str) -> Option<&'a str> {
    resp.lines().take_while(|l| !l.is_empty()).find_map(|l| l.split_once(':').filter(|(h, _)| h.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim()))
}

/// `method` over the socket with no credential — as synapse with no
/// `_login` calls: its first item.
async fn call(ws: u16, method: &str, params: Value) -> Result<Value, String> {
    let client = WsClientBuilder::default().build(format!("ws://127.0.0.1:{ws}")).await.map_err(|e| e.to_string())?;
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    let mut sub = client.subscribe::<Value, _>("menger.call", p, "menger.call_unsub").await.map_err(|e| e.to_string())?;
    let item = sub.next().await.expect("an item").map_err(|e| e.to_string())?;
    match item["type"].as_str() {
        Some("data") => Ok(item["content"].clone()),
        _ => Err(item.to_string()),
    }
}

/// The local admin's principal: the key the start made in the data directory.
fn local_admin(home: &Path) -> String {
    menger::first_run::local_admin(&home.join(".local/share/menger")).unwrap()
}

/// A browser on this machine opens the URL the banner prints: the app
/// draws, as the local admin, with no sign-in page and no link — nothing
/// set, so nothing to expire: a reload an hour later is the same request.
/// The banner says who reaches it, and how an agent adds it by URL.
#[tokio::test]
async fn a_browser_opens_the_app_as_the_local_admin_with_no_sign_in() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let (_server, lines) = start(home, ws, shell);

    // The banner: the address with no token, who reaches it, the agent's line as a URL.
    assert!(lines[0].starts_with("menger ") && lines[0].ends_with("— running"), "{lines:?}");
    assert_eq!(lines[1].trim_start(), format!("open:  http://127.0.0.1:{shell}/"), "{lines:?}");
    assert_eq!(lines[2].trim_start(), "who:   anyone on this machine reaches this menger as its admin (it has no login)");
    assert_eq!(lines[3].trim_start(), format!("mcp:   claude mcp add --transport http menger http://127.0.0.1:{shell}/mcp"));
    assert_eq!(lines[4].trim_start(), "data:  ~/.local/share/menger/local.db");
    assert!(!lines.iter().any(|l| l.contains("once=") || l.contains("_login") || l.contains("menger login")), "{lines:?}");
    // The local admin's key, as before: 0600, in the data directory.
    use std::os::unix::fs::PermissionsExt;
    let data = home.join(".local/share/menger");
    assert_eq!(std::fs::metadata(data.join("local.key")).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(data.join("local.db").exists() && !data.join("tickets.db").exists());

    // The address goes to the app, which draws — no sign-in page, no cookie.
    let root = get(shell, "/", &[]).await;
    assert_eq!((status(&root), header(&root, "location")), (302, Some("/app/")), "{root}");
    let nav = [("Sec-Fetch-Site", "none"), ("Sec-Fetch-Mode", "navigate"), ("Sec-Fetch-Dest", "document")];
    for _reload in 0..2 {
        let app = get(shell, "/app/", &nav).await;
        assert_eq!(status(&app), 200, "{app}");
        assert!(header(&app, "location").is_none() && header(&app, "set-cookie").is_none(), "{app}");
    }
    assert_eq!(status(&get(shell, "/login", &nav).await), 404, "there is no sign-in page");
    // A ticket's link goes to the app, not to a sign-in.
    let link = get(shell, "/KILN-1", &nav).await;
    assert_eq!((status(&link), header(&link, "location")), (302, Some("/app/#/ticket/KILN-1")), "{link}");
    // And the page's socket is the local admin's: what the app's own page sends.
    let me = call(ws, "session.whoami", json!({})).await.expect("the socket answers");
    assert_eq!(me["principal"], local_admin(home), "{me}");
}

/// synapse with no `_login` and no key: `tickets health` answers and
/// `session whoami` names the local admin. A key's proof presented is
/// checked as before, and names the key.
#[tokio::test]
async fn synapse_with_no_sign_in_is_the_local_admin() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(home, ws, shell);
    let health = call(ws, "tickets.health", json!({})).await.expect("health answers");
    assert_eq!(health["type"], "health", "{health}");
    let me = call(ws, "session.whoami", json!({})).await.expect("whoami answers");
    assert_eq!(me["principal"], local_admin(home), "{me}");
    assert_eq!(me["name"], "local admin", "{me}");
    // The admin's reach: a write, and what only an admin holds.
    let created = call(ws, "tickets.create", json!({ "epic": "KILN", "title": "no login", "kind": "scope" })).await.expect("a write");
    assert_eq!(created["ticket"]["id"], "KILN-1", "{created}");
    call(ws, "members.list", json!({})).await.expect("an admin's read");
}

/// The person's own connections present no credential, and are many: every
/// tab, synapse, each agent. They are held to the caps of connections in all
/// (256 from one address), not to the anonymous door's (32) — forty at once
/// are all admitted.
#[tokio::test]
async fn forty_connections_with_no_credential_are_all_admitted() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(dir.path(), ws, shell);
    let mut held = Vec::new();
    for n in 0..40 {
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", ws)).await.expect("the socket accepts");
        let req = format!(
            "GET / HTTP/1.1\r\nHost: 127.0.0.1:{ws}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        s.write_all(req.as_bytes()).await.unwrap();
        let mut buf = vec![0u8; 4096];
        let got = tokio::time::timeout(Duration::from_secs(10), s.read(&mut buf)).await.expect("an answer").unwrap();
        let head = String::from_utf8_lossy(&buf[..got]).into_owned();
        assert_eq!(status(&head), 101, "connection {n}: {head}");
        held.push(s);
    }
    assert_eq!(held.len(), 40);
}

/// An MCP client given `http://127.0.0.1:<shell>/mcp`, sending no
/// `Authorization`: it lists `tickets.create`, creates a ticket and reads it back.
#[tokio::test(flavor = "multi_thread")]
async fn an_mcp_client_by_url_needs_no_credential() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(dir.path(), ws, shell);
    let config = StreamableHttpClientTransportConfig::with_uri(format!("http://127.0.0.1:{shell}/mcp"));
    let client = ().serve(StreamableHttpClientTransport::with_client(reqwest13::Client::default(), config)).await.unwrap_or_else(|e| panic!("initialize: {e}"));
    let names: Vec<String> = client.peer().list_all_tools().await.unwrap().into_iter().map(|t| t.name.to_string()).collect();
    for expected in ["tickets.create", "tickets.get", "members.grant"] {
        assert!(names.contains(&expected.to_string()), "{expected} among {names:?}");
    }
    let params = |name: &str, args: Value| CallToolRequestParams::new(name.to_string()).with_arguments(args.as_object().cloned().unwrap());
    let created = client.peer().call_tool(params("tickets.create", json!({ "epic": "MCP", "title": "by URL", "kind": "scope" }))).await.unwrap();
    assert_ne!(created.is_error, Some(true), "{created:?}");
    assert_eq!(created.structured_content.as_ref().and_then(|s| s["items"][0]["ticket"]["id"].as_str()), Some("MCP-1"), "{created:?}");
    let got = client.peer().call_tool(params("tickets.get", json!({ "id": "MCP-1" }))).await.unwrap();
    let text: String = got.content.iter().filter_map(|c| c.as_text().map(|t| t.text.clone())).collect();
    assert!(text.contains("by URL"), "{text}");
    // And the documents that point an agent here say no sign-in is needed.
    let llms = get(shell, "/llms.txt", &[]).await;
    assert!(status(&llms) == 200 && llms.contains("No sign-in is needed here"), "{llms}");
    let card = get(shell, "/mcp/server-card", &[]).await;
    assert!(status(&card) == 200 && card.contains("no sign-in needed here"), "{card}");
}

/// A credential that is no session of this server is refused 401 — at
/// `/mcp` and at the socket's upgrade — never answered as the local admin.
#[tokio::test]
async fn a_bad_credential_is_still_refused() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(dir.path(), ws, shell);
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}"#;
    let mcp = |auth: Option<&'static str>| {
        let mut h = vec![("Content-Type", "application/json"), ("Accept", "application/json, text/event-stream")];
        h.extend(auth.map(|a| ("Authorization", a)));
        async move { request(shell, "POST", "/mcp", &h, init).await }
    };
    assert_eq!(status(&mcp(None).await), 200, "no credential: the local admin");
    let bad = mcp(Some("Bearer not-a-session-of-this-server")).await;
    assert_eq!(status(&bad), 401, "{bad}");
    let socket = upgrade(ws, &[("Authorization", "Bearer not-a-session-of-this-server")]).await;
    assert_eq!(status(&socket), 401, "{socket}");
    assert_eq!(status(&upgrade(ws, &[]).await), 101, "no credential: admitted");
}

/// A flag that needs a login — or a reach beyond this machine — and the
/// default build exits non-zero having bound nothing, saying the one fix.
#[tokio::test]
async fn a_flag_that_needs_login_is_refused_binding_nothing() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let refused: &[&[&str]] = &[
        &["--auth-provider", "key"],
        &["--identity", "memory"],
        &["--dev-login", "plexus-idp", "--dev-password", "x", "--dev-idp-ws", "ws://127.0.0.1:1"],
        &["--allowed-host", "tickets.example"],
        &["--trusted-proxy", "none"],
        &["--allowed-origin", "https://other.example"],
        &["--login-button", "Google=workos:GoogleOAuth"],
        &["--mcp-authorization-server", "https://auth.example"],
        &["--frame-ancestor", "https://app.example"],
        &["--return-origin", "https://other.example"],
        &["--session-hours", "1"],
        &["--bind", "0.0.0.0"],
        &["--bind", "192.0.2.1"],
        &["--public-url", "https://tickets.example"],
    ];
    for flags in refused {
        let (ws, shell) = (free_port(), free_port());
        let out = open(home).args(["start", "--foreground", "--port", &ws.to_string(), "--shell-port", &shell.to_string()]).args(*flags).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{flags:?}: {out:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("cargo install menger --features login") && err.contains("built without"), "{flags:?}: {err}");
        assert!(out.stdout.is_empty(), "{flags:?}: no banner");
        for port in [ws, shell] {
            assert!(std::net::TcpListener::bind(("127.0.0.1", port)).is_ok(), "{flags:?}: {port} was never bound");
        }
    }
    assert!(!home.join(".local/share/menger").exists(), "nothing was made: the refusal comes before the data directory");
    // From the environment too.
    let out = open(home).args(["start", "--foreground"]).env("MENGER_AUTH_PROVIDERS", "key").output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("--auth-provider"), "{out:?}");
}

/// The flags app-test's image starts menger with (the Dockerfile's
/// environment and `deploy/env/app-test.env`), on the default build: it
/// refuses to start — a release that forgot the feature fails its deploy.
#[tokio::test]
async fn the_image_s_flags_on_the_wrong_binary_refuse_to_start() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut env: Vec<(String, String)> = Vec::new();
    let dockerfile = std::fs::read_to_string(root.join("deploy/image/Dockerfile")).unwrap();
    let mut in_env = false;
    for line in dockerfile.lines() {
        let l = line.trim().trim_end_matches('\\').trim();
        in_env = (in_env || l.starts_with("ENV ")) && !l.is_empty() && !l.starts_with('#');
        if in_env {
            if let Some((k, v)) = l.trim_start_matches("ENV ").split_once('=') {
                env.push((k.trim().into(), v.trim().into()));
            }
            in_env = line.trim_end().ends_with('\\');
        }
    }
    for line in std::fs::read_to_string(root.join("deploy/env/app-test.env")).unwrap().lines() {
        if let Some((k, v)) = line.split_once('=').filter(|_| !line.starts_with('#')) {
            env.push((k.trim().into(), v.trim().into()));
        }
    }
    assert!(env.iter().any(|(k, _)| k == "MENGER_BIND") && env.iter().any(|(k, _)| k == "MENGER_AUTH_PROVIDERS"), "{env:?}");
    let (ws, shell) = (free_port(), free_port());
    let data = dir.path().join("data");
    let out = open(dir.path())
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .env("MENGER_WS_PORT", ws.to_string())
        .args(["start", "--foreground", "--port", &ws.to_string(), "--shell-port", &shell.to_string(), "--db-path"])
        .arg(data.join("t.db"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("--auth-provider") && err.contains("--features login"), "{err}");
    assert!(!data.exists(), "nothing opened");
    for port in [ws, shell] {
        assert!(std::net::TcpListener::bind(("127.0.0.1", port)).is_ok(), "{port} was never bound");
    }
}

/// None of those flags in the default build's `--help` or `--help-all`;
/// the build with login keeps every one. `--version` says which it is.
#[test]
fn the_help_shows_no_login_flag_and_the_version_says_no_login() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let flags = [
        "--auth-provider", "--identity", "--dev-login", "--dev-user", "--login-button", "--login-email", "--login-password",
        "--allowed-host", "--trusted-proxy", "--allowed-origin", "--public-url", "--bind", "--mcp-authorization-server",
        "--frame-ancestor", "--return-origin", "--session-hours", "--workos-api-key-file",
    ];
    for help in ["--help", "--help-all"] {
        let out = open(dir.path()).arg(help).output().unwrap();
        assert!(out.status.success());
        let text = String::from_utf8(out.stdout).unwrap();
        for f in flags {
            assert!(!text.contains(&format!("{f} ")) && !text.contains(&format!("{f}=")) && !text.contains(&format!("{f}\n")), "{help} shows {f}:\n{text}");
        }
        assert!(text.contains("no login") && text.contains("cargo install menger --features login"), "{help}:\n{text}");
    }
    let all = String::from_utf8(with_login(dir.path()).arg("--help-all").output().unwrap().stdout).unwrap();
    for f in flags {
        assert!(all.contains(f), "the build with login shows {f}");
    }
    assert!(!all.contains("no login"), "{all}");
    let version = |cmd: &mut Command| String::from_utf8(cmd.arg("--version").output().unwrap().stdout).unwrap();
    assert_eq!(version(&mut open(dir.path())).trim(), format!("menger {} (no login: this machine only)", env!("CARGO_PKG_VERSION")));
    assert_eq!(version(&mut with_login(dir.path())).trim(), format!("menger {}", env!("CARGO_PKG_VERSION")), "unchanged with login");
}

/// A page at another origin opens the socket, fetches `/mcp`, places
/// `/media/<hash>` in an `<img>`: each refused 403. A link on that page to
/// the app's own URL still opens it.
#[tokio::test]
async fn a_page_on_another_site_is_refused() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(dir.path(), ws, shell);
    // The socket: a browser always sends Origin on an upgrade.
    assert_eq!(status(&upgrade(ws, &[("Origin", "https://evil.example")]).await), 403);
    assert_eq!(status(&upgrade(ws, &[("Origin", &format!("http://127.0.0.1:{shell}"))]).await), 101, "the app's own page");
    // `/mcp` fetched from another site, with its Origin, or as a no-cors request without one.
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}"#;
    let json = [("Content-Type", "application/json"), ("Accept", "application/json, text/event-stream")];
    let with = |extra: &[(&'static str, &'static str)]| json.iter().copied().chain(extra.iter().copied()).collect::<Vec<_>>();
    for extra in [
        &[("Origin", "https://evil.example"), ("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Mode", "cors")][..],
        &[("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Mode", "no-cors")][..],
        &[("Origin", "http://127.0.0.1:1"), ("Sec-Fetch-Site", "same-site"), ("Sec-Fetch-Mode", "cors")][..],
    ] {
        let r = request(shell, "POST", "/mcp", &with(extra), init).await;
        assert_eq!(status(&r), 403, "{extra:?}: {r}");
    }
    // `/media/<hash>` in another site's `<img>`: no Origin, cross-site.
    let img = [("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Mode", "no-cors"), ("Sec-Fetch-Dest", "image")];
    let hash = "0".repeat(64);
    assert_eq!(status(&get(shell, &format!("/media/{hash}"), &img).await), 403);
    assert_eq!(status(&get(shell, &format!("/media/{hash}"), &[]).await), 404, "this machine's own request: asked, and none such");
    // The app's pages and the documents, from another site's script.
    for path in ["/app/", "/llms.txt", "/studio/", "/"] {
        let r = get(shell, path, &[("Origin", "https://evil.example"), ("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Mode", "cors")]).await;
        assert_eq!(status(&r), 403, "{path}: {r}");
    }
    // A link on that page to the app opens it: a top-level navigation.
    let nav = get(shell, "/app/", &[("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Mode", "navigate"), ("Sec-Fetch-Dest", "document")]).await;
    assert_eq!(status(&nav), 200, "{nav}");
    // A navigation that is not a GET is not a link.
    let post = request(shell, "POST", "/mcp", &with(&[("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Mode", "navigate")]), init).await;
    assert_eq!(status(&post), 403, "{post}");
    // A foreign Host is still refused first, 421 (DNS rebinding).
    assert_eq!(status(&get(shell, "/app/", &[("Host", "evil.example")]).await), 421);
}

/// A request a proxy forwarded — `X-Forwarded-For`, `Forwarded`,
/// `X-Forwarded-Host`, `X-Real-IP` — is refused 403 on every route of the
/// shell: this menger serves this machine alone.
#[tokio::test]
async fn a_proxy_in_front_is_refused() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(dir.path(), ws, shell);
    let hash = "0".repeat(64);
    let media = format!("/media/{hash}");
    for (h, v) in [("X-Forwarded-For", "203.0.113.9"), ("Forwarded", "for=203.0.113.9"), ("X-Forwarded-Host", "tickets.example"), ("X-Real-IP", "203.0.113.9")] {
        for path in ["/", "/app/", "/studio/", "/llms.txt", "/mcp/server-card", media.as_str(), "/frame", "/app/fonts/x.woff2", "/KILN-1", "/nowhere"] {
            let r = get(shell, path, &[(h, v)]).await;
            assert_eq!(status(&r), 403, "{h} on {path}: {r}");
        }
        let r = request(shell, "POST", "/mcp", &[(h, v), ("Content-Type", "application/json"), ("Accept", "application/json, text/event-stream")], "{}").await;
        assert_eq!(status(&r), 403, "{h} on /mcp: {r}");
    }
}

/// `menger login` says there is nothing to sign in to, and prints the
/// address; `menger mcp` still works — the bridge on stdio, as the local admin.
#[tokio::test]
async fn menger_login_prints_the_address_and_menger_mcp_still_works() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let (_server, _) = start(home, ws, shell);
    let out = open(home).arg("login").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(said.contains("nothing to sign in to") && said.contains(&format!("http://127.0.0.1:{shell}/")) && !said.contains("once="), "{said}");

    let mut child = open(home).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().unwrap();
    let (mut to, out) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    let _bridge = Server(child);
    let (tx, from) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let mut ask = |id: u64, method: &str, params: Value| -> Value {
        use std::io::Write;
        writeln!(to, "{}", json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })).unwrap();
        to.flush().unwrap();
        loop {
            let line = from.recv_timeout(Duration::from_secs(30)).unwrap_or_else(|e| panic!("{method}: no answer ({e})"));
            let m: Value = serde_json::from_str(&line).unwrap();
            if m["id"] == id {
                return m["result"].clone();
            }
        }
    };
    let hello = ask(1, "initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "open", "version": "0" } }));
    assert_eq!(hello["serverInfo"]["name"], "menger", "{hello}");
    let created = ask(2, "tools/call", json!({ "name": "tickets.create", "arguments": { "epic": "KILN", "title": "over the bridge", "kind": "scope" } }));
    assert_eq!(created["structuredContent"]["items"][0]["ticket"]["id"], "KILN-1", "{created}");
}

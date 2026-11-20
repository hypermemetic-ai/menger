//! DIST-14: `menger` with no flags just works — on a fresh HOME and free
//! ports it prints a one-time link, the link signs a browser in once (as
//! the local admin, who reaches the service), a second use is refused, and
//! `menger login` prints a fresh one. Never open mode: a server with a
//! provider serves no `once` link, and beyond loopback with none it refuses
//! to start, naming the flag. And prod is untouched: deploy/ names its
//! database and ports.

#[path = "support/ports.rs"]
mod ports;
use jsonrpsee::core::client::SubscriptionClientT;
use jsonrpsee::core::params::ObjectParams;
use jsonrpsee::ws_client::WsClientBuilder;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const ENV: &[&str] = &[
    "MENGER_DB_PATH",
    "MENGER_DATA_DIR",
    "MENGER_AUTH_PROVIDERS",
    "MENGER_ADMINS",
    "MENGER_IDENTITY",
    "MENGER_BIND",
    "MENGER_PUBLIC_URL",
    "MENGER_ENV",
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

fn menger(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_menger"));
    cmd.env("HOME", home).env("PLEXUS_NO_REGISTRY", "1").stdin(Stdio::null());
    for v in ENV {
        cmd.env_remove(v);
    }
    cmd
}

/// The binary with no flags but its ports, on `home`: the server and what
/// it printed up to and including `stop:`.
fn start(home: &Path, ws: u16, shell: u16, extra: &[&str]) -> (Server, Vec<String>) {
    let mut child = menger(home)
        .args(["start", "--foreground", "--port", &ws.to_string(), "--shell-port", &shell.to_string()])
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn menger");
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
    panic!("menger printed no banner: {lines:?}");
}

/// `GET path` on the shell, with `cookie`: the whole answer.
async fn get(port: u16, path: &str, cookie: Option<&str>) -> String {
    let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.expect("the shell accepts");
    let c = cookie.map(|c| format!("Cookie: {c}\r\n")).unwrap_or_default();
    s.write_all(format!("GET {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n{c}\r\n").as_bytes()).await.unwrap();
    let mut resp = Vec::new();
    s.read_to_end(&mut resp).await.unwrap();
    String::from_utf8_lossy(&resp).into_owned()
}

/// An answer's status code.
fn status(resp: &str) -> u16 {
    resp.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0)
}

fn path_of(link: &str) -> &str {
    &link[link.find("/login").expect("a /login link")..]
}

/// The session cookie an answer sets, as `name=value`.
fn session_cookie(resp: &str) -> Option<String> {
    resp.lines()
        .filter_map(|l| l.strip_prefix("set-cookie: ").or_else(|| l.strip_prefix("Set-Cookie: ")))
        .find(|c| c.starts_with("menger_session"))
        .map(|c| c.split(';').next().unwrap().to_string())
}

/// `tickets.health` over the socket carrying `cookie`, as the app's does.
async fn health(ws: u16, cookie: &str) -> Result<Value, String> {
    let mut h = jsonrpsee::ws_client::HeaderMap::new();
    h.insert("cookie", cookie.parse().unwrap());
    let client = WsClientBuilder::default().set_headers(h).build(format!("ws://127.0.0.1:{ws}")).await.map_err(|e| e.to_string())?;
    let mut p = ObjectParams::new();
    p.insert("method", "tickets.health").unwrap();
    p.insert("params", serde_json::json!({})).unwrap();
    let mut sub = client.subscribe::<Value, _>("menger.call", p, "menger.call_unsub").await.map_err(|e| e.to_string())?;
    let item = sub.next().await.expect("an item").map_err(|e| e.to_string())?;
    match item["type"].as_str() {
        Some("data") => Ok(item["content"].clone()),
        _ => Err(item.to_string()),
    }
}

#[tokio::test]
async fn a_first_run_prints_a_link_that_signs_in_once_and_menger_login_prints_another() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let (_server, lines) = start(home, ws, shell, &[]);

    // What it prints, in this order.
    assert!(lines[0].starts_with("menger ") && lines[0].ends_with("— running"), "{lines:?}");
    let open = lines[1].trim_start();
    assert!(open.starts_with(&format!("open:  http://127.0.0.1:{shell}/login?once=")), "{lines:?}");
    assert!(open.contains("`menger login` for another"), "{open}");
    // DIST-17: under open, how an agent signs in.
    assert_eq!(lines[2].trim_start(), format!("agents: synapse -P {ws} _login menger --key menger-local --as menger-local"));
    // DIST-21: then how an agent adds its MCP — this binary by its path (it
    // is not on PATH here), the default data directory not named.
    assert_eq!(lines[3].trim_start(), format!("mcp:   claude mcp add --scope user menger -- {} mcp", this_binary()));
    assert_eq!(lines[4].trim_start(), "data:  ~/.local/share/menger/local.db");
    assert_eq!(lines[5].trim_start(), "stop:  Ctrl-C");
    let link = open.split_whitespace().nth(1).unwrap().to_string();

    // Its own data directory, the key 0600, never prod's tickets.db.
    let data = home.join(".local/share/menger");
    assert!(data.join("local.db").exists() && !data.join("tickets.db").exists());
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(data.join("local.key")).unwrap().permissions().mode() & 0o777, 0o600);

    // Nobody is signed in before the link: the page says how to get one.
    let page = get(shell, "/login", None).await;
    assert!(page.contains("menger login"), "{page}");
    assert!(status(&get(shell, "/login/me", None).await) == 401);

    // The link signs the browser in, once.
    let first = get(shell, path_of(&link), None).await;
    assert!(status(&first) == 303, "{first}");
    let cookie = session_cookie(&first).expect("a session cookie");
    let me = get(shell, "/login/me", Some(&cookie)).await;
    assert!(status(&me) == 200 && me.contains("\"principal\":\"key:"), "{me}");
    // As the local admin, who reaches the service.
    let h = health(ws, &cookie).await.expect("the session reaches the service");
    assert_eq!(h["type"], "health", "{h}");
    // A second use is refused, and says how to get another.
    let again = get(shell, path_of(&link), None).await;
    assert!(status(&again) == 403, "{again}");
    assert!(session_cookie(&again).is_none());
    assert!(again.contains("already used or has expired") && again.contains("menger login"), "{again}");

    // `menger login` prints a fresh one, which works.
    let out = menger(home).arg("login").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let fresh = String::from_utf8(out.stdout).unwrap();
    let fresh = fresh.lines().next().unwrap();
    assert!(fresh.starts_with(&format!("http://127.0.0.1:{shell}/login?once=")) && fresh != link, "{fresh}");
    let second = get(shell, path_of(fresh), None).await;
    assert!(status(&second) == 303 && session_cookie(&second).is_some(), "{second}");
}

/// FRAME-21: the no-flags start keeps its sessions in its data directory —
/// `local.sessions.jsonl` beside `local.db`, the service's own (0600) — and the
/// cookie the link set is not in it.
#[tokio::test]
async fn a_first_run_keeps_its_sessions_in_its_data_dir() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let (_server, lines) = start(home, ws, shell, &[]);
    let link = lines[1].trim_start().split_whitespace().nth(1).unwrap().to_string();
    let first = get(shell, path_of(&link), None).await;
    let cookie = session_cookie(&first).expect("a session cookie");
    let file = home.join(".local/share/menger/local.sessions.jsonl");
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    assert_eq!(meta.permissions().mode() & 0o777, 0o600, "the service's own file");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.is_empty(), "the sign-in is kept");
    assert!(!text.contains(cookie.split_once('=').unwrap().1), "the cookie itself is never at rest");
}

/// DIST-17: a local start links its key for synapse, says how to sign in,
/// `menger login --agent` says it again, an existing file is never
/// overwritten, and a provider's server links nothing and prints no line.
#[tokio::test]
async fn a_local_start_hands_its_key_to_synapse_and_never_overwrites() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let line = format!("synapse -P {ws} _login menger --key menger-local --as menger-local");
    let link = home.join(".plexus/keys/menger-local.key");
    {
        let (_server, lines) = start(home, ws, shell, &[]);
        assert!(lines.iter().any(|l| l.trim_start() == format!("agents: {line}")), "{lines:?}");
        let key = home.join(".local/share/menger/local.key");
        assert_eq!(std::fs::read_link(&link).unwrap().canonicalize().unwrap(), key.canonicalize().unwrap(), "a link to the key, not a copy");
        assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
        let out = menger(home).args(["login", "--agent"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), line);
    }
    // A second start changes nothing and says the same.
    let (ws2, shell2) = (free_port(), free_port());
    let target = std::fs::read_link(&link).unwrap();
    {
        let (_server, lines) = start(home, ws2, shell2, &[]);
        assert!(lines.iter().any(|l| l.contains(&format!("synapse -P {ws2} _login menger"))), "{lines:?}");
        assert_eq!(std::fs::read_link(&link).unwrap(), target);
    }
    // Something else already there: left alone, said, no line.
    std::fs::remove_file(&link).unwrap();
    std::fs::write(&link, "someone else's").unwrap();
    {
        let (_server, lines) = start(home, free_port(), free_port(), &[]);
        assert_eq!(std::fs::read_to_string(&link).unwrap(), "someone else's");
        assert!(lines.iter().any(|l| l.contains("is already there and is not this key")), "{lines:?}");
        assert!(!lines.iter().any(|l| l.contains("agents:")), "{lines:?}");
    }
    // A provider's server: no link, no line.
    let other = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (_server, lines) = start(other.path(), free_port(), free_port(), &["--auth-provider", "key", "--admin", &format!("key:{}", "ab".repeat(32))]);
    assert!(!lines.iter().any(|l| l.contains("agents:")), "{lines:?}");
    assert!(!other.path().join(".plexus").exists());
}

/// The binary under test as the banner names it: its canonical path.
fn this_binary() -> String {
    std::fs::canonicalize(env!("CARGO_BIN_EXE_menger")).unwrap().display().to_string()
}

/// An MCP client on a child's stdin and stdout: one JSON-RPC message a line.
struct Bridge {
    child: Child,
    to: std::process::ChildStdin,
    from: std::sync::mpsc::Receiver<String>,
    next: u64,
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Bridge {
    fn spawn(mut cmd: Command) -> Bridge {
        let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().expect("spawn menger mcp");
        let (to, out) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let (tx, from) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                let _ = tx.send(line);
            }
        });
        Bridge { child, to, from, next: 0 }
    }

    fn send(&mut self, message: Value) {
        use std::io::Write;
        writeln!(self.to, "{message}").unwrap();
        self.to.flush().unwrap();
    }

    /// A request, and its answer's `result` — every line on stdout being a
    /// JSON-RPC message (nothing else is ever written there).
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.send(serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let line = self.from.recv_timeout(Duration::from_secs(30)).unwrap_or_else(|e| panic!("{method}: no answer ({e})"));
            let message: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("stdout holds only the protocol, not {line:?}: {e}"));
            if message["id"] == id {
                assert!(message.get("error").is_none(), "{method}: {message}");
                return message["result"].clone();
            }
        }
    }
}

/// DIST-21: `menger start` is the server; its banner says how to add
/// menger to an agent; and the command it names, `menger mcp`, is an MCP
/// server on stdio that reaches the service as the local admin with no
/// sign-in — and goes on reaching it after the server restarts on another
/// port.
#[tokio::test(flavor = "multi_thread")]
async fn menger_start_names_the_bridge_and_the_bridge_reaches_the_service_signed_in() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    // Flags after the word, as a person types them.
    let mut child = menger(home).args(["start", "--foreground", "--port", &ws.to_string(), "--shell-port", &shell.to_string()]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let server = Server(child);
    let mut lines = Vec::new();
    loop {
        let mut l = String::new();
        assert!(out.read_line(&mut l).unwrap() > 0, "the banner ended early: {lines:?}");
        let done = l.trim_start().starts_with("stop:");
        lines.push(l.trim_end().to_string());
        if done {
            break;
        }
    }
    let line = format!("claude mcp add --scope user menger -- {} mcp", this_binary());
    assert_eq!(lines[3].trim_start(), format!("mcp:   {line}"), "{lines:?}");
    assert!(lines[1].contains(&format!("http://127.0.0.1:{shell}/login?once=")), "the flags after `start` are taken: {lines:?}");
    // No terminal: no prompt, and `menger mcp --print` says the line alone.
    assert!(!lines.iter().any(|l| l.contains("keys:")), "{lines:?}");
    let printed = menger(home).args(["mcp", "--print"]).output().unwrap();
    assert_eq!(String::from_utf8(printed.stdout).unwrap().trim(), line);

    // The command the line names, driven as an agent drives it.
    let mut cmd = menger(home);
    cmd.arg("mcp");
    let mut mcp = Bridge::spawn(cmd);
    let hello = mcp.request("initialize", serde_json::json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "first_run", "version": "0" } }));
    assert_eq!(hello["serverInfo"]["name"], "menger", "{hello}");
    mcp.send(serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let tools = mcp.request("tools/list", serde_json::json!({}));
    let names: Vec<&str> = tools["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    // The admin's view, not the door's: writes, and what only an admin holds.
    for expected in ["tickets.create", "tickets.get", "members.grant"] {
        assert!(names.contains(&expected), "{expected} among {names:?}");
    }
    let created = mcp.request("tools/call", serde_json::json!({ "name": "tickets.create", "arguments": { "epic": "KILN", "title": "over the bridge", "kind": "scope" } }));
    assert_ne!(created["isError"], true, "{created}");
    assert_eq!(created["structuredContent"]["items"][0]["ticket"]["id"], "KILN-1", "{created}");

    // The server restarts on other ports: the same bridge reads where it is
    // now and signs in again, with nothing from the agent.
    drop(server);
    let (ws2, shell2) = (free_port(), free_port());
    let (_server, _) = start(home, ws2, shell2, &[]);
    let got = mcp.request("tools/call", serde_json::json!({ "name": "tickets.get", "arguments": { "id": "KILN-1" } }));
    assert_ne!(got["isError"], true, "{got}");
    assert!(got.to_string().contains("over the bridge"), "{got}");
}

/// DIST-21: the line is for a start the bridge can reach — none beside a
/// provider (the key is not that server's), none with `--no-mcp`.
#[tokio::test]
async fn the_mcp_line_is_a_local_start_s_alone() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (_server, lines) = start(dir.path(), free_port(), free_port(), &["--no-mcp"]);
    assert!(!lines.iter().any(|l| l.contains("mcp:")), "{lines:?}");
    let other = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (_server, lines) = start(other.path(), free_port(), free_port(), &["--auth-provider", "key", "--admin", &format!("key:{}", "ab".repeat(32))]);
    assert!(!lines.iter().any(|l| l.contains("mcp:")), "{lines:?}");
    // And the bridge finds no local menger there (a provider's server says
    // nothing in the data directory), rather than serving the door.
    let out = menger(other.path()).arg("mcp").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("isn't running"), "{out:?}");
    assert!(out.stdout.is_empty(), "stdout is the protocol's alone");
}

#[tokio::test]
async fn menger_mcp_with_nothing_running_says_how_to_start_it() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let out = menger(dir.path()).arg("mcp").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("isn't running") && err.contains("`menger start`"), "{err}");
    assert!(out.stdout.is_empty(), "stdout is the protocol's alone");
}

#[tokio::test]
async fn menger_login_with_nothing_running_says_how_to_start_it() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let out = menger(dir.path()).arg("login").output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("isn't running") && err.contains("Start it with `menger start`"), "{err}");
}

#[tokio::test]
async fn with_a_provider_no_once_link_is_served_and_beyond_loopback_with_none_it_refuses() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let (ws, shell) = (free_port(), free_port());
    let (_server, lines) = start(home, ws, shell, &["--auth-provider", "key", "--admin", &format!("key:{}", "ab".repeat(32))]);
    assert!(!lines[1].contains("once="), "a provider's server prints its address: {lines:?}");
    assert!(lines[1].trim_start().starts_with(&format!("open:  http://127.0.0.1:{shell}/")), "{lines:?}");
    // A token minted where the links would be names nothing here.
    let data = home.join(".local/share/menger");
    assert!(!data.join("local.key").exists(), "no local admin beside a provider");
    let link = menger_login_token(&data);
    let resp = get(shell, &format!("/login?once={link}"), None).await;
    assert!(session_cookie(&resp).is_none(), "{resp}");
    assert!(status(&resp) == 200, "{resp}");

    // Beyond loopback with no provider: refused, naming the flag.
    for extra in [&["--bind", "0.0.0.0"][..], &["--public-url", "https://tickets.example"][..]] {
        let out = menger(home).args(["start", "--foreground", "--port", &free_port().to_string(), "--shell-port", &free_port().to_string()]).args(extra).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{extra:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(extra[0]) && err.contains("--auth-provider"), "{err}");
        assert!(!["ACCESS-", "DIST-"].iter().any(|id| err.contains(id)), "no ticket ids: {err}");
    }
}

/// A token in the shape the links take, written where they are kept.
fn menger_login_token(data: &Path) -> String {
    let once = menger::first_run::OnceLinks::new(data, "key:x".into());
    once.mint().unwrap()
}

/// Prod is untouched: every environment names its database (never the
/// default) and its ports, and the launcher passes the ports — so a change
/// of the default database or a port that falls back never moves prod.
#[test]
fn deploy_names_its_database_and_ports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for env in ["deploy/env/prod.env", "deploy/env/test.env", "deploy/image/Dockerfile"] {
        let text = std::fs::read_to_string(root.join(env)).unwrap();
        let has = |k: &str| text.lines().any(|l| l.trim_start().starts_with(&format!("{k}=")));
        assert!(has("MENGER_DB_PATH") && has("MENGER_WS_PORT") && has("MENGER_SHELL_PORT"), "{env} names its database and ports");
        assert!(!text.contains("local.db"), "{env}");
    }
    let launch = std::fs::read_to_string(root.join("deploy/launch/run-menger")).unwrap();
    assert!(launch.contains("--port \"$MENGER_WS_PORT\"") && launch.contains("--shell-port \"$MENGER_SHELL_PORT\""), "{launch}");
    // DIST-29: and runs the server in the foreground, by `start`.
    assert!(launch.contains("set -- start --foreground "), "{launch}");
}

/// STUDIO-3's review: the ui service's author key is never a --ui-signer —
/// a start naming it as one is refused, naming both flags; a key file open
/// to its group or others is refused, naming its mode; a missing one is made
/// 0600 and the start goes on.
#[test]
fn the_author_key_is_never_a_signer() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dir.path();
    let key = home.join("ui-author.key");
    let seed = [0x42u8; 32];
    std::fs::write(&key, seed.iter().map(|b| format!("{b:02x}")).collect::<String>()).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
    let public: String = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key().as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    let run = |extra: &[&str]| {
        menger(home)
            .args(["start", "--foreground", "--port", &free_port().to_string(), "--shell-port", &free_port().to_string(), "--auth-provider", "key", "--admin", &format!("key:{}", "ab".repeat(32))])
            .args(extra)
            .output()
            .unwrap()
    };
    let out = run(&["--ui-author-key", key.to_str().unwrap(), "--ui-signer", &public]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("--ui-author-key") && err.contains("--ui-signer"), "{err}");

    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
    let out = run(&["--ui-author-key", key.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("644") && err.contains("0600"), "{err}");

    let made = home.join("made.key");
    let (_server, lines) = start(home, free_port(), free_port(), &["--auth-provider", "key", "--admin", &format!("key:{}", "ab".repeat(32)), "--ui-author-key", made.to_str().unwrap()]);
    assert!(!lines.is_empty(), "it started");
    assert_eq!(std::fs::metadata(&made).unwrap().permissions().mode() & 0o777, 0o600, "made 0600");
}

//! DIST-29: **`menger start` runs in the background by default, and bare
//! `menger` is the help** — tested on
//! both builds: the default (`menger-open`, the tests' own binary of the
//! build without login) and the build with login (`CARGO_BIN_EXE_menger`).
//!
//! - bare `menger` prints `--help` and starts nothing; flags with no command
//!   start nothing, name the line with `start` and exit 2;
//! - a start returns once the server listens, exit 0, with the banner
//!   (`log:`, `stop:  menger stop`); the server outlives the command in a
//!   session of its own; with a pipe on stdout and stderr the pipe closes
//!   when the command returns;
//! - a refusal and a port that is taken say why, exit non-zero and leave no
//!   process (and, for a refusal, no `local.json`);
//! - a second start starts nothing and prints the first's address; a file
//!   left by a killed server stops nothing;
//! - `menger stop` ends it (SIGTERM, cleanly: the ports free, no lock held, a
//!   later start starts), says when none runs, and never signals a pid that
//!   is now another program's; `menger status` says either way;
//! - `--foreground` and `MENGER_FOREGROUND` keep today's server, ended by
//!   SIGTERM; the detached server's log is `menger.log`, 0600.
//!
//! Every test holds a [`Reaper`]: whatever happens, every process whose
//! command line names its temp directory is killed when it ends.

#[path = "support/ports.rs"]
mod ports;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Everything the environment could set that names a flag — cleared.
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
    "MENGER_FOREGROUND",
    "XDG_DATA_HOME",
    "RUST_LOG",
];

const OPEN: &str = env!("CARGO_BIN_EXE_menger-open");
const LOGIN: &str = env!("CARGO_BIN_EXE_menger");

/// The pids whose command line names `needle`.
fn processes_naming(needle: &str) -> Vec<u32> {
    let mut found = Vec::new();
    for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        if pid == std::process::id() {
            continue;
        }
        let Ok(cmd) = std::fs::read(e.path().join("cmdline")) else { continue };
        let state = std::fs::read_to_string(e.path().join("stat")).ok().and_then(|s| s.rsplit(')').next().map(|r| r.trim_start().chars().next() == Some('Z')));
        if state == Some(true) {
            continue;
        }
        if String::from_utf8_lossy(&cmd).contains(needle) {
            found.push(pid);
        }
    }
    found
}

fn sigkill(pid: u32) {
    let _ = Command::new("kill").args(["-KILL", &pid.to_string()]).stderr(Stdio::null()).status();
}

/// A test's temp directory (its HOME and data), and the guard that kills
/// every process naming it, when the test ends however it ends.
struct Reaper {
    dir: tempfile::TempDir,
}

impl Reaper {
    fn new() -> Reaper {
        Reaper { dir: tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap() }
    }
    fn home(&self) -> &Path {
        self.dir.path()
    }
    fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }
    /// The servers on this test's directory.
    fn servers(&self) -> Vec<u32> {
        processes_naming(&self.dir.path().display().to_string())
    }
}

impl Drop for Reaper {
    fn drop(&mut self) {
        for pid in self.servers() {
            sigkill(pid);
        }
        let t0 = Instant::now();
        while !self.servers().is_empty() && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn command(bin: &str, home: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env("HOME", home).env("PLEXUS_NO_REGISTRY", "1").stdin(Stdio::null());
    for v in ENV {
        cmd.env_remove(v);
    }
    cmd
}

/// `bin start` on `r`'s data directory and the ports, with `extra`.
fn menger(bin: &str, r: &Reaper, ws: u16, shell: u16, extra: &[&str]) -> Command {
    let mut cmd = command(bin, r.home());
    cmd.arg("start").arg("--data-dir").arg(r.data()).args(["--port", &ws.to_string(), "--shell-port", &shell.to_string()]).args(extra);
    cmd
}

/// `cmd` run with a pipe on stdout and on stderr, to the end of both — as an
/// agent's shell tool reads it: what it said, or a panic when it does not
/// return (and close its pipes) within `within`.
fn run_piped(mut cmd: impl std::borrow::BorrowMut<Command>, within: Duration) -> Output {
    let child = cmd.borrow_mut().stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("spawn");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    rx.recv_timeout(within).unwrap_or_else(|_| panic!("the command did not return within {within:?}: something holds its pipes")).unwrap()
}

fn run(cmd: impl std::borrow::BorrowMut<Command>) -> Output {
    run_piped(cmd, Duration::from_secs(120))
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// `GET path` on `port`, the status code.
fn get(port: u16, path: &str) -> u16 {
    use std::io::{Read, Write};
    let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) else { return 0 };
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = write!(s, "GET {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    let mut resp = String::new();
    let _ = s.read_to_string(&mut resp);
    resp.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0)
}

fn answers(port: u16) -> bool {
    std::net::TcpStream::connect(("127.0.0.1", port)).is_ok()
}

fn local_json(data: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(data.join("local.json")).expect("local.json")).unwrap()
}

fn pid_alive(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.rsplit(')').next().is_some_and(|r| r.trim_start().chars().next() != Some('Z')))
}

/// `/proc/<pid>/stat`'s field `n` (1-based).
fn stat_field(pid: u32, n: usize) -> String {
    let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    s.rsplit(')').next().unwrap().split_whitespace().nth(n - 3).unwrap().to_string()
}

fn wait_until(what: &str, within: Duration, mut f: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !f() {
        assert!(t0.elapsed() < within, "{what}: not within {within:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The line of `out` that begins (trimmed) with `word`.
fn line<'a>(out: &'a str, word: &str) -> &'a str {
    out.lines().map(str::trim_start).find(|l| l.starts_with(word)).unwrap_or_else(|| panic!("no `{word}` line in:\n{out}"))
}

/// A person starts menger (the default build): it returns with exit 0 and
/// the banner, the app answers, and the server runs on in a session of its
/// own — its input the null device, its output the log (0600), never the
/// terminal. `menger status` prints the same banner; it ends with `menger
/// stop`.
#[test]
fn a_start_returns_once_the_server_listens_and_the_server_runs_on() {
    let r = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    let t0 = Instant::now();
    let out = run(menger(OPEN, &r, ws, shell, &[]));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(t0.elapsed() < Duration::from_secs(60), "returns within seconds: {:?}", t0.elapsed());
    let said = text(&out.stdout);
    assert!(said.lines().next().unwrap().starts_with("menger ") && said.lines().next().unwrap().ends_with("— running"), "{said}");
    assert_eq!(line(&said, "open:"), format!("open:  http://127.0.0.1:{shell}/"));
    assert!(line(&said, "who:").contains("anyone on this machine"), "{said}");
    assert_eq!(line(&said, "mcp:"), format!("mcp:   claude mcp add --transport http menger http://127.0.0.1:{shell}/mcp"));
    let data = std::fs::canonicalize(r.data()).unwrap();
    assert_eq!(line(&said, "log:"), "log:   ~/data/menger.log", "under the HOME, as a person reads it");
    let stop = line(&said, "stop:");
    assert!(stop.ends_with(&format!(" stop --data-dir {}", data.display())) && !stop.contains("Ctrl-C"), "{stop}");
    assert!(!said.contains("keys:"), "no prompt: {said}");

    // The app answers, and the server is its own: a new session, no terminal.
    assert_eq!(get(shell, "/app/"), 200);
    let pid = local_json(&r.data())["pid"].as_u64().unwrap() as u32;
    assert!(pid_alive(pid));
    assert_eq!(r.servers(), vec![pid], "one process serves the data directory");
    assert_eq!(stat_field(pid, 6), pid.to_string(), "the leader of a session of its own");
    assert_eq!(stat_field(pid, 7), "0", "no controlling terminal");
    assert_eq!(std::fs::read_link(format!("/proc/{pid}/fd/0")).unwrap(), Path::new("/dev/null"));
    assert_eq!(std::fs::read_link(format!("/proc/{pid}/fd/1")).unwrap(), data.join("menger.log"));
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(r.data().join("menger.log")).unwrap().permissions().mode() & 0o777, 0o600);
    let log = std::fs::read_to_string(r.data().join("menger.log")).unwrap();
    assert!(log.contains(&format!("listening (pid {pid})")), "{log}");

    // `menger status`: the banner, exit 0.
    let st = run(command(OPEN, r.home()).arg("status").arg("--data-dir").arg(r.data()));
    assert_eq!(st.status.code(), Some(0), "{st:?}");
    assert_eq!(line(&text(&st.stdout), "open:"), format!("open:  http://127.0.0.1:{shell}/"));

    // `menger stop`: gone, its ports free, `local.json` with it.
    let s = run(command(OPEN, r.home()).arg("stop").arg("--data-dir").arg(r.data()));
    assert_eq!(s.status.code(), Some(0), "{s:?}");
    assert!(text(&s.stdout).contains("stopped"), "{s:?}");
    assert!(!pid_alive(pid) && !answers(ws) && !answers(shell));
    assert!(!r.data().join("local.json").exists(), "the server took its file with it");
    assert!(std::fs::read_to_string(r.data().join("menger.log")).unwrap().contains("stopped on SIGTERM"));
    let st = run(command(OPEN, r.home()).arg("status").arg("--data-dir").arg(r.data()));
    assert_eq!(st.status.code(), Some(1), "{st:?}");
    assert!(text(&st.stdout).contains("isn't running"), "{st:?}");
}

/// The banner's own words when menger is on PATH and on its default data
/// directory: `stop:  menger stop`.
#[test]
fn on_path_and_the_default_data_dir_the_banner_says_menger_stop() {
    let r = Reaper::new();
    let bin = r.home().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(OPEN, bin.join("menger")).unwrap();
    let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    let mut cmd = command("menger", r.home());
    cmd.env("PATH", &path).args(["start", "--port", &ws.to_string(), "--shell-port", &shell.to_string()]);
    let out = run(cmd);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let said = text(&out.stdout);
    assert_eq!(line(&said, "stop:"), "stop:  menger stop");
    assert_eq!(line(&said, "log:"), "log:   ~/.local/share/menger/menger.log");
    assert_eq!(line(&said, "data:"), "data:  ~/.local/share/menger/local.db");
    let mut stop = command("menger", r.home());
    stop.env("PATH", &path).arg("stop");
    assert_eq!(run(stop).status.code(), Some(0));
    assert!(r.servers().is_empty());
}

/// An agent starts menger: no terminal, a pipe on stdout and stderr (as
/// `menger … 2>&1 | cat`) — it returns the same way and the pipes close when
/// it returns, though a descriptor the caller left open (a pipe at 3) is in
/// its hands too: nothing the server holds keeps the caller's read open.
#[test]
fn with_pipes_the_start_returns_and_the_server_holds_none_of_them() {
    use std::os::unix::process::CommandExt;
    let r = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    let mut cmd = menger(OPEN, &r, ws, shell, &[]);
    // A third pipe, not close-on-exec, at descriptor 3 of the command.
    let mut fds = [0i32; 2];
    assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
    let (read_end, write_end) = (fds[0], fds[1]);
    unsafe {
        cmd.pre_exec(move || {
            if libc::dup2(write_end, 3) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let out = run_piped(cmd, Duration::from_secs(120));
    unsafe { libc::close(write_end) };
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(text(&out.stdout).contains(&format!("open:  http://127.0.0.1:{shell}/")), "{out:?}");
    // Every writer of the third pipe is gone: a read sees its end.
    let mut buf = [0u8; 1];
    let n = unsafe { libc::read(read_end, buf.as_mut_ptr().cast(), 1) };
    unsafe { libc::close(read_end) };
    assert_eq!(n, 0, "the server holds the caller's descriptor");
    assert_eq!(get(shell, "/app/"), 200, "and it serves");
}

/// A refusal: the default build started with `--auth-provider key` says why,
/// naming `--features login`, exits 1 as before, binds nothing, and leaves no
/// process, no data directory and no `local.json`.
#[test]
fn a_refusal_is_the_one_of_before_and_starts_nothing() {
    let r = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    let out = run(menger(OPEN, &r, ws, shell, &["--auth-provider", "key"]));
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = text(&out.stderr);
    assert!(err.contains("--auth-provider") && err.contains("cargo install menger --features login"), "{err}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(r.servers().is_empty(), "no process");
    assert!(!r.data().join("local.json").exists() && !r.data().exists(), "nothing made");
    for port in [ws, shell] {
        assert!(std::net::TcpListener::bind(("127.0.0.1", port)).is_ok(), "{port} was never bound");
    }
    // With login: beyond loopback without a provider, the same.
    let out = run(menger(LOGIN, &r, ws, shell, &["--bind", "0.0.0.0"]));
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text(&out.stderr).contains("--bind 0.0.0.0") && text(&out.stderr).contains("--auth-provider"), "{out:?}");
    assert!(r.servers().is_empty() && !r.data().exists());
}

/// A port that is taken: the command says why — the server's own words,
/// shown on the terminal, not only the log's path — exits non-zero, and no
/// server is left. On both builds.
#[test]
fn a_port_that_is_taken_is_said_and_no_server_is_left() {
    for bin in [OPEN, LOGIN] {
        let r = Reaper::new();
        let held = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let taken = held.local_addr().unwrap().port();
        // The app's port taken.
        let out = run(menger(bin, &r, ports::free_port(), taken, &[]));
        assert_eq!(out.status.code(), Some(1), "{bin}: {out:?}");
        let err = text(&out.stderr);
        assert!(err.contains(&format!("can't listen on 127.0.0.1:{taken}")) && err.contains("--shell-port"), "{bin}: {err}");
        assert!(r.servers().is_empty(), "{bin}: no server left");
        // The socket's port taken.
        let out = run(menger(bin, &r, taken, ports::free_port(), &[]));
        assert_ne!(out.status.code(), Some(0), "{bin}: {out:?}");
        assert!(!text(&out.stderr).trim().is_empty(), "{bin}: why is said");
        assert!(r.servers().is_empty(), "{bin}: no server left");
        assert!(out.stdout.is_empty(), "{bin}: no banner: {out:?}");
        drop(held);
    }
}

/// Started twice on one data directory: the second starts nothing, prints
/// the first's address, exits 0 — one process serves it. Then the server is
/// killed (SIGKILL: its `local.json` stays) and a start starts a new one.
#[test]
fn a_second_start_starts_nothing_and_a_stale_file_stops_nothing() {
    let r = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    assert_eq!(run(menger(OPEN, &r, ws, shell, &[])).status.code(), Some(0));
    let first = local_json(&r.data())["pid"].as_u64().unwrap() as u32;
    // Other ports asked: still the first, and nothing started.
    let out = run(menger(OPEN, &r, ports::free_port(), ports::free_port(), &[]));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let said = text(&out.stdout);
    assert!(said.starts_with("menger is already running on") && said.contains(&format!("(pid {first})")), "{said}");
    assert_eq!(line(&said, "open:"), format!("open:  http://127.0.0.1:{shell}/"));
    assert_eq!(r.servers(), vec![first], "one process serves the data directory");

    sigkill(first);
    wait_until("the kill", Duration::from_secs(10), || !pid_alive(first) && !answers(ws));
    assert!(r.data().join("local.json").exists(), "a killed server leaves its file");
    let st = run(command(OPEN, r.home()).arg("status").arg("--data-dir").arg(r.data()));
    assert_eq!(st.status.code(), Some(1), "a crash: none runs there: {st:?}");
    assert!(std::fs::read_to_string(r.data().join("menger.log")).unwrap().contains(&format!("listening (pid {first})")), "the log holds what it said");
    let out = run(menger(OPEN, &r, ws, shell, &[]));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!text(&out.stdout).contains("already running"), "{out:?}");
    let second = local_json(&r.data())["pid"].as_u64().unwrap() as u32;
    assert_ne!(second, first);
    assert_eq!(get(shell, "/app/"), 200);
}

/// `menger stop` with nothing running says so, exit 0; and a `local.json`
/// naming a pid that now belongs to another program — alive, its port
/// answering — signals nothing and says no menger runs there.
#[test]
fn stop_signals_nothing_that_is_not_the_data_dir_s_menger() {
    let r = Reaper::new();
    let out = run(command(OPEN, r.home()).arg("stop").arg("--data-dir").arg(r.data()));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(text(&out.stdout).contains("isn't running") && text(&out.stdout).contains("nothing to stop"), "{out:?}");

    std::fs::create_dir_all(r.data()).unwrap();
    let held = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = held.local_addr().unwrap().port();
    let mut other = Command::new("sleep").arg("60").spawn().unwrap();
    std::fs::write(r.data().join("local.json"), serde_json::json!({ "pid": other.id(), "ws_port": port, "shell_port": port }).to_string()).unwrap();
    for bin in [OPEN, LOGIN] {
        let out = run(command(bin, r.home()).arg("stop").arg("--data-dir").arg(r.data()));
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(text(&out.stdout).contains("isn't running"), "{out:?}");
        assert!(other.try_wait().unwrap().is_none(), "{bin}: the other program was not signalled");
        let st = run(command(bin, r.home()).arg("status").arg("--data-dir").arg(r.data()));
        assert_eq!(st.status.code(), Some(1), "{st:?}");
    }
    let _ = other.kill();
    let _ = other.wait();
}

/// `menger stop` ends the server cleanly: the process gone, its ports free,
/// no lock left on its files, and a later start starts.
#[test]
fn stop_leaves_no_lock_and_a_later_start_starts() {
    let r = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    assert_eq!(run(menger(OPEN, &r, ws, shell, &[])).status.code(), Some(0));
    let pid = local_json(&r.data())["pid"].as_u64().unwrap() as u32;
    assert_eq!(run(command(OPEN, r.home()).arg("stop").arg("--data-dir").arg(r.data())).status.code(), Some(0));
    assert!(!pid_alive(pid) && !answers(ws) && !answers(shell));
    let lock = std::fs::OpenOptions::new().read(true).write(true).open(r.data().join("local.sessions.jsonl.lock")).unwrap();
    assert!(lock.try_lock().is_ok(), "the sessions' lock is free");
    drop(lock);
    let db = rusqlite::Connection::open(r.data().join("local.db")).unwrap();
    db.execute_batch("BEGIN EXCLUSIVE; COMMIT;").expect("no lock held on the database");
    drop(db);
    let out = run(menger(OPEN, &r, ws, shell, &[]));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(get(shell, "/app/"), 200);
}

/// `--foreground` is the server of before: the banner on stdout with `stop:
/// Ctrl-C`, the process the command's own — and SIGTERM ends it, exit 0, its
/// `local.json` gone. `MENGER_FOREGROUND=1` is the same.
#[test]
fn the_foreground_is_the_server_of_before_and_sigterm_ends_it() {
    use std::io::BufRead;
    for (bin, how) in [(OPEN, "--foreground"), (LOGIN, "--foreground"), (OPEN, "MENGER_FOREGROUND")] {
        let r = Reaper::new();
        let (ws, shell) = (ports::free_port(), ports::free_port());
        let mut cmd = menger(bin, &r, ws, shell, &[]);
        if how == "--foreground" {
            cmd.arg("--foreground");
        } else {
            cmd.env("MENGER_FOREGROUND", "1");
        }
        let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut lines = Vec::new();
        for l in out.lines().map_while(Result::ok) {
            let done = l.trim_start().starts_with("stop:");
            lines.push(l);
            if done {
                break;
            }
        }
        assert_eq!(lines.last().map(|l| l.trim_start()), Some("stop:  Ctrl-C"), "{bin} {how}: {lines:?}");
        assert!(!lines.iter().any(|l| l.contains("log:")), "{lines:?}");
        assert_eq!(local_json(&r.data())["pid"].as_u64(), Some(child.id() as u64), "the server is the command itself");
        assert!(!r.data().join("menger.log").exists(), "the foreground logs on stderr");
        let _ = Command::new("kill").args(["-TERM", &child.id().to_string()]).status();
        let (tx, rx) = std::sync::mpsc::channel();
        let pid = child.id();
        std::thread::spawn(move || {
            let _ = tx.send(child.wait());
        });
        let status = rx.recv_timeout(Duration::from_secs(30)).unwrap_or_else(|_| {
            sigkill(pid);
            panic!("{bin} {how}: SIGTERM did not end it")
        });
        assert_eq!(status.unwrap().code(), Some(0), "{bin} {how}: a clean end");
        assert!(!r.data().join("local.json").exists(), "{bin} {how}");
        assert!(!answers(ws) && !answers(shell));
    }
}

/// The build with login in the background: the banner's one-time link is
/// minted by the command, works once, is in no log; `menger status` prints a
/// fresh one; a provider's server (`--auth-provider key`) is found and
/// stopped the same way.
#[test]
fn with_login_the_link_is_the_command_s_and_a_provider_s_server_stops_too() {
    let r = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    let out = run(menger(LOGIN, &r, ws, shell, &[]));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let said = text(&out.stdout);
    let open = line(&said, "open:");
    assert!(open.starts_with(&format!("open:  http://127.0.0.1:{shell}/login?once=")) && open.contains("`menger login` for another"), "{said}");
    assert!(line(&said, "agents:").contains(&format!("synapse -P {ws} _login menger")), "{said}");
    assert!(line(&said, "mcp:").contains("claude mcp add --scope user menger --"), "{said}");
    let token = open.split("once=").nth(1).unwrap().split_whitespace().next().unwrap();
    let log = std::fs::read_to_string(r.data().join("menger.log")).unwrap();
    assert!(!log.contains(token) && !log.contains("once="), "no token in the log: {log}");
    let pid = local_json(&r.data())["pid"].as_u64().unwrap() as u32;
    let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap();
    assert!(!text(&cmdline).contains(token), "no token in argv");
    assert_eq!(get(shell, &format!("/login?once={token}")), 303, "the link signs in");
    let st = run(command(LOGIN, r.home()).arg("status").arg("--data-dir").arg(r.data()));
    assert_eq!(st.status.code(), Some(0));
    let again = line(&text(&st.stdout), "open:").split("once=").nth(1).unwrap().split_whitespace().next().unwrap().to_string();
    assert_ne!(again, token, "a fresh link");
    assert_eq!(run(command(LOGIN, r.home()).arg("stop").arg("--data-dir").arg(r.data())).status.code(), Some(0));
    assert!(r.servers().is_empty());

    let p = Reaper::new();
    let (ws, shell) = (ports::free_port(), ports::free_port());
    let out = run(menger(LOGIN, &p, ws, shell, &["--auth-provider", "key", "--admin", &format!("key:{}", "ab".repeat(32))]));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let said = text(&out.stdout);
    assert_eq!(line(&said, "open:"), format!("open:  http://127.0.0.1:{shell}/"));
    assert!(!said.contains("agents:") && !said.contains("mcp:"), "{said}");
    let login = run(command(LOGIN, p.home()).arg("login").arg("--data-dir").arg(p.data()));
    assert!(!login.status.success() && text(&login.stderr).contains("login provider"), "{login:?}");
    let s = run(command(LOGIN, p.home()).arg("stop").arg("--data-dir").arg(p.data()));
    assert_eq!(s.status.code(), Some(0), "{s:?}");
    assert!(text(&s.stdout).contains("stopped"), "{s:?}");
    assert!(p.servers().is_empty() && !answers(ws) && !answers(shell));
}

/// `--help` names the background, `--foreground`, `stop` and `status`, on
/// both builds.
#[test]
fn the_help_says_how_it_runs_and_stops() {
    let r = Reaper::new();
    for bin in [OPEN, LOGIN] {
        let help = text(&run({
            let mut c = command(bin, r.home());
            c.arg("--help");
            c
        })
        .stdout);
        for word in ["--foreground", "background", "menger stop", "stop ", "status "] {
            assert!(help.contains(word), "{bin} --help says {word}:\n{help}");
        }
    }
}

/// Bare `menger` is `menger --help`: the same output, exit 0, and nothing
/// started — no process, no data directory. On both builds.
#[test]
fn bare_menger_is_the_help_and_starts_nothing() {
    for bin in [OPEN, LOGIN] {
        let r = Reaper::new();
        let bare = run(command(bin, r.home()));
        let help = run({
            let mut c = command(bin, r.home());
            c.arg("--help");
            c
        });
        assert_eq!(bare.status.code(), Some(0), "{bin}: {bare:?}");
        assert_eq!(text(&bare.stdout), text(&help.stdout), "{bin}: bare is --help");
        assert!(text(&bare.stdout).contains("menger start"), "{bin}: the help says how to start it");
        assert!(bare.stderr.is_empty(), "{bin}: {bare:?}");
        assert!(!r.home().join(".local/share/menger").exists(), "{bin}: no data directory");
        assert!(r.servers().is_empty(), "{bin}: no process");
    }
}

/// A launcher written for the binary of before — flags, no command — starts
/// nothing, names the line with `start`, and exits 2. `--foreground` without
/// `start` too. On both builds.
#[test]
fn flags_with_no_command_start_nothing_and_name_menger_start() {
    for bin in [OPEN, LOGIN] {
        let r = Reaper::new();
        let (ws, shell) = (ports::free_port(), ports::free_port());
        let data = r.data().display().to_string();
        for extra in [&[][..], &["--foreground"][..]] {
            let mut cmd = command(bin, r.home());
            cmd.args(["--data-dir", &data, "-p", &ws.to_string(), "--shell-port", &shell.to_string()]).args(extra);
            let out = run(cmd);
            assert_eq!(out.status.code(), Some(2), "{bin} {extra:?}: {out:?}");
            let err = text(&out.stderr);
            let want = format!(" start --data-dir {data} -p {ws} --shell-port {shell}");
            assert!(err.contains("menger start") && err.contains(&want), "{bin} {extra:?}: {err}");
            assert!(out.stdout.is_empty(), "{out:?}");
            assert!(!r.data().exists() && r.servers().is_empty() && !answers(ws) && !answers(shell), "{bin}: nothing started");
        }
    }
}

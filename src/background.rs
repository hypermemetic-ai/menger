//! DIST-29: `menger start` runs in the background by default.
//!
//! Owner, 2026-11-20: *"update the menger cli to start menger in the bg by
//! default"*, and *"just `menger` is equal to `menger --help` and to start
//! requires `menger start`"* (src/cli.rs). `menger start` starts the server
//! as a process of its own and gives the terminal back; `--foreground` (and
//! `MENGER_FOREGROUND`) keeps it in the terminal, as before, and is what every
//! supervisor and test passes.
//!
//! - **Spawn, never fork** ([`spawn`]): the command starts its own executable
//!   again with the same arguments and `--foreground --detached-child`, in a
//!   new session (`setsid`), its standard input the null device, its output
//!   on `menger.log` in the data directory ([`LOG_FILE`], 0600, appended), and
//!   every other descriptor closed at exec — so a caller reading a pipe sees
//!   it close when the command returns.
//! - **Ready is `local.json`** ([`wait`]): the server writes where it listens
//!   once its socket answers; the command waits for a file naming the child's
//!   pid, or for the child to end — then it shows the lines the child wrote
//!   and exits with its code. It waits as long as the child lives (a large
//!   store opens for minutes), saying after a few seconds where the log is.
//! - **The banner is the command's** ([`show`]): made from what the server
//!   wrote in `local.json` ([`Serving`]); the one-time link of the build with
//!   login is minted by the command, as `menger login` mints one, so no token
//!   passes through argv, the environment or the log.
//! - **Whose process it is** ([`live`]): `local.json` is trusted only when its
//!   pid is alive, is a menger (its executable's name), started when the file
//!   says (`/proc/<pid>/stat`), and its port answers. [`stop`] signals nothing
//!   else.
//! - **The log stays bounded** ([`keep_log_bounded`]): past [`LOG_KEEP_BYTES`]
//!   it moves to `menger.log.1` (one earlier generation) and the server
//!   writes a new one.
//!
//! Unix only, as the rest of the binary is (`first_run` makes 0600 files and
//! symlinks): `setsid` is POSIX. `/proc` is Linux's; elsewhere the start time
//! is not known and the name is asked of `ps`.

use crate::first_run::{self, Running, Serving, ServingMode};
use crate::start;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The detached server's log, in its data directory.
pub const LOG_FILE: &str = "menger.log";

/// The log moves to `menger.log.1` past this many bytes.
pub const LOG_KEEP_BYTES: u64 = 16 << 20;

/// The hidden flag the command adds for the server it starts.
pub const DETACHED_FLAG: &str = "--detached-child";

/// How long `menger stop` waits for the server to end.
pub const STOP_WAIT: Duration = Duration::from_secs(30);

/// After how long a start that has not listened yet says so.
pub const STILL_STARTING: Duration = Duration::from_secs(5);

/// The lines of a failed start shown on the terminal, at most.
const SHOWN_LINES: usize = 30;

/// `data_dir`'s log.
pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join(LOG_FILE)
}

/// The generation before `log`.
pub fn previous_log(log: &Path) -> PathBuf {
    let mut p = log.as_os_str().to_owned();
    p.push(".1");
    PathBuf::from(p)
}

/// `log` moved to its previous generation when it is past `keep` bytes:
/// whether it moved.
pub fn rotate(log: &Path, keep: u64) -> bool {
    match std::fs::metadata(log) {
        Ok(m) if m.len() > keep => std::fs::rename(log, previous_log(log)).is_ok(),
        _ => false,
    }
}

/// `log` opened to append, made 0600 (and held to it).
pub fn open_log(log: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let f = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(log)?;
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    Ok(f)
}

/// A pid this module may ask about: never 0 or 1 (`kill(0, …)` is the
/// caller's own group), never past `pid_t`.
fn pid_t(pid: u32) -> Option<libc::pid_t> {
    libc::pid_t::try_from(pid).ok().filter(|p| *p > 1)
}

/// `/proc/<pid>/stat`'s fields after the command's name: the state first.
fn stat_fields(pid: u32) -> Option<Vec<String>> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after = &stat[stat.rfind(')')? + 1..];
    Some(after.split_whitespace().map(String::from).collect())
}

/// When `pid` started, in clock ticks since boot (`/proc/<pid>/stat`, field
/// 22) — None where there is no `/proc`.
pub fn process_start(pid: u32) -> Option<u64> {
    // Field 3 is the state, the first after the name: field 22 is the 20th.
    stat_fields(pid)?.get(19)?.parse().ok()
}

/// Whether `pid` is a process that has not ended (a zombie has).
pub fn alive(pid: u32) -> bool {
    let Some(p) = pid_t(pid) else { return false };
    // SAFETY: signal 0 sends nothing; it asks whether the process exists.
    let r = unsafe { libc::kill(p, 0) };
    if r != 0 && std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM) {
        return false;
    }
    !matches!(stat_fields(pid).and_then(|f| f.first().cloned()).as_deref(), Some("Z"))
}

/// Whether `pid` runs a menger: its executable's name, or its command's,
/// begins `menger`.
pub fn is_menger(pid: u32) -> bool {
    let named = |p: &Path| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("menger"));
    if let Ok(exe) = std::fs::read_link(format!("/proc/{pid}/exe")) {
        return named(&exe);
    }
    if let Ok(cmd) = std::fs::read(format!("/proc/{pid}/cmdline")) {
        let argv0 = cmd.split(|b| *b == 0).next().unwrap_or_default();
        return named(Path::new(&*String::from_utf8_lossy(argv0)));
    }
    // No /proc: ask ps.
    Command::new("ps")
        .args(["-o", "comm=", "-p", &pid.to_string()])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .is_some_and(|o| named(Path::new(String::from_utf8_lossy(&o.stdout).trim())))
}

/// Where a server bound at `bind` is reached from this machine.
fn reach(bind: std::net::IpAddr) -> std::net::IpAddr {
    match bind {
        std::net::IpAddr::V4(a) if a.is_unspecified() => std::net::Ipv4Addr::LOCALHOST.into(),
        std::net::IpAddr::V6(a) if a.is_unspecified() => std::net::Ipv6Addr::LOCALHOST.into(),
        other => other,
    }
}

fn bind_of(r: &Running) -> std::net::IpAddr {
    r.serving.as_ref().map_or(std::net::Ipv4Addr::LOCALHOST.into(), |s| s.bind)
}

/// Whether something answers on `port` at `bind`.
fn answers(bind: std::net::IpAddr, port: u16) -> bool {
    std::net::TcpStream::connect_timeout(&(reach(bind), port).into(), Duration::from_secs(2)).is_ok()
}

/// DIST-29: the server running on `data_dir`, if one does — `local.json`
/// trusted only when its pid is alive, is a menger, started when the file
/// says, and answers on the port the file names. A file left by a server
/// that is gone, or naming a pid another program now has, is no server.
pub fn live(data_dir: &Path) -> Option<Running> {
    let r = Running::read(data_dir)?;
    if !alive(r.pid) || !is_menger(r.pid) {
        return None;
    }
    if let (Some(said), Some(is)) = (r.started, process_start(r.pid)) {
        if said != is {
            return None;
        }
    }
    answers(bind_of(&r), r.ws_port).then_some(r)
}

/// A detached server just spawned: the child, its log, and where in the log
/// this start's lines begin.
pub struct Started {
    pub child: Child,
    pub log: PathBuf,
    pub from: u64,
}

/// DIST-29: the server started again from this executable with `argv` (the
/// command's own arguments, without the program's name) and `--foreground
/// --detached-child`, in a new session, its input the null device and its
/// output `data_dir`'s log — made, and moved aside first when it is past
/// [`LOG_KEEP_BYTES`].
pub fn spawn(argv: &[OsString], data_dir: &Path) -> anyhow::Result<Started> {
    use std::os::unix::process::CommandExt;
    first_run::ensure_dir(data_dir)?;
    let log = log_path(data_dir);
    rotate(&log, LOG_KEEP_BYTES);
    let out = open_log(&log).map_err(|e| anyhow::anyhow!("can't write the log {}: {e}", log.display()))?;
    let from = out.metadata().map(|m| m.len()).unwrap_or(0);
    let exe = std::env::current_exe().map_err(|e| anyhow::anyhow!("can't find this program to start it again: {e}"))?;
    let mut cmd = Command::new(exe);
    cmd.args(argv).arg("--foreground").arg(DETACHED_FLAG).stdin(Stdio::null()).stdout(out.try_clone()?).stderr(out);
    // SAFETY: between fork and exec only async-signal-safe calls: setsid,
    // and close_range or fcntl on descriptors.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            close_at_exec_from(3);
            Ok(())
        });
    }
    let child = cmd.spawn().map_err(|e| anyhow::anyhow!("can't start the server: {e}"))?;
    Ok(Started { child, log, from })
}

/// Every descriptor from `first` up closed when the child execs — what the
/// caller's process left open (a pipe, a lock) never reaches the server.
/// std's own descriptors are close-on-exec already.
fn close_at_exec_from(first: libc::c_int) {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: a system call on descriptors, no memory.
        let r = unsafe { libc::syscall(libc::SYS_close_range, first as libc::c_uint, libc::c_uint::MAX, libc::CLOSE_RANGE_CLOEXEC) };
        if r == 0 {
            return;
        }
    }
    // SAFETY: as above.
    let max = match unsafe { libc::sysconf(libc::_SC_OPEN_MAX) } {
        n if n > 0 => n.min(65_536) as libc::c_int,
        _ => 1024,
    };
    for fd in first..max {
        // SAFETY: fcntl on a descriptor that may not be open: EBADF, ignored.
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags >= 0 {
                libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
            }
        }
    }
}

/// How a detached start came out.
pub enum Outcome {
    /// It listens, as `local.json` says.
    Ready(Running),
    /// The server ended before it listened: its exit code and the lines it
    /// wrote in this start.
    Failed { code: i32, said: Vec<String>, earlier: usize },
    /// The person pressed Ctrl-C while it started: the server was stopped.
    Interrupted,
}

/// The lines `log` holds from byte `from` on.
fn lines_from(log: &Path, from: u64) -> Vec<String> {
    use std::io::{Read, Seek};
    let mut text = Vec::new();
    if let Ok(mut f) = std::fs::File::open(log) {
        if f.seek(std::io::SeekFrom::Start(from)).is_ok() {
            let _ = f.read_to_end(&mut text);
        }
    }
    String::from_utf8_lossy(&text).lines().map(String::from).collect()
}

/// DIST-29: wait until the server spawned listens (a `local.json` naming
/// its pid, its port answering) or ends. As long as it lives — after
/// [`STILL_STARTING`], said once on stderr with where the log is.
pub async fn wait(started: &mut Started, data_dir: &Path) -> anyhow::Result<Outcome> {
    let pid = started.child.id();
    let t0 = Instant::now();
    let mut said = false;
    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(interrupt);
    loop {
        if let Some(status) = started.child.try_wait()? {
            use std::os::unix::process::ExitStatusExt;
            let code = status.code().or_else(|| status.signal().map(|s| 128 + s)).unwrap_or(1);
            let all = lines_from(&started.log, started.from);
            let earlier = all.len().saturating_sub(SHOWN_LINES);
            return Ok(Outcome::Failed { code, said: all[earlier..].to_vec(), earlier });
        }
        if let Some(r) = Running::read(data_dir).filter(|r| r.pid == pid) {
            if answers(bind_of(&r), r.ws_port) {
                return Ok(Outcome::Ready(r));
            }
        }
        if !said && t0.elapsed() >= STILL_STARTING {
            eprintln!("menger is still starting (a large store takes a while to open); its log: {}", first_run::shown(&started.log));
            said = true;
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(50)) => {}
            _ = &mut interrupt => {
                if let Some(p) = pid_t(pid) {
                    // SAFETY: our own child, not yet reaped.
                    unsafe { libc::kill(p, libc::SIGTERM) };
                }
                let _ = started.child.wait();
                return Ok(Outcome::Interrupted);
            }
        }
    }
}

/// What a banner made for a running server holds.
pub struct Shown {
    /// What a person opens (a one-time link with login).
    pub url: String,
    /// The banner.
    pub text: String,
    /// Whether the server is this machine's local one (no provider).
    pub local: bool,
    /// Whether the banner names the line that adds menger to an agent.
    pub bridged: bool,
    /// That line, as an argv.
    pub add_argv: Vec<String>,
}

/// The address a person opens for `serving`: a fresh one-time link (with
/// login, no provider), the app's address (no login), the public URL (a
/// provider's) — or, with no web app, the socket's.
pub fn address(serving: &Serving, data_dir: &Path, ws_port: u16, shell_port: u16) -> anyhow::Result<String> {
    if !serving.shell {
        return Ok(format!("ws://{}", std::net::SocketAddr::new(reach(serving.bind), ws_port)));
    }
    Ok(match serving.mode {
        ServingMode::Local => first_run::link(shell_port, &first_run::mint(data_dir)?),
        ServingMode::Open => first_run::open_url(shell_port),
        ServingMode::Providers => serving.url.clone().unwrap_or_else(|| format!("http://127.0.0.1:{shell_port}/")),
    })
}

/// The command that stops the server on `data_dir`, as a person types it:
/// `menger stop`, the data directory named when it is not the default.
pub fn stop_line(menger: &str, data_dir: &Path) -> String {
    let mut argv = vec![menger.to_string(), "stop".to_string()];
    if let Some(dir) = start::named_data_dir(data_dir) {
        argv.push("--data-dir".into());
        argv.push(dir.display().to_string());
    }
    start::shell_line(&argv)
}

/// DIST-29: the banner of the server `serving` on `data_dir` — the one a
/// foreground start has always printed (`background` false: `stop:  Ctrl-C`),
/// or a background one's (`stop:  menger stop`, and a `log:` line). `menger`
/// is how this binary is called; `url` what [`address`] gave.
#[allow(clippy::too_many_arguments)]
pub fn show(serving: &Serving, data_dir: &Path, ws_port: u16, shell_port: u16, menger: &str, url: String, moved: &[String], background: bool) -> Shown {
    let once = serving.mode == ServingMode::Local;
    let open = serving.mode == ServingMode::Open;
    let local = once || open;
    // DIST-17: a local start hands its key to synapse and says how to sign in.
    let mut agents = if once { first_run::agent_lines(&first_run::hand_key_to_synapse(data_dir), data_dir, ws_port) } else { vec![] };
    // DIST-26: without login, who reaches it, said in plain words.
    if open {
        agents.push(first_run::OPEN_WHO.to_string());
    }
    // DIST-21: how an agent adds its MCP — by URL without login (DIST-26).
    let bridged = local && serving.mcp && serving.shell;
    let add_argv = if open { start::mcp_url_argv(shell_port) } else { start::mcp_argv(menger, start::named_data_dir(data_dir).as_deref()) };
    if bridged {
        agents.push(start::mcp_line(&add_argv));
    }
    let (log, stop) = if background { (Some(log_path(data_dir)), stop_line(menger, data_dir)) } else { (None, "Ctrl-C".to_string()) };
    let text = first_run::banner_with(&serving.version, &url, once, &agents, &serving.db, log.as_deref(), &stop, moved);
    Shown { url, text, local, bridged, add_argv }
}

/// The banner of the server `r` on `data_dir`, as a background start, an
/// "already running" or `menger status` prints it; one written by a menger
/// before 0.11 says only where it listens.
pub fn banner_of(r: &Running, data_dir: &Path, menger: &str, moved: &[String]) -> anyhow::Result<Shown> {
    match &r.serving {
        Some(s) => {
            let url = address(s, data_dir, r.ws_port, r.shell_port)?;
            Ok(show(s, data_dir, r.ws_port, r.shell_port, menger, url, moved, true))
        }
        None => {
            let url = first_run::open_url(r.shell_port);
            let text = format!(
                "menger — running (pid {})\n  open:  {url}\n  data:  {}\n  stop:  {}\n",
                r.pid,
                first_run::shown(data_dir),
                stop_line(menger, data_dir)
            );
            Ok(Shown { url, text, local: false, bridged: false, add_argv: vec![] })
        }
    }
}

/// DIST-29: `menger stop` — SIGTERM to the server running on `data_dir`,
/// then wait until it has gone and its ports are free: the exit code. With
/// none running there (none at all, a file left by one killed, or a pid that
/// is now another program's), says so and signals nothing.
pub fn stop(data_dir: &Path) -> i32 {
    let Some(r) = live(data_dir) else {
        println!("menger isn't running on {}: nothing to stop.", first_run::shown(data_dir));
        return 0;
    };
    let Some(p) = pid_t(r.pid) else { return 1 };
    // SAFETY: a signal to the pid `live` just checked is this data
    // directory's menger.
    if unsafe { libc::kill(p, libc::SIGTERM) } != 0 {
        eprintln!("menger: can't stop pid {}: {}", r.pid, std::io::Error::last_os_error());
        return 1;
    }
    let bind = bind_of(&r);
    let shell = r.serving.as_ref().is_none_or(|s| s.shell);
    let t0 = Instant::now();
    loop {
        let gone = !alive(r.pid) || r.started.is_some_and(|s| process_start(r.pid) != Some(s));
        let free = !answers(bind, r.ws_port) && !(shell && answers(bind, r.shell_port));
        if gone && free {
            println!("menger stopped (pid {}, {}).", r.pid, first_run::shown(data_dir));
            return 0;
        }
        if t0.elapsed() >= STOP_WAIT {
            eprintln!("menger: pid {} was asked to stop and is still running after {} s ({}).", r.pid, STOP_WAIT.as_secs(), if gone { "its ports still answer" } else { "it has not ended" });
            return 1;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// DIST-29: `menger status` — the running server's banner, exit 0; or that
/// none runs on `data_dir`, exit 1.
pub fn status(data_dir: &Path, menger: &str) -> anyhow::Result<i32> {
    match live(data_dir) {
        Some(r) => {
            print!("{}", banner_of(&r, data_dir, menger, &[])?.text);
            Ok(0)
        }
        None => {
            println!("menger isn't running on {}.", first_run::shown(data_dir));
            Ok(1)
        }
    }
}

/// DIST-29: the detached server's log held to [`LOG_KEEP_BYTES`]: checked
/// every half minute; past it, moved to `menger.log.1` and a new file put
/// under the server's standard output and error.
pub fn keep_log_bounded(log: PathBuf) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(30));
        loop {
            tick.tick().await;
            if rotate(&log, LOG_KEEP_BYTES) {
                if let Ok(f) = open_log(&log) {
                    use std::os::unix::io::AsRawFd;
                    // SAFETY: dup2 onto this process's own stdout and stderr.
                    unsafe {
                        libc::dup2(f.as_raw_fd(), 1);
                        libc::dup2(f.as_raw_fd(), 2);
                    }
                }
            }
        }
    });
}

/// DIST-29: the signals that end the server — SIGTERM (`menger stop`, a
/// supervisor) and SIGINT (Ctrl-C) — taken from the moment this is made, so
/// one that comes before the server waits on them is not the default's kill.
pub struct Endings {
    term: tokio::signal::unix::Signal,
    int: tokio::signal::unix::Signal,
}

impl Endings {
    pub fn new() -> std::io::Result<Endings> {
        use tokio::signal::unix::{signal, SignalKind};
        Ok(Endings { term: signal(SignalKind::terminate())?, int: signal(SignalKind::interrupt())? })
    }

    /// The one that came.
    pub async fn recv(&mut self) -> &'static str {
        tokio::select! {
            _ = self.term.recv() => "SIGTERM",
            _ = self.int.recv() => "SIGINT",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_moves_aside_past_its_size_one_generation_kept() {
        let dir = tempfile::tempdir().unwrap();
        let log = log_path(dir.path());
        assert!(!rotate(&log, 10), "no file: nothing moves");
        std::fs::write(&log, "0123456789").unwrap();
        assert!(!rotate(&log, 10), "at the size: kept");
        std::fs::write(&log, "0123456789a").unwrap();
        assert!(rotate(&log, 10));
        assert_eq!(std::fs::read_to_string(previous_log(&log)).unwrap(), "0123456789a");
        assert!(!log.exists());
        std::fs::write(&log, "second generation, long").unwrap();
        assert!(rotate(&log, 10));
        assert_eq!(std::fs::read_to_string(previous_log(&log)).unwrap(), "second generation, long", "one earlier generation, no more");
        use std::os::unix::fs::PermissionsExt;
        let f = open_log(&log).unwrap();
        assert_eq!(f.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn this_process_is_alive_and_known_by_its_start_and_no_pid_0_or_1_is_asked() {
        let me = std::process::id();
        assert!(alive(me));
        assert!(!alive(0) && !alive(1) && !alive(u32::MAX));
        if Path::new("/proc/self/stat").exists() {
            assert!(process_start(me).is_some());
        }
        // This test binary is `menger-<hash>`: a menger by its name.
        assert_eq!(is_menger(me), std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().starts_with("menger"));
    }

    #[test]
    fn a_file_naming_a_dead_or_foreign_pid_is_no_server() {
        let dir = tempfile::tempdir().unwrap();
        assert!(live(dir.path()).is_none(), "no file");
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        // Another program: alive, its port answering, but no menger.
        let mut other = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        Running::at(other.id(), port, port).write(dir.path()).unwrap();
        assert!(live(dir.path()).is_none(), "not a menger");
        let _ = other.kill();
        let _ = other.wait();
        Running::at(u32::MAX - 7, port, port).write(dir.path()).unwrap();
        assert!(live(dir.path()).is_none(), "no such process");
    }

    #[test]
    fn the_stop_line_names_a_data_dir_that_is_not_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let canon = std::fs::canonicalize(dir.path()).unwrap();
        assert_eq!(stop_line("menger", dir.path()), format!("menger stop --data-dir {}", canon.display()));
    }
}

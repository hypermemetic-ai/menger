//! DIST-14: `menger start` with no flags — the first run, which just works.
//!
//! Still never open mode (ACCESS-24). With no login provider and every
//! listener on loopback, menger signs its one person in by itself, the way
//! Jupyter does:
//!
//! - a **local admin key** is made on the first start, in the data
//!   directory (`local.key`, 0600, synapse's format — a base64 Ed25519
//!   seed), and its principal `key:<hex>` is the server's `--admin`; the
//!   `key` provider is on, so synapse signs in with it too;
//! - each start prints a **one-time sign-in link**,
//!   `http://127.0.0.1:<shell>/login?once=<token>` — single use, ten
//!   minutes, taken only from loopback ([`plexus_login::once`]); opening it
//!   signs the browser in as the local admin;
//! - `menger login` prints a fresh one for the server running on that data
//!   directory.
//!
//! The links are files, so the server and `menger login` share them without
//! a method on the wire: `once/<sha256 of the token>` in the data directory
//! (0700), each holding its expiry. Taking one is removing its file, which
//! succeeds once. The server writes where it listens to `local.json`, which
//! `menger login` reads.
//!
//! Beyond loopback (`--bind`, a `--public-url` off this machine) with no
//! provider, menger refuses, saying which flag to add ([`mode`]).
//!
//! DIST-26: that is the build with login (`--features login`). The default
//! build has none ([`Mode::Open`], [`open_mode`]): the same local admin key,
//! but no link — every request on loopback that carries no credential is
//! that admin ([`local_admin_context`]); the banner prints the app's address
//! ([`open_url`]) and says who that lets in ([`OPEN_WHO`]); `menger login`
//! prints the address ([`open_address`]). Every flag that needs a login or a
//! reach beyond this machine is refused at start, naming the build that has it.

use crate::login::Provider;
use plexus_rpc::core::plexus::AuthContext;
use sha2::Digest;
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

/// How long a one-time link lasts.
pub const ONCE_SECS: i64 = 10 * 60;

/// The local admin key's file in the data directory.
pub const KEY_FILE: &str = "local.key";

/// The database a first run keeps, in the data directory. Never prod's
/// `tickets.db`: an install of menger on a machine that runs prod does not
/// reach its data.
pub const DB_FILE: &str = "local.db";

/// Where the running server says it listens.
const RUNNING_FILE: &str = "local.json";

/// The default data directory: `~/.local/share/menger` on Linux
/// (`$XDG_DATA_HOME/menger`), the platform's data directory elsewhere.
pub fn default_data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("menger")
}

/// How this start signs people in.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    /// The providers the flags name.
    Providers,
    /// None named, on loopback: the local admin and one-time links.
    Local,
    /// DIST-26: built without login — on loopback alone, every caller with no
    /// credential the local admin.
    Open,
}

/// Whether a server bound at `bind`, reached at `public_url`, is reached
/// from beyond this machine.
pub fn beyond_loopback(bind: IpAddr, public_url: Option<&str>) -> bool {
    let off = public_url
        .and_then(|u| url::Url::parse(u).ok())
        .and_then(|u| {
            u.host().map(|h| match h {
                url::Host::Domain(d) => !d.eq_ignore_ascii_case("localhost"),
                url::Host::Ipv4(ip) => !ip.is_loopback(),
                url::Host::Ipv6(ip) => !ip.is_loopback(),
            })
        })
        .unwrap_or(false);
    !bind.is_loopback() || off
}

/// How this start signs people in, or why it does not start: with a
/// provider (or `--identity`), the providers; with none, on loopback, the
/// local admin; with none, reached beyond this machine, a refusal naming
/// the flag to add. `--stdio` is refused either way.
pub fn mode(providers: &[Provider], identity: bool, stdio: bool, bind: IpAddr, public_url: Option<&str>) -> Result<Mode, String> {
    // ACCESS-24: stdio carries no credential.
    if stdio {
        return Err("--stdio is not supported: nothing on stdio can prove who is calling.\n\
                    Reach menger over its WebSocket instead, e.g. `synapse -P <port> menger`."
            .into());
    }
    if !providers.is_empty() || identity {
        return Ok(Mode::Providers);
    }
    if beyond_loopback(bind, public_url) {
        // ACCESS-24: no open mode — beyond this machine, someone must be
        // able to sign in, and the local link is this machine's alone.
        let what = match public_url {
            Some(u) if bind.is_loopback() => format!("--public-url {u}"),
            _ => format!("--bind {bind}"),
        };
        return Err(format!(
            "can't be reached from other machines ({what}) without a way to sign in.\n\
             Add a login provider, for example:\n\
             \x20 menger start {what} --auth-provider workos=<client-id> --admin <your principal>\n\
             or leave out {} to run on this machine only (it then signs you in with a one-time link).",
            what.split(' ').next().unwrap_or("--bind")
        ));
    }
    Ok(Mode::Local)
}

/// DIST-26: how a menger built without login starts, or why it does not:
/// `given` is the login flags the start was given ([`crate::cli::LOGIN_FLAGS`],
/// by their long names), each refused; `--bind` beyond loopback and a
/// `--public-url` off this machine are refused; `--stdio` as ever. Each
/// refusal names the one fix — the build with login.
pub fn open_mode(given: &[String], stdio: bool, bind: IpAddr, public_url: Option<&str>) -> Result<Mode, String> {
    if stdio {
        return mode(&[], false, true, bind, public_url);
    }
    let fix = crate::cli::WITH_LOGIN;
    if !given.is_empty() {
        let all = given.join(", ");
        return Err(format!(
            "{all}: needs login, and this menger is built without it — it has no sign-in and serves this machine alone.\n\
             Build it with login:\n\
             \x20 {fix}"
        ));
    }
    if beyond_loopback(bind, public_url) {
        let what = match public_url {
            Some(u) if bind.is_loopback() => format!("--public-url {u}"),
            _ => format!("--bind {bind}"),
        };
        return Err(format!(
            "can't be reached from other machines ({what}): this menger is built without login, so anyone who reached it would be its admin.\n\
             It serves this machine alone. To serve beyond it, with a way to sign in, build it with login:\n\
             \x20 {fix}"
        ));
    }
    Ok(Mode::Open)
}

/// DIST-26: the banner's line saying who reaches a menger without login.
pub const OPEN_WHO: &str = "who:   anyone on this machine reaches this menger as its admin (it has no login)";

/// DIST-26: the app's address without login — no token in it.
pub fn open_url(shell_port: u16) -> String {
    format!("http://127.0.0.1:{shell_port}/")
}

/// DIST-26: who a request without a credential is, without login — the
/// local admin `principal` (`key:<hex>`), a sign-in that never ends.
pub fn local_admin_context(principal: &str) -> AuthContext {
    let meta = serde_json::json!({ "principal": principal, "name": "local admin", "provider": "local", "auth_method": "none" });
    AuthContext::new(principal.to_string(), "local".into(), vec![], meta)
}

/// DIST-26: `menger login` without login — the address of the menger
/// running on `data_dir`, or why there is none.
pub fn open_address(data_dir: &Path) -> Result<String, String> {
    let not_running = || format!("menger isn't running on {}. Start it with `menger start`.", shown(data_dir));
    let running = Running::read(data_dir).ok_or_else(not_running)?;
    if std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], running.shell_port).into(), std::time::Duration::from_secs(2)).is_err() {
        return Err(not_running());
    }
    Ok(open_url(running.shell_port))
}

/// The data directory, made (0700) when missing.
pub fn ensure_dir(dir: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if !dir.is_dir() {
        std::fs::create_dir_all(dir).map_err(|e| anyhow::anyhow!("can't make the data directory {}: {e}", dir.display()))?;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// The local admin's principal, `key:<hex>`: the key in `dir/local.key`,
/// made on the first start (a fresh seed, base64 as synapse writes it,
/// 0600, made new — never over another).
pub fn local_admin(dir: &Path) -> anyhow::Result<String> {
    use base64::Engine as _;
    use std::os::unix::fs::OpenOptionsExt;
    ensure_dir(dir)?;
    let file = dir.join(KEY_FILE);
    let seed: [u8; 32] = if file.exists() {
        local_seed(dir)?
    } else {
        let seed: [u8; 32] = rand::random();
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&file)
            .map_err(|e| anyhow::anyhow!("can't write {}: {e}", file.display()))?;
        f.write_all(base64::engine::general_purpose::STANDARD.encode(seed).as_bytes())?;
        f.write_all(b"\n")?;
        seed
    };
    let public = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key().to_bytes();
    Ok(plexus_rpc::auth_core::adapters::key_principal(&public).to_string())
}

/// The local admin key's seed, read from `dir/local.key` — never made here.
/// DIST-21: what `menger mcp` signs its key proofs with.
pub fn local_seed(dir: &Path) -> anyhow::Result<[u8; 32]> {
    use base64::Engine as _;
    let file = dir.join(KEY_FILE);
    let text = std::fs::read_to_string(&file).map_err(|e| anyhow::anyhow!("can't read {}: {e}", file.display()))?;
    base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .ok()
        .and_then(|s| s.try_into().ok())
        .ok_or_else(|| anyhow::anyhow!("{} is not a key (32 bytes, base64); move it aside and start again for a new one", file.display()))
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn hash(token: &str) -> String {
    sha2::Sha256::digest(token.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// The one-time links of a data directory, signing in `principal`.
pub struct OnceLinks {
    dir: PathBuf,
    principal: String,
}

impl OnceLinks {
    /// The links in `data_dir/once`, each signing in `principal`.
    pub fn new(data_dir: &Path, principal: String) -> Self {
        Self { dir: data_dir.join("once"), principal }
    }

    /// A fresh token, good once for [`ONCE_SECS`]; the expired ones are
    /// cleared on the way.
    pub fn mint(&self) -> anyhow::Result<String> {
        mint_in(&self.dir)
    }
}

/// A fresh token in `dir` (made 0700 when missing).
fn mint_in(dir: &Path) -> anyhow::Result<String> {
    use base64::Engine as _;
    use std::os::unix::fs::OpenOptionsExt;
    ensure_dir(dir)?;
    let t = now();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let stale = std::fs::read_to_string(e.path()).ok().and_then(|s| s.trim().parse::<i64>().ok()).is_none_or(|exp| exp <= t);
            if stale {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(dir.join(hash(&token)))?;
    write!(f, "{}", t + ONCE_SECS)?;
    Ok(token)
}

impl plexus_login::once::OnceLinks for OnceLinks {
    fn redeem(&self, token: &str) -> Option<AuthContext> {
        // A token is URL-safe base64 of 32 bytes; anything else names no file.
        if token.len() != 43 || !token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            return None;
        }
        let file = self.dir.join(hash(token));
        let expires = std::fs::read_to_string(&file).ok()?.trim().parse::<i64>().ok()?;
        // Taking it is removing it: of two at once, one succeeds.
        std::fs::remove_file(&file).ok()?;
        if expires <= now() {
            return None;
        }
        let meta = serde_json::json!({ "principal": self.principal, "name": "local admin", "provider": "local", "auth_method": "once" });
        Some(AuthContext::new(self.principal.clone(), "once".into(), vec![], meta))
    }

    fn spent(&self) -> String {
        "This sign-in link was already used or has expired. Run `menger login` for a new one.".into()
    }

    fn hint(&self) -> String {
        "Sign in with the link menger printed when it started, or run `menger login` for a new one.".into()
    }
}

/// Where a running server listens, as `local.json` keeps it.
///
/// DIST-29: and, from 0.11, what `menger stop` and `menger status` need to
/// know it again — when its process started (so a pid a later process took
/// is never trusted, [`crate::background::live`]) and what its banner says
/// ([`Serving`]). Both are absent in a file an earlier menger wrote.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Running {
    pub pid: u32,
    pub ws_port: u16,
    pub shell_port: u16,
    /// When the process started, in the system's own clock ticks since boot
    /// (`/proc/<pid>/stat`, field 22) — where the system says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started: Option<u64>,
    /// How it serves: what its banner is made from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serving: Option<Serving>,
}

/// DIST-29: how a running server serves — what a banner printed by another
/// command (a detached start, `menger status`) is made from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Serving {
    /// Its version.
    pub version: String,
    /// How it signs people in.
    pub mode: ServingMode,
    /// Its database file.
    pub db: PathBuf,
    /// Whether it serves the web app (`--no-shell`: not).
    pub shell: bool,
    /// Whether it serves `/mcp` (`--no-mcp`: not).
    pub mcp: bool,
    /// The address it is bound to (`--bind`).
    pub bind: IpAddr,
    /// Where people open it, with providers: `--public-url`'s, else the app's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// [`Mode`], as `local.json` keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServingMode {
    Providers,
    Local,
    Open,
}

impl From<&Mode> for ServingMode {
    fn from(m: &Mode) -> Self {
        match m {
            Mode::Providers => ServingMode::Providers,
            Mode::Local => ServingMode::Local,
            Mode::Open => ServingMode::Open,
        }
    }
}

impl Running {
    /// Where a server listens, and nothing else said.
    pub fn at(pid: u32, ws_port: u16, shell_port: u16) -> Running {
        Running { pid, ws_port, shell_port, started: None, serving: None }
    }

    /// DIST-29: `dir/local.json` removed when it names `pid` — what a server
    /// does as it ends (SIGTERM, Ctrl-C), so a file left there is a server's
    /// that was killed.
    pub fn remove_if(dir: &Path, pid: u32) {
        if Running::read(dir).is_some_and(|r| r.pid == pid) {
            let _ = std::fs::remove_file(dir.join(RUNNING_FILE));
        }
    }

    /// Written to `dir/local.json` when the server listens.
    pub fn write(&self, dir: &Path) -> anyhow::Result<()> {
        let tmp = dir.join(format!("{RUNNING_FILE}.tmp"));
        std::fs::write(&tmp, serde_json::to_vec(self)?)?;
        std::fs::rename(&tmp, dir.join(RUNNING_FILE))?;
        Ok(())
    }

    /// What `dir/local.json` says, if anything.
    pub fn read(dir: &Path) -> Option<Running> {
        serde_json::from_slice(&std::fs::read(dir.join(RUNNING_FILE)).ok()?).ok()
    }
}

/// The one-time link to `shell_port`'s login page.
pub fn link(shell_port: u16, token: &str) -> String {
    format!("http://127.0.0.1:{shell_port}/login?once={token}")
}

/// `menger login`: a fresh link for the server running on `data_dir`, or
/// why there is none.
pub fn login(data_dir: &Path) -> Result<String, String> {
    let not_running = || format!("menger isn't running on {}. Start it with `menger start`.", shown(data_dir));
    let running = Running::read(data_dir).ok_or_else(not_running)?;
    if std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], running.shell_port).into(), std::time::Duration::from_secs(2)).is_err() {
        return Err(not_running());
    }
    // DIST-29: a detached provider's server says so in `local.json`; a key
    // left by an earlier local start is not its.
    let providers = running.serving.as_ref().is_some_and(|s| s.mode == ServingMode::Providers);
    if providers || !data_dir.join(KEY_FILE).exists() {
        return Err(format!(
            "the menger running on {} signs people in with a login provider, not a one-time link: open http://127.0.0.1:{}/",
            shown(data_dir),
            running.shell_port
        ));
    }
    let token = mint(data_dir).map_err(|e| format!("can't make a sign-in link in {}: {e}", shown(data_dir)))?;
    Ok(link(running.shell_port, &token))
}

/// DIST-29: a fresh one-time token in `data_dir`'s links — what a start, a
/// detached start's command and `menger login` hand a person.
pub fn mint(data_dir: &Path) -> anyhow::Result<String> {
    mint_in(&data_dir.join("once"))
}

/// A path as a person reads it: under the home directory, `~/…`.
pub fn shown(path: &Path) -> String {
    match dirs::home_dir().and_then(|h| path.strip_prefix(h).ok().map(Path::to_path_buf)) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// A port to listen on at `bind`: `asked` when given (taken or not —
/// the caller's bind says), else the first free one from `default`, never
/// one in `taken`. Whether it moved off the default.
pub fn pick_port(bind: IpAddr, asked: Option<u16>, default: u16, taken: &[u16]) -> anyhow::Result<(u16, bool)> {
    if let Some(p) = asked {
        return Ok((p, false));
    }
    for p in default..default.saturating_add(100) {
        if !taken.contains(&p) && std::net::TcpListener::bind((bind, p)).is_ok() {
            return Ok((p, p != default));
        }
    }
    anyhow::bail!("no free port from {default} to {}: give one with --port / --shell-port", default.saturating_add(99))
}

/// DIST-17: the name synapse knows the local admin's key by.
pub const AGENT_KEY: &str = "menger-local";

/// The line an agent runs once to sign in as the local admin, for the
/// WebSocket on `ws_port`.
pub fn agent_line(ws_port: u16) -> String {
    format!("synapse -P {ws_port} _login menger --key {AGENT_KEY} --as {AGENT_KEY}")
}

/// What handing the key to synapse came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Handed {
    /// `~/.plexus/keys/menger-local.key` is a link to the key (made now, or already).
    Linked,
    /// Something else is there; left alone.
    Elsewhere(PathBuf),
    /// No link could be made (no symlinks here, or no home): why.
    Manual(String),
}

/// DIST-17: make `~/.plexus/keys/menger-local.key` a symlink to
/// `data_dir/local.key`, so synapse can `_login` with it. Never a copy of
/// the seed; an existing file or link is left alone (and reported when it
/// is not this key).
pub fn hand_key_to_synapse(data_dir: &Path) -> Handed {
    use std::os::unix::fs::DirBuilderExt;
    let key = data_dir.join(KEY_FILE);
    let Some(home) = dirs::home_dir() else { return Handed::Manual("there is no home directory".into()) };
    let keys = home.join(".plexus").join("keys");
    let link = keys.join(format!("{AGENT_KEY}.key"));
    let same = |l: &Path| matches!((std::fs::canonicalize(l), std::fs::canonicalize(&key)), (Ok(a), Ok(b)) if a == b);
    if link.symlink_metadata().is_ok() {
        return if same(&link) { Handed::Linked } else { Handed::Elsewhere(link) };
    }
    let made = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&keys)
        .and_then(|_| std::os::unix::fs::symlink(std::fs::canonicalize(&key).unwrap_or(key.clone()), &link));
    match made {
        Ok(()) => Handed::Linked,
        // Another start made the same link first.
        Err(_) if link.symlink_metadata().is_ok() => if same(&link) { Handed::Linked } else { Handed::Elsewhere(link) },
        Err(e) => Handed::Manual(e.to_string()),
    }
}

/// The banner's lines about agents: the `_login` line when the key is
/// handed over, else a note saying why not.
pub fn agent_lines(handed: &Handed, data_dir: &Path, ws_port: u16) -> Vec<String> {
    match handed {
        Handed::Linked => vec![format!("agents: {}", agent_line(ws_port))],
        Handed::Elsewhere(p) => vec![format!("note:  {} is already there and is not this key; left alone", shown(p))],
        Handed::Manual(why) => vec![format!(
            "note:  no key link for synapse ({why}); make {AGENT_KEY}.key in synapse's keys a link to {}, then: {}",
            shown(&data_dir.join(KEY_FILE)),
            agent_line(ws_port)
        )],
    }
}

/// `menger login --agent`: the agent line for the server running on
/// `data_dir`, or why there is none.
pub fn login_agent(data_dir: &Path) -> Result<String, String> {
    let not_running = || format!("menger isn't running on {}. Start it with `menger start`.", shown(data_dir));
    let running = Running::read(data_dir).ok_or_else(not_running)?;
    if std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], running.ws_port).into(), std::time::Duration::from_secs(2)).is_err() {
        return Err(not_running());
    }
    if !data_dir.join(KEY_FILE).exists() {
        return Err(format!("the menger running on {} signs people in with a login provider: there is no local key to hand to an agent", shown(data_dir)));
    }
    match hand_key_to_synapse(data_dir) {
        Handed::Linked => Ok(agent_line(running.ws_port)),
        Handed::Elsewhere(p) => Err(format!("{} is already there and is not this key; left alone", shown(&p))),
        Handed::Manual(why) => Err(format!("can't link the key for synapse: {why}")),
    }
}

/// What a start prints, in this order: that it runs, where to open it
/// (`once`: a one-time link), the agents' lines (local starts: synapse's,
/// then DIST-21's `mcp:` line), the data, how to stop it — and a port that
/// moved, said.
pub fn banner(version: &str, url: &str, once: bool, agents: &[String], db: &Path, moved: &[String]) -> String {
    banner_with(version, url, once, agents, db, None, "Ctrl-C", moved)
}

/// DIST-29: [`banner`] with how it is stopped (`Ctrl-C` in the foreground,
/// `menger stop` in the background) and, in the background, the log under
/// the data.
#[allow(clippy::too_many_arguments)]
pub fn banner_with(version: &str, url: &str, once: bool, agents: &[String], db: &Path, log: Option<&Path>, stop: &str, moved: &[String]) -> String {
    let note = if once { "   (one-time; `menger login` for another)" } else { "" };
    let mut out = format!("menger {version} — running\n  open:  {url}{note}\n");
    for a in agents {
        out.push_str(&format!("  {a}\n"));
    }
    out.push_str(&format!("  data:  {}\n", shown(db)));
    if let Some(log) = log {
        out.push_str(&format!("  log:   {}\n", shown(log)));
    }
    out.push_str(&format!("  stop:  {stop}\n"));
    for m in moved {
        out.push_str(&format!("  note:  {m}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use plexus_login::once::OnceLinks as _;

    fn lo() -> IpAddr {
        "127.0.0.1".parse().unwrap()
    }

    #[test]
    fn no_provider_on_loopback_is_the_local_mode_and_beyond_it_a_refusal_naming_the_flag() {
        assert_eq!(mode(&[], false, false, lo(), None), Ok(Mode::Local));
        assert_eq!(mode(&[], false, false, lo(), Some("http://localhost:4456")), Ok(Mode::Local));
        let key: Vec<Provider> = vec!["key".parse().unwrap()];
        assert_eq!(mode(&key, false, false, "0.0.0.0".parse().unwrap(), None), Ok(Mode::Providers));
        assert_eq!(mode(&[], true, false, lo(), None), Ok(Mode::Providers), "--identity is a provider");

        let bound = mode(&[], false, false, "0.0.0.0".parse().unwrap(), None).unwrap_err();
        assert!(bound.contains("--bind 0.0.0.0") && bound.contains("--auth-provider"), "{bound}");
        // DIST-29: the line it suggests starts menger the one way it starts.
        assert!(bound.contains("menger start --bind 0.0.0.0 --auth-provider"), "{bound}");
        let public = mode(&[], false, false, lo(), Some("https://tickets.example")).unwrap_err();
        assert!(public.contains("--public-url https://tickets.example") && public.contains("--auth-provider"), "{public}");
        let stdio = mode(&key, false, true, lo(), None).unwrap_err();
        assert!(stdio.contains("--stdio"), "{stdio}");
        for m in [bound, public, stdio] {
            assert!(!["ACCESS-", "DIST-", "RUN-"].iter().any(|id| m.contains(id)), "no ticket ids: {m}");
        }
    }

    /// DIST-26: without login, loopback alone and no login flag: every one
    /// given is refused, as is a reach beyond this machine — each naming the
    /// build with login.
    #[test]
    fn without_login_every_login_flag_and_every_reach_beyond_loopback_is_refused() {
        assert_eq!(open_mode(&[], false, lo(), None), Ok(Mode::Open));
        assert_eq!(open_mode(&[], false, "::1".parse().unwrap(), Some("http://localhost:4456")), Ok(Mode::Open));
        let flag = open_mode(&["--auth-provider".into(), "--trusted-proxy".into()], false, lo(), None).unwrap_err();
        assert!(flag.contains("--auth-provider, --trusted-proxy") && flag.contains("--features login"), "{flag}");
        let bound = open_mode(&[], false, "0.0.0.0".parse().unwrap(), None).unwrap_err();
        assert!(bound.contains("--bind 0.0.0.0") && bound.contains("--features login"), "{bound}");
        let public = open_mode(&[], false, lo(), Some("https://tickets.example")).unwrap_err();
        assert!(public.contains("--public-url https://tickets.example") && public.contains("--features login"), "{public}");
        assert!(open_mode(&[], true, lo(), None).unwrap_err().contains("--stdio"));
        for m in [flag, bound, public] {
            assert!(!["ACCESS-", "DIST-", "RUN-"].iter().any(|id| m.contains(id)), "no ticket ids: {m}");
        }
    }

    /// DIST-26: the local admin as a caller — signed in, its principal the key's.
    #[test]
    fn the_local_admin_context_names_the_key_and_is_signed_in() {
        let admin = format!("key:{}", "cd".repeat(32));
        let ctx = local_admin_context(&admin);
        assert!(ctx.is_authenticated());
        assert_eq!(ctx.principal().map(|p| p.to_string()), Some(admin));
        assert_eq!(open_url(4456), "http://127.0.0.1:4456/");
    }

    #[test]
    fn the_local_admin_key_is_made_once_0600_and_read_back() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("menger");
        let a = local_admin(&data).unwrap();
        assert!(a.starts_with("key:") && a.len() == 4 + 64, "{a}");
        assert_eq!(std::fs::metadata(data.join(KEY_FILE)).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::metadata(&data).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(local_admin(&data).unwrap(), a, "the same key every start");
        std::fs::write(data.join(KEY_FILE), "not a key").unwrap();
        assert!(local_admin(&data).unwrap_err().to_string().contains("is not a key"));
    }

    #[test]
    fn a_link_signs_in_once_and_never_after_it_expires() {
        let dir = tempfile::tempdir().unwrap();
        let admin = format!("key:{}", "ab".repeat(32));
        let links = OnceLinks::new(dir.path(), admin.clone());
        let t = links.mint().unwrap();
        let ctx = links.redeem(&t).expect("the first use signs in");
        assert_eq!(ctx.principal().map(|p| p.to_string()), Some(admin));
        assert!(links.redeem(&t).is_none(), "a second use is refused");
        assert!(links.redeem("../../local.key").is_none());
        assert!(links.redeem("").is_none());

        let old = links.mint().unwrap();
        std::fs::write(dir.path().join("once").join(hash(&old)), (now() - 1).to_string()).unwrap();
        assert!(links.redeem(&old).is_none(), "expired");
        let stale = links.mint().unwrap();
        std::fs::write(dir.path().join("once").join(hash(&stale)), (now() - 1).to_string()).unwrap();
        links.mint().unwrap();
        assert!(!dir.path().join("once").join(hash(&stale)).exists(), "a mint clears the expired");
    }

    #[test]
    fn login_needs_a_running_server_on_the_data_dir() {
        let dir = tempfile::tempdir().unwrap();
        assert!(login(dir.path()).unwrap_err().contains("isn't running"));
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        Running::at(1, 1, port).write(dir.path()).unwrap();
        assert!(login(dir.path()).unwrap_err().contains("login provider"), "no local key: a provider's server");
        local_admin(dir.path()).unwrap();
        let link = login(dir.path()).unwrap();
        assert!(link.starts_with(&format!("http://127.0.0.1:{port}/login?once=")), "{link}");
        drop(l);
    }

    #[test]
    fn a_port_given_is_kept_and_a_default_that_is_taken_moves_on() {
        let held = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let busy = held.local_addr().unwrap().port();
        assert_eq!(pick_port(lo(), Some(busy), 1, &[]).unwrap(), (busy, false), "asked: kept, the bind says");
        let (p, moved) = pick_port(lo(), None, busy, &[]).unwrap();
        assert!(p > busy && moved, "{p}");
        let (q, _) = pick_port(lo(), None, busy, &[p]).unwrap();
        assert!(q != p && q != busy);
    }

    #[test]
    fn the_banner_says_it_runs_the_link_the_data_and_how_to_stop() {
        let b = banner("0.6.1", "http://127.0.0.1:4456/login?once=x", true, &[], Path::new("/data/local.db"), &[]);
        let lines: Vec<&str> = b.lines().collect();
        assert_eq!(lines[0], "menger 0.6.1 — running");
        assert!(lines[1].trim_start().starts_with("open:  http://127.0.0.1:4456/login?once=x"));
        assert!(lines[2].contains("data:  /data/local.db"));
        assert!(lines[3].contains("stop:  Ctrl-C"));
        assert!(lines[1].contains("`menger login` for another"));
        let p = banner("0.6.1", "https://t.example/", false, &[], Path::new("/d.db"), &["port 4455 was taken: the WebSocket is on 4457".into()]);
        assert!(p.contains("open:  https://t.example/\n") && p.contains("note:  port 4455 was taken"), "{p}");
    }

    #[test]
    fn the_banner_puts_the_agents_line_under_open() {
        let agents = agent_lines(&Handed::Linked, Path::new("/d"), 4455);
        let b = banner("0.6.1", "http://127.0.0.1:4456/login?once=x", true, &agents, Path::new("/data/local.db"), &[]);
        let lines: Vec<&str> = b.lines().collect();
        assert_eq!(lines[2].trim_start(), "agents: synapse -P 4455 _login menger --key menger-local --as menger-local");
        assert!(lines[3].contains("data:"));
    }

    #[test]
    fn the_banner_puts_the_mcp_line_between_the_agents_line_and_the_data() {
        let mut agents = agent_lines(&Handed::Linked, Path::new("/d"), 4455);
        agents.push(crate::start::mcp_line(&crate::start::mcp_argv("menger", None)));
        let b = banner("0.7.2", "http://127.0.0.1:4456/login?once=x", true, &agents, Path::new("/data/local.db"), &[]);
        let lines: Vec<&str> = b.lines().collect();
        assert!(lines[2].trim_start().starts_with("agents: synapse"));
        assert_eq!(lines[3], "  mcp:   claude mcp add --scope user menger -- menger mcp");
        assert!(lines[4].contains("data:") && lines[5].contains("stop:"));
    }

    #[test]
    fn the_seed_is_read_back_and_never_made_by_a_read() {
        let dir = tempfile::tempdir().unwrap();
        assert!(local_seed(dir.path()).is_err(), "no key: an error, not a new key");
        assert!(!dir.path().join(KEY_FILE).exists());
        let admin = local_admin(dir.path()).unwrap();
        let seed = local_seed(dir.path()).unwrap();
        let public = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key().to_bytes();
        assert_eq!(plexus_rpc::auth_core::adapters::key_principal(&public).to_string(), admin);
    }

    #[test]
    fn the_key_is_linked_never_copied_and_an_existing_one_is_left_alone() {
        // HOME is process-wide: this is the only test that sets it.
        let home = tempfile::tempdir().unwrap();
        let data = home.path().join("data");
        local_admin(&data).unwrap();
        let prev = std::env::var_os("HOME");
        // SAFETY: no other test in this binary reads HOME.
        unsafe { std::env::set_var("HOME", home.path()) };
        let link = home.path().join(".plexus/keys/menger-local.key");
        assert_eq!(hand_key_to_synapse(&data), Handed::Linked);
        assert_eq!(std::fs::read_link(&link).unwrap(), std::fs::canonicalize(data.join(KEY_FILE)).unwrap(), "a link, not a copy");
        assert_eq!(hand_key_to_synapse(&data), Handed::Linked, "a second time changes nothing");
        // Another file there: left alone.
        std::fs::remove_file(&link).unwrap();
        std::fs::write(&link, "other").unwrap();
        assert_eq!(hand_key_to_synapse(&data), Handed::Elsewhere(link.clone()));
        assert_eq!(std::fs::read_to_string(&link).unwrap(), "other");
        match prev {
            Some(h) => unsafe { std::env::set_var("HOME", h) },
            None => unsafe { std::env::remove_var("HOME") },
        }
    }
}

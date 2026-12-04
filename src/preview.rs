//! NOTES-22: **the picture of a public note's slot**, for its link's preview
//! and its public page. Drawn by a browser this server runs
//! (`--preview-browser`; none: no pictures), from a page made for that one
//! picture: the slot's component of its pinned version in the same sandboxed
//! frame the app draws it in, every call it makes refused, signed in as no
//! one. The browser reaches this server on this machine and nothing else (its
//! proxy is an address that answers nothing), and is started with none of
//! this server's environment, in a directory of its own that goes after.

use crate::shell::NO_STORE;
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use menger_notes::Fill;
use menger_shares::{Kind, Seam, SharesStore};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 630;
/// How long a component has to draw, and the browser to be done with it all.
const DRAW: Duration = Duration::from_secs(15);
const WHOLE: Duration = Duration::from_secs(40);
/// How often every public note's slot is looked at.
const EVERY: Duration = Duration::from_secs(30);
/// How long until a slot that would not draw is tried again.
const AGAIN: i64 = 3600;
/// The largest picture kept.
const PNG_MAX: usize = 4 * 1024 * 1024;

/// What a picture is of: the version, the component and its props.
pub fn key((fill, props): &(Fill, String)) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for part in [&fill.version, &fill.component, props] {
        h.update((part.len() as u64).to_be_bytes());
        h.update(part.as_bytes());
    }
    h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
}

struct Shot {
    note: String,
    fill: Fill,
    props: String,
    /// `None` until the page says: drawn, or not.
    done: watch::Sender<Option<bool>>,
}

/// Takes the pictures, one at a time.
#[derive(Clone)]
pub struct Previews {
    browser: PathBuf,
    /// `--preview-no-sandbox`: the browser's own sandbox cannot start here (a container).
    no_sandbox: bool,
    port: u16,
    shares: Arc<SharesStore>,
    seam: Seam,
    ui: Arc<plexus_ui_service::UiStore>,
    shots: Arc<Mutex<HashMap<String, Arc<Shot>>>>,
}

impl Previews {
    pub fn new(browser: PathBuf, no_sandbox: bool, port: u16, shares: Arc<SharesStore>, seam: Seam, ui: Arc<plexus_ui_service::UiStore>) -> Self {
        Self { browser, no_sandbox, port, shares, seam, ui, shots: Arc::default() }
    }

    /// The pages a picture is taken of: each behind a token made for it.
    pub fn router(&self) -> axum::Router {
        use axum::routing::get;
        axum::Router::new()
            .route("/preview/{token}", get(shot_page))
            .route("/preview/{token}/wait", get(shot_wait))
            .route("/preview/{token}/drawn", get(shot_drawn))
            .route("/preview/{token}/failed", get(shot_failed))
            .with_state(self.clone())
    }

    /// Keeps every public note's picture its slot's, for the life of the process.
    pub async fn run(self) {
        loop {
            if let Err(e) = self.look().await {
                tracing::warn!("preview: {e}");
            }
            tokio::select! {
                _ = tokio::time::sleep(EVERY) => {}
                _ = self.shares.changed.notified() => {}
            }
        }
    }

    async fn look(&self) -> Result<(), String> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        for share in self.shares.list().map_err(|e| e.to_string())?.into_iter().filter(|s| s.kind == Kind::Note) {
            let Some(slot) = self.seam.read_slot(&share.id).await? else { continue };
            let want = key(&slot);
            let had = self.shares.picture(&share.id).map_err(|e| e.to_string())?;
            if had.is_some_and(|p| p.key == want && (p.png.is_some() || now - p.at < AGAIN)) {
                continue;
            }
            let png = match self.take(&share.id, slot).await {
                Ok(png) => Some(png),
                Err(e) => {
                    tracing::warn!("preview: note {}'s slot has no picture: {e}", share.id);
                    None
                }
            };
            self.shares.keep_picture(&share.id, &want, png).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    async fn take(&self, note: &str, (fill, props): (Fill, String)) -> Result<Vec<u8>, String> {
        let token = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
        let (done, mut said) = watch::channel(None);
        let shot = Arc::new(Shot { note: note.to_string(), fill, props, done });
        self.lock().insert(token.clone(), shot);
        let taken = self.browse(&token).await;
        self.lock().remove(&token);
        let png = taken?;
        let drawn = *said.borrow_and_update();
        match drawn {
            Some(true) => Ok(png),
            Some(false) => Err("the component could not be drawn with no sign-in".into()),
            None => Err("the component did not draw in time".into()),
        }
    }

    async fn browse(&self, token: &str) -> Result<Vec<u8>, String> {
        let dir = std::env::temp_dir().join(format!("menger-preview-{}", &token[..16]));
        std::fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let out = dir.join("shot.png");
        let mut cmd = tokio::process::Command::new(&self.browser);
        cmd.env_clear().env("HOME", &dir).env("PATH", "/usr/local/bin:/usr/bin:/bin").current_dir(&dir).kill_on_drop(true);
        cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        if self.no_sandbox {
            cmd.arg("--no-sandbox");
        }
        cmd.args(["--headless", "--disable-gpu", "--disable-dev-shm-usage", "--no-first-run", "--disable-extensions", "--disable-background-networking", "--disable-sync", "--mute-audio", "--hide-scrollbars"])
            .args(["--proxy-server=socks5://127.0.0.1:1".to_string(), format!("--proxy-bypass-list=<-loopback>;127.0.0.1:{}", self.port)])
            .args([format!("--user-data-dir={}", dir.join("profile").display()), format!("--window-size={WIDTH},{HEIGHT}"), format!("--screenshot={}", out.display())])
            .arg(format!("http://127.0.0.1:{}/preview/{token}", self.port));
        let ran = match cmd.spawn() {
            Err(e) => Err(format!("{}: {e}", self.browser.display())),
            Ok(mut child) => match tokio::time::timeout(WHOLE, child.wait()).await {
                Ok(Ok(s)) if s.success() => Ok(()),
                Ok(Ok(s)) => Err(format!("the browser ended {s}")),
                Ok(Err(e)) => Err(e.to_string()),
                Err(_) => {
                    let _ = child.kill().await;
                    Err("the browser took too long".into())
                }
            },
        };
        let png = ran.and_then(|()| std::fs::read(&out).map_err(|e| format!("no picture: {e}")));
        let _ = std::fs::remove_dir_all(&dir);
        match png {
            Ok(p) if p.len() > PNG_MAX || !p.starts_with(b"\x89PNG") => Err("the picture is not one to keep".into()),
            p => p,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Arc<Shot>>> {
        self.shots.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn shot(&self, token: &str) -> Option<Arc<Shot>> {
        self.lock().get(token).cloned()
    }
}

/// The page: the frame, what it is handed, and "no" to every call. Its last
/// image is not answered until the frame is drawn, so the browser's `load`,
/// and the picture, come after.
const PAGE: &str = r#"<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="/app/__VERSION__/theme.css"><style>html,body{margin:0;height:100%;overflow:hidden;background:var(--bg,#fff)}iframe{display:block;border:0;width:100%;height:100vh}</style></head><body><script>
const want = __WANT__, channel = "p" + Array.from(crypto.getRandomValues(new Uint8Array(12)), (b) => b.toString(16).padStart(2, "0")).join("");
let sent = false, over = false;
const say = (what) => { if (!over) { over = true; fetch(want.at + "/" + what); } };
const f = document.createElement("iframe");
f.setAttribute("sandbox", "allow-scripts");
const post = (m, t) => f.contentWindow.postMessage({ ...m, channel }, "*", t || []);
const text = (p, none) => fetch(p).then((r) => (r.ok ? r.text() : none ? null : Promise.reject(new Error(p))));
addEventListener("message", async (e) => {
  const d = e.data;
  if (e.source !== f.contentWindow || !d || d.channel !== channel) return;
  if (d.type === "plexus:boot" && !sent) {
    sent = true;
    try {
      const at = "/app/" + want.version;
      // As the app's own frames do: a version that holds no engine is drawn with the live app's.
      const engineOf = async (v) => {
        const r = await fetch("/app/" + v + "/engine.wasm");
        if (r.ok) return [v, await r.arrayBuffer()];
        if (r.status === 404 && want.own && v !== want.own) return engineOf(want.own);
        throw new Error("engine");
      };
      const [manifest, components, [engine, wasm]] = await Promise.all([text(at + "/manifest.json"), text(at + "/components.json", true), engineOf(want.version)]);
      const css = getComputedStyle(document.documentElement), names = new Set();
      for (const s of document.styleSheets) for (const r of s.cssRules) if (r.style) for (const n of r.style) if (n.startsWith("--")) names.add(n);
      const theme = ":root{color-scheme:light;" + [...names].map((n) => n + ":" + css.getPropertyValue(n)).join(";") + "}";
      post({ type: "plexus:component", version: want.version, engine, name: want.name, props: want.props, manifest, components, wasm, css: theme, fill: true }, [wasm]);
    } catch (_) { say("failed"); }
  } else if (d.type === "plexus:call") post({ type: "plexus:answer", id: d.id, ok: false, events: [], message: "signed out", refused: true });
  else if (d.type === "plexus:stream") post({ type: "plexus:item", id: d.id, item: { type: "refused", message: "signed out" } });
  else if (d.type === "plexus:failed") say("failed");
  // A component that covers its frame says no height: it has longer, then is taken as it is.
  else if (d.type === "plexus:size" && sent) setTimeout(() => say("drawn"), d.height > 0 ? 1500 : 5000);
});
f.src = "/frame#" + channel;
document.body.append(f);
</script><img src="__AT__/wait" alt="" style="position:absolute;width:0;height:0"></body></html>"#;

async fn shot_page(State(p): State<Previews>, Path(token): Path<String>) -> Response {
    let Some(shot) = p.shot(&token) else { return StatusCode::NOT_FOUND.into_response() };
    let at = format!("/preview/{token}");
    let own = p.ui.pointer().ok().flatten().map(|l| l.hash).unwrap_or_default();
    let want = serde_json::json!({ "at": at, "own": own, "version": shot.fill.version, "name": shot.fill.component, "props": { "note": shot.note, "props": shot.props } });
    // In a script: no `<` ends it.
    let want = want.to_string().replace('<', "\\u003c");
    let html = PAGE.replace("__VERSION__", &own).replace("__AT__", &at).replace("__WANT__", &want);
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, NO_STORE),
            (header::CONTENT_SECURITY_POLICY, "default-src 'none'; script-src 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'self'; frame-src 'self'; base-uri 'none'; frame-ancestors 'none'"),
        ],
        html,
    )
        .into_response()
}

async fn shot_wait(State(p): State<Previews>, Path(token): Path<String>) -> Response {
    let Some(shot) = p.shot(&token) else { return StatusCode::NOT_FOUND.into_response() };
    let mut said = shot.done.subscribe();
    let _ = tokio::time::timeout(DRAW, said.wait_for(Option::is_some)).await;
    StatusCode::NO_CONTENT.into_response()
}

async fn say(p: Previews, token: String, drawn: bool) -> Response {
    match p.shot(&token) {
        Some(shot) => {
            shot.done.send_if_modified(|d| d.is_none() && { *d = Some(drawn); true });
            StatusCode::NO_CONTENT.into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn shot_drawn(State(p): State<Previews>, Path(token): Path<String>) -> Response {
    say(p, token, true).await
}

async fn shot_failed(State(p): State<Previews>, Path(token): Path<String>) -> Response {
    say(p, token, false).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_fill_or_new_props_is_another_picture() {
        let f = |c: &str, v: &str| Fill { n: 1, component: c.into(), version: v.into(), say: None, by: String::new(), principal: String::new(), at: 0 };
        let a = key(&(f("x", "1"), "{}".into()));
        assert_eq!(a, key(&(Fill { n: 9, at: 5, ..f("x", "1") }, "{}".into())));
        for other in [(f("y", "1"), "{}"), (f("x", "2"), "{}"), (f("x", "1"), "{\"a\":1}")] {
            assert_ne!(a, key(&(other.0, other.1.to_string())));
        }
    }
}

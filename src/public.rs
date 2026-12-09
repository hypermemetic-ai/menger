//! NOTES-22: **what anyone may read, signed out** — a note at `/n/<id>` or a
//! ticket at `/t/<uid>` while the shares service says it is public.
//!
//! - NOTES-24: the page is the live app's own (its route `#/shared`,
//!   `page-shared`), with no sign-in in it. It reads the one thing from
//!   `…/data`, which asks on every request whether it is public, and answers
//!   no one's name. Nothing is opened on the socket for it. For a browser with
//!   no script (and a live bundle with no such page) the words are drawn here.
//!
//! - A reader who is signed in and reads the thing goes to it in the app
//!   (`?view=public` shows them this page instead). Anyone else, when it is
//!   not public or is not there, goes to the sign-in page: one answer.
//! - Its files are under its own address (`…/media/<hash>`), each request
//!   asking all of it again: the thing is public, the file is attached to
//!   it, its words name the file — or, a note's, its slot's props do (what
//!   the slot's component draws). A browser asks before it uses its copy.
//! - NOTES-26: a slot's props are read here only as a visitor may be sent
//!   them (`menger_shares::for_visitor`, applied in `Seam::read_slot`): none of
//!   the app's own `menger.` props — comments, replies, answers, ink — and no
//!   `by`; so the data, the files it serves and the picture all go without.
//! - A link's preview is a picture of the slot ([`crate::preview`]); on the page the
//!   slot is live, and the page answers its calls for its own note alone.
//! - With no script, markdown is drawn by [`render`]: no HTML of the writer's, no address but
//!   http(s) and mailto, no image but the thing's own files.

use crate::media_route::{self, MediaServe};
use crate::shell::{Who, NO_STORE};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use menger_media::MediaInfo;
use menger_shares::{Answer, Kind, Read, Seam, Share, SharesStore};
use menger_tickets_api::members::Role;
use pulldown_cmark::{html, CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// What the public routes serve from.
#[derive(Clone)]
pub struct PublicServe {
    pub shares: Arc<SharesStore>,
    pub seam: Seam,
    pub media: MediaServe,
    pub who: Who,
    /// The origin people reach this server at, with no slash at its end.
    pub origin: String,
    /// Whether there is a sign-in page to go to.
    pub login: bool,
    /// The app's page: where its live version is kept, its stamps and its policy.
    pub ui: Arc<plexus_ui_service::UiStore>,
    pub stamps: Vec<(String, String)>,
    pub csp: String,
    pub ws_port: u16,
}

/// The component of the live bundle that draws a shared thing.
const PAGE: &str = "page-shared";
/// Its route is the page's whole address: the visitor's hash, if any, is not one.
const START: &str = "<script>if(location.hash!==\"#/shared\")history.replaceState(null,\"\",\"#/shared\")</script>";

/// Nothing runs, nothing loads from elsewhere, nothing frames it.
const CSP: &str = "default-src 'none'; img-src 'self'; media-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// The public routes.
pub fn router(serve: PublicServe) -> axum::Router {
    use axum::routing::get;
    axum::Router::new()
        .route("/n/{id}", get(note))
        .route("/n/{id}/data", get(note_data))
        .route("/t/{uid}/data", get(ticket_data))
        .route("/n/{id}/picture.png", get(picture))
        .route("/n/{id}/media/{hash}", get(note_media))
        .route("/t/{uid}", get(ticket))
        .route("/t/{uid}/{tail}", get(ticket_tail))
        .route("/t/{uid}/media/{hash}", get(ticket_media))
        .with_state(serve)
}

fn gone() -> Response {
    (StatusCode::NOT_FOUND, [(header::CACHE_CONTROL, NO_STORE)], "not found").into_response()
}

fn go(to: &str) -> Response {
    (StatusCode::SEE_OTHER, [(header::LOCATION, to), (header::CACHE_CONTROL, NO_STORE)]).into_response()
}

/// Into the app, as a path that names a ticket always went.
fn into(app: &str) -> Response {
    (StatusCode::FOUND, [(header::LOCATION, app), (header::CACHE_CONTROL, NO_STORE)]).into_response()
}

/// The thing as public now: its share and its words.
async fn shared(s: &PublicServe, kind: Kind, id: &str) -> Option<(Share, Read)> {
    let share = s.shares.get(kind, id).ok().flatten()?;
    let read = match kind {
        Kind::Note => s.seam.read_note(id).await,
        Kind::Ticket => s.seam.read_ticket(id).await,
    };
    match read {
        Ok(read) => read.map(|r| (share, r)),
        Err(e) => {
            tracing::warn!("public {} {id}: {e}", kind.as_str());
            None
        }
    }
}

async fn page(s: PublicServe, kind: Kind, id: String, app: String, query: HashMap<String, String>, headers: HeaderMap, uri: Uri) -> Response {
    let id = id.to_ascii_lowercase();
    let who = s.who.of(&headers);
    if let Some(who) = who.as_ref().filter(|_| query.get("view").map(String::as_str) != Some("public")) {
        let held = match kind {
            Kind::Note => s.seam.note_may(who, &id, Role::Viewer).await,
            Kind::Ticket => s.seam.ticket_may(who, &id, Role::Viewer).await,
        };
        if matches!(held, Ok(Answer::Held(_))) {
            return into(&app);
        }
    }
    let Some((_, read)) = shared(&s, kind, &id).await else {
        if who.is_some() || !s.login {
            return into(&app);
        }
        let path = uri.path_and_query().map_or("/", |p| p.as_str());
        return go(&format!("/login?next={}", url::form_urlencoded::byte_serialize(path.as_bytes()).collect::<String>()));
    };
    let base = match kind {
        Kind::Note => format!("/n/{id}"),
        Kind::Ticket => format!("/t/{id}"),
    };
    let files = files(&s, kind, &read, slot_props(&s, kind, &id).await.as_deref()).await;
    let picture = match kind {
        Kind::Note => current_picture(&s, &id).await.map(|p| format!("{base}/picture.png?v={}", p.key)),
        Kind::Ticket => None,
    };
    let plain = document(&s.origin, &base, &read, &files, picture.as_deref());
    let (html, csp) = match app_page(&s, &head(&s.origin, &base, &read, picture.as_deref()), &words_of(&base, &read, &files), &read.title).await {
        Some(html) => {
            let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
            let csp = plexus_webapp::page_policy(&s.csp, &plexus_webapp::script_hashes(&html), host, s.ws_port);
            (html, csp)
        }
        None => (plain, CSP.to_string()),
    };
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CONTENT_SECURITY_POLICY, csp.as_str()),
            (header::CACHE_CONTROL, NO_STORE),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::REFERRER_POLICY, "no-referrer"),
            (header::HeaderName::from_static("x-robots-tag"), "noindex"),
        ],
        html,
    )
        .into_response()
}

/// NOTES-24: the live app's page for the thing: its own `index.html`, the
/// link's preview in its head, no sign-in named, its route the shared page's.
/// `None`: no live bundle, or one with no such page.
async fn app_page(s: &PublicServe, head: &str, words: &str, title: &str) -> Option<String> {
    let ui = s.ui.clone();
    let (hash, html, files, packages) = tokio::task::spawn_blocking(move || {
        let (hash, _, manifest) = ui.live_version().ok()??;
        let manifest: serde_json::Value = serde_json::from_str(&manifest).ok()?;
        manifest["components"].get(PAGE)?;
        let html = ui.file(&hash, "index.html").ok()??;
        let (files, packages) = (ui.files_of(&hash).ok()?, ui.version_packages(&hash).ok()?);
        Some((hash, html, files, packages))
    })
    .await
    .ok()??;
    let mut stamps: Vec<(String, String)> = s.stamps.iter().filter(|(k, _)| k != "{{TITLE}}").cloned().collect();
    stamps.push(("{{UI_VERSION}}".into(), hash.clone()));
    // The writer's words go in after everything stamped: nothing of theirs is a placeholder.
    let html = plexus_webapp::stamp(&String::from_utf8_lossy(&html), &stamps);
    let html = plexus_ui_service::routes::with_content_urls(&html, &hash, &files, &packages);
    let html = without_login(&html).replace("<title>{{TITLE}}</title>", "");
    let at = html.find("<head>")? + "<head>".len();
    let end = html.rfind("</body>")?;
    Some(format!("{}{START}<title>{}</title>{head}{}<noscript>{words}</noscript>{}", &html[..at], escaped(title), &html[at..end], &html[end..]))
}

/// The page with no sign-in named: one refused call must not send a visitor there.
fn without_login(html: &str) -> String {
    let mut out = html.to_string();
    while let Some(i) = out.find("<meta name=\"plexus-login\"") {
        let Some(n) = out[i..].find('>') else { break };
        out.replace_range(i..=i + n, "");
    }
    out
}

/// NOTES-24: what the page draws, and nothing else of the thing.
async fn data(s: PublicServe, kind: Kind, id: String, headers: HeaderMap) -> Response {
    let id = id.to_ascii_lowercase();
    let Some((_, read)) = shared(&s, kind, &id).await else { return gone() };
    let fill = match kind {
        Kind::Note => s.seam.read_slot(&id).await.ok().flatten(),
        Kind::Ticket => None,
    };
    let files: std::collections::BTreeMap<String, serde_json::Value> = files(&s, kind, &read, fill.as_ref().map(|(_, props)| props.as_str()))
        .await
        .into_iter()
        .map(|(h, i)| (h.clone(), serde_json::json!({ "type": "info", "hash": h, "mime": i.mime, "bytes": i.bytes, "width": i.width, "height": i.height, "kind": i.kind, "name": i.name })))
        .collect();
    let slot = fill.map(|(f, props)| {
        serde_json::json!({ "component": f.component, "version": f.version, "props": serde_json::from_str::<serde_json::Value>(&props).unwrap_or_default() })
    });
    // Asked once more, last: one made private while this was read is not answered.
    if !matches!(s.shares.get(kind, &id), Ok(Some(_))) {
        return gone();
    }
    let body = serde_json::json!({ "kind": kind.as_str(), "id": read.id, "title": read.title, "body": read.body, "at": read.at, "files": files, "slot": slot,
        "ticket_kind": read.kind, "status": read.status })
    .to_string();
    let tag = {
        use sha2::{Digest, Sha256};
        format!("\"{}\"", Sha256::digest(body.as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect::<String>())
    };
    let same = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.split(',').any(|t| t.trim().trim_start_matches("W/") == tag));
    let status = if same { StatusCode::NOT_MODIFIED } else { StatusCode::OK };
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, NO_STORE),
            (header::ETAG, tag.as_str()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::HeaderName::from_static("x-robots-tag"), "noindex"),
        ],
        if same { String::new() } else { body },
    )
        .into_response()
}

async fn note_data(State(s): State<PublicServe>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    data(s, Kind::Note, id, headers).await
}

async fn ticket_data(State(s): State<PublicServe>, Path(uid): Path<String>, headers: HeaderMap) -> Response {
    data(s, Kind::Ticket, uid, headers).await
}

async fn note(State(s): State<PublicServe>, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, headers: HeaderMap, uri: Uri) -> Response {
    if id.parse::<menger_notes::NoteId>().is_err() {
        return gone();
    }
    let app = format!("/app/#/note/{}", id.to_ascii_lowercase());
    page(s, Kind::Note, id, app, q, headers, uri).await
}

async fn ticket(State(s): State<PublicServe>, Path(uid): Path<String>, Query(q): Query<HashMap<String, String>>, headers: HeaderMap, uri: Uri) -> Response {
    let Some(app) = crate::shell::ticket_redirect(uri.path()) else { return gone() };
    page(s, Kind::Ticket, uid, app, q, headers, uri).await
}

async fn ticket_tail(State(s): State<PublicServe>, Path((uid, _)): Path<(String, String)>, Query(q): Query<HashMap<String, String>>, headers: HeaderMap, uri: Uri) -> Response {
    ticket(State(s), Path(uid), Query(q), headers, uri).await
}

async fn note_media(State(s): State<PublicServe>, Path((id, hash)): Path<(String, String)>, method: Method, headers: HeaderMap) -> Response {
    file(s, Kind::Note, id, hash, method, headers).await
}

async fn ticket_media(State(s): State<PublicServe>, Path((uid, hash)): Path<(String, String)>, method: Method, headers: HeaderMap) -> Response {
    file(s, Kind::Ticket, uid, hash, method, headers).await
}

/// A public thing's file: everything asked again on every request.
async fn file(s: PublicServe, kind: Kind, id: String, hash: String, method: Method, headers: HeaderMap) -> Response {
    let (id, hash) = (id.to_ascii_lowercase(), hash.to_ascii_lowercase());
    let Some((share, read)) = shared(&s, kind, &id).await else { return gone() };
    let names = names(&read.body, slot_props(&s, kind, &id).await.as_deref());
    let Some(info) = attached(&s, kind, &read, &names, &hash).await else { return gone() };
    let tag = format!("\"{hash}\"");
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.split(',').any(|t| t.trim().trim_start_matches("W/") == tag)) {
        return (StatusCode::NOT_MODIFIED, [(header::ETAG, tag.as_str()), (header::CACHE_CONTROL, ASK_AGAIN)]).into_response();
    }
    // The bytes are of the allowance of whoever made it public.
    let mut r = media_route::answer(&s.media, &share.by, info, &headers, method == Method::HEAD).await;
    if r.status().is_success() {
        r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(ASK_AGAIN));
    }
    r
}

/// A copy may be kept by the browser alone, and is asked about before each use.
const ASK_AGAIN: &str = "private, no-cache";

/// The file, when the thing names it ([`names`]) and it is attached to the thing.
async fn attached(s: &PublicServe, kind: Kind, read: &Read, names: &BTreeSet<String>, hash: &str) -> Option<MediaInfo> {
    if !names.contains(hash) {
        return None;
    }
    let kept = s.media.store.kept(hash).await.ok()?;
    for owner in &kept.owners {
        let its = match (kind, owner) {
            (Kind::Note, menger_media::Owner::Note(id)) => *id == read.id,
            // A ticket's file is kept by the id it had; a moved ticket answers to both.
            (Kind::Ticket, menger_media::Owner::Ticket(id)) => {
                *id == read.id || matches!(s.seam.read_ticket(id).await, Ok(Some(t)) if t.id == read.id)
            }
            _ => false,
        };
        if its {
            return Some(kept.info);
        }
    }
    None
}

async fn files(s: &PublicServe, kind: Kind, read: &Read, props: Option<&str>) -> HashMap<String, MediaInfo> {
    let mut out = HashMap::new();
    let names = names(&read.body, props);
    for hash in &names {
        if let Some(info) = attached(s, kind, read, &names, hash).await {
            out.insert(hash.clone(), info);
        }
    }
    out
}

/// A note's slot's props, as JSON text; a ticket has no slot.
async fn slot_props(s: &PublicServe, kind: Kind, id: &str) -> Option<String> {
    match kind {
        Kind::Note => s.seam.read_slot(id).await.ok().flatten().map(|(_, props)| props),
        Kind::Ticket => None,
    }
}

/// What a thing names: its words' files, and (NOTES-24) its slot's props' — every string in them that is a
/// hash (64 hex) or names one as words do. Naming is not enough: a file is served only when it is attached
/// to the thing too ([`attached`]).
pub fn names(body: &str, props: Option<&str>) -> BTreeSet<String> {
    fn walk(v: &serde_json::Value, out: &mut BTreeSet<String>) {
        match v {
            serde_json::Value::String(t) if t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()) => {
                out.insert(t.to_ascii_lowercase());
            }
            serde_json::Value::String(t) => out.extend(named(t)),
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = named(body);
    if let Some(v) = props.and_then(|p| serde_json::from_str::<serde_json::Value>(p).ok()) {
        walk(&v, &mut out);
    }
    out
}

/// The hashes a body names (`media:<64 hex>`), lower-cased.
pub fn named(body: &str) -> BTreeSet<String> {
    body.match_indices("media:")
        .filter_map(|(i, m)| body.get(i + m.len()..i + m.len() + 64))
        .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
        .collect()
}

/// The picture of the slot as it is now; one of an older fill is none.
async fn current_picture(s: &PublicServe, id: &str) -> Option<menger_shares::Picture> {
    let key = crate::preview::key(s.seam.read_slot(id).await.ok().flatten().as_ref()?);
    s.shares.picture(id).ok().flatten().filter(|p| p.key == key && p.png.is_some())
}

async fn picture(State(s): State<PublicServe>, Path(id): Path<String>) -> Response {
    let id = id.to_ascii_lowercase();
    if shared(&s, Kind::Note, &id).await.is_none() {
        return gone();
    }
    match current_picture(&s, &id).await.and_then(|p| p.png) {
        Some(png) => ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, ASK_AGAIN), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], png).into_response(),
        None => gone(),
    }
}

fn escaped(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// The words a piece of raw HTML holds, its tags away; nothing of a script,
/// a style, a comment or a page in a body.
fn words(raw: &str) -> String {
    let low = raw.trim_start().to_ascii_lowercase();
    if ["<script", "<style", "<!--", "<m-mockup", "<template", "<iframe", "<svg"].iter().any(|t| low.starts_with(t)) {
        return String::new();
    }
    let (mut out, mut inside) = (String::new(), false);
    for c in raw.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

/// A body with its frontmatter taken off.
fn without_frontmatter(body: &str) -> &str {
    body.strip_prefix("---\n").and_then(|rest| rest.find("\n---\n").map(|i| &rest[i + 5..])).unwrap_or(body)
}

enum Media {
    Image(String),
    Link(String),
    Unsafe,
}

/// Markdown as this page draws it: see the module's word on what it lets through.
pub fn render(body: &str, base: &str, files: &HashMap<String, MediaInfo>) -> String {
    let place = |dest: &str| -> Media {
        if let Some(h) = dest.trim().strip_prefix("media:") {
            let h = h.to_ascii_lowercase();
            return match files.get(&h) {
                Some(i) if i.kind == "image" => Media::Image(format!("{base}/media/{h}")),
                Some(_) => Media::Link(format!("{base}/media/{h}")),
                None => Media::Unsafe,
            };
        }
        let low = dest.trim().to_ascii_lowercase();
        if ["https://", "http://", "mailto:"].iter().any(|p| low.starts_with(p)) {
            Media::Link(dest.trim().to_string())
        } else {
            Media::Unsafe
        }
    };
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut out: Vec<Event<'_>> = Vec::new();
    // What a link or an image left to close: whether its tag was written.
    let mut open: Vec<bool> = Vec::new();
    let mut block: Option<String> = None;
    let mut hidden = false;
    // An image's words, gathered whole and escaped as an attribute; images inside its words are words too.
    let mut image: Option<(Option<String>, String, usize)> = None;
    for ev in Parser::new_ext(without_frontmatter(body), options) {
        match ev {
            Event::Start(Tag::HtmlBlock) => block = Some(String::new()),
            Event::End(TagEnd::HtmlBlock) => {
                let text = words(&block.take().unwrap_or_default());
                if !text.trim().is_empty() {
                    out.push(Event::Html(CowStr::from(format!("<p>{}</p>\n", escaped(text.trim())))));
                }
            }
            Event::Html(h) => match &mut block {
                Some(b) => b.push_str(&h),
                None => out.push(Event::Text(CowStr::from(words(&h)))),
            },
            Event::InlineHtml(h) => {
                if h.trim().to_ascii_lowercase().starts_with("<br") {
                    out.push(Event::HardBreak);
                }
            }
            // A page in a fence is the app's to draw.
            Event::Start(Tag::CodeBlock(ref k)) if matches!(k, pulldown_cmark::CodeBlockKind::Fenced(l) if l.starts_with("mockup")) => hidden = true,
            Event::End(TagEnd::CodeBlock) if hidden => hidden = false,
            _ if hidden => {}
            ev if image.is_some() => {
                let (src, alt, deep) = image.as_mut().expect("an image is open");
                match ev {
                    Event::Text(t) | Event::Code(t) => alt.push_str(&t),
                    Event::SoftBreak | Event::HardBreak => alt.push(' '),
                    Event::Start(Tag::Image { .. }) => *deep += 1,
                    Event::End(TagEnd::Image) if *deep > 0 => *deep -= 1,
                    Event::End(TagEnd::Image) => {
                        out.push(match src {
                            Some(src) => Event::InlineHtml(CowStr::from(format!("<img loading=\"lazy\" src=\"{}\" alt=\"{}\">", escaped(src), escaped(alt)))),
                            None => Event::Text(CowStr::from(alt.clone())),
                        });
                        image = None;
                    }
                    _ => {}
                }
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let src = match place(&dest_url) {
                    Media::Image(src) => Some(src),
                    _ => None,
                };
                image = Some((src, String::new(), 0));
            }
            Event::Start(Tag::Link { dest_url, link_type, .. }) => {
                let dest = if link_type == LinkType::Email && !dest_url.starts_with("mailto:") { format!("mailto:{dest_url}") } else { dest_url.to_string() };
                match place(&dest) {
                    Media::Unsafe => open.push(false),
                    Media::Image(href) | Media::Link(href) => {
                        let info = dest.trim().strip_prefix("media:").and_then(|h| files.get(&h.to_ascii_lowercase()));
                        if let Some(i) = info.filter(|i| i.kind == "video" || i.kind == "audio") {
                            out.push(Event::InlineHtml(CowStr::from(format!("<{0} controls preload=\"metadata\" src=\"{1}\"></{0}>", i.kind, escaped(&href)))));
                        }
                        let rel = if info.is_some() { " download" } else { " rel=\"noopener noreferrer nofollow\"" };
                        out.push(Event::InlineHtml(CowStr::from(format!("<a href=\"{}\"{rel}>", escaped(&href)))));
                        open.push(true);
                    }
                }
            }
            Event::End(TagEnd::Link) => {
                if open.pop() == Some(true) {
                    out.push(Event::InlineHtml("</a>".into()));
                }
            }
            ev => out.push(ev),
        }
    }
    let mut s = String::new();
    html::push_html(&mut s, out.into_iter());
    s
}

/// The opening words, for a preview: plain, at most 200 characters.
pub fn opening(body: &str) -> String {
    let mut text = String::new();
    let mut skip = 0;
    let mut block = false;
    for ev in Parser::new_ext(without_frontmatter(body), Options::ENABLE_TABLES) {
        match ev {
            Event::Start(Tag::CodeBlock(_) | Tag::Image { .. } | Tag::Heading { .. }) => skip += 1,
            Event::End(TagEnd::CodeBlock | TagEnd::Image | TagEnd::Heading(_)) => skip -= 1,
            Event::Start(Tag::HtmlBlock) => block = true,
            Event::End(TagEnd::HtmlBlock) => block = false,
            Event::Text(t) | Event::Code(t) if skip == 0 && !block => text.push_str(&t),
            Event::End(TagEnd::Paragraph | TagEnd::Item) | Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
        if text.len() > 1200 {
            break;
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.char_indices().nth(200) {
        Some((i, _)) => format!("{}…", text[..i].trim_end()),
        None => text,
    }
}

const STYLE: &str = ":root{color-scheme:light dark;--ink:#111;--bg:#fff;--soft:#666;--line:#ddd}\
@media(prefers-color-scheme:dark){:root{--ink:#eee;--bg:#111;--soft:#999;--line:#333}}\
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:17px/1.6 system-ui,sans-serif}\
main{max-width:44rem;margin:0 auto;padding:3rem 1.25rem 5rem;overflow-wrap:break-word}h1,h2,h3{line-height:1.25}\
main>h1{margin:0 0 1.5rem;font-size:2rem}a{color:inherit}img,video{max-width:100%;height:auto}audio{width:100%}\
pre{overflow:auto;padding:1rem;border:1px solid var(--line)}code{font-size:.9em}blockquote{margin:1rem 0;padding-left:1rem;border-left:3px solid var(--line);color:var(--soft)}\
table{border-collapse:collapse;display:block;overflow:auto}td,th{border:1px solid var(--line);padding:.3rem .6rem}\
figure{margin:0 0 2rem}figure img{display:block;border:1px solid var(--line)}footer{margin-top:4rem;color:var(--soft);font-size:.85rem}";

/// The link's preview: its title, its opening words, and the slot's picture.
fn head(origin: &str, base: &str, read: &Read, picture: Option<&str>) -> String {
    let title = escaped(&read.title);
    let about = escaped(&opening(&read.body));
    let address = escaped(&format!("{origin}{base}"));
    let meta = match picture {
        Some(p) => format!(
            "<meta property=\"og:image\" content=\"{0}\"><meta property=\"og:image:width\" content=\"{1}\"><meta property=\"og:image:height\" content=\"{2}\"><meta name=\"twitter:card\" content=\"summary_large_image\"><meta name=\"twitter:image\" content=\"{0}\">",
            escaped(&format!("{origin}{p}")),
            crate::preview::WIDTH,
            crate::preview::HEIGHT
        ),
        None => "<meta name=\"twitter:card\" content=\"summary\">".to_string(),
    };
    format!(
        "<link rel=\"canonical\" href=\"{address}\"><meta name=\"robots\" content=\"noindex\">\
<meta name=\"description\" content=\"{about}\"><meta property=\"og:type\" content=\"article\"><meta property=\"og:site_name\" content=\"menger\">\
<meta property=\"og:title\" content=\"{title}\"><meta property=\"og:description\" content=\"{about}\"><meta property=\"og:url\" content=\"{address}\">{meta}"
    )
}

/// The words, drawn with no script.
fn words_of(base: &str, read: &Read, files: &HashMap<String, MediaInfo>) -> String {
    format!("<main><h1>{}</h1>{}</main>", escaped(&read.title), render(&read.body, base, files))
}

fn document(origin: &str, base: &str, read: &Read, files: &HashMap<String, MediaInfo>, picture: Option<&str>) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title>\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">{}<style>{STYLE}</style></head><body>{}</body></html>",
        escaped(&read.title),
        head(origin, base, read, picture),
        words_of(base, read, files)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(hash: &str, kind: &str) -> MediaInfo {
        MediaInfo { hash: hash.into(), mime: "x/y".into(), bytes: 1, width: 0, height: 0, kind: kind.into(), name: None }
    }

    #[test]
    fn nothing_of_the_writers_runs_or_loads_from_elsewhere() {
        let evil = "<script>alert(1)</script>\n\nhi <b onclick=\"x()\">there</b> <img src=x onerror=y>\n\n[a](javascript:alert(1)) [b](data:text/html,x) ![c](https://track.er/p.png) [ok](https://a.b/?q=\"x)\n\n<m-mockup>\n<p>page</p>\n</m-mockup>\n\n```mockup\n<script>z()</script>\n```\n";
        let h = render(evil, "/n/x", &HashMap::new());
        for bad in ["<script", "onclick", "onerror", "javascript:", "data:", "track.er", "<b", "z()"] {
            assert!(!h.contains(bad), "{bad} in {h}");
        }
        assert!(h.contains("there") && h.contains("href=\"https://a.b/"), "{h}");
    }

    #[test]
    fn a_body_shows_its_own_files_alone() {
        let (mine, clip, other) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
        let files = HashMap::from([(mine.clone(), info(&mine, "image")), (clip.clone(), info(&clip, "video"))]);
        let body = format!("![a \"pic\"](media:{}) [clip](media:{clip}) ![no](media:{other}) [no](media:{other})", mine.to_uppercase());
        let h = render(&body, "/n/x", &files);
        assert!(h.contains(&format!("src=\"/n/x/media/{mine}\" alt=\"a &quot;pic&quot;\"")), "{h}");
        assert!(h.contains(&format!("<video controls preload=\"metadata\" src=\"/n/x/media/{clip}\">")), "{h}");
        assert!(!h.contains(&other), "{h}");
        let h = render(&format!("![x\" onerror=\"y() *a* ![<b>](z)](media:{mine})"), "/n/x", &files);
        assert!(h.contains("alt=\"x&quot; onerror=&quot;y() a") && !h.contains("\" onerror"), "{h}");
        assert_eq!(named(&body).len(), 3);
        assert!(named("media:é media:12").is_empty());
    }

    #[test]
    fn a_notes_slot_props_name_its_files_too() {
        let (a, b, c, d) = ("a".repeat(64), "B".repeat(64), "c".repeat(64), "d".repeat(64));
        let props = format!(r#"{{"items":[{{"hash":"{a}","n":1}},{{"hash":"{b}"}}],"note":"see ![x](media:{c})","short":"{}","long":["{d}x"]}}"#, &d[..63]);
        let n = names(&format!("![w](media:{d})"), Some(&props));
        assert_eq!(n, BTreeSet::from([a.clone(), b.to_ascii_lowercase(), c.clone(), d.clone()]));
        assert_eq!(names("words", Some(&props)).len(), 3, "one hex short of a hash, or one past, is none");
        assert!(names("words", Some("not json")).is_empty() && names("words", None).is_empty());
    }

    #[test]
    fn the_preview_says_the_opening_words() {
        assert_eq!(opening("---\na: b\n---\n# Title\n\nFirst **words**\nhere.\n\n```js\nx\n```"), "First words here.");
        assert!(opening(&"é".repeat(400)).ends_with('…'));
    }
}

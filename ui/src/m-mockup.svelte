<!-- COMPS-3: `<m-mockup>` — a full page in a body, drawn as itself,
     interactive, in a sandboxed frame at its own height: an ordinary
     svelte/1 component on plexus-ui's frame API (`bus.frame`), mounted where
     the body has the tag. The owner, 2026-11-05: "adding m-mockups actual
     implementation should be a plexus-ui svelte component". ticket-view keeps
     no frame code: it draws a page piece by its tag's component (its `TAGS`
     table) — this one, `m-live` (the test app) or `m-page` (a body of raw
     HTML, framed whole through this one). EDITOR-14 (the owner: "we currently
     don't support the same level of tickets rendering full iframes. full
     pages inside. we need to support that", and "also you know that v1 could
     just host raw html inside a frame right?"); v1 drew these (tag v0.0.1,
     frontend/src/md.rs `is_framed`, mockup.rs, frame.rs).
     What it draws (`source`, the piece's markdown):
     - `<m-mockup label|title|description|width|height|widths>…a page…</m-mockup>`
       (v1's form, as stored), and the fences ```mockup / ```page, or ```html
       with a page's attributes (`label`, `title`, `width`, `height`,
       `widths="390,1440"`, or the bare word `page`) — the page in a frame;
     - a body that is a whole page (`<!doctype html>` …) — one frame, its
       widths from `<meta name="menger-widths">`, its label its `<title>`;
     - `<m-mockup ref="X">` — a link to X, whose body is the page;
     - `doc` (m-page's): a body holding raw HTML the page cannot draw
       (`holdsRaw` below), its frame document built by m-page, drawn whole
       (`data-kind=body`): the app's tokens in its head and sent again when
       the theme flips, popups that escape the sandbox, so a link opens a tab.
     The parsing below (`pageSpec`, `holdsRaw`, …) is ticket-view's and
     m-live's too. Every framed page carries `data-surface=page-frame`.

     COMPS-2: the frame is plexus-ui's — the engine's `bus.frame` (its
     CONTRACT.md "Frames"), on the service's `/frame`. `<iframe
     sandbox="allow-scripts allow-forms">`, never `allow-same-origin` — an
     opaque origin, so the page's scripts run but read no cookie or storage
     of the app, reach no socket and cannot touch `parent` or `top`.
     `allow-forms` because Chrome fires no `submit` in a sandbox without it,
     so a form a script handles would be dead; a real submission is still
     refused, by the frame's `form-action 'none'`. The engine does the
     handshake (a message taken only from that frame's own `contentWindow`
     carrying its channel), the height (the content's, at most MAX px, then
     the frame scrolls inside; a page that grows with its frame is held
     after a few steps), the theme (a body's: the app's tokens, again on a
     flip) and the double buffer (a changed page — an amend, an edit, a
     width switched — loads in a second, hidden frame that replaces the
     first once it says its height, so nothing flashes). And the bridge: a
     framed page's `plexus.call(method, params)` reads the tracker as the
     reader — `READS` below, kept only where the component drawing the
     ticket holds it too (EDITOR-15, v1's `menger.call`); anything else is
     refused in words. A body's ```mermaid fences are drawn before it is
     handed over (`prepare`, m-page's), so a diagram draws inside the
     frame as outside. Here: which pages are frames, a width the page names
     drawn at that width and scaled down to the column (EDITOR-12: nothing
     wider than the column on a phone), with a switch when it names
     several; COMPS-17: a named width is a device — its screen's height by
     default (844, 1024, 900), its body drawn around the frame
     (`[data-device=phone|tablet|screen]`), a longer page scrolling inside;
     COMPS-19: a window — `[data-field=window]`'s w and h and the corner
     `[data-action=resize]` set the viewport by hand (to 4,000 high), drawn
     only under the pointer or the focus; COMPS-20: `[data-action=side]`
     draws every size at once (`[data-field=side]`, a pane each, one scale),
     and `[data-action=full]` the page alone over the whole screen
     (`[data-action=close-full]`, or Escape); COMPS-26: `[data-action=site]`
     the page alone filling the tab, as a site, at an address of its own
     (`?site`, `?site=N` for its body's Nth mockup; `[data-site]` while it is
     open, closed by `close`, Escape or the browser's Back); COMPS-21: several pages in one
     mockup — a whole document each under a comment line `page: NAME`, the
     first shown; a link to `page:NAME` turns to another inside the same frame,
     and `[data-action=page]` opens one from the head. With the bare attribute
     `variants` the same named documents are independent designs in the device frame; the label and the description above the frame, never inside
     it; a frame that never says it is up (an older server) a note and the
     source. -->
<script module>
  export const uses = [];

  /** The frame's height at most, in the page's own pixels. */
  export const MAX = 2000;
  /** COMPS-2: what a framed page may read through the bridge (`plexus.call`) — held, by the engine, to what the
   *  component drawing the ticket holds too, and to the reader's grants by the service. */
  export const READS = ["tickets.get", "tickets.list", "tickets.search"];

  const ATTR = /([a-zA-Z][\w:-]*)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
  /** `key=value`, `key="a value"`, `key='…'` and bare words, as an object (keys lower-cased). */
  export function attrsOf(s) {
    const out = {};
    for (const m of String(s ?? "").matchAll(ATTR)) out[m[1].toLowerCase()] = m[2] ?? m[3] ?? m[4] ?? "";
    return out;
  }

  const PAGE_ATTRS = ["label", "title", "description", "width", "height", "widths", "page", "variants"];
  /** A fence's info string as a page — ```mockup, ```page, ```live, or ```html with a page's attributes — else null. */
  export function fencePage(info) {
    const m = /^\s*([\w-]+)(.*)$/.exec(String(info ?? ""));
    if (!m) return null;
    const lang = m[1].toLowerCase(), attrs = attrsOf(m[2]);
    if (lang === "mockup" || lang === "page") return { kind: "page", attrs };
    if (lang === "live") return { kind: "live", attrs };
    if (lang === "html" && PAGE_ATTRS.some((k) => k in attrs)) return { kind: "page", attrs };
    return null;
  }

  /** A line that opens a page element: `<m-mockup …>` or `<m-live …>`. */
  export const PAGE_TAG = /^ {0,3}<(m-mockup|m-live)(\s[^>]*)?>/i;
  /** A body that is a whole page: `<!doctype html>` or `<html>` first (after comments and blank lines). */
  export const WHOLE = /^\s*(?:<!--[\s\S]*?-->\s*)*<(?:!doctype\s+html|html[\s>])/i;

  /** The line after the page element opened on line `i` closes (`</m-mockup>`, on that line or a later one), or the end. */
  export function pageEnd(lines, i) {
    const tag = PAGE_TAG.exec(lines[i])[1].toLowerCase();
    const close = `</${tag}>`;
    if (lines[i].toLowerCase().includes(close)) return i + 1;
    for (let k = i + 1; k < lines.length; k++) if (lines[k].toLowerCase().includes(close)) return k + 1;
    return lines.length;
  }

  // The engine's sanitizer (../plexus-ui/engine/src/html/mod.rs): the tags it keeps and the attributes it keeps on them.
  const KEPT = new Set(["a", "abbr", "b", "blockquote", "br", "code", "dd", "del", "div", "dl", "dt", "em", "h1", "h2", "h3", "h4", "h5", "h6", "hr", "i", "img", "kbd", "li",
    "mark", "ol", "p", "pre", "q", "s", "small", "span", "strong", "sub", "sup", "table", "tbody", "td", "tfoot", "th", "thead", "tr", "u", "ul"]);
  const KEPT_ATTRS = new Set(["a href", "code class", "img alt", "img height", "img src", "img width", "ol start", "pre class", "td colspan", "td rowspan", "th colspan", "th rowspan"]);
  // HTML's own elements beyond those (a placeholder like `<org>` is none, so it never frames a body).
  const ELEMENTS = new Set(("address area article aside audio base bdi bdo body button canvas caption cite col colgroup data datalist details dfn dialog embed fieldset "
    + "figcaption figure footer form head header hgroup html iframe input ins label legend link main map menu meta meter nav noscript object optgroup option "
    + "output picture progress rp rt ruby samp script search section select slot source style summary svg math template textarea time title track var video wbr "
    + "center font marquee").split(" "));

  /** EDITOR-14: whether markdown `text` holds raw HTML the page cannot draw: outside code spans (a fence is the
   *  caller's to skip), a tag naming an HTML element the sanitizer drops, or one it keeps with an attribute it
   *  drops (`<div class>`, `<span style>`). The house's marks (`m-*`), custom tags and comments never do. */
  export function holdsRaw(text) {
    const src = String(text ?? "").replace(/(`+)[\s\S]*?\1/g, "");
    for (const m of src.matchAll(/<(\/?)([a-zA-Z][a-zA-Z0-9-]*)(\s[^<>]*?)?\/?>/g)) {
      const name = m[2].toLowerCase();
      if (name.includes("-")) continue;
      if (!KEPT.has(name)) { if (ELEMENTS.has(name)) return true; continue; }
      if (m[1]) continue;
      for (const a of Object.keys(attrsOf(m[3] ?? ""))) if (!KEPT_ATTRS.has(`${name} ${a}`)) return true;
    }
    return false;
  }

  /** What `text` (one piece of a body) draws as a page: `{ kind: "page" | "live" | "ref", attrs, html }`, else null. */
  export function pageSpec(text) {
    const src = String(text ?? "");
    const fm = /^ {0,3}(`{3,}|~{3,})([^\n]*)(?:\n|$)/.exec(src);
    if (fm) {
      const f = fencePage(fm[2]);
      if (!f) return null;
      const fence = fm[1][0] === "`" ? "`" : "~";
      const html = src.slice(fm[0].length).replace(new RegExp(`\\n? {0,3}\\${fence}{${fm[1].length},}\\s*$`), "");
      return { ...f, html };
    }
    const tm = PAGE_TAG.exec(src);
    if (tm) {
      const kind = tm[1].toLowerCase() === "m-live" ? "live" : "page";
      const attrs = attrsOf(tm[2]);
      const rest = src.slice(tm[0].length);
      const end = rest.toLowerCase().indexOf(`</${tm[1].toLowerCase()}>`);
      const html = (end >= 0 ? rest.slice(0, end) : rest).replace(/^[ \t]*\n/, "");
      if (kind === "page" && attrs.ref && !html.trim()) return { kind: "ref", attrs, html: "" };
      return { kind, attrs, html };
    }
    if (WHOLE.test(src)) {
      const attrs = {};
      const meta = (name) => new RegExp(`<meta\\s+name=["']?${name}["']?\\s+content=["']([^"']*)["']`, "i").exec(src)?.[1];
      const widths = meta("menger-widths");
      if (widths) attrs.widths = widths;
      const title = /<title[^>]*>([^<]*)<\/title>/i.exec(src)?.[1]?.trim();
      if (title) attrs.title = title;
      return { kind: "page", attrs, html: src, whole: true };
    }
    return null;
  }

  /** The widths a page names — `widths="390,1440"` (each `W` or `WxH`, at most 6), else `width` (and `height`) —
   *  as `[{ w, h }]`, `h` null when the content decides; none: the column's width. */
  export function widthsOf(attrs) {
    const n = (v) => { const x = Math.round(Number(v)); return Number.isFinite(x) && x > 0 ? x : null; };
    const fit = (w) => Math.min(2560, Math.max(200, w));
    const out = [];
    if (attrs?.widths) {
      for (const part of String(attrs.widths).split(/[,\s]+/)) {
        const m = /^(\d+)(?:x(\d+))?$/i.exec(part.trim());
        if (m && n(m[1])) out.push({ w: fit(n(m[1])), h: m[2] ? Math.min(MAX, n(m[2]) ?? 0) || null : null });
        if (out.length === 6) break;
      }
    }
    if (!out.length && n(attrs?.width)) out.push({ w: fit(n(attrs.width)), h: null });
    return out;
  }

  /** The height a frame starts at, before its page says its own: a device's screen at a named width. */
  export const startHeight = (w, named) => (!named ? 320 : w <= 480 ? 844 : w <= 1024 ? 1024 : 900);
  /** COMPS-21: a mockup's pages — each a whole document under a line `<!-- page: NAME -->` — as `[{ name, html }]`;
   *  a mockup with no such line is no list (it is one page, as written). */
  export function pagesOf(html) {
    const parts = String(html ?? "").split(/^[ \t]*<!--\s*page:\s*([\w .-]{1,40}?)\s*-->[ \t]*$/m);
    if (parts.length < 5) return [];
    const out = [];
    for (let i = 1; i + 1 < parts.length; i += 2) if (parts[i + 1].trim()) out.push({ name: parts[i].trim(), html: parts[i + 1].trim() });
    return out.length > 1 ? out.slice(0, 24) : [];
  }
  /** The document a frame is handed for several pages: it holds them all and shows one, in a frame of its own
   *  that fills it. A page's `<a href="page:NAME">` asks it for another — a message taken only from that inner
   *  frame's own window — so the pages turn inside the one sandboxed frame, and nothing new reaches the app. */
  export function pagesDoc(pages, start) {
    const hook = '<script>document.addEventListener("click",function(e){var a=e.target&&e.target.closest&&e.target.closest("a[href]");if(!a)return;var h=a.getAttribute("href")||"";if(h.indexOf("page:")===0){e.preventDefault();parent.postMessage({plexusPage:decodeURIComponent(h.slice(5))},"*");}});<\/script>';
    const map = {};
    for (const pg of pages) map[pg.name] = pg.html;
    const json = JSON.stringify(map).replace(/</g, "\\u003c");
    return '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light dark">'
      + '<style>html,body{margin:0;height:100%;overflow:hidden}iframe{display:block;width:100%;height:100%;border:0}</style></head><body><iframe id="p" title="page"></iframe>'
      + '<script>var P=' + json + ',f=document.getElementById("p"),H=' + JSON.stringify(hook).replace(/</g, "\\u003c") + ';'
      + 'function show(n){if(Object.prototype.hasOwnProperty.call(P,n)){f.setAttribute("data-page",n);f.srcdoc=P[n]+H;}}'
      + 'addEventListener("message",function(e){if(e.source===f.contentWindow&&e.data&&Object.prototype.hasOwnProperty.call(P,e.data.plexusPage)){show(e.data.plexusPage);parent.postMessage({type:"menger:mockup-page",name:e.data.plexusPage},"*");}});'
      + 'show(' + JSON.stringify(start).replace(/</g, "\\u003c") + ');<\/script></body></html>';
  }
  /** COMPS-17: the device a named width is drawn in — its body around the frame. */
  export const deviceOf = (w) => (w <= 480 ? "phone" : w <= 1024 ? "tablet" : "screen");
  /** The device's edge, in the page's own pixels (it scales with the frame). */
  const EDGE = { phone: 12, tablet: 14, screen: 10 };
</script>

<script>
  import { untrack } from "svelte";
  import { bus as member } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";
  import Self from "./m-mockup.svelte";

  const bus = member();

  /** `source`: the piece's markdown. `doc`: a body framed whole (m-page built it), its kind `body`;
   *  `prepare(html, within)` → a promise of the html to hand over (m-page draws its diagrams, in `within`). */
  /** COMPS-20: `only`: the one of its sizes this instance draws, with no head — a pane of its side-by-side row.
   *  COMPS-26: `onSite`: a pane's `as a site` is its mockup's to open. */
  let { source = "", doc = null, prepare = null, only = null, pageName = null, onPhase = null, onNavigate = null, onSite = null } = $props();
  const spec = $derived(doc != null ? { kind: "body", attrs: {}, html: doc } : pageSpec(source));
  const all = $derived.by(() => {
    const widths = widthsOf(spec?.attrs ?? {});
    if (widths.length || spec?.kind !== "page" || spec.whole || spec.attrs.height) return widths;
    return [{ w: 390, h: 844 }, { w: 1280, h: 800 }];
  });
  const sizes = $derived(only != null ? all.slice(only, only + 1) : all);
  let pick = $state(null);
  const selected = $derived(pick ?? (available > 0 && available < 500 ? Math.max(0, sizes.findIndex(s => deviceOf(s.w) === "phone")) : 0));
  const size = $derived(sizes[Math.min(selected, Math.max(0, sizes.length - 1))] ?? null);
  const label = $derived(spec?.attrs?.label || spec?.attrs?.title || "");
  // COMPS-21: several pages in one mockup — the frame is handed them all, opened at `at`.
  const pages = $derived(spec?.kind === "page" ? pagesOf(spec.html) : []);
  let at = $state(null);
  // Independent designs use the device frame directly. Linked page flows keep their in-frame navigation.
  const variants = $derived("variants" in (spec?.attrs ?? {}));
  const selectedPage = $derived(pages.find(pg => pg.name === (pageName ?? at)) ?? pages[0]);
  const html0 = $derived(!selectedPage ? spec?.html : variants ? selectedPage.html : pagesDoc(pages, selectedPage.name));
  let linkedPage = $state(null);
  const displayedName = $derived(!variants && pages.some(pg => pg.name === linkedPage) ? linkedPage : selectedPage?.name);
  function selectPage(name) {
    if (!variants && !side && name === selectedPage?.name && name !== displayedName) reload();
    linkedPage = null;
    at = name;
  }
  const about = $derived(spec?.attrs?.description || "");
  let col = $state(0);
  let phase = $state("loading"); // loading · drawn · failed
  let said = $state(null); // the content's height, as the frame said it

  // COMPS-19 (the owner: "I want the mockup viewport to have a defined height, settable … implicit windows
  // (don't render it unless we mouse over) where we can adjust the size"): a size set by hand — typed in the
  // window's bar or dragged by its corner — over the one the body names. `drag` is the size while the corner
  // is held: only the box follows it, and the page is handed its new viewport when the drag ends.
  const LIMIT = 4000;
  let own = $state(null);
  // COMPS-20 (the owner: "the option to show the two sizes side by side. only the aspect ratio has to be
  // preserved. and … open them up like they are real sites. full screen"): `side` draws every size at once, a
  // pane each, their columns in the proportion of their widths so one scale holds them all; `full` is the
  // screen's own size while the page fills it, with no device around it.
  let available = $state(0);
  let compare = $state(null);
  // COMPS-26 (the owner: "make the mockup component capable of rendering itself full size inside the browser as
  // if it's the actual site"): `site` is the page alone filling the tab — full's box, the browser's own full
  // screen not asked for — and it is the address that says so: `?site` after the page's own (`?site=N` for the
  // Nth mockup of its body), read on mount and at every move of the address. So the address is a link to the
  // site, and the browser's Back returns to the page.
  let root = $state(null);
  let site = $state(false);
  const siteAsked = () => {
    const part = (location.hash.split("?")[1] ?? "").split("&").find(p => /^site(=|$)/.test(p));
    return part == null ? 0 : Math.max(1, Math.round(Number(part.slice(5))) || 1);
  };
  const siteHash = (n) => {
    const [path, query = ""] = (location.hash || "#/").split("?");
    const rest = query.split("&").filter(p => p && !/^site(=|$)/.test(p));
    if (n) rest.push(n > 1 ? `site=${n}` : "site");
    return path + (rest.length ? `?${rest.join("&")}` : "");
  };
  /** This mockup's place among those of the body it is in, from 1 (a pane is its mockup's, and has none). The
   *  body is asked, never the document: a body is drawn before it is put on the page. */
  const place = () => [...((root?.parentElement?.closest("[data-surface]") ?? root?.getRootNode())?.querySelectorAll?.("[data-mockup]") ?? [])].indexOf(root) + 1;
  function openSite() {
    if (only != null) { onSite?.(); return; }
    const n = place();
    if (n > 0) location.hash = siteHash(n);
  }
  const side = $derived(only == null && all.length > 1 && !site && (compare ?? (available >= 500 &&
    all.some(s => deviceOf(s.w) === "phone") && all.some(s => deviceOf(s.w) === "screen"))));
  let panePhases = $state([]);
  const visiblePhase = $derived(!side ? phase : panePhases.includes("failed") ? "failed" :
    all.every((_, i) => panePhases[i] === "drawn") ? "drawn" : "loading");
  $effect(() => { onPhase?.(phase); });
  let full = $state(null);
  let box = $state(null);
  let wasFs = false;
  const screenSize = () => ({ w: Math.max(200, window.innerWidth), h: Math.max(120, window.innerHeight) });
  function openFull() {
    full = screenSize();
    try { box?.requestFullscreen?.()?.catch?.(() => {}); } catch { /* the overlay alone */ }
  }
  function closeFull() {
    if (site) { site = false; if (siteAsked()) location.hash = siteHash(0); return; }
    full = null; wasFs = false;
    try { if (document.fullscreenElement) document.exitFullscreen?.()?.catch?.(() => {}); } catch { /* already out */ }
  }
  $effect(() => {
    if (!full) return;
    const fit = () => { full = screenSize(); };
    const fs = () => { if (document.fullscreenElement) { wasFs = true; fit(); } else if (wasFs) closeFull(); };
    const key = (e) => { if (e.key === "Escape") closeFull(); };
    window.addEventListener("resize", fit); document.addEventListener("fullscreenchange", fs); window.addEventListener("keydown", key);
    return () => { window.removeEventListener("resize", fit); document.removeEventListener("fullscreenchange", fs); window.removeEventListener("keydown", key); };
  });
  $effect(() => {
    if (only != null || !framed || !root) return;
    const follow = () => { const n = siteAsked(); site = n > 0 && n === place(); };
    follow();
    window.addEventListener("hashchange", follow); window.addEventListener("popstate", follow);
    return () => { window.removeEventListener("hashchange", follow); window.removeEventListener("popstate", follow); };
  });
  // As a site the tab is the page's: its size, and its name while it is open. Its box is shown in the browser's
  // top layer (a popover nothing dismisses), where full screen puts it too: under the page's own boxes a fixed
  // one is held and clipped by whichever keeps its own containing block (the ticket page's `content-visibility`).
  $effect(() => {
    if (!site) return;
    const name = label, was = document.title;
    full = screenSize();
    if (name) document.title = name;
    return () => { full = null; if (name && document.title === name) document.title = was; };
  });
  $effect(() => {
    if (!site || !box) return;
    let waiting = 0;
    const show = () => {
      if (!box.isConnected) { waiting = requestAnimationFrame(show); return; } // drawn, and not on the page yet
      try { if (!box.matches(":popover-open")) box.showPopover(); } catch { /* no top layer here: the overlay alone */ }
    };
    show();
    return () => cancelAnimationFrame(waiting);
  });
  let drag = $state(null);
  const sized = $derived(!!(size || own || full));
  const W = $derived(full?.w ?? own?.w ?? (size ? size.w : Math.max(1, col)));
  // COMPS-17 (the owner: "default to the height of the viewport set inside the mockup. it should show it as if
  // it's inside a phone"): a named width is a device — its screen's height unless the page names one, its body
  // drawn around the frame, and a longer page scrolls inside it.
  const device = $derived(sized && !full ? deviceOf(W) : null);
  const edge = $derived(device ? EDGE[device] : 0);
  const scale = $derived(full ? 1 : sized && col > 0 ? Math.min(1, col / ((drag?.w ?? W) + 2 * edge)) : 1);
  const framed = $derived(spec?.kind === "page" || spec?.kind === "body");
  // A height the page names (`WxH`, or `height=`) is kept; else the device's screen at a named width; else the content's.
  const fixed = $derived(full?.h ?? own?.h ?? size?.h ?? (Number(spec?.attrs?.height) > 0 ? Math.round(Number(spec.attrs.height)) : size ? startHeight(size.w, true) : null));
  const H = $derived(Math.max(40, Math.min(own || full ? LIMIT : MAX, fixed ?? said ?? startHeight(W, !!size))));
  const Wv = $derived(drag?.w ?? W), Hv = $derived(drag?.h ?? H);
  const fitW = (v) => Math.min(2560, Math.max(200, Math.round(Number(v) || 0)));
  const fitH = (v) => Math.min(LIMIT, Math.max(120, Math.round(Number(v) || 0)));
  const setSize = (w, h) => { own = { w: fitW(w), h: fitH(h) }; };
  function grab(ev) {
    const x0 = ev.clientX, y0 = ev.clientY, w0 = W, h0 = H, k = scale || 1, el = ev.currentTarget;
    el.setPointerCapture(ev.pointerId);
    const move = (e) => { drag = { w: fitW(w0 + (e.clientX - x0) / k), h: fitH(h0 + (e.clientY - y0) / k) }; };
    const up = () => { el.removeEventListener("pointermove", move); el.removeEventListener("pointerup", up); el.removeEventListener("pointercancel", up); if (drag) setSize(drag.w, drag.h); drag = null; };
    el.addEventListener("pointermove", move); el.addEventListener("pointerup", up); el.addEventListener("pointercancel", up);
    ev.preventDefault();
  }
  function nudge(ev) {
    const d = { ArrowRight: [20, 0], ArrowLeft: [-20, 0], ArrowDown: [0, 20], ArrowUp: [0, -20] }[ev.key];
    if (d) { ev.preventDefault(); setSize(W + d[0], H + d[1]); }
  }

  // COMPS-2: the frame, the engine's — made once its stage is drawn, handed every new page after.
  let stage = $state(null);
  $effect(() => {
    if (variants || !pages.length || !stage) return;
    function moved(event) {
      const frame = stage?.querySelector('iframe[data-buffer="shown"]');
      const data = event.data;
      if (!frame || event.source !== frame.contentWindow || data?.type !== "menger:mockup-page" ||
          !pages.some(pg => pg.name === data.name)) return;
      linkedPage = data.name;
      onNavigate?.(data.name);
    }
    window.addEventListener("message", moved);
    return () => window.removeEventListener("message", moved);
  });
  let f = null, asked = 0;
  // COMPS-24 (the owner: "I need a button in the component which lets me reload"): `turn` counts the reloads —
  // the frame is thrown away and the same page drawn in a new one, from its first moment, at the size it had.
  let turn = $state(0);
  function reload() { f?.destroy(); f = null; phase = "loading"; turn += 1; }
  $effect(() => {
    if (!framed || !stage) return;
    void turn;
    const html = html0, body = spec.kind === "body", width = sized ? W : undefined, height = fixed ?? undefined, start = startHeight(W, !!size), title = label || (body ? "the body" : "a page");
    untrack(() => {
      linkedPage = null;
      const n = ++asked;
      const hand = (page) => {
        if (n !== asked) return;
        if (!f) {
          f = bus.frame(stage, { html: page, width, height, max: LIMIT, start, title, popups: body, theme: body, uses: READS,
            onsize: (h) => (said = h), onstate: (s) => { if (s !== "loading") phase = s; } });
        } else f.update({ html: page, width, height });
      };
      if (body && prepare) Promise.resolve(prepare(html, stage)).then(hand, () => hand(html));
      else hand(html);
    });
  });
  $effect(() => () => { f?.destroy(); f = null; });
  // Side by side the panes hold the frames; this one's stage is gone, and its frame with it.
  $effect(() => { if (!stage && f) { f.destroy(); f = null; } });
</script>

{#snippet resizeGrip()}
  <button type="button" class="pf-grip" data-action="resize" aria-label="Resize the viewport (arrow keys move it by 20)" onpointerdown={grab} onkeydown={nudge}></button>
{/snippet}

{#if spec && spec.kind !== "live"}
<figure class="pf" bind:this={root} bind:clientWidth={available} data-surface="page-frame" data-mockup={only == null && framed ? "" : undefined} data-site={site ? "" : undefined} data-kind={spec.kind} data-state={framed ? visiblePhase : "note"} data-width={size?.w ?? undefined} data-device={device ?? undefined}>
  {#if only == null && (label || about || sizes.length > 1 || pages.length)}
    <figcaption class="pf-head">
      {#if label}<span class="pf-label" data-field="label">{label}</span>{/if}
      {#if sizes.length > 1}
        <span class="pf-widths" role="group" aria-label="width">
          {#each sizes as s, i (i)}<button type="button" data-action="width" data-width={s.w} aria-pressed={!side && i === selected && !own} onclick={() => { compare = false; pick = i; own = null; }}>{deviceOf(s.w) === "phone" ? "Phone" : deviceOf(s.w) === "screen" ? "Desktop" : "Tablet"} · {s.w}{s.h ? `×${s.h}` : ""}</button>{/each}
        </span>
        <button type="button" class="pf-side" data-action="side" aria-pressed={side} onclick={() => { compare = !side; own = null; }}>side by side</button>
      {/if}
      {#if pages.length}
        <span class="pf-widths" role="group" aria-label={variants ? "Variant" : "page"} data-field="pages">
          {#each pages as pg (pg.name)}<button type="button" data-action="page" data-page={pg.name} aria-pressed={pg.name === displayedName} onclick={() => selectPage(pg.name)}>{#if pg.name === displayedName}<span aria-hidden="true">✓ </span>{/if}{pg.name}</button>{/each}
        </span>
      {/if}
      {#if about}<span class="pf-about" data-field="description">{about}</span>{/if}
    </figcaption>
  {/if}
  {#if spec.kind === "ref"}
    <p class="pf-note" data-field="note">The page is <a href={ticketHref({ id: encodeURIComponent(spec.attrs.ref) })}>{spec.attrs.ref}</a>'s body; open it there.</p>
  {:else if side && only == null && all.length > 1}
    <div class="pf-row" data-field="side">
      {#each all as s, i (i)}<div class="pf-pane" style:flex={`${s.w + 2 * EDGE[deviceOf(s.w)]} 1 0`}><Self {source} {doc} {prepare} only={i} pageName={displayedName} onNavigate={selectPage} onSite={openSite} onPhase={value => { panePhases[i] = value; }}/></div>{/each}
    </div>
  {:else}
    <div class="pf-stage" bind:clientWidth={col}>
      <div class="pf-box" bind:this={box} class:bare={spec.kind === "body" || !!device} class:held={!!drag} class:full={!!full} class:site={site} popover={site ? "manual" : undefined}
           style:width={sized ? `${Math.round((Wv + 2 * edge) * scale)}px` : "100%"} style:height={`${Math.round((Hv + 2 * edge) * scale)}px`}>
        <div class="pf-dev" data-device={device ?? undefined} style:width={sized ? `${Wv + 2 * edge}px` : "100%"} style:padding={edge ? `${edge}px` : null} style:transform={scale < 1 ? `scale(${scale})` : null}>
          <div class="pf-frames" bind:this={stage} style:width={sized ? `${Wv}px` : "100%"} style:height={`${Hv}px`}></div>
        </div>
        {#if full}<button type="button" class="pf-close pf-again" data-action="reload" onclick={reload}>reload</button><button type="button" class="pf-close" data-action="close-full" onclick={closeFull}>close</button>{/if}
        {#if framed && !full && only == null}{@render resizeGrip()}{/if}
      </div>
      {#if framed}
        <div class="pf-win" data-field="window" class:held={!!drag}>
          {#if only != null && !full}{@render resizeGrip()}{/if}
          <label>w <input type="number" data-field="w" min="200" max="2560" step="10" value={Wv} onchange={(e) => setSize(e.currentTarget.value, H)}/></label>
          <label>h <input type="number" data-field="h" min="120" max={LIMIT} step="10" value={Hv} onchange={(e) => setSize(W, e.currentTarget.value)}/></label>
          {#if scale < 1}<span data-field="scale">{Math.round(scale * 100)}%</span>{/if}
          {#if own}<button type="button" data-action="reset-size" onclick={() => (own = null)}>reset</button>{/if}
          <button type="button" data-action="reload" onclick={reload}>reload</button>
          <button type="button" data-action="full" onclick={openFull}>full screen</button>
          <button type="button" data-action="site" onclick={openSite}>as a site</button>
        </div>
      {/if}
    </div>
    {#if phase === "failed"}
      <p class="pf-note" data-field="note">This page could not be drawn here; its source is below.</p>
      <details class="pf-src"><summary>the page's source</summary><pre>{spec.kind === "body" ? source : spec.html}</pre></details>
    {/if}
  {/if}
</figure>
{/if}

<style>
  .pf { display: block; margin: 8px 0; min-width: 0; max-width: 100%; }
  .pf-head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; margin: 0 0 6px; font-family: var(--font-text); font-size: 12px; color: var(--muted); }
  .pf-label { color: var(--ink); font-weight: var(--weight-strong); overflow-wrap: anywhere; }
  .pf-about { flex-basis: 100%; overflow-wrap: anywhere; }
  .pf-widths { display: inline-flex; flex-wrap: wrap; gap: 4px; }
  .pf-widths button { padding: 0 7px; font: inherit; font-size: 11px; line-height: 18px; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; }
  .pf-widths button[aria-pressed=true], .pf-widths button:global([data-sheet~=checked]) { color: var(--ink); border-color: var(--muted); background: var(--panel); }
  .pf-widths button[data-action=page][aria-pressed=true] { color: var(--bg); background: var(--ink); border-color: var(--ink); font-weight: var(--weight-strong); }
  .pf-widths button[data-action=page]:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .pf-stage { width: 100%; min-width: 0; }
  .pf-box { position: relative; max-width: 100%; overflow: hidden; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--panel); }
  .pf-box.bare { border: 0; border-radius: 0; background: none; }
  .pf-dev { box-sizing: border-box; transform-origin: 0 0; }
  /* COMPS-19: the window — its bar and its corner are drawn only while the pointer is over the mockup, a
     control of it has the focus, or its corner is held; always where there is no pointer to hover with. */
  /* COMPS-20: side by side — a pane a size, their columns in the proportion of their widths; and the page alone, filling the screen. */
  .pf-row { display: flex; gap: 14px; align-items: flex-start; min-width: 0; }
  .pf-pane { min-width: 0; overflow-wrap: anywhere; }
  .pf-pane > :global(.pf) { margin: 0; }
  .pf-side { padding: 0 7px; font: inherit; font-size: 11px; line-height: 18px; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; }
  .pf-side[aria-pressed=true] { color: var(--ink); border-color: var(--muted); background: var(--panel); }
  .pf-box.full { position: fixed; inset: 0; z-index: 2147483000; max-width: none; border: 0; border-radius: 0; background: var(--bg); }
  .pf-close { position: fixed; top: 10px; right: 10px; z-index: 2147483001; padding: 2px 10px; font-family: var(--font-text); font-size: 12px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; opacity: .35; }
  .pf-close:hover, .pf-close:focus-visible { opacity: 1; }
  .pf-again { right: 72px; }
  /* COMPS-26: as a site the two controls leave the page's own bar alone — at the foot, shown as it opens, then
     gone until the pointer is on them again; always shown where there is no pointer. */
  .pf-box.site { margin: 0; padding: 0; }
  .pf-box.site .pf-close { top: auto; bottom: 10px; animation: pf-settle 4s ease-out both; }
  .pf-box.site .pf-close:hover, .pf-box.site .pf-close:focus-visible { animation: none; opacity: 1; }
  @keyframes pf-settle { 0%, 60% { opacity: .8; } 100% { opacity: 0; } }
  @media (hover: none) { .pf-box.site .pf-close { animation: none; } }
  .pf-win { display: flex; flex-wrap: wrap; gap: 4px 10px; align-items: center; min-height: 26px; font-family: var(--font-text); font-size: 11px; color: var(--muted); opacity: 0; }
  .pf-win label { display: inline-flex; gap: 4px; align-items: center; }
  .pf-win input { width: 7ch; padding: 1px 4px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .pf-win button { padding: 0 7px; font: inherit; line-height: 18px; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; }
  .pf-win button:hover { color: var(--ink); }
  .pf-grip { position: absolute; right: 0; bottom: 0; width: 18px; height: 18px; padding: 0; border: 0; border-radius: var(--radius-sm) 0 0 0; background: var(--accent); cursor: nwse-resize; opacity: 0; touch-action: none; }
  .pf:hover .pf-win, .pf:focus-within .pf-win, .pf-win.held, .pf:hover .pf-grip, .pf-grip:focus-visible, .pf-box.held .pf-grip { opacity: 1; }
  .pf-win .pf-grip { position: static; flex: none; padding: 0; background: var(--accent); border: 0; }
  .pf-grip:focus-visible { outline: none; box-shadow: 0 0 0 2px var(--focus); }
  .pf-box.held :global(iframe) { pointer-events: none; }
  @media (hover: none) { .pf-win, .pf-grip { opacity: 1; } }
  .pf-frames { position: relative; }
  /* COMPS-17: the device's body — the frame is its screen; it scales with the frame. */
  .pf-dev[data-device] { background: var(--ink); }
  .pf-dev[data-device] .pf-frames { overflow: hidden; background: var(--panel); }
  .pf-dev[data-device=phone] { border-radius: 40px; }
  .pf-dev[data-device=phone] .pf-frames { border-radius: 28px; }
  .pf-dev[data-device=tablet] { border-radius: 26px; }
  .pf-dev[data-device=tablet] .pf-frames { border-radius: 12px; }
  .pf-dev[data-device=screen] { border-radius: 12px; }
  .pf-dev[data-device=screen] .pf-frames { border-radius: 3px; }
  .pf-note { margin: 0; font-family: var(--font-text); font-size: 12px; color: var(--muted); }
  .pf-src summary { cursor: pointer; font-family: var(--font-text); font-size: 12px; color: var(--muted); }
  .pf-src pre { max-height: 320px; overflow: auto; margin: 4px 0 0; padding: 8px 10px; font-family: var(--font-text); font-size: 12px; white-space: pre-wrap; overflow-wrap: anywhere; background: var(--panel); border-radius: var(--radius); }
</style>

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
     APP-157: `component="name" version="hash"` (with `props`, JSON
     text) draws a kept component of that version in the frame in place of
     HTML (`bus.frame { component }`: that version's own engine and code, its
     calls the viewer's, held to its `uses`), at the same widths, devices and
     heights as a page — so a draft of the app is seen at a standard viewport;
     COMPS-19: a window — `[data-field=window]`'s w and h and the corner
     `[data-action=resize]` set the viewport by hand (to 4,000 high), drawn
     only under the pointer or the focus; COMPS-20: `[data-action=side]`
     draws every size at once (`[data-field=side]`, a pane each, one scale),
     and `[data-action=full]` the page alone over the whole screen
     (`[data-action=close-full]`, or Escape); COMPS-27: a phone's width is
     drawn in a real phone — its body, buttons and camera, the page its
     screen: the newest iPhone unless `device=` names another of PHONES (by
     id or name: `Pixel 10`, `galaxy-s25`), `color=` one of its finishes; a
     whole page says them in `<meta name="menger-device">` and
     `menger-device-color`. `[data-phone]` is its id, `[data-field=phone]` in
     the bar the choice of them, `[data-surface=phone-frame]` the phone
     (`data-color`; `data-art` once its art is drawn). The art is
     react-mockframe 1.3.0's (github.com/mbdev3/react-mockframe, MIT; adapted
     from Marvel's devices.css, MIT), measured by its author from the makers'
     product pictures: its minified sheets' base rules, every rule naming the
     iPhone 17 or the iPhone 18 Pro, and its Android family whole (Pixel 10,
     Galaxy S25), unchanged, with the markup its React component writes. It
     is carried as text, not imported by name: a package a bundle imports is
     pinned in plexus-ui's own package.json, a change to the framework. Its
     colours are the phones' own, never the theme's, so they live in a shadow
     tree of the phone's element: that sheet reaches nothing else, and
     nothing of the app's reaches the art. COMPS-26: `[data-action=site]`
     the page alone filling the tab, as a site, at an address of its own
     (`?site`, `?site=N` for its body's Nth mockup; `[data-site]` while it is
     open, closed by `close`, Escape or the browser's Back); COMPS-28 (the
     owner: "esc should take me back to the ticket if I loaded it from the
     ticket. generally it should load in the previous page but should have a
     way to go into the ticket from it"): `close` and Escape leave a site for
     the page the reader was on before it, going back in the tab's history
     to that page and adding no step; with no page of the app before it, for
     the page the mockup is on. Escape is heard from inside the page too (a
     line the page's document carries tells of it, unless the page took the
     key). `[data-action=host]`, at the foot beside reload and close, opens
     the page the mockup is on: `ticket`, or `note`; COMPS-21: several pages in one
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

  const PAGE_ATTRS = ["label", "title", "description", "width", "height", "widths", "page", "variants", "device"];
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
      const device = meta("menger-device"), color = meta("menger-device-color");
      if (device) attrs.device = device;
      if (color) attrs.color = color;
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
  /** COMPS-28: the line a handed document carries so that Escape pressed inside it is heard outside it: a key
   *  pressed in a sandboxed frame is the frame's alone. It says nothing when the page took the key itself. */
  const MENU_HOOK = '<script src="/menger-frame-menu.js"><\/script>';
  export function withMenuRelay(html) {
    return html.replace(/^(\s*<!doctype[^>]*>)?/i, "$&" + MENU_HOOK);
  }
  export const KEY_HOOK = '<script>addEventListener("keydown",function(e){if(e.key==="Escape"&&!e.defaultPrevented)parent.postMessage({type:"menger:mockup-key",key:"Escape"},"*");});<\/script>';
  export function pagesDoc(pages, start) {
    const hook = KEY_HOOK + '<script>document.addEventListener("click",function(e){var a=e.target&&e.target.closest&&e.target.closest("a[href]");if(!a)return;var h=a.getAttribute("href")||"";if(h.indexOf("page:")===0){e.preventDefault();parent.postMessage({plexusPage:decodeURIComponent(h.slice(5))},"*");}});<\/script>';
    const map = {};
    for (const pg of pages) map[pg.name] = withMenuRelay(pg.html);
    const json = JSON.stringify(map).replace(/</g, "\\u003c");
    return '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light dark">'
      + '<style>html,body{margin:0;height:100%;overflow:hidden}iframe{display:block;width:100%;height:100%;border:0}</style></head><body><iframe id="p" title="page"></iframe>'
      + '<script>var P=' + json + ',f=document.getElementById("p"),H=' + JSON.stringify(hook).replace(/</g, "\\u003c") + ';'
      + 'function show(n){if(Object.prototype.hasOwnProperty.call(P,n)){f.setAttribute("data-page",n);f.srcdoc=P[n]+H;}}'
      + 'addEventListener("message",function(e){if(e.source===f.contentWindow&&e.data&&Object.prototype.hasOwnProperty.call(P,e.data.plexusPage)){show(e.data.plexusPage);parent.postMessage({type:"menger:mockup-page",name:e.data.plexusPage},"*");}'
      + 'else if(e.source===f.contentWindow&&e.data&&e.data.type==="menger:mockup-key"){parent.postMessage({type:"menger:mockup-key",key:e.data.key},"*");}});'
      + 'show(' + JSON.stringify(start).replace(/</g, "\\u003c") + ');<\/script></body></html>';
  }
  /** COMPS-17: the device a named width is drawn in — its body around the frame. */
  export const deviceOf = (w) => (w <= 480 ? "phone" : w <= 1024 ? "tablet" : "screen");
  /** The device's edge, in the page's own pixels (it scales with the frame). COMPS-27: a phone's is its own
   *  bezel, and room at its sides for its buttons (`edgesOf`). */
  const EDGE = { tablet: 14, screen: 10 };

  /** The phones, the newest iPhone first: the one drawn when none is named. `cls` and `colors` are the art's own
   *  names (the first colour is the one drawn when none is named: a light one, seen on a dark page too);
   *  `bezel` the art's padding around the screen, top and bottom then the sides; `island` whether it has one. */
  export const PHONES = [
    { id: "iphone-18-pro", name: "iPhone 18 Pro", cls: "iphone18pro", island: true, bezel: [15.67, 15.83], colors: ["silver", "black", "glacier", "burgundy", "gold", "natural-titanium"] },
    { id: "iphone-17", name: "iPhone 17", cls: "iphone17", island: true, bezel: [14.33, 14.67], colors: ["white", "black", "mist-blue", "sage", "lavender", "cosmic-orange", "deep-blue"] },
    { id: "pixel-10", name: "Pixel 10", cls: "pixel10", island: false, bezel: [21.5, 21.5], colors: ["frost", "obsidian", "indigo", "lemongrass"] },
    { id: "galaxy-s25", name: "Galaxy S25", cls: "galaxy-s25", island: false, bezel: [12.5, 12.5], colors: ["silver-shadow", "blue-black", "icy-blue", "navy", "mint", "coral-red", "pink-gold"] },
  ];
  /** How far a phone's buttons stand out of its body, each side, in px. */
  export const BUTTONS = 3;
  const key = (s) => String(s ?? "").toLowerCase().replace(/[^a-z0-9]+/g, "");
  /** The phone a name means — its id, its name or the art's class, however written — else the first. */
  export const phoneOf = (name) => PHONES.find((p) => [p.id, p.name, p.cls].some((n) => key(n) === key(name))) ?? PHONES[0];
  /** The colour drawn for a phone: the one named when it has it, else its first. */
  export const colorOf = (phone, name) => phone.colors.find((c) => key(c) === key(name)) ?? phone.colors[0];

  /*! MockFrame device styles — react-mockframe 1.3.0 (https://github.com/mbdev3/react-mockframe)
   *  Adapted from Marvel devices.css (https://github.com/marvelapp/devices.css)
   *  Original work Copyright (c) 2014 Marvelapp — MIT License
   *  Modifications Copyright (c) 2026 Mohammed Banani — MIT License
   *
   *  Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
   *  documentation files (the "Software"), to deal in the Software without restriction, including without limitation
   *  the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
   *  to permit persons to whom the Software is furnished to do so, subject to the following conditions: The above
   *  copyright notice and this permission notice shall be included in all copies or substantial portions of the
   *  Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT
   *  LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
   *  SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
   *  OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
   *  DEALINGS IN THE SOFTWARE. */
  const ART = `/*! MockFrame device styles (react-mockframe 1.3.0), adapted from Marvel devices.css — (c) 2014 Marvelapp, (c) 2026 Mohammed Banani — MIT License */
.mockframe{display:inline-block;position:relative;box-sizing:content-box!important}.mockframe .screen{z-index:3;background:#fff;border-radius:1px;width:100%;height:100%;display:block;position:relative;overflow:hidden;box-shadow:0 0 0 3px #111}.mockframe .top-bar,.mockframe .bottom-bar{background:#000;width:100%;height:3px;display:block}.mockframe .middle-bar{background:#000;width:3px;height:4px;position:absolute;top:0;left:90px}.mockframe.iphone17{width:402px;height:874px;box-shadow:inset 0 0 0 .667px var(--mf-b1),inset 0 0 0 1.333px var(--mf-b2),inset 0 0 0 2px var(--mf-b3),inset 0 0 0 2.667px var(--mf-b4),inset 0 0 0 3.333px var(--mf-b5),inset 0 0 0 3.667px var(--mf-b6),inset 0 0 0 4px var(--mf-b7),inset 0 0 0 4.333px var(--mf-b8),inset 0 0 0 4.667px var(--mf-b9),inset 0 0 0 5px var(--mf-b10),inset 0 0 0 5.333px var(--mf-b11),inset 0 0 0 5.667px var(--mf-b12),inset 0 0 3px 8.5px var(--mf-glass);--mf-b1:#333536;--mf-b2:#434445;--mf-b3:#555657;--mf-b4:#656667;--mf-b5:#767778;--mf-b6:#898a8b;--mf-b7:#999a9a;--mf-b8:#a7a8a8;--mf-b9:#999a9b;--mf-b10:#737575;--mf-b11:#4d4e4f;--mf-b12:#353636;--mf-glass:#393939;background:#000;border-radius:78.4px;padding:14.33px 14.67px}.mockframe.iphone17 .screen{box-shadow:none;border-radius:63.5px}.mockframe.iphone17 .dynamic-island{z-index:10;background:#000;border-radius:18px;width:124.67px;height:36px;margin-left:-62.33px;position:absolute;top:28.67px;left:50%}.mockframe.iphone17 .dynamic-island:before,.mockframe.iphone17 .dynamic-island:after{content:"";position:absolute}.mockframe.iphone17 .dynamic-island:before{background:#060606;border-radius:17px;width:78px;height:34px;top:1px;left:.33px}.mockframe.iphone17 .dynamic-island:after{background:#000;border-radius:11px;width:65.67px;height:22px;top:7px;left:6.67px}.mockframe.iphone17 .dynamic-island .camera{top:13px;right:13px;box-shadow:0 0 0 4.5px #0a0d10,0 0 0 12.33px #060606}.mockframe.iphone17:before{background:#0d0d0d;width:85.33px;height:3px;margin-left:-42.67px;top:5.67px}.mockframe.iphone17 .action{height:41.67px;top:185px}.mockframe.iphone17 .volume{height:67.67px;top:257.33px}.mockframe.iphone17 .sleep{height:106.67px;top:280.67px}.mockframe.iphone17.white{--mf-b1:#8e8e8d;--mf-b2:#989796;--mf-b3:#a7a6a5;--mf-b4:#bbbab9;--mf-b5:#cbcbca;--mf-b6:#d8d8d7;--mf-b7:#e1e1e0;--mf-b8:#e8e8e8;--mf-b9:#dfdfde;--mf-b10:#c9c8c8;--mf-b11:#9d9d9c;--mf-b12:#555;--mf-glass:#494949}.mockframe.iphone17.mist-blue{--mf-b1:#5e6c83;--mf-b2:#728198;--mf-b3:#8897af;--mf-b4:#9cabc5;--mf-b5:#aab9d2;--mf-b6:#b7c5dd;--mf-b7:#c1cee4;--mf-b8:#cbd7ea;--mf-b9:#c1cde2;--mf-b10:#a8b6ce;--mf-b11:#818ea2;--mf-b12:#4a4f57;--mf-glass:#494949}.mockframe.iphone17.sage{--mf-b1:#5d694d;--mf-b2:#6e7a5b;--mf-b3:#7a8867;--mf-b4:#869572;--mf-b5:#99a884;--mf-b6:#b0bf9c;--mf-b7:#c1cfae;--mf-b8:#cedbbe;--mf-b9:#bfccad;--mf-b10:#9fad89;--mf-b11:#778365;--mf-b12:#4b5042;--mf-glass:#393939}.mockframe.iphone17.lavender{--mf-b1:#91879c;--mf-b2:#9e95aa;--mf-b3:#b0a6bb;--mf-b4:#beb5ca;--mf-b5:#cac1d5;--mf-b6:#d8d1e1;--mf-b7:#e4deea;--mf-b8:#ece8f1;--mf-b9:#e5e0eb;--mf-b10:#d2cada;--mf-b11:#a49dad;--mf-b12:#57545b;--mf-glass:#494949}.mockframe.iphone17.cosmic-orange{--mf-b1:#c14e23;--mf-b2:#da6837;--mf-b3:#ea824d;--mf-b4:#f59d67;--mf-b5:#fbb885;--mf-b6:#fdcca1;--mf-b7:#fed8b6;--mf-b8:#fee0c5;--mf-b9:#fedfc6;--mf-b10:#f4ba97;--mf-b11:#d3784f;--mf-b12:#a84825;--mf-glass:#535252}.mockframe.iphone17.deep-blue{--mf-b1:#252b3b;--mf-b2:#353b4c;--mf-b3:#444b5e;--mf-b4:#585f73;--mf-b5:#727a90;--mf-b6:#8c93aa;--mf-b7:#9fa6be;--mf-b8:#aeb5cd;--mf-b9:#adb4cc;--mf-b10:#7c8399;--mf-b11:#3d4355;--mf-b12:#212736;--mf-glass:#3b3b3b}.mockframe.iphone17.landscape{width:874px;height:402px;padding:14.67px 14.33px}.mockframe.iphone17.landscape:before{width:3px;height:85.33px;margin:-42.67px 0 0;top:50%;left:5.67px}.mockframe.iphone17.landscape .dynamic-island{width:36px;height:124.67px;margin:-62.33px 0 0;top:50%;left:28.67px}.mockframe.iphone17.landscape .dynamic-island:before{width:34px;height:78px;top:auto;bottom:.33px;left:1px}.mockframe.iphone17.landscape .dynamic-island:after{width:22px;height:65.67px;top:auto;bottom:6.67px;left:7px}.mockframe.iphone17.landscape .dynamic-island .camera{top:13px;left:13px;right:auto}.mockframe.iphone17.landscape .action{width:41.67px;left:185px}.mockframe.iphone17.landscape .volume{width:67.67px;left:257.33px}.mockframe.iphone17.landscape .sleep{width:106.67px;left:280.67px}.mockframe.iphone18pro{width:402px;height:874px;box-shadow:inset 0 0 0 .667px var(--mf-b1),inset 0 0 0 1.333px var(--mf-b2),inset 0 0 0 2px var(--mf-b3),inset 0 0 0 2.667px var(--mf-b4),inset 0 0 0 3.333px var(--mf-b5),inset 0 0 0 4px var(--mf-b6),inset 0 0 0 4.333px var(--mf-b7),inset 0 0 0 4.667px var(--mf-b8),inset 0 0 0 5px var(--mf-b9),inset 0 0 0 5.333px var(--mf-b10),inset 0 0 0 5.667px var(--mf-b11),inset 0 0 0 6.333px var(--mf-b12),inset 0 0 3px 9.3px var(--mf-glass);--mf-b1:#141314;--mf-b2:#161516;--mf-b3:#1b191b;--mf-b4:#222022;--mf-b5:#2e2c2e;--mf-b6:#444144;--mf-b7:#605d60;--mf-b8:#747173;--mf-b9:#747174;--mf-b10:#4f4c4f;--mf-b11:#272527;--mf-b12:#232223;--mf-glass:#3d3d3d;background:#000;border-radius:80.5px;padding:15.67px 15.83px}.mockframe.iphone18pro .screen{box-shadow:none;border-radius:63.6px}.mockframe.iphone18pro .dynamic-island{z-index:10;background:#000;border-radius:18px;width:94px;height:36px;margin-left:-47px;position:absolute;top:30px;left:50%}.mockframe.iphone18pro .dynamic-island .camera{top:13px;right:13px;box-shadow:0 0 0 5.5px #080a0c}.mockframe.iphone18pro:before{background:#020202;width:162px;height:2.33px;margin-left:-81px;top:6.33px}.mockframe.iphone18pro .action{height:41.67px;top:186px}.mockframe.iphone18pro .volume{height:67.67px;top:258.33px}.mockframe.iphone18pro .sleep{height:107px;top:281.67px}.mockframe.iphone18pro.silver{--mf-b1:#727272;--mf-b2:#8c8c8c;--mf-b3:#a4a4a4;--mf-b4:#b9b9b9;--mf-b5:#c9c9c9;--mf-b6:#d7d7d7;--mf-b7:#e2e2e2;--mf-b8:#e8e8e8;--mf-b9:#e8e8e8;--mf-b10:#d4d4d4;--mf-b11:#aaa;--mf-b12:#777;--mf-glass:#3d3d3d}.mockframe.iphone18pro.glacier{--mf-b1:#788598;--mf-b2:#8a97aa;--mf-b3:#9daabe;--mf-b4:#b0bccf;--mf-b5:#bfcada;--mf-b6:#cdd6e5;--mf-b7:#d9e1ed;--mf-b8:#e0e7f1;--mf-b9:#dfe6f0;--mf-b10:#cad4e2;--mf-b11:#a1adbf;--mf-b12:#6f7c8f;--mf-glass:#3d3d3d}.mockframe.iphone18pro.burgundy{--mf-b1:#341d21;--mf-b2:#392024;--mf-b3:#402529;--mf-b4:#4a2c31;--mf-b5:#58373c;--mf-b6:#70494f;--mf-b7:#8d6068;--mf-b8:#a3727a;--mf-b9:#a4737b;--mf-b10:#7e555c;--mf-b11:#503036;--mf-b12:#381f24;--mf-glass:#3d3d3d}.mockframe.iphone18pro.gold{--mf-b1:#797262;--mf-b2:#948c78;--mf-b3:#aea48c;--mf-b4:#c4b99f;--mf-b5:#d3c9b1;--mf-b6:#dfd7c3;--mf-b7:#e8e2d4;--mf-b8:#ede8dc;--mf-b9:#ede8dc;--mf-b10:#ddd4be;--mf-b11:#b4aa91;--mf-b12:#7e7766;--mf-glass:#3d3d3d}.mockframe.iphone18pro.natural-titanium{--mf-b1:#5e5a53;--mf-b2:#69645e;--mf-b3:#77716b;--mf-b4:#8d8780;--mf-b5:#afa89f;--mf-b6:#d0cac1;--mf-b7:#dfd9d0;--mf-b8:#e4ded5;--mf-b9:#dad4cb;--mf-b10:#b6afa7;--mf-b11:#7d7770;--mf-b12:#403c37;--mf-glass:#393939}.mockframe.iphone18pro.landscape{width:874px;height:402px;padding:15.83px 15.67px}.mockframe.iphone18pro.landscape:before{width:2.33px;height:162px;margin:-81px 0 0;top:50%;left:6.33px}.mockframe.iphone18pro.landscape .dynamic-island{width:36px;height:94px;margin:-47px 0 0;top:50%;left:30px}.mockframe.iphone18pro.landscape .dynamic-island .camera{top:13px;left:13px;right:auto}.mockframe.iphone18pro.landscape .action{width:41.67px;left:186px}.mockframe.iphone18pro.landscape .volume{width:67.67px;left:258.33px}.mockframe.iphone18pro.landscape .sleep{width:107px;left:281.67px}:is(.mockframe.iphone17,.mockframe.iphone18pro):before{content:"";border-radius:0 0 2px 2px;position:absolute;left:50%}:is(.mockframe.iphone17,.mockframe.iphone18pro).landscape:before{border-radius:0 2px 2px 0}:is(.mockframe.iphone17,.mockframe.iphone18pro) .dynamic-island .camera{background:radial-gradient(circle at 50% 40%,#3b3a8f 0%,#1f1c63 25%,#0d0b30 50%,#12394a 66%,#0a1118 80%,#05070a 100%);border-radius:50%;width:10px;height:10px;position:absolute}:is(.mockframe.iphone17,.mockframe.iphone18pro) .action,:is(.mockframe.iphone17,.mockframe.iphone18pro) .volume,:is(.mockframe.iphone17,.mockframe.iphone18pro) .sleep{z-index:0;position:absolute}:is(.mockframe.iphone17,.mockframe.iphone18pro) .action,:is(.mockframe.iphone17,.mockframe.iphone18pro) .volume{background:linear-gradient(to left,var(--mf-b1)0%,var(--mf-b3)25%,var(--mf-b4)50%,var(--mf-b6)68%,var(--mf-b8)80%,var(--mf-b10)100%);border-radius:1.5px 0 0 1.5px;width:3px;left:-3px;box-shadow:inset 0 1px .5px #ffffff4d,inset 0 -1px .5px #ffffff4d}:is(.mockframe.iphone17,.mockframe.iphone18pro) .volume:before{content:"";border-radius:inherit;background:inherit;width:100%;height:100%;box-shadow:inherit;position:absolute;top:85.67px;left:0}:is(.mockframe.iphone17,.mockframe.iphone18pro) .sleep{background:linear-gradient(to right,var(--mf-b1)0%,var(--mf-b3)25%,var(--mf-b4)50%,var(--mf-b6)68%,var(--mf-b8)80%,var(--mf-b10)100%);border-radius:0 1.5px 1.5px 0;width:2.67px;right:-2.67px;box-shadow:inset 0 1px .5px #ffffff4d,inset 0 -1px .5px #ffffff4d}:is(.mockframe.iphone17,.mockframe.iphone18pro).landscape .action,:is(.mockframe.iphone17,.mockframe.iphone18pro).landscape .volume{background:linear-gradient(to bottom,var(--mf-b1)0%,var(--mf-b3)25%,var(--mf-b4)50%,var(--mf-b6)68%,var(--mf-b8)80%,var(--mf-b10)100%);border-radius:0 0 1.5px 1.5px;height:3px;top:auto;bottom:-3px;box-shadow:inset 1px 0 .5px #ffffff4d,inset -1px 0 .5px #ffffff4d}:is(.mockframe.iphone17,.mockframe.iphone18pro).landscape .volume:before{top:0;left:85.67px}:is(.mockframe.iphone17,.mockframe.iphone18pro).landscape .sleep{background:linear-gradient(to top,var(--mf-b1)0%,var(--mf-b3)25%,var(--mf-b4)50%,var(--mf-b6)68%,var(--mf-b8)80%,var(--mf-b10)100%);border-radius:1.5px 1.5px 0 0;height:2.67px;top:-2.67px;right:auto;box-shadow:inset 1px 0 .5px #ffffff4d,inset -1px 0 .5px #ffffff4d}:is(.mockframe.iphone17,.mockframe.iphone18pro)>.camera,:is(.mockframe.iphone17,.mockframe.iphone18pro) .top-bar,:is(.mockframe.iphone17,.mockframe.iphone18pro) .bottom-bar,:is(.mockframe.iphone17,.mockframe.iphone18pro) .home,:is(.mockframe.iphone17,.mockframe.iphone18pro) .sensor,:is(.mockframe.iphone17,.mockframe.iphone18pro) .speaker,:is(.mockframe.iphone17,.mockframe.iphone18pro) .sensors,:is(.mockframe.iphone17,.mockframe.iphone18pro) .more-sensors,:is(.mockframe.iphone17,.mockframe.iphone18pro) .inner,:is(.mockframe.iphone17,.mockframe.iphone18pro) .inner-shadow{display:none}.mockframe.pixel10{width:412px;height:924px;box-shadow:inset 0 0 0 .75px #0000004d,inset 0 0 2px 2.5px #ffffff29,inset 0 0 0 6px var(--mf-frame),inset 0 0 3px 7.5px #1c1c1c;--mf-frame:#4a4d4d;background:#000;border-radius:74px;padding:21.5px}.mockframe.pixel10 .screen{box-shadow:none;border-radius:50px}.mockframe.pixel10 .camera{z-index:5;background:radial-gradient(circle,#2a2c3c 0,#15161f 22%,#2b2b2e 38%,#0b0b0c 50%,#000 70%);border-radius:50%;width:28px;height:28px;margin-left:-14px;position:absolute;top:36.5px;left:50%}.mockframe.pixel10 .sleep,.mockframe.pixel10 .volume{background:var(--mf-frame);border-radius:0 2px 2px 0;width:3px;position:absolute;right:-3px;box-shadow:inset -1px 0 1px #fff3,inset 1px 0 1px #00000040}.mockframe.pixel10 .sleep{height:75.3px;top:269.7px}.mockframe.pixel10 .volume{height:131.7px;top:390.6px}.mockframe.pixel10.frost{--mf-frame:#d1d8ed}.mockframe.pixel10.indigo{--mf-frame:#5585e0}.mockframe.pixel10.lemongrass{--mf-frame:#dfe1c3}.mockframe.pixel10.porcelain{--mf-frame:#e8e5e1}.mockframe.pixel10.mint{--mf-frame:#afdbc5}.mockframe.pixel10.rose{--mf-frame:#e8c4c4}.mockframe.pixel10.landscape{width:924px;height:412px}.mockframe.pixel10.landscape .camera{margin:-14px 0 0;top:50%;left:36.5px}.mockframe.pixel10.landscape .sleep,.mockframe.pixel10.landscape .volume{border-radius:2px 2px 0 0;height:3px;top:-3px;right:auto;box-shadow:inset 0 1px 1px #fff3,inset 0 -1px 1px #00000040}.mockframe.pixel10.landscape .sleep{width:75.3px;left:269.7px}.mockframe.pixel10.landscape .volume{width:131.7px;left:390.6px}.mockframe.pixel10 .top-bar,.mockframe.pixel10 .bottom-bar,.mockframe.pixel10 .sensor,.mockframe.pixel10 .speaker,.mockframe.pixel10 .sensors,.mockframe.pixel10 .more-sensors,.mockframe.pixel10 .inner-shadow,.mockframe.pixel10 .home,.mockframe.pixel10 .inner{display:none}.mockframe.galaxy-s25{width:360px;height:780px;box-shadow:inset 0 0 0 .75px #0000004d,inset 0 0 1.5px 1.5px #ffffff24,inset 0 0 0 5.5px var(--mf-frame),inset 0 0 2px 6.5px #1a1a1a;--mf-frame:#3a3e48;background:#000;border-radius:49px;padding:12.5px}.mockframe.galaxy-s25 .screen{box-shadow:none;border-radius:36px}.mockframe.galaxy-s25 .camera{z-index:5;background:radial-gradient(circle,#1e2030 0,#0d0e16 35%,#030304 60%,#000 100%);border-radius:50%;width:16px;height:16px;margin-left:-8px;position:absolute;top:23.5px;left:50%}.mockframe.galaxy-s25 .speaker{z-index:4;background:#0a0a0a;border-radius:0 0 1.5px 1.5px;width:55px;height:1.5px;margin-left:-27.5px;position:absolute;top:5.5px;left:50%}.mockframe.galaxy-s25 .sleep,.mockframe.galaxy-s25 .volume{background:var(--mf-frame);border-radius:0 2px 2px 0;width:2.5px;position:absolute;right:-2.5px;box-shadow:inset -1px 0 1px #ffffff2e,inset 1px 0 1px #00000040}.mockframe.galaxy-s25 .volume{height:109.4px;top:146.7px}.mockframe.galaxy-s25 .sleep{height:59.9px;top:308.9px}.mockframe.galaxy-s25.icy-blue{--mf-frame:#bdc4d5}.mockframe.galaxy-s25.navy{--mf-frame:#283a5e}.mockframe.galaxy-s25.mint{--mf-frame:#bdcfc3}.mockframe.galaxy-s25.silver-shadow,.mockframe.galaxy-s25.silver{--mf-frame:#a7a8ab}.mockframe.galaxy-s25.coral-red{--mf-frame:#ea646b}.mockframe.galaxy-s25.pink-gold{--mf-frame:#e8d7cd}.mockframe.galaxy-s25.phantom-black{--mf-frame:#2a2a2c}.mockframe.galaxy-s25.landscape{width:780px;height:360px}.mockframe.galaxy-s25.landscape .camera{margin:-8px 0 0;top:50%;left:23.5px}.mockframe.galaxy-s25.landscape .speaker{border-radius:0 1.5px 1.5px 0;width:1.5px;height:55px;margin:-27.5px 0 0;top:50%;left:5.5px}.mockframe.galaxy-s25.landscape .sleep,.mockframe.galaxy-s25.landscape .volume{border-radius:2px 2px 0 0;height:2.5px;top:-2.5px;right:auto;box-shadow:inset 0 1px 1px #ffffff2e,inset 0 -1px 1px #00000040}.mockframe.galaxy-s25.landscape .volume{width:109.4px;left:146.7px}.mockframe.galaxy-s25.landscape .sleep{width:59.9px;left:308.9px}.mockframe.galaxy-s25 .top-bar,.mockframe.galaxy-s25 .bottom-bar,.mockframe.galaxy-s25 .sensor,.mockframe.galaxy-s25 .sensors,.mockframe.galaxy-s25 .more-sensors,.mockframe.galaxy-s25 .inner-shadow,.mockframe.galaxy-s25 .home,.mockframe.galaxy-s25 .inner{display:none}`;
  // The mockup's own, after the art: the screen waits in the theme's panel where the art's is white; and with
  // no phone the tree is its slot alone.
  const OWN = `
.mockframe .screen { background: var(--panel, #fff); }
.none, .none > .screen { display: contents; }
.none > :not(.screen) { display: none; }`;
  // The parts the art draws, in the order its own component writes them: the island holds its camera, the screen
  // the slot. Each is an element made here, none of it markup: a component writes no HTML of its own (FRAME-25).
  const PARTS = ["inner", "dynamic-island", "action", "top-bar", "sleep", "bottom-bar", "volume", "camera", "sensor", "speaker", "sensors", "more-sensors", "inner-shadow", "screen", "home"];
  function parts() {
    const part = (name, ...held) => { const e = document.createElement("div"); e.className = name; e.append(...held); return e; };
    return PARTS.map((name) => (name === "dynamic-island" ? part(name, part("camera")) : name === "screen" ? part(name, document.createElement("slot")) : part(name)));
  }
  let shared = null;
  /** The one sheet every phone's tree adopts; null where a sheet cannot be constructed. */
  function sheet() {
    if (shared) return shared;
    try { const s = new CSSStyleSheet(); s.replaceSync(ART + OWN); shared = s; } catch { shared = null; }
    return shared;
  }
  /** The phone chosen in a bar is its mockup's, so every pane and the row's proportions follow it: a pane reaches
   *  its mockup's choice through the context. */
  const CHOICE = "m-mockup:phone";
</script>

<script>
  import { untrack, getContext, setContext } from "svelte";
  import { bus as member } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";
  import { showPageLayer } from "./message-artifact.svelte";
  import Self from "./m-mockup.svelte";

  const bus = member();

  /** `source`: the piece's markdown. `doc`: a body framed whole (m-page built it), its kind `body`;
   *  `prepare(html, within)` → a promise of the html to hand over (m-page draws its diagrams, in `within`). */
  /** COMPS-20: `only`: the one of its sizes this instance draws, with no head — a pane of its side-by-side row.
   *  COMPS-26: `onSite`: a pane's `as a site` is its mockup's to open. */
  let { source = "", doc = null, prepare = null, only = null, pageName = null, onPhase = null, onNavigate = null, onSite = null } = $props();
  const inlinePages = getContext("menger:inline-pages");
  const inline = $derived(inlinePages?.() ?? false);
  const spec = $derived(doc != null ? { kind: "body", attrs: {}, html: doc } : pageSpec(source));
  const all = $derived.by(() => {
    const widths = widthsOf(spec?.attrs ?? {});
    if (inline || widths.length || spec?.kind !== "page" || spec.whole || spec.attrs.height) return widths;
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
  /** COMPS-28: the page the reader was on before this site — the nearest earlier step of the tab's history that
   *  is a page of this app and not this same site. Read from the Navigation API, which lists the tab's own steps
   *  and none that the framed page's links made; null where there is none, or no such API. */
  function before() {
    try {
      const nav = window.navigation, at = nav?.currentEntry?.index;
      if (!nav || !(at > 0)) return null;
      const here = new URL(location.href), mine = siteHash(0).split("?")[0], steps = nav.entries();
      for (let i = at - 1; i >= 0; i--) {
        const u = new URL(steps[i].url);
        if (u.origin !== here.origin || u.pathname !== here.pathname) return null;   // another document: no page of the app
        const [path, query = ""] = u.hash.split("?");
        if (path !== mine || !query.split("&").some(p => /^site(=|$)/.test(p))) return steps[i];
      }
    } catch { /* no Navigation API here */ }
    return null;
  }
  /** The page the mockup is on: the site's own address without `?site`. A step forward, so Back returns here. */
  function openHost() { site = false; if (siteAsked()) location.hash = siteHash(0); }
  /** `close` and Escape: back to the page before the site, by its key (past any step the page's own links
   *  made, which Back alone would only undo one at a time); with none before it, to the page the mockup is on. */
  function leaveSite() {
    const to = before();
    if (to) { try { window.navigation.traverseTo(to.key).committed.catch(openHost); return; } catch { /* as with none */ } }
    openHost();
  }
  function closeFull() {
    if (site) { leaveSite(); return; }
    full = null; wasFs = false;
    try { if (document.fullscreenElement) document.exitFullscreen?.()?.catch?.(() => {}); } catch { /* already out */ }
  }
  $effect(() => {
    if (!full) return;
    const fit = () => { full = screenSize(); };
    const fs = () => { if (document.fullscreenElement) { wasFs = true; fit(); } else if (wasFs) closeFull(); };
    window.addEventListener("resize", fit); document.addEventListener("fullscreenchange", fs);
    return () => { window.removeEventListener("resize", fit); document.removeEventListener("fullscreenchange", fs); };
  });
  // COMPS-28: Escape is the host's chord, declared while the page fills the tab or the screen and taken by it
  // alone (`only`), as an open image's and the code's are. A listener of the component's own heard the key
  // beside the page under it, so the ticket's own `escape` ran too and Escape from a site ended on the board.
  const filling = $derived(!!full);
  $effect(() => {
    if (!filling) return;
    return untrack(() => bus.keys({ escape: { to: () => closeFull(), label: "leave the page that fills the tab", in_inputs: true, only: true } }));
  });
  // COMPS-28: Escape pressed inside the page, as its own line tells it (KEY_HOOK): taken only from this
  // mockup's shown frame, and only while the page fills the tab or the screen.
  $effect(() => {
    if (!full || !stage) return;
    const told = (event) => {
      const frame = stage?.querySelector('iframe[data-buffer="shown"]');
      if (frame && event.source === frame.contentWindow && event.data?.type === "menger:mockup-key" && event.data.key === "Escape") closeFull();
    };
    window.addEventListener("message", told);
    return () => window.removeEventListener("message", told);
  });
  /** What the page the mockup is on is called at the site's foot. */
  const holder = () => (/^#\/(sv\/)?(t|ticket|edit)\//.test(location.hash) ? "ticket" : /^#\/(note|doc)\//.test(location.hash) ? "note" : "page");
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
    return showPageLayer(box);
  });
  let drag = $state(null);
  const sized = $derived(!!(size || own || full));
  const W = $derived(full?.w ?? own?.w ?? (size ? size.w : Math.max(1, col)));
  // COMPS-17 (the owner: "default to the height of the viewport set inside the mockup. it should show it as if
  // it's inside a phone"): a named width is a device — its screen's height unless the page names one, its body
  // drawn around the frame, and a longer page scrolls inside it.
  const device = $derived(sized && !full ? deviceOf(W) : null);
  // COMPS-27 (the owner: "make it so the phone mockup renders inside a real looking phone … we default to the
  // most recent iphone"): a phone's width is drawn in a real phone — the one chosen in the bar, else the one the
  // mockup names (`device=`), else the newest iPhone. Its edge is its own bezel, with room for its buttons.
  const above = getContext(CHOICE), mine = $state({ phone: null });
  setContext(CHOICE, mine);
  const choice = $derived(only != null && above ? above : mine);
  const named = $derived(phoneOf(choice.phone ?? spec?.attrs?.device));
  const pickPhone = (id) => { choice.phone = id; };
  const phone = $derived(device === "phone" ? named : null);
  const finish = $derived(phone ? colorOf(phone, spec?.attrs?.color) : null);
  // The phone's tree is made once for its element and kept: the screen, and so the page in it, never leaves the
  // document as the phone, its colour or its size change, or as it goes (full screen, a wider size) and returns.
  let phoneHost = $state(null);
  let art = $state(false);
  let tree = null;
  $effect(() => {
    const host = phoneHost;
    if (!host) { tree = null; art = false; return; }
    if (tree?.host === host) return;
    const css = sheet();
    if (!css || !host.attachShadow) return;
    try {
      const root = host.shadowRoot ?? host.attachShadow({ mode: "open" });
      root.adoptedStyleSheets = [css];
      const frame = document.createElement("div");
      frame.className = "none";
      frame.append(...parts());
      root.replaceChildren(frame);
      tree = { host, frame };
      art = true;
    } catch { tree = null; art = false; }
  });
  $effect(() => {
    const p = phone, c = finish, w = Wv, h = Hv;
    if (!art || !tree) return;
    tree.frame.className = p ? `mockframe ${p.cls} ${c}` : "none";
    tree.frame.style.width = p ? `${w}px` : "";
    tree.frame.style.height = p ? `${h}px` : "";
    for (const part of tree.frame.querySelectorAll(":scope > .dynamic-island, :scope > .action")) part.hidden = !p?.island;
  });
  /** A device's edges around a `w`-wide screen, the sides' then the top's and bottom's. */
  const edgesOf = (w) => { const d = deviceOf(w); return d === "phone" ? [named.bezel[1] + BUTTONS + 1, named.bezel[0]] : [EDGE[d], EDGE[d]]; };
  const edges = $derived(device ? edgesOf(W) : [0, 0]);
  const edgeX = $derived(edges[0]), edgeY = $derived(edges[1]);
  const scale = $derived(full || inline ? 1 : sized && col > 0 ? Math.min(1, col / ((drag?.w ?? W) + 2 * edgeX)) : 1);
  const framed = $derived(spec?.kind === "page" || spec?.kind === "body");
  // APP-157 (the owner, 2026-12-11: "if the mockup component can't support this make sure it does. we need to use it
  // so that we can ensure the size of the viewports are standardized"): `component="name" version="hash"` (and
  // `props`, JSON text) — the page is that kept component, not HTML of the body's.
  const stored = $derived.by(() => {
    const a = spec?.kind === "page" ? spec.attrs : null;
    if (!a?.component || !a.version) return null;
    let props = {};
    try { const given = a.props ? JSON.parse(a.props) : {}; if (given && typeof given === "object" && !Array.isArray(given)) props = given; } catch {}
    return { name: a.component, version: a.version, props };
  });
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
    const comp = stored;
    untrack(() => {
      linkedPage = null;
      const n = ++asked;
      // APP-157: a kept component, drawn as itself at the mockup's sizes — its own version's engine and code.
      if (comp) {
        if (!f) f = bus.frame(stage, { component: { version: comp.version, name: comp.name }, props: comp.props, width, height, max: LIMIT, start, title, theme: true,
          onsize: (h) => (said = h), onstate: (st) => { if (st !== "loading") phase = st; } });
        else f.update({ component: { version: comp.version, name: comp.name }, props: comp.props, width, height });
        return;
      }
      const hand = (given) => {
        if (n !== asked) return;
        const page = withMenuRelay(given) + KEY_HOOK;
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
<figure class="pf" bind:this={root} bind:clientWidth={available} data-surface="page-frame" data-mockup={only == null && framed ? "" : undefined} data-site={site ? "" : undefined} data-kind={spec.kind} data-state={framed ? visiblePhase : "note"} data-width={size?.w ?? undefined} data-device={device ?? undefined} data-phone={phone?.id}>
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
      {#each all as s, i (i)}<div class="pf-pane" style:flex={inline ? `0 0 ${s.w + 2 * edgesOf(s.w)[0]}px` : `${s.w + 2 * edgesOf(s.w)[0]} 1 0`}><Self {source} {doc} {prepare} only={i} pageName={displayedName} onNavigate={selectPage} onSite={openSite} onPhase={value => { panePhases[i] = value; }}/></div>{/each}
    </div>
  {:else}
    <div class="pf-stage" class:inline bind:clientWidth={col}>
      <div class="pf-box" bind:this={box} class:bare={spec.kind === "body" || !!device} class:held={!!drag} class:full={!!full} class:site={site} popover={site ? "manual" : undefined}
           style:width={sized ? `${Math.round((Wv + 2 * edgeX) * scale)}px` : "100%"} style:height={`${Math.round((Hv + 2 * edgeY) * scale)}px`}>
        <div class="pf-dev" data-device={device ?? undefined} style:width={sized ? `${Wv + 2 * edgeX}px` : "100%"} style:padding={phone ? `0 ${BUTTONS + 1}px` : edgeX ? `${edgeX}px` : null} style:transform={scale < 1 ? `scale(${scale})` : null}>
          <!-- One element holds the frame in a phone and out of it: the page is never moved, so never loaded again. -->
          <div class="pf-phone" bind:this={phoneHost} data-surface="phone-frame" data-phone={phone?.id} data-color={finish ?? undefined} data-art={art && phone ? "" : undefined}
               class:none={!phone} class:plain={!!phone && !art} style:padding={phone && !art ? `${phone.bezel[0]}px ${phone.bezel[1]}px` : null}>
            <div class="pf-frames" bind:this={stage} style:width={sized ? `${Wv}px` : "100%"} style:height={`${Hv}px`}></div>
          </div>
        </div>
        {#if full}{#if site}<button type="button" class="pf-close pf-host" data-action="host" title={`open the ${holder()} this page is in`} onclick={openHost}>{holder()}</button>{/if}<button type="button" class="pf-close pf-again" data-action="reload" onclick={reload}>reload</button><button type="button" class="pf-close" data-action="close-full" onclick={closeFull}>close</button>{/if}
        {#if framed && !full && only == null}{@render resizeGrip()}{/if}
      </div>
      {#if framed}
        <div class="pf-win" data-field="window" class:held={!!drag}>
          {#if only != null && !full}{@render resizeGrip()}{/if}
          <label>w <input type="number" data-field="w" min="200" max="2560" step="10" value={Wv} onchange={(e) => setSize(e.currentTarget.value, H)}/></label>
          <label>h <input type="number" data-field="h" min="120" max={LIMIT} step="10" value={Hv} onchange={(e) => setSize(W, e.currentTarget.value)}/></label>
          {#if scale < 1}<span data-field="scale">{Math.round(scale * 100)}%</span>{/if}
          {#if phone}<select data-field="phone" aria-label="The phone it is drawn in" value={phone.id} onchange={(e) => pickPhone(e.currentTarget.value)}>{#each PHONES as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select>{/if}
          {#if own}<button type="button" data-action="reset-size" onclick={() => (own = null)}>reset</button>{/if}
          <button type="button" data-action="reload" onclick={reload}>reload</button>
          {#if !inline}<button type="button" data-action="full" onclick={openFull}>full screen</button>
          <button type="button" data-action="site" onclick={openSite}>as a site</button>{/if}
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
  .pf-head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; margin: 0 0 6px; font-family: var(--font-text); font-size: 13px; color: var(--muted); }
  .pf-label { color: var(--ink); font-weight: var(--weight-strong); overflow-wrap: anywhere; }
  .pf-about { flex-basis: 100%; overflow-wrap: anywhere; }
  .pf-widths { display: inline-flex; flex-wrap: wrap; gap: 4px; }
  .pf-widths button { padding: 0 7px; font: inherit; font-size: 13px; line-height: 18px; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; }
  .pf-widths button[aria-pressed=true], .pf-widths button:global([data-sheet~=checked]) { color: var(--ink); border-color: var(--muted); background: var(--panel); }
  .pf-widths button[data-action=page][aria-pressed=true] { color: var(--bg); background: var(--ink); border-color: var(--ink); font-weight: var(--weight-strong); }
  .pf-widths button[data-action=page]:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .pf-stage { width: 100%; min-width: 0; }
  .pf-box { position: relative; max-width: 100%; overflow: hidden; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--panel); }
  .pf-stage.inline > .pf-box { max-width:none; }
  .pf-box.bare { border: 0; border-radius: 0; background: none; }
  .pf-dev { box-sizing: border-box; transform-origin: 0 0; }
  /* COMPS-19: the window — its bar and its corner are drawn only while the pointer is over the mockup, a
     control of it has the focus, or its corner is held; always where there is no pointer to hover with. */
  /* COMPS-20: side by side — a pane a size, their columns in the proportion of their widths; and the page alone, filling the screen. */
  .pf-row { display: flex; gap: 14px; align-items: flex-start; min-width: 0; }
  .pf-pane { min-width: 0; overflow-wrap: anywhere; }
  .pf-pane > :global(.pf) { margin: 0; }
  .pf-side { padding: 0 7px; font: inherit; font-size: 13px; line-height: 18px; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; }
  .pf-side[aria-pressed=true] { color: var(--ink); border-color: var(--muted); background: var(--panel); }
  .pf-box.full { position: fixed; inset: 0; z-index: 2147483000; max-width: none; border: 0; border-radius: 0; background: var(--bg); }
  .pf-close { position: fixed; top: 10px; right: 10px; z-index: 2147483001; padding: 2px 10px; font-family: var(--font-text); font-size: 13px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-md); cursor: pointer; opacity: .35; }
  .pf-close:hover, .pf-close:focus-visible { opacity: 1; }
  .pf-again { right: 72px; }
  .pf-host { right: 141px; }
  /* COMPS-26: as a site the two controls leave the page's own bar alone — at the foot, shown as it opens, then
     gone until the pointer is on them again; always shown where there is no pointer. */
  .pf-box.site { margin: 0; padding: 0; }
  /* motion-ok: a reading aid that fades by itself, not an answer to a press */
  .pf-box.site .pf-close { top: auto; bottom: 10px; animation: pf-settle 4s ease-out both; }
  /* motion-ok: stops that fade under the pointer */
  .pf-box.site .pf-close:hover, .pf-box.site .pf-close:focus-visible { animation: none; opacity: 1; }
  @keyframes pf-settle { 0%, 60% { opacity: .8; } 100% { opacity: 0; } }
  /* motion-ok: stops that fade under the pointer */
  @media (hover: none) { .pf-box.site .pf-close { animation: none; } }
  .pf-win { display: flex; flex-wrap: wrap; gap: 4px 10px; align-items: center; min-height: 26px; font-family: var(--font-text); font-size: 13px; color: var(--muted); opacity: 0; }
  .pf-win label { display: inline-flex; gap: 4px; align-items: center; }
  .pf-win input { width: 7ch; padding: 1px 4px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .pf-win select { padding: 0 4px; font: inherit; line-height: 18px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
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
  .pf-dev[data-device=tablet], .pf-dev[data-device=screen] { background: var(--ink); }
  .pf-dev[data-device] .pf-frames { overflow: hidden; background: var(--panel); }
  /* COMPS-27: the phone — its art is in its own tree; here, only that it takes its body's size, that it is
     nothing at all around a page with no phone, and the plain body of a browser that cannot draw the art. */
  .pf-phone { display: inline-block; vertical-align: top; }
  .pf-phone.none { display: contents; }
  .pf-phone.plain { background: var(--ink); border-radius: 56px; }
  .pf-phone.plain .pf-frames { border-radius: 42px; }
  .pf-dev[data-device=tablet] { border-radius: 26px; }
  .pf-dev[data-device=tablet] .pf-frames { border-radius: 12px; }
  .pf-dev[data-device=screen] { border-radius: 12px; }
  .pf-dev[data-device=screen] .pf-frames { border-radius: 3px; }
  .pf-note { margin: 0; font-family: var(--font-text); font-size: 13px; color: var(--muted); }
  .pf-src summary { cursor: pointer; font-family: var(--font-text); font-size: 13px; color: var(--muted); }
  .pf-src pre { max-height: 320px; overflow: auto; margin: 4px 0 0; padding: 8px 10px; font-family: var(--mono); font-size: 13px; white-space: pre-wrap; overflow-wrap: anywhere; background: var(--panel); border-radius: var(--radius); }
</style>

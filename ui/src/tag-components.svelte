<!-- COMPS-4: components defined in tickets, and any tag in any body drawn by its component. The owner,
     2026-11-05: "we should be able to refer to any component inside a ticket and define them in tickets,
     which would trigger a save to plexus ui!"; frames "serve as foundation for rendering other peoples ui
     elements inside your tickets".
     - **A definition** is a fence, ```component <name> (rhx, profile rhx/1) or ```component <name> html
       (a custom element's HTML and script, which only ever runs framed) — `definitions(body)`. A name is
       a tag's: lower case, with a hyphen (`x-counter`).
     - **On save** (`authorChanged(b, before, after)`, called by the editor after its amend, ticket-edit
       after its body's, a note after a pause) each definition whose text changed is `ui.author`ed: into
       the live bundle when the saver holds ui.author on `*`, else — refused `forbidden` — into their own
       namespace (`own: true`, plexus-ui's COMPS-4); an html one into the namespace always. The answer is
       kept by name (`registry.results`) and said under the block by this file's component (`DefLine`,
       `[data-surface=component-def]`), in the editor too.
     - **A tag** (`<x-name …>` — the sanitizer's `m-el data-tag` — or an `m-*` the house draws no card
       for) is looked up (`drawTags`): `ui.components` resolves it, the live bundle first, then the newest
       authored. The bundle's (ours, and a `*`-editor's: it went into the bundle) is mounted natively, a
       bound mark the engine fills (FRAME-29); anyone else's in a frame (`bus.frame`, COMPS-2): an rhx one
       from its kept version, an html one as a page. Its attributes are its props (`data-prop-*`, the
       sanitizer's), its children its `body`. A name nothing holds keeps its words and says "no component
       named x" on hover. The table follows `ui.watch`: a namespace's write (`component`) and the bundle's
       move (resolved again), so every ticket using a definition redraws with its new version.
     - **v1's definitions** (COMPS-5): a fence with no `html` is read by its content — a `<template>`, or a
       script reading `this.root`, `this.menger` or `this.attr`, is v1's custom element (`isV1`), never rhx
       (rhx drops `<template>`; its own `<script>` and `<style>` say nothing either way). v1's words after
       the name (its preview attributes) are kept as a definition's head. It is saved as plexus-ui's
       `element/1` and drawn by plexus-ui (`bus.frame(…, { element })`: an open shadow root, the script with
       `this.root` and `this.menger`, the theme, the cleanup — CONTRACT.md "An element component"). The ones
       v1's bodies held were registered by the server at start (`src/v1_components.rs`). -->
<script module>
  import { tick } from "svelte";
  import { expandableCard } from "./editor-place.svelte";
  import { childrenOf } from "./tag-source.svelte";
  export const uses = ["tickets.components", "ui.components", "ui.watch", "ui.history", "ui.author"];

  // ── definitions ────────────────────────────────────────────────────────
  const FENCE = /^ {0,3}(`{3,}|~{3,})(.*)$/;
  // COMPS-5: v1 wrote words after the name (its preview attributes, `component x-a data-field=b`).
  const DEF = /^\s*component\s+([a-z][a-z0-9]*(?:-[a-z0-9]+)+)(?:\s+(\S.*?))?\s*$/;
  /** v1's custom element (COMPS-5): a `<template>` (rhx drops one), or a script reading v1's element. */
  const V1 = /<template[\s>]|\bthis\.(?:root|menger|attr)\b/;

  /** A fence's info string as a definition's head: `{ name, html }` (`html`: the word after the name is
   *  `html`), or null. */
  export function defHead(info) {
    const m = DEF.exec(String(info ?? ""));
    if (!m) return null;
    const options = m[2] ?? "";
    let scope = "";
    for (const attr of options.matchAll(/(?:^|\s)([^\s=]+)(?:=(?:"([^"]*)"|'([^']*)'|([^\s]*)))?/g)) {
      if (attr[1] === "local-only") scope = "local-only";
      if (attr[1] === "needed-by") scope = "needed-by=" + (attr[2] ?? attr[3] ?? attr[4] ?? "");
    }
    return { name: m[1], html: options.split(/\s+/)[0] === "html", scope };
  }

  /** Whether `source` is v1's custom element (COMPS-5): plexus-ui's `element/1`. */
  export const isV1 = (source) => V1.test(String(source ?? ""));

  /** The definitions in `body`, in order: `{ name, html, v1, source }` (the fence's lines, a newline after);
   *  `v1` a fence with no `html` holding v1's custom element (`isV1`), framed as html is. */
  export function definitions(body) {
    const lines = String(body ?? "").split("\n");
    const out = [];
    for (let i = 0; i < lines.length; i++) {
      const open = FENCE.exec(lines[i]);
      if (!open) continue;
      const ch = open[1][0], len = open[1].length;
      let k = i + 1;
      for (; k < lines.length; k++) {
        const c = /^ {0,3}(`{3,}|~{3,})\s*$/.exec(lines[k]);
        if (c && c[1][0] === ch && c[1].length >= len) break;
      }
      const head = defHead(open[2]);
      if (head) {
        const source = lines.slice(i + 1, k).join("\n") + "\n";
        const v1 = !head.html && isV1(source);
        out.push({ name: head.name, scope: head.scope, html: head.html || v1, v1, source });
      }
      i = k;
    }
    return out;
  }

  /** The definitions of `after` that `before` does not hold as they are (new, or their text changed). */
  export function changed(before, after) {
    const was = new Map(definitions(before).map((d) => [d.name, d]));
    return definitions(after).filter((d) => was.get(d.name)?.source !== d.source || was.get(d.name)?.html !== d.html || was.get(d.name)?.v1 !== d.v1 || was.get(d.name)?.scope !== d.scope);
  }

  // ── the table: what a name resolves to, and what each save answered ─────
  const listeners = new Set();
  // COMPS-5: told after the flush (Svelte's tick(), COMPS-7), never inside the caller's effect — a listener that reads and writes its
  // own state there (the definition line's `tick++`) made that effect depend on what it wrote, and the page
  // looped until Svelte gave up the flush (`effect_update_depth_exceeded`), dropping the effects behind it.
  let saying = false;
  const say = () => {
    if (saying) return;
    saying = true;
    tick().then(() => { saying = false; for (const f of [...listeners]) f(); });
  };
  /** `table`: name → `ui.components`' row; `results`: name → the last save's answer on this page
   *  (`{ state: saving | authored | refused, source, version, own, reason, message, line }`).
   *  SHELL.176-7 (the owner, 2026-11-17: "menger takes forever on mobile to load a page"): the table is
   *  kept for the page's life and holds only the names asked — `names`, every name a tag or a definition on
   *  screen wanted; `fresh`, those answered since the watch was last taken up (a name answered and not in
   *  `table` is one nothing holds); `asking`, those out now. The whole table (556 KB on the tracker) is
   *  never read. */
  export const registry = { table: new Map(), results: new Map(), names: new Set(), fresh: new Set(), asking: new Set(), wanted: false, bus: null };
  export function listen(fn) { listeners.add(fn); return () => listeners.delete(fn); }
  /** This file's components mounted now; and each namespace write taken (`name` → `version:at`), once. */
  let mounted = 0;
  const heard = new Map();

  /** A name `ui.components` takes (plexus-ui's component name); any other is one nothing holds. */
  const NAMED = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)+$/;
  /** Asked for by a tag or a definition on screen, by its names: this file's component asks for those not
   *  yet answered, then. */
  export function want(names = []) {
    let more = !registry.wanted;
    registry.wanted = true;
    for (const n of names) {
      if (registry.names.has(n)) continue;
      registry.names.add(n);
      if (!NAMED.test(n) || n.length > 64) registry.fresh.add(n);
      more = true;
    }
    if (more) say();
  }
  /** The names wanted and not answered since the watch was taken up, nor out now. */
  export const missing = () => [...registry.names].filter((n) => !registry.fresh.has(n) && !registry.asking.has(n));
  /** The table's rows, from this file's component: `asked`, the names a read asked (each answered or held by
   *  none), its rows; or, with no `asked`, a namespace write the watch says. */
  export function took(rows, asked = null) {
    for (const n of asked ?? []) { registry.table.delete(n); registry.fresh.add(n); registry.asking.delete(n); }
    for (const row of rows) if (row?.name) { registry.table.set(row.name, row); registry.fresh.add(row.name); }
    say();
  }
  /** Whether `name` has been answered (held, or held by none) on this page. */
  export const known = (name) => registry.table.has(name) || registry.fresh.has(name);

  /** What `name` draws as now: `{ mode: native | framed | unknown | pending, row }`. A row kept from before
   *  draws while its name is asked again. */
  export function lookup(name) {
    const row = registry.table.get(name);
    if (row) return { mode: row.native ? "native" : "framed", row };
    return { mode: registry.fresh.has(name) ? "unknown" : "pending", row: null };
  }

  // ── on save ────────────────────────────────────────────────────────────
  const first = (r) => (r?.events ?? []).find((e) => e && (e.type === "authored" || e.type === "refused" || e.type === "error")) ?? null;

  // One replacement stream for all tags in a ticket. The last tag releases it.
  const byBus = new WeakMap();
  export function followPlacement(b, id) {
    let placements = byBus.get(b);
    if (!placements) { placements = new Map(); byBus.set(b, placements); }
    let p = placements.get(id);
    if (!p) {
      p = { users: 0, rows: new Map(), ambiguous: new Set(), ready: false };
      placements.set(id, p);
      p.stream = b.stream("tickets.components", { id, watch: true }, item => {
        if (placements.get(id) !== p || item.type === "progress") return;
        const e = item.type === "data" ? item.content : null;
        p.ready = true;
        p.rows = new Map((e?.components ?? []).map(r => [r.name, r]));
        p.ambiguous = new Set(e?.ambiguous ?? []);
        say();
      });
    }
    p.users++;
    return { placement: p, stop() {
      if (--p.users === 0) { placements.delete(id); p.stream.stop(); }
    } };
  }

  /** Each definition `after` changed from `before`, `ui.author`ed in turn (one at a time: a live author
   *  moves the pointer the next is built on); answered by name in `registry.results`. */
  export async function authorChanged(b, before, after) {
    const defs = changed(before, after).filter(d => !d.scope);
    if (!defs.length || !b) return [];
    want(defs.map((d) => d.name));
    for (const d of defs) registry.results.set(d.name, { state: "saving", source: d.source });
    say();
    const out = [];
    for (const d of defs) {
      const src = { name: d.name, source: d.source, ...(d.v1 ? { profile: "element/1" } : d.html ? { profile: "html/1" } : {}) };
      let e = null;
      try {
        if (!d.html) e = first(await b.call("ui.author", { sources: [src] }));
        // Not held on `*`: the saver's own namespace (an html one goes there always).
        if (d.html || (e?.type === "refused" && e.reason === "forbidden")) e = first(await b.call("ui.author", { sources: [src], own: true }));
      } catch (err) {
        e = { type: "error", message: String(err?.message ?? err) };
      }
      const res = e?.type === "authored"
        ? { state: "authored", source: d.source, version: e.version, own: !!e.own }
        : { state: "refused", source: d.source, reason: e?.reason ?? "error", message: e?.message ?? "no answer", line: e?.line ?? null };
      registry.results.set(d.name, res);
      out.push({ name: d.name, ...res });
      say();
    }
    return out;
  }

  // ── tags ───────────────────────────────────────────────────────────────
  /** The house's marks ticket-view draws as cards or inline (never looked up). */
  let houseMarks = new Set();
  export function houseOwns(set) { houseMarks = new Set(set); }

  /** The section's own names and the engine's (FRAME-29's `MARK_NAMES`): never a prop through a mark. */
  const MARK_NAMES = new Set(["slot", "component", "version", "layout", "failed", "css", "refused"]);
  /** A tag's props: its attributes (`data-prop-x` → `x`, `data-id` → `id`, another `data-x` → `x`, the
   *  house's words as they are), and its children's words as `body` unless an attribute says one. */
  function propsOf(e, inner) {
    const props = {};
    for (const a of e.attributes) {
      const n = a.name;
      if (n === "data-tag" || n === "data-caption" || n === "class" || n === "title" && e.dataset.unknown != null) continue;
      const k = n.startsWith("data-prop-") ? n.slice(10) : n.startsWith("data-") ? n.slice(5) : n;
      if (k && !(k in props)) props[k] = a.value;
    }
    if (!("body" in props) && inner.trim()) props.body = inner;
    return props;
  }
  /** A ticket's before/after comparison. Each pane is a native bound mark pinned to its version. */
  export function drawComparison(el, ticket) {
    const props = propsOf(el, "");
    const disposers = [];
    const child = (parent, tag, text) => {
      const elem = document.createElement(tag);
      if (text != null) elem.textContent = text;
      parent.appendChild(elem);
      return elem;
    };
    const comparison = child(el, "section");
    comparison.setAttribute("aria-label", "Component comparison");
    comparison.dataset.surface = "design-compare";
    for (const label of ["Before", "After"]) {
      const side = label.toLowerCase();
      const version = props[side];
      const name = props[side + "name"] || props.of;
      const pane = child(comparison, "section");
      pane.setAttribute("aria-label", label);
      const head = child(pane, "header");
      child(head, "strong", label);
      if (!version && side === "after") {
        child(pane, "p", "The after example will appear when the change is ready.");
        continue;
      }
      if (!NAMED.test(name ?? "") || !/^[0-9a-f]{64}$/.test(version ?? "")) {
        child(pane, "p", "Choose a component and a full version hash for this example.");
        continue;
      }
      child(head, "code", version.slice(0, 8)).title = version;
      const canvas = child(pane, "div");
      canvas.className = "dc-canvas";
      const mark = child(canvas, "div");
      const status = child(canvas, "p", "Loading " + name + "…");
      status.setAttribute("role", "status");
      const unavailable = (message) => {
        canvas.classList.add("dc-compact");
        status.textContent = message;
        if (ticket) {
          const link = child(status, "a", "Open ticket in its own tab ↗");
          link.href = "#/ticket/" + encodeURIComponent(ticket);
          link.target = "_blank";
          link.rel = "noopener";
        }
      };
      try {
        const values = JSON.parse(props[side + "props"] || "{}");
        if (!values || Array.isArray(values) || typeof values !== "object") throw new Error();
        for (const [key, val] of Object.entries(values)) {
          if (!/^[a-z][a-z0-9-]*$/.test(key) || MARK_NAMES.has(key)) throw new Error();
          if (val != null) mark.setAttribute("data-" + key, typeof val === "object" ? JSON.stringify(val) : String(val));
        }
      } catch {
        unavailable("This example needs a JSON object with valid component props.");
        continue;
      }
      if (el.closest(name)) {
        unavailable("This component already surrounds the comparison.");
        continue;
      }
      mark.setAttribute("data-slot", "compare-" + side);
      mark.setAttribute("data-component", name);
      mark.setAttribute("data-version", version);
      const stop = () => {
        observer.disconnect();
        clearTimeout(timer);
      };
      const inspect = () => {
        if (mark.hasAttribute("data-failed") || mark.querySelector(":scope > [data-failed]")) {
          unavailable("This component version could not be loaded.");
          stop();
        } else if (mark.firstElementChild) {
          status.hidden = true;
          canvas.classList.remove("dc-compact");
          stop();
        }
      };
      const observer = new MutationObserver(inspect);
      observer.observe(mark, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-failed"] });
      const timer = setTimeout(() => {
        if (!mark.firstElementChild) unavailable("This component version could not be loaded.");
      }, 10000);
      disposers.push(stop);
    }
    el.dataset.tagDrawn = "native";
    el.classList.remove("any", "any-inline");
    el.removeAttribute("data-caption");
    return () => { for (const dispose of disposers) dispose(); comparison.remove(); };
  }

  const esc = (t) => String(t).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  /** An html component's frame document: its props as `window.props` (and `plexus.props`), its source. */
  function htmlDoc(name, source, props) {
    const json = JSON.stringify(props).replace(/</g, "\\u003c");
    return `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>${esc(name)}</title>`
      + `<script>window.props = ${json};<\/script></head><body>\n${source}\n</body></html>`;
  }
  let slotSeq = 0;

  /** COMPS-16: a drawn tag's children as structure, from the DOM the markdown made (a tag drawn from its
   *  source takes tag-source's `childrenOf` instead): `{ tag, attrs: [[name, value], …], text }`. */
  function kidsOf(e) {
    const out = [];
    for (const c of e.children) {
      const tag = c.localName === "m-el" ? c.getAttribute("data-tag") : c.localName;
      if (!tag?.includes("-")) continue;
      const attrs = [];
      for (const a of c.attributes) if (a.name !== "data-tag") attrs.push([a.name.startsWith("data-prop-") ? a.name.slice(10) : a.name, a.value]);
      out.push({ tag, attrs, text: c.textContent ?? "" });
    }
    return out;
  }

  /** Every tag under `node` drawn by its component (framed through the page's bus, the one this file's
   *  component holds), kept so as the table moves; `{ destroy }`. COMPS-16: `ctx` is what the framer knows —
   *  `src` (`{ name, n, source }`: the block-form tag this node draws, its own text and its place among the
   *  body's tags of its name, ticket-view's `blocks()`) and `of` (`{ kind: ticket | note, id, editor }`: the
   *  body it sits in, from the context ticket-body and editor-body give). A native tag is handed them as
   *  props — `source`, `n`, `ticket` or `note`, `editor` — and its `children` as structure, always. */
  /** COMPS-23: a block-form tag's words from its source (its open and close lines are all the page draws of it). */
  const wordsOf = (source) => String(source ?? "").split("\n").slice(1, -1).join("\n").replace(/<[^>]*>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&amp;/g, "&");
  export function drawTags(node, ctx = null) {
    const found = [];
    let srcTaken = false;
    for (const e of node.querySelectorAll("*")) {
      const tag = e.localName === "m-el" ? e.getAttribute("data-tag") : e.localName;
      if (!tag || !tag.includes("-") || houseMarks.has(tag) || e.closest("[data-tag-host]")) continue;
      if (e.parentElement?.closest("m-el, [data-tag-name]") && found.some((f) => f.e.contains(e))) continue; // a tag inside a drawn tag is its body
      const own = !srcTaken && ctx?.src?.name === tag ? ctx.src : null;
      if (own) srcTaken = true;
      found.push({ e, tag, inner: own ? wordsOf(own.source) : e.textContent ?? "", kids: own ? childrenOf(own.source) : kidsOf(e), src: own, drawn: null });
    }
    if (!found.length) return { destroy() {} };
    for (const f of found) f.e.setAttribute("data-tag-name", f.tag);
    want(found.map((f) => f.tag));
    const followed = ctx?.of?.kind === "ticket" && ctx.of.id ? followPlacement(ctx.bus, ctx.of.id) : null;
    const clear = (f) => {
      if (!f.drawn) return;
      f.drawn.frame?.destroy();
      f.drawn.host.remove();
      f.e.textContent = f.inner;
      f.drawn = null;
      f.e.removeAttribute("data-tag-drawn");
    };
    const draw = () => {
      for (const f of found) {
        const p = followed?.placement;
        const local = p?.rows.get(f.tag);
        const { mode, row } = !p ? lookup(f.tag) : !p.ready ? { mode: "pending" }
          : local ? { mode: "framed", row: local } : p.ambiguous.has(f.tag) ? { mode: "ambiguous" } : lookup(f.tag);
        const want = row ? `${mode}:${row.version}:${row.origin ?? row.author ?? ""}` : mode;
        if (f.drawn?.want === want) continue;
        clear(f);
        if (f.e.hasAttribute("data-unknown")) f.e.removeAttribute("title");
        f.e.removeAttribute("data-unknown");
        if (mode === "pending") continue;
        if (mode === "unknown" || mode === "ambiguous") {
          f.e.setAttribute("data-unknown", "");
          f.e.setAttribute("title", mode === "ambiguous" ? `Multiple tickets share ${f.tag} here` : `no component named ${f.tag}`);
          continue;
        }
        if (f.e.getAttribute("title") === `no component named ${f.tag}`) f.e.removeAttribute("title");
        const props = propsOf(f.e, f.inner);
        const host = document.createElement("div");
        host.setAttribute("data-tag-host", "");
        host.setAttribute("data-surface", "tag-component");
        host.setAttribute("data-name", f.tag);
        host.setAttribute("data-mode", mode);
        let frame = null;
        if (mode === "native") {
          // Ours: a bound mark the engine fills with the live bundle's component, its props as data-*.
          // COMPS-16: and what it sits in — its children as structure, its source and place, the body's owner.
          if (!("children" in props)) props.children = f.kids;
          if (f.src) { props.source = f.src.source; if (f.src.n != null) props.n = String(f.src.n); }
          const of = ctx?.of;
          if (of?.id) props[of.kind === "note" ? "note" : "ticket"] = String(of.id);
          if (of?.editor) props.editor = "true";
          const mark = document.createElement("div");
          mark.setAttribute("data-slot", `tag-${++slotSeq}`);
          mark.setAttribute("data-component", f.tag);
          for (const [k, v] of Object.entries(props)) {
            const n = k.toLowerCase();
            if (!MARK_NAMES.has(n) && /^[a-z][a-z0-9-]*$/.test(n)) mark.setAttribute(`data-${n}`, typeof v === "string" ? v : JSON.stringify(v));
          }
          host.appendChild(mark);
        } else {
          // Someone else's: framed — never in the page — its calls the viewer's, held to its uses.
          host.style.position = "relative";
          host.setAttribute("data-tag-version", row.version);
          host.setAttribute("data-tag-props", JSON.stringify(props));
          host.setAttribute("data-author", row.by ?? row.origin ?? row.author ?? "");
          // COMPS-5: v1's custom element is plexus-ui's to draw (element/1).
          const opts = row.profile === "element/1"
            ? { element: { name: f.tag, source: row.source ?? "" }, props, theme: true, title: f.tag }
            : row.profile === "html/1"
            ? { html: htmlDoc(f.tag, row.source ?? "", props), theme: true, title: f.tag }
            : { component: { version: row.version, name: f.tag }, props, theme: true, title: f.tag };
          try {
            const frameBus = ctx?.bus ?? registry.bus;
            if (!frameBus) throw new Error("no bus on this page to frame it with");
            frame = frameBus.frame(host, opts);
          } catch (err) {
            host.textContent = `${f.tag}: ${err?.message ?? err}`;
          }
        }
        if (row.origin) {
          const link = document.createElement("a");
          link.href = "#/t/" + row.origin;
          link.textContent = "Definition ticket";
          host.append(link);
        }
        let surface = host;
        if (ctx?.of?.kind === "note" && registry.bus) {
          surface = document.createElement("div");
          surface.className = "nm-tag-zoom";
          host.classList.add("nm-fill");
          expandableCard(surface, null, host, registry.bus)(f.tag);
        }
        f.e.replaceChildren(surface);
        f.e.setAttribute("data-tag-drawn", mode);
        f.e.classList.remove("any", "any-inline");
        f.e.removeAttribute("data-caption");
        f.drawn = { want, host: surface, frame };
      }
    };
    draw();
    const off = listen(draw);
    return { destroy() { off(); followed?.stop(); for (const f of found) clear(f); } };
  }

  /** Each ```component fence's code under `node` (in the order of `src`'s definitions) given its line;
   *  COMPS-8: the fence's code card (`.code` before its <pre>, when drawn) handed to the line, which shows it. */
  export function defLines(node, src, mountLine) {
    const defs = definitions(src);
    const codes = [...node.querySelectorAll("pre > code.language-component")];
    const placed = [];
    codes.forEach((code, k) => {
      const d = defs[k];
      if (!d) return;
      const pre = code.parentElement;
      const card = pre.previousElementSibling?.classList.contains("code") ? pre.previousElementSibling : null;
      const at = document.createElement("div");
      at.className = "def-line";
      pre.after(at);
      placed.push({ at, app: mountLine(at, d, card) });
    });
    return placed;
  }
</script>

<script>
  // The table: what the names on screen resolve to (`ui.components { names }`), kept for the page's life,
  // asked again when the bundle moves (the history's top move) and kept by each namespace write
  // (`component` on `ui.watch`) — asked only once a tag or a definition is on screen (`want`). Placed once
  // by ticket-view; no markup of its own.
  // SHELL.176-7: the watch lives while a table is mounted (and the engine's few seconds after); what was
  // answered before it was taken up again may have moved meanwhile, so a mount with none other mounted
  // asks the names on screen again as they are wanted, drawing what was kept until the answer.
  import { onDestroy, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  const b = bus();
  registry.bus ??= b;
  if (mounted++ === 0) { registry.fresh.clear(); registry.names.clear(); }
  onDestroy(() => { mounted -= 1; });
  let wanted = $state(registry.wanted);
  let need = $state(missing());
  onDestroy(listen(() => { wanted = registry.wanted; need = missing(); }));
  const writes = live({ snapshot: "ui.components", params: { names: ["x-none"] }, changes: "ui.watch", key: "name", on: { component: "upsert:." }, when: () => wanted });
  const moves = live({ snapshot: "ui.history", params: { limit: 1 }, changes: "ui.watch", key: "seq", on: { live: "upsert:." }, when: () => wanted });
  let top = null;
  /** The names given, asked once (each answered, or held by none); a refusal holds each by none. */
  function ask(names) {
    if (!names.length) return;
    for (const n of names) registry.asking.add(n);
    b.call("ui.components", { names }).then(
      (r) => took(r?.ok ? (r.events ?? []).filter((e) => e.type === "component") : [], names),
      () => took([], names),
    );
  }
  $effect(() => { const n = need; untrack(() => ask(n.filter((x) => !registry.asking.has(x) && !registry.fresh.has(x)))); });
  // Each write once (a row kept from an earlier write never undoes a read since), across mounts.
  $effect(() => {
    const fresh = writes.rows.filter((r) => r?.name && heard.get(r.name) !== `${r.version}:${r.at}`);
    for (const r of fresh) heard.set(r.name, `${r.version}:${r.at}`);
    if (fresh.length) untrack(() => took(fresh));
  });
  $effect(() => {
    const seq = Math.max(0, ...moves.rows.map((r) => Number(r.seq) || 0));
    // The bundle moved: every name kept is asked again (those on screen first drawn as they were).
    if (top !== null && seq > top) untrack(() => { const kept = [...new Set([...registry.names, ...registry.table.keys()])]; for (const n of kept) registry.fresh.delete(n); ask(kept); });
    top = Math.max(top ?? 0, seq);
  });
</script>

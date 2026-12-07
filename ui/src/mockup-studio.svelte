<!-- mockup-studio: a studio for arbitrary HTML mockups, on a canvas. Every option is laid out at
     every width at once, a row an option and a column a width, each drawn live in a sandboxed frame
     at the device's own size; the canvas pans and zooms over them and takes all the height it is
     given (a note's slot, filled). The owner, 2026-12-06: "we want to implement views that can take
     full advantage of the height. I suggest building inside a canvas that can move around."

     Its options come from a body: a `<mockup-studio>` block, each option under a line
       option: A · Requests first › A2 · Dense table   (inside an HTML comment)
     or an `<m-mockup variants>` with m-mockup's own `page: NAME` lines (COMPS-21); a comment line
       about: one line said above the option's row, never inside it
     under the name says what it shows. `›` nests an option under another. As a native component
     (a ticket's block-form tag) it is handed its own source (COMPS-16); in a note's slot the slot's
     props name the ticket whose body it reads (`{"ticket":"ACCESS-75"}`, again on Reload).

     Moving: drag the canvas, or hold Space (or turn on Move) to drag anywhere, over the frames too;
     scroll or two fingers to pan, Ctrl or ⌘ with the wheel, or a pinch, to zoom at the pointer;
     F or Fit shows everything, 1 is 100%, a row's name or an option in the bar flies to it, a frame's
     caption double-clicked fits that frame. Without Move a frame is used as the page it is.

     A frame: the engine's (`bus.frame`) in the page; inside a frame (a note's slot) the engine's
     cannot load — its document lets only the app frame it, and a slot's frame is an opaque origin —
     so a sandboxed srcdoc frame of our own, the same opaque origin, handed the theme's tokens. -->
<script module>
  export const uses = ["tickets.get"];

  const OPTION = /^\s*<!--\s*(?:option|page):\s*(.*?)\s*-->\s*$/;
  const ABOUT = /^\s*<!--\s*about:\s*(.*?)\s*-->\s*$/;
  const OPEN = /^\s*<([a-z][a-z0-9]*(?:-[a-z0-9]+)+)\b([^>]*)>\s*$/;
  const CLOSE = /^\s*<\/[a-z][a-z0-9-]*>\s*$/;
  const ATTR = /([a-zA-Z][\w:-]*)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;

  export function attrsOf(s) {
    const out = {};
    for (const m of String(s ?? "").matchAll(ATTR)) out[m[1].toLowerCase()] = m[2] ?? m[3] ?? m[4] ?? "";
    return out;
  }

  /** The tag's source as `{ attrs, options: [{ id, path, label, about, html }] }`. */
  export function studioOf(source) {
    let lines = String(source ?? "").split("\n");
    let attrs = {};
    const open = OPEN.exec(lines[0] ?? "");
    if (open) {
      attrs = attrsOf(open[2]);
      lines = lines.slice(1);
      while (lines.length && !lines[lines.length - 1].trim()) lines.pop();
      if (CLOSE.test(lines[lines.length - 1] ?? "")) lines.pop();
    }
    const found = [];
    let cur = null;
    for (const line of lines) {
      const o = OPTION.exec(line);
      if (o) {
        const path = o[1].split("›").map((s) => s.trim()).filter(Boolean);
        cur = { path, about: "", lines: [] };
        found.push(cur);
        continue;
      }
      if (!cur) continue;
      const a = cur.lines.some((l) => l.trim()) ? null : ABOUT.exec(line);
      if (a) { cur.about += (cur.about ? " " : "") + a[1]; continue; }
      cur.lines.push(line);
    }
    const options = found.filter((o) => o.path.length).map((o, i) => ({
      id: "o" + i, path: o.path, label: o.path[o.path.length - 1], about: o.about, html: o.lines.join("\n").trim(),
    }));
    return { attrs, options };
  }

  /** The first studio in a body — a `<mockup-studio>` block, else an `<m-mockup>` with pages — as its source. */
  export function blockIn(body) {
    const text = String(body ?? "");
    for (const tag of ["mockup-studio", "m-mockup"]) {
      const at = text.search(new RegExp(`^[ \\t]*<${tag}\\b`, "m"));
      if (at < 0) continue;
      const end = text.indexOf(`</${tag}>`, at);
      const block = text.slice(at, end < 0 ? text.length : end + tag.length + 3).trim();
      if (studioOf(block).options.length) return block;
    }
    return "";
  }

  const DEVICES = [[600, "Phone", 844], [1100, "Tablet", 1024], [Infinity, "Desktop", 900]];
  /** `widths` ("390,1440", "390x700,1280") as `[{ w, h, name }]`. */
  export function widthsOf(s) {
    const out = [];
    for (const part of String(s || "390,1440").split(/[,\s]+/)) {
      const m = /^(\d{3,4})(?:x(\d{3,4}))?$/.exec(part.trim());
      if (!m) continue;
      const w = +m[1];
      const [, name, h] = DEVICES.find(([max]) => w < max);
      out.push({ w, h: m[2] ? +m[2] : h, name });
    }
    return out.length ? out : [{ w: 390, h: 844, name: "Phone" }, { w: 1440, h: 900, name: "Desktop" }];
  }

  /** The page's theme as a sheet: every token its root holds, and its colour scheme. */
  export function themeCss() {
    try {
      const cs = getComputedStyle(document.documentElement);
      const out = [];
      for (let i = 0; i < cs.length; i++) if (cs[i].startsWith("--")) out.push(`${cs[i]}:${cs.getPropertyValue(cs[i]).trim()}`);
      return `:root{color-scheme:${cs.colorScheme || "normal"};${out.join(";")}}`;
    } catch { return ""; }
  }

  const BASE = "<style>html,body{margin:0}body{background:var(--bg);color:var(--ink);font-family:var(--font-text);font-size:var(--text-size);line-height:1.45}</style>";
  /** An option's HTML as a whole document: as it is when it is one, else wrapped in one. */
  export function pageDoc(html) {
    if (/^\s*(<!doctype|<html)/i.test(html)) return html;
    return '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light dark">'
      + BASE + "</head><body>" + html + "</body></html>";
  }

  /** Where each option's row and each frame sits on the canvas, in the frames' own pixels. */
  export const GAP = 100, HEAD = 200;
  export function layoutOf(options, sizes) {
    const xs = [];
    let x = 0;
    for (const s of sizes) { xs.push(x); x += s.w + GAP; }
    const width = Math.max(0, x - GAP);
    const rowH = Math.max(0, ...sizes.map((s) => s.h));
    const rows = options.map((o, i) => {
      const y = i * (HEAD + rowH + GAP);
      return { o, y, frames: sizes.map((s, j) => ({ s, x: xs[j], y: y + HEAD })) };
    });
    return { rows, width, height: Math.max(0, options.length * (HEAD + rowH + GAP) - GAP), rowH };
  }

  const DEMO = `<mockup-studio title="A demo" widths="390,1440">
<!-- option: A · A list -->
<!-- about: The plainest page: one column, a row each. -->
<main style="padding:16px;max-width:900px;margin:auto"><h1 style="font-family:var(--font-display)">People</h1><ul style="padding:0;list-style:none">${["Ada", "Grace", "Linus"].map((n) => `<li style="padding:12px 0;border-bottom:1px solid var(--line)">${n}</li>`).join("")}</ul></main>
<!-- option: A · A list › A2 · With a count -->
<!-- about: The same list, with how many there are and a button that counts. -->
<main style="padding:16px;max-width:900px;margin:auto"><h1 style="font-family:var(--font-display)">People <small style="color:var(--muted)">3</small></h1><button onclick="this.textContent='Clicked '+(++window.n||(window.n=1))">Click</button></main>
<!-- option: B · Cards -->
<!-- about: A card each, as many to a row as the width holds. -->
<main style="padding:16px;display:grid;gap:12px;grid-template-columns:repeat(auto-fill,minmax(180px,1fr))">${["Ada", "Grace", "Linus", "Barbara"].map((n) => `<div style="border:1px solid var(--line);border-radius:10px;padding:16px">${n}</div>`).join("")}</main>
</mockup-studio>`;
</script>

<script>
  import { bus as member } from "plexus-ui/host";

  let { source = "", ticket = "", note = "", props = "", title = "", widths = "" } = $props();
  const bus = member();
  const framedHere = (() => { try { return window.parent !== window; } catch { return true; } })();

  // ── where the options come from ──
  const slotProps = $derived.by(() => { try { return JSON.parse(props || "{}") ?? {}; } catch { return {}; } });
  const from = $derived(String(ticket || slotProps.ticket || ""));
  const given = $derived(!!String(source ?? "").trim());
  let fetched = $state("");
  let said = $state("");
  let turn = $state(0);
  $effect(() => {
    const id = from;
    void turn;
    if (!id || given) return;
    said = `Reading ${id}…`;
    bus.call("tickets.get", { id }).then((r) => {
      const t = r?.ok ? r.events?.find((e) => e?.type === "ticket")?.ticket : null;
      if (!t) { said = r?.message ?? `No ticket ${id}`; return; }
      fetched = blockIn(t.body);
      said = fetched ? "" : `${id} holds no studio: no <mockup-studio>, and no <m-mockup> with pages.`;
    }, (e) => (said = String(e?.message ?? e)));
  });
  const spec = $derived(studioOf(given ? source : fetched || (from ? "" : DEMO)));
  const options = $derived(spec.options);
  const allSizes = $derived(widthsOf(spec.attrs.widths || widths));
  const name = $derived(spec.attrs.title || spec.attrs.label || title || "Studio");

  // ── which widths are on the canvas ──
  let hidden = $state({});
  const sizes = $derived.by(() => { const on = allSizes.filter((s) => !hidden[s.w]); return on.length ? on : allSizes; });
  const lay = $derived(layoutOf(options, sizes));

  // ── the camera: the canvas's offset and scale ──
  let vw = $state(0), vh = $state(0);
  let cam = $state({ x: 40, y: 80, k: 0.4 });
  let fitted = false;
  let move = $state(false), space = $state(false), dragging = $state(false);
  const shield = $derived(move || space || dragging);
  const clampK = (k) => Math.min(4, Math.max(0.05, k));

  /** The camera that shows the box `b` (canvas pixels) whole, under the bar. */
  function fitBox(b, most = 1) {
    if (!vw || !vh || !b.w || !b.h) return;
    const top = 64, pad = 32;
    const k = clampK(Math.min(most, (vw - 2 * pad) / b.w, (vh - top - 2 * pad) / b.h));
    cam = { k, x: (vw - b.w * k) / 2 - b.x * k, y: top + pad + (vh - top - 2 * pad - b.h * k) / 2 - b.y * k };
  }
  const fitAll = () => fitBox({ x: 0, y: 0, w: lay.width, h: lay.height });
  const fitRow = (r) => fitBox({ x: 0, y: r.y, w: lay.width, h: HEAD + lay.rowH });
  const fitFrame = (f) => fitBox({ x: f.x, y: f.y - 40, w: f.s.w, h: f.s.h + 40 });
  $effect(() => {
    // The first time there is something to show and room to show it in: the first option, filling the width.
    if (!fitted && vw && vh && options.length) { fitted = true; fitRow(lay.rows[0]); }
  });
  function zoomAt(px, py, k) {
    k = clampK(k);
    cam = { k, x: px - ((px - cam.x) * k) / cam.k, y: py - ((py - cam.y) * k) / cam.k };
  }
  const zoomBy = (f) => zoomAt(vw / 2, vh / 2, cam.k * f);

  let view;
  function onwheel(e) {
    e.preventDefault();
    const r = view.getBoundingClientRect();
    if (e.ctrlKey || e.metaKey) zoomAt(e.clientX - r.left, e.clientY - r.top, cam.k * Math.exp(-e.deltaY * 0.0022));
    else cam = { ...cam, x: cam.x - e.deltaX, y: cam.y - e.deltaY };
  }
  // Pointers down on the canvas: one drags it, two pinch it.
  const pts = new Map();
  let pinch = null;
  function ondown(e) {
    if (e.button !== 0 && e.pointerType === "mouse") return;
    if (e.target.closest?.("button, input, select, a, [data-no-pan]")) return;
    pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
    e.currentTarget.setPointerCapture?.(e.pointerId);
    dragging = true;
    if (pts.size === 2) {
      const [a, b] = [...pts.values()];
      pinch = { d: Math.hypot(a.x - b.x, a.y - b.y), k: cam.k };
    }
  }
  function onmove(e) {
    const p = pts.get(e.pointerId);
    if (!p) return;
    const nx = e.clientX, ny = e.clientY;
    if (pts.size === 1) cam = { ...cam, x: cam.x + nx - p.x, y: cam.y + ny - p.y };
    pts.set(e.pointerId, { x: nx, y: ny });
    if (pts.size === 2 && pinch) {
      const [a, b] = [...pts.values()];
      const r = view.getBoundingClientRect();
      zoomAt((a.x + b.x) / 2 - r.left, (a.y + b.y) / 2 - r.top, pinch.k * (Math.hypot(a.x - b.x, a.y - b.y) / (pinch.d || 1)));
    }
  }
  function onup(e) {
    pts.delete(e.pointerId);
    if (pts.size < 2) pinch = null;
    if (!pts.size) dragging = false;
  }
  function onkeydown(e) {
    if (e.target.closest?.("input, textarea, select")) return;
    if (e.key === " ") { space = true; e.preventDefault(); }
    else if (e.key === "f" || e.key === "F" || e.key === "0") fitAll();
    else if (e.key === "1") zoomAt(vw / 2, vh / 2, 1);
    else if (e.key === "+" || e.key === "=") zoomBy(1.25);
    else if (e.key === "-") zoomBy(0.8);
  }
  function onkeyup(e) { if (e.key === " ") space = false; }

  /** An option drawn live at `w`×`h`, handed the next page in place. */
  function framed(node, a) {
    let f = null, last = "";
    const own = (x) => {
      const el = document.createElement("iframe");
      el.setAttribute("sandbox", "allow-scripts allow-forms");
      el.setAttribute("title", x.title || "an option");
      el.setAttribute("loading", "lazy");
      const put = (y) => {
        const doc = pageDoc(y.html), sheet = "<style>" + themeCss() + "</style>";
        el.srcdoc = /<head[^>]*>/i.test(doc) ? doc.replace(/<head[^>]*>/i, (h) => h + sheet) : sheet + doc;
      };
      put(x);
      node.appendChild(el);
      return { update: (y) => put(y), destroy: () => el.remove() };
    };
    const make = (x) => {
      f?.destroy();
      if (framedHere || typeof bus?.frame !== "function") { f = own(x); return; }
      try { f = bus.frame(node, { html: pageDoc(x.html), width: x.w, height: x.h, max: x.h, start: x.h, title: x.title, theme: true, uses: [] }); }
      catch { f = own(x); }
    };
    const keyOf = (x) => x.html + "\u0000" + x.w + "x" + x.h;
    make(a); last = keyOf(a);
    return {
      update(x) {
        const k = keyOf(x);
        if (k === last) return;
        last = k;
        if (f?.update) f.update({ html: pageDoc(x.html), width: x.w, height: x.h }); else make(x);
      },
      destroy() { f?.destroy(); f = null; },
    };
  }
</script>

<svelte:window {onkeydown} {onkeyup} onblur={() => (space = false)} />

<style>
  .ms { position: relative; height: 100%; min-height: 520px; overflow: hidden; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .view { position: absolute; inset: 0; overflow: hidden; touch-action: none; cursor: grab;
    background-image: radial-gradient(color-mix(in srgb, var(--muted) 28%, transparent) 1px, transparent 1.2px); background-size: 24px 24px; }
  .view.drag { cursor: grabbing; }
  .world { position: absolute; left: 0; top: 0; transform-origin: 0 0; will-change: transform; }
  .row-head { position: absolute; left: 0; display: flex; flex-direction: column; gap: 6px; }
  .row-head button { all: unset; cursor: pointer; font-family: var(--font-display); font-weight: var(--weight-strong, 650); font-size: 44px; line-height: 1.1; color: var(--ink); }
  .row-head button:hover { color: var(--accent); }
  .row-head p { margin: 0; color: var(--muted); font-size: 22px; line-height: 1.35; max-width: 1600px; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .board { position: absolute; }
  .cap { position: absolute; left: 0; bottom: 100%; padding-bottom: 8px; font-size: 18px; color: var(--muted); white-space: nowrap; cursor: zoom-in; user-select: none; }
  .screen { position: absolute; inset: 0; background: var(--bg); border: 1px solid var(--border, var(--line)); border-radius: 10px; overflow: hidden; box-shadow: 0 10px 40px var(--studio-shadow); }
  .screen :global(iframe) { display: block; border: 0; width: 100%; height: 100%; }
  .shield { position: absolute; inset: 0; z-index: 2; cursor: grab; }
  .drag .shield { cursor: grabbing; }
  .bar { position: absolute; top: 10px; left: 10px; right: 10px; z-index: 3; display: flex; align-items: center; gap: 8px; flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none;
    padding: 6px 8px; background: color-mix(in srgb, var(--panel, var(--bg)) 92%, transparent); border: 1px solid var(--line); border-radius: 10px; backdrop-filter: blur(8px); box-shadow: 0 4px 18px var(--studio-bar-shadow); }
  .name { font-family: var(--font-display); font-weight: var(--weight-strong, 650); white-space: nowrap; padding: 0 4px; }
  .muted { color: var(--muted); white-space: nowrap; font-size: 0.9em; }
  .sep { width: 1px; align-self: stretch; background: var(--line); flex: none; }
  .spacer { flex: 1; }
  button { font: inherit; color: var(--ink); background: var(--card, var(--bg)); border: 1px solid var(--border, var(--line)); border-radius: var(--radius-sm, 6px); padding: 3px 9px; cursor: pointer; white-space: nowrap; flex: none; }
  button:hover { background: var(--hover, var(--panel)); }
  button[aria-pressed="true"] { background: var(--accent); color: var(--bg); border-color: var(--accent); }
  button:focus-visible { outline: 2px solid var(--focus, var(--accent)); outline-offset: 1px; }
  .opt { border-color: transparent; background: transparent; }
  .pct { min-width: 3.4em; text-align: center; font-variant-numeric: tabular-nums; }
  .hint { position: absolute; left: 12px; bottom: 10px; z-index: 3; color: var(--muted); font-size: 12px; background: color-mix(in srgb, var(--bg) 80%, transparent); padding: 2px 8px; border-radius: 6px; pointer-events: none; }
  .said { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); color: var(--muted); z-index: 1; }
</style>

<section class="ms" data-surface="mockup-studio" aria-label={name}>
  <div class="view" class:drag={dragging} bind:this={view} bind:clientWidth={vw} bind:clientHeight={vh} data-field="canvas"
    {onwheel} onpointerdown={ondown} onpointermove={onmove} onpointerup={onup} onpointercancel={onup}>
    <div class="world" style:transform={`translate(${cam.x}px, ${cam.y}px) scale(${cam.k})`}>
      {#each lay.rows as r (r.o.id)}
        <div class="row-head" style:top={`${r.y}px`} style:width={`${lay.width}px`} data-option={r.o.id}>
          <button type="button" onclick={() => fitRow(r)} title="Fit this option">{r.o.path.join(" › ")}</button>
          {#if r.o.about}<p>{r.o.about}</p>{/if}
        </div>
        {#each r.frames as f (f.s.w)}
          <div class="board" style:left={`${f.x}px`} style:top={`${f.y}px`} style:width={`${f.s.w}px`} style:height={`${f.s.h}px`} data-width={f.s.w}>
            <span class="cap" role="button" tabindex="-1" ondblclick={() => fitFrame(f)} title="Double-click to fit this frame">{f.s.name} · {f.s.w}×{f.s.h}</span>
            <div class="screen" use:framed={{ html: r.o.html, w: f.s.w, h: f.s.h, title: `${r.o.label} at ${f.s.w}` }}></div>
          </div>
        {/each}
      {/each}
    </div>
    {#if shield}<div class="shield" aria-hidden="true"></div>{/if}
  </div>

  {#if said}<p class="said" role="status" data-field="said">{said}</p>{/if}

  <header class="bar" data-no-pan>
    <span class="name" data-field="title">{name}</span>
    {#if from && !given}<span class="muted">from {from}</span><button type="button" data-action="reload" onclick={() => turn++}>Reload</button>{/if}
    <span class="sep"></span>
    {#each lay.rows as r (r.o.id)}<button type="button" class="opt" data-action="option" onclick={() => fitRow(r)}>{r.o.path.join(" › ")}</button>{/each}
    <span class="spacer"></span>
    {#each allSizes as s (s.w)}<button type="button" data-action="width" aria-pressed={!hidden[s.w]} onclick={() => (hidden = { ...hidden, [s.w]: !hidden[s.w] })}>{s.name} {s.w}</button>{/each}
    <span class="sep"></span>
    <button type="button" data-action="move" aria-pressed={move} title="Drag anywhere, over the frames too (or hold Space)" onclick={() => (move = !move)}>Move</button>
    <button type="button" aria-label="Zoom out" onclick={() => zoomBy(0.8)}>−</button>
    <button type="button" class="pct" data-field="zoom" title="100%" onclick={() => zoomAt(vw / 2, vh / 2, 1)}>{Math.round(cam.k * 100)}%</button>
    <button type="button" aria-label="Zoom in" onclick={() => zoomBy(1.25)}>+</button>
    <button type="button" data-action="fit" onclick={fitAll}>Fit</button>
  </header>

  <p class="hint">Drag the canvas · Space or Move to drag over frames · ⌘/Ctrl + scroll or pinch to zoom · F fits all</p>
</section>

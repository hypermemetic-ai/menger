<!-- mockup-studio: a studio for arbitrary HTML mockups. Written in a body as a block-form tag, its
     options inside it, each a page of any HTML (a whole document, or a fragment wrapped in one that
     wears the app's tokens), opened by a comment line naming it:

       <mockup-studio title="Users page" widths="390,768,1440">
       <!-- option: A · Requests first › A2 · Dense table --(end)
       <!-- about: one line said above the frame, never inside it --(end)
       …the page…
       </mockup-studio>

     (each comment line ends in a plain HTML comment close, written here as --(end) so this one stays open)

     `›` nests an option under another (or under a group no option names), so the options read as a
     tree, as hyperforge-decision-tree's decisions do. Each is drawn in a sandboxed frame (plexus-ui's
     `bus.frame`: scripts run, nothing of the app is reachable) at one of `widths` (default 390 and
     1440; `WxH` names a height), scaled down to the column; Side by side draws every option at once
     at that width; Full screen is the desktop view, the studio over the whole window (Escape closes).
     As a native component in the bundle it is handed the tag's own source (COMPS-16), so nothing in
     the HTML is lost to the body's sanitizer. Drawn with no source (a note's slot) it shows a demo. -->
<script module>
  export const uses = ["tickets.get"];

  // An option opens on `option: A › B` — or on m-mockup's own `page: NAME` (COMPS-21), so a ticket's
  // `<m-mockup variants>` is a studio's source as it stands.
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

  /** The options as a tree: `[{ key, label, option?, children }]`, a path's segments its nodes. */
  export function treeOf(options) {
    const root = { children: [] };
    for (const o of options) {
      let at = root;
      o.path.forEach((seg, i) => {
        const key = o.path.slice(0, i + 1).join(" › ");
        let next = at.children.find((c) => c.key === key);
        if (!next) { next = { key, label: seg, option: null, children: [] }; at.children.push(next); }
        if (i === o.path.length - 1) next.option = o;
        at = next;
      });
    }
    return root.children;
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

  /** The theme's tokens as a sheet: every custom property this document's root rules set, read from its
   *  sheets (a frame holds the app's tokens in its own), so a frame made by hand wears them too. */
  export function tokenSheet() {
    let out = "";
    try {
      for (const s of document.styleSheets) {
        let rules;
        try { rules = s.cssRules; } catch { continue; }
        for (const r of rules) {
          if (r.selectorText && /(^|,)\s*(:root|html)\s*(,|$)/.test(r.selectorText) && r.cssText.includes("--")) out += r.cssText + "\n";
          else if (r.media && r.cssRules) for (const q of r.cssRules) if (q.selectorText && /(:root|html)/.test(q.selectorText) && q.cssText.includes("--")) out += `@media ${r.media.mediaText}{${q.cssText}}\n`;
        }
      }
    } catch {}
    const cs = getComputedStyle(document.documentElement);
    const own = [];
    for (let i = 0; i < cs.length; i++) if (cs[i].startsWith("--")) own.push(`${cs[i]}:${cs.getPropertyValue(cs[i])}`);
    if (own.length) out += `:root{${own.join(";")}}`;
    return out;
  }

  const BASE = "<style>html,body{margin:0}body{background:var(--bg);color:var(--ink);font-family:var(--font-text);font-size:var(--text-size);line-height:1.45}</style>";
  /** An option's HTML as a whole document: as it is when it is one, else wrapped in one. */
  export function pageDoc(html) {
    if (/^\s*(<!doctype|<html)/i.test(html)) return html;
    return '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light dark">'
      + BASE + "</head><body>" + html + "</body></html>";
  }

  const DEMO = `<mockup-studio title="A demo" widths="390,768,1440">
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

  // In a note's slot the slot's props say which ticket holds the options (`{"ticket":"ACCESS-75"}`); the
  // studio reads that ticket's body and draws the first studio in it, again on Reload.
  const slotProps = $derived.by(() => { try { return JSON.parse(props || "{}") ?? {}; } catch { return {}; } });
  const from = $derived(String(ticket || slotProps.ticket || ""));
  let fetched = $state("");
  let said = $state("");
  let turn = $state(0);
  $effect(() => {
    const id = from;
    void turn;
    if (!id || String(source ?? "").trim()) return;
    said = `Reading ${id}…`;
    bus.call("tickets.get", { id }).then((r) => {
      const t = r?.ok ? r.events?.find((e) => e?.type === "ticket")?.ticket : null;
      if (!t) { said = r?.message ?? `No ticket ${id}`; return; }
      fetched = blockIn(t.body);
      said = fetched ? "" : `${id} holds no studio: no <mockup-studio>, and no <m-mockup> with pages.`;
    }, (e) => (said = String(e?.message ?? e)));
  });
  const spec = $derived(studioOf(String(source ?? "").trim() ? source : fetched || (from ? "" : DEMO)));
  const options = $derived(spec.options);
  const tree = $derived(treeOf(options));
  const sizes = $derived(widthsOf(spec.attrs.widths || widths));
  const name = $derived(spec.attrs.title || spec.attrs.label || title || "Studio");

  let picked = $state(null);
  const chosen = $derived(options.find((o) => o.id === picked) ?? options[0] ?? null);
  let sizePick = $state(null);
  let compare = $state(false);
  let full = $state(false);
  let col = $state(0);
  let mainW = $state(0);
  let winH = $state(900);

  const wide = $derived(col >= 760);
  const sizeIdx = $derived(sizePick ?? (col && col < 600 ? 0 : sizes.length - 1));
  const size = $derived(sizes[Math.min(sizeIdx, sizes.length - 1)]);
  const fit = (avail, w, h) => Math.min(1, avail > 0 ? avail / w : 1, full ? Math.max(0.1, (winH - 120) / h) : 1);
  // The column's own width, inside its padding (12px each side) and the box's border.
  const inner = $derived(Math.max(0, mainW - 26));
  const scale = $derived(size ? fit(inner, size.w, size.h) : 1);
  const cols = $derived(Math.max(1, Math.min(options.length, size && size.w < 600 ? Math.floor((inner + 12) / 260) : Math.floor((inner + 12) / 420)) || 1));
  const paneW = $derived(Math.max(120, (inner - (cols - 1) * 12) / cols - 2));
  const paneScale = $derived(size ? Math.min(1, paneW / size.w) : 1);

  function pick(o) { picked = o.id; compare = false; }
  function step(d) {
    const i = options.findIndex((o) => o.id === chosen?.id);
    const next = options[(i + d + options.length) % options.length];
    if (next) picked = next.id;
  }
  function onkey(ev) {
    if (ev.key === "Escape" && full) { full = false; ev.preventDefault(); return; }
    if (ev.target?.closest?.("input, textarea, select")) return;
    if (ev.key === "ArrowDown" || ev.key === "j") { step(1); ev.preventDefault(); }
    else if (ev.key === "ArrowUp" || ev.key === "k") { step(-1); ev.preventDefault(); }
  }

  /** An option drawn in a frame of the engine's, at `w`×`h`; handed the next page or size in place. */
  function framed(node, a) {
    let f = null;
    let last = null;
    // The engine's frame where the page has one; inside a frame (a note's slot) a sandboxed frame of
    // our own, the same opaque origin, handed the theme's tokens before the option's own styles.
    const own = (x) => {
      const el = document.createElement("iframe");
      el.setAttribute("sandbox", "allow-scripts allow-forms");
      el.setAttribute("title", x.title || "an option");
      const put = (y) => {
        const doc = pageDoc(y.html), sheet = "<style>" + tokenSheet() + "</style>";
        el.srcdoc = /<head[^>]*>/i.test(doc) ? doc.replace(/<head[^>]*>/i, (h) => h + sheet) : sheet + doc;
      };
      put(x);
      node.appendChild(el);
      return { update: (y) => put(y), destroy: () => el.remove() };
    };
    const make = (x) => {
      f?.destroy();
      try {
        f = typeof bus?.frame === "function"
          ? bus.frame(node, { html: pageDoc(x.html), width: x.w, height: x.h, max: x.h, start: x.h, title: x.title, theme: true, uses: [] })
          : own(x);
      } catch { f = own(x); }
    };
    const keyOf = (x) => x.html + "\u0000" + x.w + "x" + x.h;
    make(a); last = keyOf(a);
    return {
      update(x) {
        const k = keyOf(x);
        if (k === last) return;
        last = k;
        if (f?.update) f.update({ html: pageDoc(x.html), width: x.w, height: x.h });
        else make(x);
      },
      destroy() { f?.destroy(); f = null; },
    };
  }
</script>

<svelte:window onkeydown={(e) => full && e.key === "Escape" && (full = false)} bind:innerHeight={winH} />

<style>
  .ms { --gap: 12px; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); border: 1px solid var(--line); border-radius: var(--radius, 10px); overflow: hidden; }
  .ms.full { position: fixed; inset: 0; z-index: 1000; border: 0; border-radius: 0; display: flex; flex-direction: column; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 10px 12px; border-bottom: 1px solid var(--line); background: var(--panel, var(--bg)); }
  .name { font-family: var(--font-display); font-weight: var(--weight-strong, 600); }
  .count { color: var(--muted); font-size: 0.9em; }
  .spacer { flex: 1; }
  .group { display: inline-flex; border: 1px solid var(--border, var(--line)); border-radius: var(--radius-sm, 6px); overflow: hidden; }
  .group button { border: 0; border-radius: 0; }
  .group button + button { border-left: 1px solid var(--border, var(--line)); }
  button { font: inherit; color: var(--ink); background: var(--card, var(--bg)); border: 1px solid var(--border, var(--line)); border-radius: var(--radius-sm, 6px); padding: 4px 10px; cursor: pointer; }
  button:hover { background: var(--hover, var(--panel)); }
  button[aria-pressed="true"] { background: var(--accent); color: var(--bg); border-color: var(--accent); }
  button:focus-visible { outline: 2px solid var(--focus, var(--accent)); outline-offset: 1px; }
  .body { display: grid; grid-template-columns: 1fr; min-height: 0; }
  .body.wide { grid-template-columns: 240px 1fr; }
  .full .body { flex: 1; overflow: auto; }
  .rail { border-bottom: 1px solid var(--line); padding: 8px; overflow: auto; }
  .wide .rail { border-bottom: 0; border-right: 1px solid var(--line); max-height: none; }
  .rail ul { list-style: none; margin: 0; padding: 0; }
  .rail ul ul { padding-left: 14px; border-left: 1px dashed var(--line); margin-left: 8px; }
  .rail:not(.tall) > ul { display: flex; gap: 6px; overflow-x: auto; }
  .rail:not(.tall) ul ul { display: contents; }
  .rail .opt { display: block; width: 100%; text-align: left; border-color: transparent; background: transparent; padding: 6px 8px; white-space: nowrap; }
  .rail.tall .opt { white-space: normal; }
  .rail .opt[aria-current="true"] { background: var(--row-sel, var(--panel)); border-color: var(--accent); }
  .rail .grp { display: block; color: var(--muted); font-size: 0.85em; padding: 6px 8px 2px; }
  .main { padding: var(--gap); min-width: 0; }
  .about { margin: 0 0 10px; color: var(--muted); }
  .about b { color: var(--ink); margin-right: 6px; }
  .box { position: relative; overflow: hidden; margin: 0 auto; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); }
  .screen { position: absolute; top: 0; left: 0; transform-origin: 0 0; }
  .screen :global(iframe) { display: block; border: 0; width: 100%; height: 100%; }
  .pct { position: absolute; right: 6px; bottom: 6px; font-size: 11px; color: var(--muted); background: var(--bg); border-radius: 4px; padding: 0 4px; }
  .grid { display: grid; gap: var(--gap); align-items: start; }
  .pane { min-width: 0; }
  .pane > button { display: block; width: 100%; text-align: left; margin-bottom: 6px; }
  .empty { color: var(--muted); padding: 24px; }
</style>

{#snippet branch(nodes)}
  <ul>
    {#each nodes as n (n.key)}
      <li>
        {#if n.option}
          <button type="button" class="opt" data-option={n.option.id} aria-current={!compare && chosen?.id === n.option.id} onclick={() => pick(n.option)}>{n.label}</button>
        {:else}
          <span class="grp">{n.label}</span>
        {/if}
        {#if n.children.length}{@render branch(n.children)}{/if}
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet stage(o, s, k)}
  <div class="box" style:width={`${Math.round(s.w * k)}px`} style:height={`${Math.round(s.h * k)}px`}>
    <div class="screen" style:width={`${s.w}px`} style:height={`${s.h}px`} style:transform={k < 1 ? `scale(${k})` : null}
      use:framed={{ html: o.html, w: s.w, h: s.h, title: o.label }}></div>
    {#if k < 1}<span class="pct" data-field="scale">{Math.round(k * 100)}%</span>{/if}
  </div>
{/snippet}

<section class="ms" class:full bind:clientWidth={col} data-surface="mockup-studio" tabindex="-1" onkeydown={onkey} aria-label={name}>
  <header class="bar">
    <span class="name" data-field="title">{name}</span>
    <span class="count">{options.length} {options.length === 1 ? "option" : "options"}{#if from && !String(source ?? "").trim()}&nbsp;· from {from}{/if}</span>
    {#if from && !String(source ?? "").trim()}<button type="button" data-action="reload" title={`Read ${from} again`} onclick={() => turn++}>Reload</button>{/if}
    {#if said}<span class="count" role="status" data-field="said">{said}</span>{/if}
    <span class="spacer"></span>
    <span class="group" role="group" aria-label="Width">
      {#each sizes as s, i (i)}<button type="button" data-action="width" data-width={s.w} aria-pressed={i === sizeIdx} onclick={() => (sizePick = i)}>{s.name} · {s.w}</button>{/each}
    </span>
    <button type="button" data-action="compare" aria-pressed={compare} onclick={() => (compare = !compare)}>Side by side</button>
    <button type="button" data-action="full" aria-pressed={full} onclick={() => (full = !full)}>{full ? "Close" : "Full screen"}</button>
  </header>
  {#if !options.length}
    <p class="empty">No options: write each as <code>&lt;!-- option: Name --&gt;</code> followed by its HTML.</p>
  {:else}
    <div class="body" class:wide>
      <nav class="rail" class:tall={wide} aria-label="Options">
        {#if wide}{@render branch(tree)}{:else}
          <ul>{#each options as o (o.id)}<li><button type="button" class="opt" data-option={o.id} aria-current={!compare && chosen?.id === o.id} onclick={() => pick(o)}>{o.path.join(" › ")}</button></li>{/each}</ul>
        {/if}
      </nav>
      <div class="main" bind:clientWidth={mainW}>
        {#if compare}
          <div class="grid" style:grid-template-columns={`repeat(${cols}, minmax(0, 1fr))`} data-field="side">
            {#each options as o (o.id)}
              <div class="pane">
                <button type="button" onclick={() => pick(o)} title="Open this option alone">{o.path.join(" › ")}</button>
                {#if size}{@render stage(o, size, paneScale)}{/if}
              </div>
            {/each}
          </div>
        {:else if chosen && size}
          <p class="about" data-field="about"><b>{chosen.path.join(" › ")}</b>{chosen.about}</p>
          {@render stage(chosen, size, scale)}
        {/if}
      </div>
    </div>
  {/if}
</section>

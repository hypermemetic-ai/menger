<!-- NOTES-24: a shared note or ticket as a visitor sees it, signed out (the owner, 2026-12-03: "I would like
     the actual page to load"). Served by the shell at `/n/<id>` and `/t/<uid>` while the thing is public; the
     thing is what the address's `/data` answers, asked again every 3 s (no method is called: a visitor holds
     none). The note on the left as the editor draws it unfocused (ticket-view), its slot live on the right in
     the app's sandboxed frame; a ticket as its page draws its body. Read-only. The frame's calls never reach
     the socket: this page answers `notes.get`, `notes.slot` and `notes.watch` of its own note, and refuses the
     rest. A link to anywhere else of the app opens the app (its sign-in). 404: the page ends, holding nothing.
     Marks: `[data-surface=shared-thing]` (`data-kind`, `data-state` loading | shown | gone), `[data-field=fill]`. -->
<script module>
  export const uses = [];
  const EVERY = 3000;
  const REFUSED = "signed out: a visitor reads this note alone";
</script>

<script>
  import { bus } from "plexus-ui/host";
  import { tick } from "svelte";
  import TicketView, { blocks, refDefs } from "./ticket-view.svelte";
  import { drawAll } from "./media-draw.svelte";

  let { sheet = null } = $props();
  const b = bus();
  const base = location.pathname.replace(/\/+$/, "").split("/").slice(0, 3).join("/");
  let thing = $state(null);
  let mode = $state("loading");
  let late = $state(false);
  let tab = $state("note");
  let share = $state(0.42), box = $state(null), width = $derived(box?.width ?? 0);
  const note = $derived(thing?.kind === "note");
  const slot = $derived(thing?.slot ?? null);
  const textOnly = $derived(note && (!slot || slot.props?.["menger.noteLayout"] === "text"));
  const full = $derived(slot?.props?.["menger.slotLayout"] === "full");
  // Its own files by its own address; any other stays what it says and draws nothing.
  const body = $derived((thing?.body ?? "").replace(/^---\n[\s\S]*?\n---\n/, "").replace(/\]\(\s*media:([0-9a-fA-F]{64})\s*\)/g, (all, h) => (thing.files[h.toLowerCase()] ? `](${location.origin}${base}/media/${h.toLowerCase()})` : "](#)")));
  const files = { call: async (method, p) => ({ events: method === "media.info" && thing?.files[p?.hash] ? [thing.files[p.hash]] : [] }) };
  function media(node) {
    const go = () => tick().then(() => node.isConnected && drawAll(node, files));
    go();
    return { update: go };
  }

  // ── the thing, asked again while the page is open ──
  let etag = null, timer = null, over = false;
  async function ask() {
    clearTimeout(timer);
    try {
      const r = await fetch(base + "/data", { credentials: "omit", cache: "no-store", headers: etag ? { "if-none-match": etag } : {} });
      if (over) return;
      if (r.status === 404) return end();
      if (r.ok) {
        etag = r.headers.get("etag");
        thing = await r.json();
        mode = "shown";
        document.title = thing.title;
        told();
      }
      late = !(r.ok || r.status === 304);
    } catch { late = true; }
    if (!over) timer = setTimeout(ask, EVERY);
  }
  /** Private again: nothing of it stays on the page. */
  function end() {
    over = true;
    clearTimeout(timer);
    watches.clear();
    thing = null;
    mode = "gone";
    document.title = "menger";
    document.querySelectorAll("noscript").forEach((n) => n.remove());
  }

  // ── what the slot's component is told ──
  const watches = new Map();
  const noteNow = () => ({ id: thing.id, title: thing.title, body: thing.body, at: thing.at, by: "", created_by: "", created_at: thing.at, revision: thing.at, bytes: new Blob([thing.body]).size });
  const slotNow = () => ({ id: thing.id, fills: [], fill: slot ? { n: 1, component: slot.component, version: slot.version, by: "", at: 0 } : undefined, props: slot?.props ?? {} });
  const text = () => ({ type: "text", id: thing.id, revision: thing.at, body: thing.body, at: thing.at, by: "" });
  let was = "", wasSlot = "";
  function told() {
    const now = JSON.stringify([thing.title, thing.body]), nowSlot = JSON.stringify(thing.slot);
    for (const w of watches.values()) {
      if (nowSlot !== wasSlot && wasSlot) w.say({ type: "data", content: { type: "props_changed", id: thing.id, props: slot?.props ?? {}, by: "", slot: slotNow() } });
      if (now !== was && was) w.say({ type: "data", content: w.text ? text() : { type: "renamed", id: thing.id, title: thing.title, note: noteNow() } });
    }
    was = now;
    wasSlot = nowSlot;
  }
  function bridge(e) {
    const d = e.data;
    const f = [...document.querySelectorAll("[data-field=fill] iframe, [data-field=words] iframe")].find((x) => x.contentWindow === e.source);
    if (!f || !d || d.channel !== f.dataset.channel || !["plexus:call", "plexus:stream", "plexus:stop"].includes(d.type)) return;
    // Before the engine hears it: nothing a frame here asks goes to the socket.
    e.stopImmediatePropagation();
    const post = (m) => f.isConnected && f.contentWindow?.postMessage(JSON.parse(JSON.stringify({ ...m, channel: d.channel })), "*");
    const key = d.channel + " " + d.id;
    if (d.type === "plexus:stop") return void watches.delete(key);
    const mine = !!f.closest("[data-field=fill]") && thing && d.params?.id === thing.id;
    const one = mine && d.method === "notes.get" ? { type: "note", note: noteNow() } : mine && d.method === "notes.slot" ? { type: "slot", slot: slotNow() } : null;
    if (d.type === "plexus:call") return post(one ? { type: "plexus:answer", id: d.id, ok: true, events: [one], message: null } : { type: "plexus:answer", id: d.id, ok: false, events: [], message: REFUSED, refused: true });
    const say = (item) => post({ type: "plexus:item", id: d.id, item });
    if (one) { say({ type: "data", content: one }); return say({ type: "done" }); }
    if (!mine || d.method !== "notes.watch" || watches.size >= 32) return say({ type: "refused", message: REFUSED });
    watches.set(key, { say, text: d.params.text === true });
    say({ type: "data", content: { type: "watching", id: thing.id } });
    if (d.params.text === true) say({ type: "data", content: text() });
  }
  /** The fill, in the app's own sandboxed frame. */
  function framed(node, s) {
    const given = (s) => ({ note: thing?.id ?? "", props: JSON.stringify(s.props ?? {}) });
    let f = null, last = JSON.stringify(s.props ?? {});
    try {
      f = b.frame(node, { component: { version: s.version, name: s.component }, props: given(s), theme: true, text: true, fill: true, fullscreen: true, title: s.component,
        onstate: (st, message) => { node.dataset.frame = st; if (st === "failed") node.dataset.failed = message ?? ""; } });
    } catch (e) { node.dataset.frame = "failed"; node.dataset.failed = String(e?.message ?? e); }
    // Only a change is handed over: one that changes nothing makes the frame miss the next.
    const update = (s) => { const now = JSON.stringify(s?.props ?? {}); if (s && now !== last) { last = now; f?.update({ props: given(s) }); } };
    return { update, destroy: () => f?.destroy() };
  }

  // ── anywhere else is the app ──
  function click(e) {
    const a = e.target.closest?.("a[href]");
    const href = a?.getAttribute("href") ?? "";
    if (href.startsWith("#/")) { e.preventDefault(); location.assign("/app/" + href); }
    else if (href === "#") e.preventDefault();
  }
  const moved = () => { if (/^#\//.test(location.hash) && location.hash !== "#/shared") location.replace("/app/" + location.hash); };
  function grab(e) {
    if (e.button !== 0 || !width) return;
    const el = e.currentTarget, x0 = e.clientX, s0 = share;
    el.setPointerCapture(e.pointerId);
    e.preventDefault();
    const move = (m) => (share = Math.min(0.8, Math.max(0.2, s0 + (m.clientX - x0) / width)));
    const done = () => { el.removeEventListener("pointermove", move); el.removeEventListener("pointerup", done); el.removeEventListener("pointercancel", done); };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", done);
    el.addEventListener("pointercancel", done);
  }
  function nudge(e) {
    const by = { ArrowLeft: -0.02, ArrowRight: 0.02 }[e.key];
    if (by) { e.preventDefault(); share = Math.min(0.8, Math.max(0.2, share + by)); }
  }
  $effect(() => {
    if (sheet) return;
    // Hears a frame's message before the engine's own listener does (capture).
    window.addEventListener("message", bridge, true);
    window.addEventListener("hashchange", moved);
    const back = () => { if (!document.hidden && !over) ask(); };
    document.addEventListener("visibilitychange", back);
    ask();
    return () => {
      over = true;
      clearTimeout(timer);
      window.removeEventListener("message", bridge, true);
      window.removeEventListener("hashchange", moved);
      document.removeEventListener("visibilitychange", back);
    };
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="shared" data-surface="shared-thing" data-kind={thing?.kind} data-state={mode} onclick={click}>
  <header class="top"><a class="brand" href="/app/">menger</a>{#if thing}<span class="kind">{note ? "note" : (thing.ticket_kind ?? "ticket")}</span><span class="id">{thing.id}</span>{#if thing.status}<span class="status">{thing.status}</span>{/if}{/if}
    <span class="right">{#if late}<span>reconnecting…</span>{/if}<a class="in" href="/app/">sign in</a></span></header>
  {#if mode === "gone"}
    <div class="gone" data-empty><p class="lead">This is no longer public.</p></div>
  {:else if !thing}
    <div class="gone"></div>
  {:else if note}
    <div class="page" class:one={textOnly} data-tab={tab} style:grid-template-columns={textOnly ? "minmax(0, 1fr)" : `minmax(0, ${share}fr) minmax(0, ${1 - share}fr)`} bind:contentRect={box}>
      {#if !textOnly}
        <div class="tabs" role="tablist" aria-label="the note and its slot">
          <button type="button" role="tab" class="tab" aria-selected={tab === "note"} onclick={() => (tab = "note")}>note</button>
          <button type="button" role="tab" class="tab" aria-selected={tab === "slot"} onclick={() => (tab = "slot")}>slot</button>
        </div>
      {/if}
      <div class="col note-col"><div class="sheet" data-field="words" use:media={body}><TicketView {body} fragments={blocks(body)} defs={refDefs(body)} title={thing.title}/></div></div>
      {#if !textOnly}
        <div class="col slot-col" class:full>
          <div class="card">{#key slot.component + slot.version}<div class="fill" data-field="fill" data-fill-component={slot.component} use:framed={slot}></div>{/key}</div>
        </div>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div class="divider" role="separator" aria-orientation="vertical" aria-label="the note and its slot" aria-valuenow={Math.round(share * 100)} tabindex="0" style:left={`calc(${share * 100}% - 5px)`} onpointerdown={grab} onkeydown={nudge}></div>
      {/if}
    </div>
  {:else}
    <div class="scroll"><div class="sheet" data-field="words" use:media={body}><TicketView {body} fragments={blocks(body)} defs={refDefs(body)} title={thing.title}/></div></div>
  {/if}
</div>

<style>
  .shared { display: flex; flex-direction: column; height: 100vh; height: 100dvh; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .top { display: flex; flex: none; gap: 10px; align-items: center; min-height: 40px; padding: 4px 14px; font-size: 12px; color: var(--muted); background: var(--panel); border-bottom: var(--border) solid var(--line); }
  .brand { font: var(--weight-strong) 15px var(--font-display); color: var(--ink); text-decoration: none; }
  .id { font-family: var(--mono); }
  .right { display: flex; gap: 12px; margin-left: auto; }
  .in { color: var(--accent); }
  .page { position: relative; flex: 1; min-height: 0; display: grid; grid-template-rows: minmax(0, 1fr); overflow: hidden; }
  .col { min-width: 0; min-height: 0; overflow: auto; }
  .note-col { container: note-col / size; background: var(--panel); border-right: var(--border) solid var(--line); }
  .one .note-col { border-right: 0; }
  .sheet :global(.title[data-field=title]) { font-size: 20px; line-height: 1.3; }
  .scroll { flex: 1; min-height: 0; overflow: auto; background: var(--panel); }
  .sheet { max-width: 720px; margin: 0 auto; padding: 24px 28px 64px; overflow-wrap: anywhere; }
  .slot-col { display: flex; padding: 16px 20px 24px; background: var(--bg); }
  .card { display: flex; flex: 1; min-width: 0; min-height: 320px; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); overflow: hidden; }
  .slot-col.full { padding: 0; }
  .slot-col.full .card { border: 0; border-radius: 0; }
  .fill { display: flex; flex: 1; min-width: 0; }
  .fill > :global(iframe) { flex: 1; min-width: 0; }
  .fill[data-frame=failed]::after { content: attr(data-failed); padding: 10px 12px; font-family: var(--mono); font-size: 11px; color: var(--err-fg); }
  .gone { display: flex; flex: 1; align-items: center; justify-content: center; }
  .lead { font: var(--weight-strong) 18px var(--font-display); }
  .divider { position: absolute; top: 0; bottom: 0; z-index: 2; width: 9px; cursor: col-resize; touch-action: none; outline: 0; }
  .divider::before { content: ""; position: absolute; top: 0; bottom: 0; left: 4px; width: 1px; background: var(--line); }
  .divider:hover::before, .divider:global([data-sheet~=hover])::before { background: var(--muted); }
  .divider:focus-visible::before, .divider:global([data-sheet~=focus])::before { left: 3px; width: 3px; background: var(--focus); }
  .tabs { display: none; }
  a:focus-visible, .tab:focus-visible, .in:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  @media (max-width: 759px) {
    .page { grid-template-columns: minmax(0, 1fr) !important; grid-template-rows: auto minmax(0, 1fr); }
    .page.one { grid-template-rows: minmax(0, 1fr); }
    .tabs { display: flex; margin: 8px 12px; padding: 2px; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); }
    .tab { flex: 1; padding: 3px 0; font: inherit; color: var(--muted); background: none; border: 0; border-radius: var(--radius-sm); }
    .tab[aria-selected=true], .tab:global([data-sheet~=selected]) { color: var(--ink); background: var(--bg); }
    .page[data-tab=note] .slot-col, .page[data-tab=slot] .note-col, .divider { display: none; }
    .sheet { padding: 16px 12px 48px; }
    .note-col { border-right: 0; }
  }
</style>

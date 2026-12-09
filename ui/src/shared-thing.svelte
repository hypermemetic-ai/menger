<!-- NOTES-24: a shared note or ticket as a visitor sees it, signed out (the owner, 2026-12-03: "I would like
     the actual page to load"). Served by the shell at `/n/<id>` and `/t/<uid>` while the thing is public; the
     thing is what the address's `/data` answers, asked again every 3 s (no method is called: a visitor holds
     none). The owner, 2026-12-08: "I want to use the same exact component we use on the actual notes page"; and
     2026-12-09 (thread bdk5yypv): "the share page … should be EXACTLY the same. Only difference is the side bar only
     has the open tab that we are in (the note in this case but could extend later) and the ability to log in". So a
     note is the notes page itself: app-navigation (the app's sidebar, its bar on a phone) holding the one place this
     is (`only`) and a sign-in (`signin`: `/login?next=` this address, which leaves a reader who may read the note in
     the app), and editor-screen handed the thing whole (`given`), which draws the note with editor-body and the slot
     with note-slot, read-only, in page-editor's box. A ticket keeps its body under the same sidebar. The frame's
     calls never reach the socket: this page answers `notes.get`, `notes.slot` and `notes.watch` of its own note,
     `media.get` and `media.info` of its own files (those `/data` lists, read from `/n/<id>/media/<hash>`), and
     refuses the rest. A link to anywhere else of the app opens the app (its sign-in). 404: the page ends, holding
     nothing. Marks: `[data-surface=shared-thing]` (`data-kind`, `data-state` loading | shown | gone),
     `[data-field=words]` (the words: editor-screen's note column, or the ticket's), `[data-field=fill]`. -->
<script module>
  export const uses = [];
  const EVERY = 3000;
  const REFUSED = "signed out: a visitor reads this note alone";
  /** As `media.get`: a file past it is read by range, never in one answer. */
  const MEDIA_MAX = 7 * 1024 * 1024;
</script>

<script>
  import { tick } from "svelte";
  import TicketView, { blocks, refDefs } from "./ticket-view.svelte";
  import { drawAll } from "./media-draw.svelte";
  import Navigation from "./app-navigation.svelte";
  import EditorScreen from "plexus-ui:editor-screen";

  let { sheet = null } = $props();
  const base = location.pathname.replace(/\/+$/, "").split("/").slice(0, 3).join("/");
  let thing = $state(null);
  let mode = $state("loading");
  let late = $state(false);
  const note = $derived(thing?.kind === "note");
  const slot = $derived(thing?.slot ?? null);
  // Its own files by its own address; any other stays what it says and draws nothing.
  const body = $derived((thing?.body ?? "").replace(/^---\n[\s\S]*?\n---\n/, "").replace(/\]\(\s*media:([0-9a-fA-F]{64})\s*\)/g, (all, h) => (thing.files[h.toLowerCase()] ? `](${location.origin}${base}/media/${h.toLowerCase()})` : "](#)")));
  // A ticket's body that opens with its own title as a heading says it once.
  const title = $derived(/^#\s+(.*)$/.exec(body.trimStart().split("\n", 1)[0])?.[1].trim() === thing?.title?.trim() ? null : thing?.title);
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
  const fillNow = () => (slot ? { n: 1, component: slot.component, version: slot.version, by: "", at: 0 } : undefined);
  const slotNow = () => ({ id: thing.id, fills: slot ? [fillNow()] : [], fill: fillNow(), props: slot?.props ?? {} });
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
  /** A file's bytes from the note's own address, standard base64; null when it is not served. */
  async function bytesOf(hash) {
    try {
      const r = await fetch(`${base}/media/${hash}`, { credentials: "omit", cache: "no-cache" });
      if (!r.ok) return null;
      const u = new Uint8Array(await r.arrayBuffer());
      let s = "";
      for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode.apply(null, u.subarray(i, i + 0x8000));
      return btoa(s);
    } catch { return null; }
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
    const fill = !!f.closest("[data-field=fill]");
    // A file of its own (one its words or its slot's props name, and the server lists): read from its address.
    const hash = typeof d.params?.hash === "string" ? d.params.hash.toLowerCase() : "";
    if (fill && thing && (d.method === "media.get" || d.method === "media.info")) {
      const answer = (events) => d.type === "plexus:call"
        ? post({ type: "plexus:answer", id: d.id, ok: true, events, message: null })
        : (events.forEach((content) => post({ type: "plexus:item", id: d.id, item: { type: "data", content } })), post({ type: "plexus:item", id: d.id, item: { type: "done" } }));
      const info = thing.files[hash];
      if (!info) return answer([{ type: "not_found", hash }]);
      if (d.method === "media.info") return answer([info]);
      if (info.bytes > MEDIA_MAX) return answer([{ type: "refused", reason: "too_large", message: "past 7 MiB", bytes: info.bytes }]);
      return void bytesOf(hash).then((data) => answer([data == null ? { type: "not_found", hash } : { ...info, type: "media", data }]));
    }
    const mine = fill && thing && d.params?.id === thing.id;
    const one = mine && d.method === "notes.get" ? { type: "note", note: noteNow() } : mine && d.method === "notes.slot" ? { type: "slot", slot: slotNow() } : null;
    if (d.type === "plexus:call") return post(one ? { type: "plexus:answer", id: d.id, ok: true, events: [one], message: null } : { type: "plexus:answer", id: d.id, ok: false, events: [], message: REFUSED, refused: true });
    const say = (item) => post({ type: "plexus:item", id: d.id, item });
    if (one) { say({ type: "data", content: one }); return say({ type: "done" }); }
    if (!mine || d.method !== "notes.watch" || watches.size >= 32) return say({ type: "refused", message: REFUSED });
    watches.set(key, { say, text: d.params.text === true });
    say({ type: "data", content: { type: "watching", id: thing.id } });
    if (d.params.text === true) say({ type: "data", content: text() });
  }
  // The notes page, handed what `/data` answered (its words with their files by this address, and its slot as
  // note-slot reads one): a visitor calls nothing.
  const given = $derived(note ? JSON.stringify({ id: thing.id, title: thing.title, body, files: thing.files ?? {}, slot: slot ? slotNow() : null }) : null);
  // The place this is, as the app's sidebar names it (another kind of shared thing names its own), and the way in.
  const route = $derived(thing?.kind === "ticket" ? "#/t/" + thing.id : "#/note/" + (thing?.id ?? ""));
  const only = $derived(thing?.kind === "ticket" ? ["#/board"] : ["#/"]);
  const signin = "/login?next=" + encodeURIComponent(location.pathname);
  // The sidebar folds as the app's does (app-top): this browser's `menger.side`, worn on the root as `thin`, which
  // the page's frame reads for every width (`--side`, index.html). Navigation's own fold marks its header alone,
  // and the column kept its width: a press did nothing. In the sheet the tile is the navigation's (`embedded`).
  let thin = $state(false);
  try { thin = !sheet && localStorage.getItem("menger.side") === "thin"; } catch { /* kept for this page */ }
  $effect(() => {
    if (sheet) return;
    document.documentElement.classList.toggle("thin", thin);
    return () => document.documentElement.classList.remove("thin");
  });
  function fold() { thin = !thin; try { localStorage.setItem("menger.side", thin ? "thin" : "wide"); } catch { /* this page only */ } }

  // ── anywhere else is the app ──
  function click(e) {
    const a = e.target.closest?.("a[href]");
    const href = a?.getAttribute("href") ?? "";
    if (href.startsWith("#/")) { e.preventDefault(); location.assign("/app/" + href); }
    else if (href === "#") e.preventDefault();
  }
  const moved = () => { if (/^#\//.test(location.hash) && location.hash !== "#/shared") location.replace("/app/" + location.hash); };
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
  <!-- The app's sidebar: the place this is, and the sign-in. In the sheet it stands in its tile (`embedded`). -->
  <Navigation {route} here={note ? "editor" : "ticket"} {only} {signin} embedded={!!sheet} {thin} onfold={sheet ? undefined : fold} onnotes={() => {}} ontickets={() => {}}/>
  {#if late}<p class="late" role="status">reconnecting…</p>{/if}
  {#if mode === "gone"}
    <div class="gone" data-empty><p class="lead">This is no longer public.</p></div>
  {:else if !thing}
    <div class="gone"></div>
  {:else if note}
    <!-- page-editor's box with editor-screen in it: the notes page. -->
    <section class="page-note"><EditorScreen note={thing.id} {given}/></section>
  {:else}
    <div class="scroll"><div class="sheet" data-field="words" use:media={body}>
      <p class="tline"><span class="kind">{thing.ticket_kind ?? "ticket"}</span><span class="id">{thing.id}</span>{#if thing.status}<span class="status">{thing.status}</span>{/if}</p>
      <TicketView {body} fragments={blocks(body)} defs={refDefs(body)} {title}/>
    </div></div>
  {/if}
</div>

<style>
  .shared { display: flex; flex-direction: column; height: 100vh; height: calc(100dvh - var(--foot, 0px)); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  /* page-editor's own box: a full-height column, the screen filling it. */
  .page-note { position: relative; display: flex; flex: 1; flex-direction: column; min-height: 0; }
  .page-note > :global([data-slot=editor-screen]) { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .page-note > :global([data-slot=editor-screen]) > :global(*) { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  .late { position: fixed; right: 12px; bottom: calc(var(--foot, 0px) + 8px); z-index: 30; margin: 0; padding: 2px 8px; font-size: 13px; color: var(--muted); background: var(--panel); border: var(--border) solid var(--line); }
  .tline { display: flex; gap: 10px; margin: 0 0 12px; font-size: 13px; color: var(--muted); }
  .id { font-family: var(--mono); }
  .sheet :global(.title[data-field=title]) { font-size: 20px; line-height: 1.3; }
  .scroll { flex: 1; min-height: 0; overflow: auto; background: var(--panel); }
  .sheet { max-width: 720px; margin: 0 auto; padding: 24px 28px 64px; overflow-wrap: anywhere; }
  .gone { display: flex; flex: 1; align-items: center; justify-content: center; }
  .lead { font: var(--weight-strong) 18px var(--font-display); }
  @media (max-width: 759px) {
    .sheet { padding: 16px 12px 48px; }
  }
</style>

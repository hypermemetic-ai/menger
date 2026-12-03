<!-- NOTES-21: menger's one media picker (owner, 2026-12-03: "we alo need a menger level media picker"). Any
     component opens it with `bus.emit("media.pick", { token, owner })` and hears `media.picked { token, file }`
     (`file` null when it is closed with none). `owner` is `{ note }` or `{ ticket }`: the file chosen is attached
     there first (`media.attach`), so its readers see it, and one uploaded here is kept for it. It lists every file
     the reader may see and their own, by kind and by name. In app-top, so it is on every page. `sheet` draws it open.
     Marks: `[data-surface=media-picker]`, `[data-pick=<hash>]`, `[data-field=find]`, `[data-kind-chip]`, `[data-action=upload|more|close]`. -->
<script module>
  export const uses = ["media.list", "media.attach", "media.put", "media.begin", "media.chunk", "media.finish"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  import { keepFile, said } from "./media-ingest.svelte";
  import { size } from "./media-draw.svelte";
  let { sheet = null } = $props();
  const b = bus();
  const KINDS = [null, "image", "video", "audio", "pdf", "file"];
  let ask = $state(null);
  let rows = $state([]);
  let next = $state(null);
  let kind = $state(null);
  let q = $state("");
  let busy = $state("");
  let refused = $state("");
  let box = $state(null), files = $state(null);
  let turn = 0;
  const open = $derived(sheet != null || ask != null);
  const shown = $derived(rows.filter((r) => (r.name ?? r.hash).toLowerCase().includes(q.trim().toLowerCase())));
  const src = (h) => `${location.origin}/media/${h}`;

  async function load(more = false) {
    const n = ++turn;
    busy = "loading…";
    const r = await b.call("media.list", { limit: 60, ...(kind ? { kind } : {}), ...(more && next ? { after: next } : {}) }).catch((e) => ({ ok: false, message: String(e?.message ?? e) }));
    if (n !== turn) return;
    busy = "";
    if (r.ok === false) { refused = said(r); return; }
    const got = (r.events ?? []).filter((e) => e.type === "listed");
    rows = more ? [...rows, ...got] : got;
    next = (r.events ?? []).find((e) => e.type === "page")?.next ?? null;
  }
  b.on("media.pick", (d) => {
    if (sheet != null || !d?.token) return;
    if (ask) b.emit("media.picked", { token: ask.token, file: null });
    ask = { token: d.token, owner: d.owner ?? {} };
    q = ""; kind = null; refused = ""; rows = [];
    load();
  });
  function done(file) {
    const t = ask?.token;
    ask = null; turn++; busy = "";
    if (t) b.emit("media.picked", { token: t, file });
  }
  async function choose(r) {
    const mine = ask;
    if (!mine || busy) return;
    if (!mine.owner.note && !mine.owner.ticket) return done(r);
    busy = "adding…"; refused = "";
    const a = await b.call("media.attach", { hash: r.hash, ...mine.owner }).catch((e) => ({ message: String(e?.message ?? e) }));
    if (ask !== mine) return;
    busy = "";
    const kept = a.events?.find((e) => e.type === "stored");
    if (kept) done(kept); else refused = said(a);
  }
  async function upload(ev) {
    const f = ev.currentTarget.files?.[0];
    ev.currentTarget.value = "";
    const mine = ask;
    if (!f || !mine || busy) return;
    busy = `uploading ${f.name}…`; refused = "";
    try {
      const kept = await keepFile(b, mine.owner, f, (p) => { if (ask === mine) busy = `uploading ${f.name} · ${p}%`; });
      if (ask === mine) done(kept);
    } catch (why) { if (ask === mine) { busy = ""; refused = String(why?.message ?? why); } }
  }
  $effect(() => { if (!box || box.open) return; if (sheet != null) box.show(); else if (ask) box.showModal(); });
</script>

{#if open}
  <dialog class="mp" data-surface="media-picker" aria-label="Choose a file" bind:this={box} oncancel={(ev) => { ev.preventDefault(); done(null); }}>
    <header><b>Choose a file</b><button type="button" data-action="close" onclick={() => done(null)}>close</button></header>
    <div class="tools">
      <input type="search" data-field="find" placeholder="find by name…" aria-label="find a file" bind:value={q} />
      <button type="button" data-action="upload" disabled={!!busy} onclick={() => files?.click()}>upload a file</button>
      <input class="file" type="file" aria-label="a file to upload" bind:this={files} onchange={upload} />
    </div>
    <div class="chips" role="group" aria-label="kind">
      {#each KINDS as k (k ?? "all")}<button type="button" data-kind-chip={k ?? "all"} aria-pressed={kind === k ? "true" : "false"} onclick={() => { kind = k; rows = []; next = null; load(); }}>{k ?? "all"}</button>{/each}
    </div>
    <p class="said" role="status">{#if refused}<span data-refused>{refused}</span>{:else}{busy}{/if}</p>
    <div class="grid">
      {#each shown as r (r.hash)}
        <button type="button" class="one" data-pick={r.hash} data-kind={r.kind} title={r.name ?? r.hash} onclick={() => choose(r)}>
          {#if r.kind === "image"}<img src={src(r.hash)} alt="" loading="lazy" />{:else}<span class="face">{r.kind}</span>{/if}
          <span class="name">{r.name ?? r.hash.slice(0, 12)}</span><span class="n">{size(r.bytes)}</span>
        </button>
      {:else}{#if !busy && !refused}<p class="n" data-empty>no file here yet</p>{/if}{/each}
    </div>
    {#if next}<button type="button" data-action="more" disabled={!!busy} onclick={() => load(true)}>more</button>{/if}
  </dialog>
{/if}

<style>
  .mp { width: min(820px, 94vw); max-height: 84vh; padding: 14px 16px; overflow: auto; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); font-family: var(--font-text); font-size: 13px; }
  .mp::backdrop { background: var(--bg); opacity: .8; }
  header, .tools { display: flex; gap: 8px; align-items: center; justify-content: space-between; }
  .tools { margin: 10px 0; }
  .tools input[type=search] { flex: 1; min-width: 0; padding: 4px 8px; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .file { display: none; }
  button { font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); padding: 3px 10px; cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:focus-visible, input:focus-visible, button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chips [aria-pressed=true], .chips :global([data-sheet~=checked]) { color: var(--accent); border-color: var(--accent); }
  .said { min-height: 1.5em; margin: 6px 0; color: var(--muted); }
  [data-refused] { color: var(--warn); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(130px, 1fr)); gap: 10px; margin-bottom: 10px; }
  .one { display: flex; flex-direction: column; gap: 2px; min-width: 0; padding: 6px; text-align: left; }
  .one img, .face { display: flex; align-items: center; justify-content: center; width: 100%; aspect-ratio: 4 / 3; object-fit: contain; background: var(--hover); color: var(--muted); }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .n { color: var(--muted); font-size: 11px; }
</style>

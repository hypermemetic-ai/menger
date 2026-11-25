<!-- FRAME-25: the nav's Flat in real Svelte (svelte/1), nav-flat.rhx's twin —
     tickets.list orders all matches before the nav displays them in pages of 200.
     nav-tree-sv imports it (bundled into that module, on its bus); it is a
     component in its own right too. SURFACE-10: a filter no ticket matches
     says so ([data-empty]), one the language refuses says its words
     ([data-refused]). SHELL.176-4: `current`, the ticket open beside the
     nav — its row marked (`aria-current="page"`, `[data-nav-current]`); once
     the page is read it tells the nav whether it holds it (FRAME-67,
     `nav.flatRead`), which pins it when it does not. -->
<script module>
  // PERF-15: a row is the four fields drawn, not the whole summary row.
  const FIELDS = ["id", "uid", "title", "kind", "status"];
  // tickets.list orders the whole result before it pages. nav.tree returns a
  // cursor in code order, so a changed-order branch needs every sibling first.
  export async function readNavRows(request, params, limit, stopped) {
    const rows = [];
    let next = null, remaining = 0;
    do {
      const result = await request({ ...params, limit: Math.min(500, limit - rows.length), after: next });
      if (stopped()) return null;
      if (!result.ok) throw new Error(result.message || "Could not load tickets.");
      for (const event of result.events ?? []) {
        if (event.type === "page") {
          next = event.next;
          remaining = event.remaining;
        } else {
          for (const row of event.items ?? [event]) {
            if (row.summary) rows.push(row.type === "node" ? { ...row.summary, below: row.below } : row.summary);
          }
        }
      }
    } while (next && rows.length < limit);
    return { rows, remaining };
  }
  export const uses = ["tickets.list"];
</script>

<script>
  import { getContext } from "svelte";
  import { bus } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";

  let { filter = null, current = null } = $props();
  const base = location.hash.startsWith("#/sv/") ? "#/sv/" : "#/";
  const b = bus();
  const nav = getContext("menger.nav");
  let limit = $state(200);
  let result = $state(null);
  let error = $state("");
  const list = $derived(result?.rows ?? []);
  $effect(() => {
    const params = { filter, summary: true, fields: FIELDS };
    const size = limit;
    nav?.revision?.();
    let stopped = false;
    result = null;
    error = "";
    readNavRows(page => b.call("tickets.list", page), params, size, () => stopped)
      .then(rows => { if (!stopped) result = rows; })
      .catch(e => { if (!stopped) error = e.message; });
    return () => { stopped = true; };
  });
  $effect(() => {
    if (current && result) nav?.flatRead?.(current, filter, list.some(t => t.id === current), list.length);
  });
</script>

<ul class="nav-flat" data-nav-flat>
  {#each list as t (t.id)}
    <li><a class="nav-row" data-nav-flat-row={t.id} data-menu-ticket={t.id} data-status={t.status} data-nav-current={t.id === current ? t.id : undefined} aria-current={t.id === current ? "page" : undefined} href={ticketHref(t, base)}><span class="row-id">{t.id}</span> <span class="row-title">{t.title}</span></a></li>
  {/each}
</ul>
{#if result?.remaining > 0}<button class="more" onclick={() => limit += 200}>Show more ({result.remaining})</button>{/if}
{#if result && list.length === 0}<p class="empty" data-empty>No ticket matches this filter.</p>{/if}
{#if error}<p class="refused" data-refused>{error}</p>{/if}

<style>
  .nav-flat { list-style: none; margin: 0; padding: 0 4px; }
  li { position: relative; }
  .nav-row { display: flex; gap: 6px; align-items: center; height: calc(var(--pitch) - 4px); padding: 0 6px; overflow: hidden; white-space: nowrap; color: var(--ink); text-decoration: none; border-radius: var(--radius); transition: background-color var(--motion-fast) var(--ease); }
  .nav-row::before { content: ""; flex: none; width: 6px; height: 6px; border-radius: 50%; background: var(--st-draft-fg); }
  .nav-row[data-status=Pending]::before { background: var(--st-pending-fg); }
  .nav-row[data-status=Ready]::before { background: var(--st-ready-fg); }
  .nav-row[data-status=Coding]::before { background: var(--st-coding-fg); }
  .nav-row[data-status="In Review"]::before { background: var(--st-in-review-fg); }
  .nav-row[data-status=Complete]::before { background: var(--st-complete-fg); }
  .nav-row[data-status=Blocked]::before { background: var(--st-blocked-fg); }
  .nav-row[data-status=Superseded]::before { background: var(--st-superseded-fg); }
  .nav-row[data-status=Canceled]::before { background: var(--st-canceled-fg); }
  .nav-row[data-status="Epic"]::before { background: var(--st-epic-fg); }
  .nav-row[data-status="Doc"]::before { background: var(--st-doc-fg); }
  .nav-row:hover, .nav-row:global([data-sheet~=hover]) { background: var(--hover); }
  .nav-row[data-nav-current] { background: var(--row-sel); box-shadow: inset 3px 0 0 var(--accent); }
  .nav-row[data-nav-current] .row-title { font-weight: var(--weight-bold); }
  .nav-row:focus-visible, .nav-row:global([data-sheet~=focus]) { outline: none; box-shadow: inset 0 0 0 2px var(--focus); }
  .row-id { flex: none; color: var(--accent); font-variant-numeric: tabular-nums; }
  .row-title { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .empty, .refused { margin: 0; padding: 4px 10px; color: var(--muted); font-size: 11px; }
  .refused { color: var(--warn); overflow-wrap: anywhere; }
</style>

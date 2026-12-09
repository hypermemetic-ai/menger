<script module>
  export const uses = ["tickets.list", "tickets.watch", "tickets.get"];
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";
  import { readNavRows } from "./nav-flat-sv.svelte";

  let { id, parent = null, parentuid = null } = $props();
  const b = bus();
  const above = live({ snapshot: "tickets.get", params: () => ({ id: parentuid || parent }), key: "id", when: () => !!parent });
  const parentTicket = $derived(above.rows.find(row => row.id === parent && row.title) ?? { id: parent, uid: parentuid });
  let revision = $state(0);
  $effect(() => {
    const parents = [id, parent].filter(Boolean);
    let timer;
    const stream = b.stream("tickets.watch", {}, event => {
      const change = event.content;
      if (!change || (!parents.includes(change.ticket?.parent) &&
          !["parent_changed", "deleted", "undeleted", "archived", "unarchived"].includes(change.type))) return;
      if (!timer) timer = setTimeout(() => { timer = null; revision++; }, 100);
    });
    return () => { stream.stop(); clearTimeout(timer); };
  });

  function relatives(owner, exclude) {
    let limit = $state(2);
    let result = $state(null);
    let issue = $state("");
    $effect(() => {
      const key = owner(), skip = exclude(), count = limit;
      void revision;
      if (!key) return;
      let stale = false;
      const params = { parent: key, summary: true, fields: ["id", "uid", "title"] };
      readNavRows(page => b.call("tickets.list", page), params, count + (skip ? 1 : 0), () => stale)
        .then(page => {
          if (stale) return;
          const rows = page.rows.filter(row => row.id !== skip);
          result = { rows: rows.slice(0, count), more: rows.length > count || page.remaining > 0 };
          issue = "";
        }).catch(error => { if (!stale) issue = error.message; });
      return () => { stale = true; };
    });
    return {
      get rows() { return result?.rows ?? []; },
      get more() { return result?.more; },
      get pending() { return !!owner() && !result && !issue; },
      get issue() { return issue; },
      get expanded() { return limit > 2; },
      expand() { limit += 20; }, collapse() { limit = 2; }
    };
  }
  const siblings = relatives(() => parent, () => id);
  const children = relatives(() => id, () => null);
</script>

<nav class="family" aria-label="Related tickets" data-ticket-family>
  <div class="line" data-field="parent">
    <span class="label">Parent</span>
    {#if parent}
      <a data-chip="parent" data-chip-id={parent} data-menu-ticket={parent} href={ticketHref(parentTicket)} title={parentTicket.title}>
        <b>{parent}</b><span>{parentTicket.title ?? ""}</span>
      </a>
    {:else}<span class="empty">Root ticket</span>{/if}
  </div>
  {#snippet line(label, list)}
    <div class="line" data-family-group={label}>
      <span class="label">{label}</span>
      <div class="items">
        {#each list.rows as row (row.uid ?? row.id)}
          <a href={ticketHref(row)} data-menu-ticket={row.id} title={row.title}><b>{row.id}</b><span>{row.title}</span></a>
        {/each}
        {#if list.issue}<span class="empty">{list.issue}</span>
        {:else if !list.rows.length}<span class="empty">{list.pending ? "Loading…" : "None"}</span>{/if}
        {#if list.more || list.expanded}
          <div class="actions">
            {#if list.more}<button onclick={list.expand} aria-label={"Show more " + label.toLowerCase()}>Show more</button>{/if}
            {#if list.expanded}<button onclick={list.collapse} aria-label={"Show fewer " + label.toLowerCase()}>Show fewer</button>{/if}
          </div>
        {/if}
      </div>
    </div>
  {/snippet}
  {@render line("Siblings", siblings)}
  {@render line("Children", children)}
</nav>

<style>
  .family { display:grid; gap:6px; margin:12px 0 0; padding:10px 0 0; border-top:1px solid var(--line); color:var(--ink); font:12px/1.45 var(--sans); }
  .line { display:grid; grid-template-columns:8ch minmax(0,1fr); align-items:baseline; gap:8px; }
  /* One column held to the line's width: an implicit `auto` one grows to a row's unbroken title in
     Safari and Firefox, and every row ran past the page (the owner's phone, note 540tjd3a). */
  .items { display:grid; grid-template-columns:minmax(0,1fr); gap:3px; min-width:0; }
  .label,.empty { color:var(--muted); }
  .line a { display:flex; align-items:baseline; min-width:0; gap:7px; width:fit-content; max-width:100%; color:inherit; text-decoration:none; }
  .line a b { flex:none; font:500 11px/1.4 var(--font-text); color:var(--accent); }
  .line a span { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .actions { display:flex; gap:12px; }
  .actions button { padding:2px 0; border:0; background:none; color:var(--accent); font:inherit; cursor:pointer; }
  .line a:hover,.actions button:hover,.line a:global([data-sheet~=hover]),.actions button:global([data-sheet~=hover]) { text-decoration:underline; }
  .family :is(a,button):focus-visible,.family :is(a,button):global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:2px; }
</style>

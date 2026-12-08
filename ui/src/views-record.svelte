<!-- ACCESS-77: where each view as you went — the record's page (#/views). Every view of the reader
     (`views.mine`), newest first: who viewed, when, how it ended; opened, its whole trail in order
     (`views.get`): each call's time, what it was, what it named — a ticket linked by ticket-links,
     a note to its page — and whether it was refused (a write a view may not make).

       sample — `{ views: [view…] }` (JSON text, each view with its `calls`): draws them and calls nothing (the sheet). -->
<script module>
  export const uses = ["views.mine", "views.get"];

  /** What a method did, in words a person reads. */
  const said = {
    "tickets.get": "opened a ticket", "tickets.list": "listed tickets", "tickets.search": "searched", "tickets.find": "searched",
    "tickets.watch": "followed tickets", "tickets.history": "read a ticket's history", "notes.open": "opened a note", "notes.watch": "followed a note",
    "orgs.list": "listed organizations", "members.mine": "read their grants", "session.whoami": "opened the app", "session.logout": "left the view",
    "ui.watch": "loaded the app", "quota.usage": "read their usage", "tickets.nav.tree": "browsed the tree",
  };
  export function callWords(c) {
    return said[c.method] ?? c.method.replaceAll(".", " · ").replaceAll("_", " ");
  }
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";

  let { view: only = null, sample = null } = $props();
  const b = bus();
  const given = (() => { try { return sample == null ? null : JSON.parse(sample); } catch { return null; } })();

  let views = $state(given?.views ?? []);
  let trails = $state(Object.fromEntries((given?.views ?? []).map((v) => [v.id, v.calls ?? []])));
  let open = $state(only ?? given?.views?.[0]?.id ?? null);
  let loading = $state(!given);
  let failed = $state("");

  const when = (s) => new Date(s * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
  const at = (ms) => new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  const ticketish = /^[A-Z][A-Z0-9_.]*(\/[A-Z0-9_.]+)?-\d+(\.\d+)*$/;

  /** A named value as a link where it names a place: a ticket, a note. */
  function place(n) {
    if (["id", "ticket", "parent", "under"].includes(n.name) && ticketish.test(n.value)) return ticketHref({ id: n.value });
    if (n.name === "note" || n.name === "doc") return `#/note/${encodeURIComponent(n.value)}`;
    return null;
  }

  async function trail(id) {
    if (given || trails[id]) return;
    const r = await b.call("views.get", { id });
    const e = r.events?.[0];
    if (e?.type === "view") trails = { ...trails, [id]: e.view.calls };
    else failed = e?.message ?? "This view could not be read.";
  }

  function toggle(id) {
    open = open === id ? null : id;
    if (open) trail(open).catch((e) => { failed = String(e?.message ?? e); });
  }

  onMount(() => {
    if (given) return;
    b.call("views.mine", {}).then((r) => {
      views = (r.events ?? []).filter((e) => e.type === "view").map((e) => e.view).sort((a, b) => b.began - a.began);
      loading = false;
      const first = only ?? views[0]?.id;
      if (first) { open = first; trail(first).catch(() => {}); }
    }, (e) => { failed = String(e?.message ?? e); loading = false; });
  });
</script>

<section class="views-record" data-surface="views-record">
  <p class="vr-lede">When an admin views menger as you, it is listed here with every place they went.</p>
  {#if failed}<p class="vr-failed" role="alert">{failed}</p>{/if}
  {#if loading}
    <p class="vr-muted" role="status">Loading…</p>
  {:else if views.length === 0}
    <p class="vr-muted">No one has viewed menger as you.</p>
  {:else}
    <ol class="vr-views">
      {#each views as v (v.id)}
        <li class="vr-view" class:open={open === v.id}>
          <button type="button" class="vr-head" aria-expanded={open === v.id} onclick={() => toggle(v.id)}>
            <b data-field="viewer">{v.viewer}</b> viewed as you on {when(v.began)}
            <span class="vr-how">{v.ended === "exited" ? "exited" : v.ended === "expired" ? "ended after 30 minutes" : "still open"}{#if v.acknowledged_at == null} · new{/if}</span>
          </button>
          {#if open === v.id}
            {#if !trails[v.id]}
              <p class="vr-muted" role="status">Loading the trail…</p>
            {:else if trails[v.id].length === 0}
              <p class="vr-muted">The view made no call.</p>
            {:else}
              <ol class="vr-trail" data-field="trail">
                {#each trails[v.id] as c (c.id)}
                  <li class:refused={c.outcome === "refused"}>
                    <time>{at(c.at_ms)}</time>
                    <span class="vr-did">{callWords(c)}</span>
                    {#each c.named as n}
                      {@const href = place(n)}
                      <span class="vr-named">{#if href}<a {href}>{n.value}</a>{:else}<span title={n.name}>{n.value}</span>{/if}</span>
                    {/each}
                    {#if c.outcome === "refused"}<span class="vr-refused">refused — a view changes nothing</span>{/if}
                  </li>
                {/each}
              </ol>
            {/if}
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .views-record { max-width: 880px; margin: 0 auto; padding: 8px 24px 32px; color: var(--ink); font-family: var(--font-text); }
  .vr-lede, .vr-muted { color: var(--muted); }
  .vr-failed { color: var(--err-fg); }
  .vr-views, .vr-trail { list-style: none; margin: 0; padding: 0; }
  .vr-view { border-top: 1px solid var(--line); padding: 10px 0; }
  .vr-head { display: flex; flex-wrap: wrap; gap: 6px 12px; align-items: baseline; width: 100%; padding: 4px 0; border: 0; background: none; color: inherit; font: inherit; text-align: left; cursor: pointer; }
  .vr-how { color: var(--muted); font-size: .9em; }
  .vr-trail { margin: 8px 0 4px 12px; border-left: 2px solid var(--line); }
  .vr-trail li { display: flex; flex-wrap: wrap; gap: 4px 10px; align-items: baseline; padding: 3px 10px; }
  .vr-trail time { color: var(--muted); font-variant-numeric: tabular-nums; }
  .vr-named a { color: var(--accent); }
  .vr-trail li.refused .vr-did { text-decoration: line-through; }
  .vr-refused { color: var(--warn, var(--muted)); font-size: .9em; }
  @media (max-width: 720px) { .views-record { padding: 8px 12px 24px; } }
</style>

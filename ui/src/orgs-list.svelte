<!-- SURFACE-9: the organizations the reader holds a role in (#/orgs),
     svelte/1 — `orgs.list`, one `org { name, aliases, roots, shortcodes,
     tickets }` each, in the order they were made. A one-shot read: the
     organizations have no watch.
     STUDIO-12: the page's title is page-orgs's.
     ACCESS-72: the reader's own organization (V2-41, `owner` theirs) offers
     a rename on its row — `orgs.rename`, the owner's as an admin's: the
     service's refusal shown as worded (`[data-refused]` in the row), the
     answer's card drawn over the row at once and said page-wide as
     `organization.renamed { from, org }` (the switcher draws it too: one
     `orgs.list` read is shared, and has no watch to hear it by). -->
<script module>
  export const uses = ["orgs.list", "orgs.rename", "auth.whoami"];
  export function organizationChoices(rows, all, principal = null) {
    return [...rows.filter(org => org.name).map(org => ({
      value: org.name,
      label: principal && org.owner === principal ? org.name + " (personal)" : org.name
    })), all];
  }
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  // SURFACE-10: the sheet holds the loading state by its mark (data-sheet="loading").
  let { sheet = null } = $props();

  const b = bus();
  const orgs = live({ snapshot: "orgs.list", params: {}, key: "name", on: {} });
  const door = live({ snapshot: "auth.whoami", params: {}, key: "principal", on: {} });
  const principal = $derived(door.rows[0]?.principal ?? null);
  const root = (r) => r.split(":").pop();

  // ACCESS-72: what this page renamed, by the name the list still has → the card the service answered.
  let renamed = $state({});
  const rows = $derived(orgs.rows.map((o) => renamed[o.name] ?? o));
  // The row being renamed: its name, what is typed, a call out, the refusal.
  let editing = $state(null);
  let to = $state("");
  let sending = $state(false);
  let refused = $state(null);

  function start(o) {
    editing = o.name;
    to = o.name;
    refused = null;
  }
  function stop() {
    editing = null;
    refused = null;
  }
  async function save(o, listed) {
    const next = to.trim();
    if (!next || next === o.name || sending) return next === o.name ? stop() : undefined;
    sending = true;
    const r = await b.call("orgs.rename", { name: o.name, to: next });
    sending = false;
    const done = r?.ok !== false ? (r?.events ?? []).find((e) => e.type === "renamed") : null;
    if (!done) {
      const said = (r?.events ?? []).find((e) => e.type === "error" || e.type === "not_found");
      refused = said?.message ?? r?.message ?? (said?.type === "not_found" ? `no organization named ${o.name}` : "refused");
      return;
    }
    renamed = { ...renamed, [listed]: done.org };
    b.emit("organization.renamed", { from: done.from, org: done.org });
    stop();
  }
  function keyed(ev, o, listed) {
    if (ev.key === "Enter") save(o, listed);
    if (ev.key === "Escape") stop();
  }
</script>

<section class="orgs-list" data-surface="orgs-list">
  <div class="page-head">
    <span class="sub">the ones you hold a role in</span>
    {#if $orgs.status !== "live"}<span class="state" data-loading={$orgs.status}>{$orgs.status}</span>{/if}
  </div>
  <div class="panel">
    <div class="th"><span>organization</span><span>tickets</span><span>shortcodes</span><span>was</span><span>roots</span></div>
    {#each orgs.rows as listed, i (listed.name)}
      {@const o = rows[i]}
      {@const own = !!principal && o.owner === principal}
      <div class="tr" data-id={o.name} data-own={own ? "" : undefined}>
        <span class="name" data-field="name">
          {#if editing === o.name}
            <span class="rename" data-rename="">
              <!-- svelte-ignore a11y_autofocus -->
              <input class="to" data-field="to" aria-label="New name" autofocus bind:value={to} disabled={sending} onkeydown={(ev) => keyed(ev, o, listed.name)}/>
              <button type="button" data-action="save" disabled={sending || !to.trim()} onclick={() => save(o, listed.name)}>{sending ? "renaming…" : "rename"}</button>
              <button type="button" class="quiet" data-action="cancel" disabled={sending} onclick={stop}>cancel</button>
              {#if refused}<span class="said" data-refused="">{refused}</span>{/if}
            </span>
          {:else}
            {o.name}{#if own}<span class="mine" data-field="personal">yours</span><button type="button" class="quiet" data-action="rename" onclick={() => start(o)}>rename</button>{/if}
          {/if}
        </span>
        <span class="meta" data-field="tickets">{o.tickets}</span>
        <span class="meta" data-field="shortcodes">{o.shortcodes}</span>
        <span class="meta" data-field="aliases">{(o.aliases ?? []).join(", ")}</span>
        <span class="roots" data-field="roots">{#each o.roots ?? [] as r (r)}<span class="chip">{root(r)}</span>{/each}</span>
      </div>
    {/each}
    {#if sheet === "loading" || $orgs.status === "pending"}<div class="tr"><span data-loading="">hypermemetic</span></div>{/if}
    {#if $orgs.status === "live" && orgs.rows.length === 0}<p class="empty" data-empty="">You hold a role in no organization.</p>{/if}
    {#if $orgs.status === "error" || $orgs.status === "refused"}<p class="empty" data-refused="">refused: {$orgs.message}</p>{/if}
  </div>
</section>

<style>
  .orgs-list { max-width: 1180px; margin: 0 auto; padding: 18px 24px 40px; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .page-head { display: flex; align-items: baseline; gap: 10px; margin: 0 0 14px; }
  .sub { color: var(--muted); font-size: 12px; }
  .state { margin-left: auto; font-size: 11px; color: var(--muted); }
  .panel { overflow: hidden; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); }
  .th, .tr { display: grid; grid-template-columns: minmax(140px, 1fr) 90px 90px minmax(0, 1fr) minmax(0, 2fr); gap: 0 12px; align-items: center; padding: 0 10px; }
  .th { padding-top: 6px; padding-bottom: 6px; font-size: 11px; font-weight: var(--weight-medium); color: var(--muted); border-bottom: var(--border) solid var(--line); }
  .tr { min-height: 34px; padding-top: 4px; padding-bottom: 4px; border-bottom: var(--border) solid var(--line); transition: background-color var(--motion-fast) var(--ease); }
  .tr:last-child { border-bottom: 0; }
  .tr:hover, .tr:global([data-sheet~=hover]) { background: var(--hover); }
  .name { color: var(--accent); font-weight: var(--weight-medium); overflow-wrap: anywhere; }
  .mine { margin-left: 6px; font-size: 11px; font-weight: normal; color: var(--muted); }
  .rename { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .to { min-width: 0; flex: 1 1 180px; padding: 2px 6px; font: inherit; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { padding: 1px 8px; font: inherit; font-size: 12px; color: var(--ink); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-sm); cursor: pointer; }
  button.quiet { margin-left: 6px; color: var(--muted); background: transparent; border-color: transparent; }
  button:disabled, button:global([data-sheet~=disabled]) { opacity: 0.6; cursor: default; }
  .said { flex-basis: 100%; font-size: 12px; font-weight: normal; }
  .meta { color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .roots { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { padding: 0 7px; font-size: 11px; line-height: 18px; color: var(--chip-fg); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); }
  [data-loading] { color: transparent; background: var(--skeleton); border-radius: var(--radius-sm); }
  .empty { margin: 8px 10px; color: var(--muted); }
  [data-refused] { color: var(--warn); }
  @media (prefers-reduced-motion: reduce) { .tr { transition: none; } }
  @media (max-width: 720px) { .th { display: none; } .tr { grid-template-columns: 1fr auto; } .tr > span:nth-child(n+3) { display: none; } }
</style>

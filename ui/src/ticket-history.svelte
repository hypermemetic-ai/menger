<!-- The transition log and the body revisions of one ticket, newest first.
     The head shares the transition snapshot and the page shares the newest
     revision watch. Older revision pages are immutable. -->
<script module>
  export const uses = ["tickets.history", "tickets.watch", "tickets.revisions.list"];
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  import { olderPage, revWho } from "./revision-label.svelte";

  const b = bus();
  const preview = 5;
  let expandedFor = $state(null);
  let { id, uid = null, ticket: ticketKey = id, sheet = null } = $props();
  const ref = $derived(uid || id);
  const history = live({ snapshot: "tickets.history", params: () => ({ id: ref }), changes: "tickets.watch", key: "transition", on: { transition: "upsert:." } });
  const latest = live({ snapshot: "tickets.revisions.list", params: () => ({ id, limit: 1 }), changes: "tickets.watch",
    changes_params: { revisions: true }, key: "ticket", on: { revised: "upsert:." } });
  const newest = $derived(latest.rows.find(r => r.ticket === ticketKey));
  let revisions = $state.raw([]);
  let issue = $state("");
  let cache = { id: null, rev: 0, rows: [] };

  $effect(() => {
    const ticket = ref, top = newest;
    let stale = false;
    if (cache.id !== ticket) {
      cache = { id: ticket, rev: 0, rows: [] };
      revisions = [];
      expandedFor = null;
    }
    issue = "";
    // A short name may be ambiguous. The page shares its watch by that
    // name, but the UID still identifies the exact revision pages to read.
    if (!top && latest.status !== "live") return;
    async function refresh() {
      // A revised event can renew the same revision. Re-read that row too,
      // retaining everything strictly older even when several writes arrive.
      const fresh = [];
      let before = top?.rev ? top.rev + 1 : undefined;
      do {
        const page = top?.rev === 1 && top.at_unix != null
          ? { rows: [top] } : await olderPage(b, ticket, before);
        if (stale) return;
        if (page.message) throw new Error(page.message);
        if (!page.rows.length) break;
        fresh.push(...page.rows);
        before = page.rows.at(-1).rev;
      } while (before > 1 && before > cache.rev);
      const rows = fresh.concat(cache.rows.filter(r => r.rev < before));
      cache = { id: ticket, rev: rows[0]?.rev ?? 0, rows };
      revisions = rows;
    }
    refresh().catch(error => { if (!stale) issue = error.message; });
    return () => { stale = true; };
  });

  const steps = $derived.by(() => {
    const transitions = history.rows.map(r => r.transition).filter(h => h?.ticket === ticketKey).sort((a, b) => b.id - a.id);
    // Both clocks have second precision. Status and kind changes also have
    // a revision number, so an amendment in that second can be placed on
    // the correct side of them. Archive changes only have a transition id.
    const ranks = new Map();
    const group = (h, field) => JSON.stringify([h.at_unix, h.actor, field]);
    const entries = [];
    for (const r of revisions) {
      if (r.ticket !== ticketKey) continue;
      if (r.fields.includes("body")) entries.push({ ...r, field: "body", rank: r.rev });
      for (const field of r.fields) {
        if (!["created", "status", "kind"].includes(field)) continue;
        const k = group(r, field);
        if (!ranks.has(k)) ranks.set(k, []);
        ranks.get(k).push(r.rev);
      }
    }
    let ceiling = Infinity, second;
    for (const h of transitions) {
      if (second !== h.at_unix) { second = h.at_unix; ceiling = Infinity; }
      const field = h.field === "status" && h.from == null ? "created" : h.field;
      const rank = ranks.get(group(h, field))?.shift() ?? ceiling;
      entries.push({ ...h, rank });
      ceiling = rank;
    }
    return entries.sort((a, b) => b.at_unix - a.at_unix || b.rank - a.rank);
  });
  const expanded = $derived(expandedFor === ref);
  const two = (n) => String(n).padStart(2, "0");
  const when = (s) => { const d = new Date(s * 1000); return `${two(d.getUTCMonth() + 1)}-${two(d.getUTCDate())} ${two(d.getUTCHours())}:${two(d.getUTCMinutes())}`; };
  const full = (s) => new Date(s * 1000).toISOString().replace("T", " ").slice(0, 16) + " UTC";
</script>

<section class="ticket-history" data-surface="ticket-history">
  <h2 class="sec">History <span class="n">{steps.length}</span><span class="aside">UTC</span></h2>
  {#if sheet === "loading" || history.status === "pending"}<div data-loading aria-busy="true"><i class="bone"></i><i class="bone"></i></div>{/if}
  {#if history.status === "error" || history.status === "refused"}<p class="refused" data-refused>{history.message}</p>{/if}
  {#if issue || latest.status === "error" || latest.status === "refused"}<p class="refused" data-refused>{issue || latest.message}</p>{/if}
  <ol class="hist">
    {#each expanded ? steps : steps.slice(0, preview) as h (h.field === "body" ? `rev-${h.rev}` : h.id)}
      <li class="item" data-id={h.id ?? h.rev} data-transition={h.field}>
        <time class="at" data-field="at" data-at={h.at_unix} title={full(h.at_unix)}>{when(h.at_unix)}</time>
        <span class="by" data-field="actor" title={h.actor}>{revWho(h)}</span>
        <span class="what">
          {#if h.field === "status"}
            {#if h.from == null}<span class="word">created ·</span>{:else}<span class="st" data-status={h.from} data-field="from">{h.from}</span><span class="ar" aria-hidden="true">→</span>{/if}
            <span class="st" data-status={h.to} data-field="to">{h.to}</span>
          {:else if h.field === "body"}
            <span class="word">Body amended</span><span class="rev">rev {h.rev}</span>
          {:else}
            <span class="word">{h.field}</span>
            <code data-field="from">{h.from ?? "—"}</code><span class="ar" aria-hidden="true">→</span><code data-field="to">{h.to}</code>
          {/if}
          <span class="src">{h.source}</span>
          {#if h.message}<span class="why">{h.message}</span>{/if}
        </span>
      </li>
    {/each}
  </ol>
  {#if steps.length > preview}
    <button type="button" class="fold" aria-expanded={expanded} onclick={() => expandedFor = expanded ? null : ref}>{expanded ? "show fewer" : `show all ${steps.length}`}</button>
  {/if}
  {#if history.status === "live" && latest.status === "live" && !issue && steps.length === 0}<p class="empty" data-empty>no history yet</p>{/if}
</section>

<style>
  .ticket-history { color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .ticket-history .sec { display: flex; gap: 7px; align-items: baseline; margin: 22px 0 6px; font-size: 13px; font-weight: var(--weight-medium); color: var(--muted); text-transform: uppercase; letter-spacing: .06em; }
  .ticket-history .n { color: var(--ink); font-variant-numeric: tabular-nums; text-transform: none; letter-spacing: 0; }
  .ticket-history .aside { margin-left: auto; text-transform: none; letter-spacing: 0; }
  .ticket-history .hist { list-style: none; margin: 0; padding: 0 0 0 14px; border-left: var(--border) solid var(--tree-line); }
  .ticket-history .item { position: relative; display: grid; grid-template-columns: 76px 58px minmax(0, 1fr); gap: 6px; align-items: baseline; padding: 4px; font-size: 13px; border-radius: var(--radius); transition: background-color var(--motion-fast) var(--ease); }
  .ticket-history .item:hover, .ticket-history .item:global([data-sheet~=hover]) { background: var(--hover); }
  .ticket-history .item::before { content: ""; position: absolute; left: -18px; top: 10px; width: 7px; height: 7px; border-radius: 50%; background: var(--bg); border: var(--border) solid var(--tree-line); }
  .ticket-history .item[data-transition=status]::before { background: var(--accent); border-color: var(--accent); }
  .ticket-history .at { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .ticket-history .by { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: var(--weight-medium); }
  .fold { min-height: 44px; padding: 0 6px; font: inherit; font-size: 13px; color: var(--accent); border: 0; background: transparent; cursor: pointer; }
  .fold:hover { background: var(--hover); }
  .fold:focus-visible, .fold:global([data-sheet~=focus]) { outline: 2px solid var(--focus); }
  .ticket-history .what { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; color: var(--muted); }
  .ticket-history code { font-family: var(--mono); color: var(--accent); }
  .ticket-history .src { padding: 0 5px; font-size: 13px; line-height: 15px; color: var(--chip-fg); background: var(--chip-bg); border-radius: var(--radius-sm); }
  .ticket-history .why { flex-basis: 100%; overflow-wrap: anywhere; color: var(--ink); font-family: var(--sans); }
  .ticket-history .st { display: inline-block; padding: 0 7px; font-size: 13px; line-height: 18px; white-space: nowrap; border-radius: var(--radius-md); background: var(--st-draft-bg); color: var(--st-draft-fg); }
  .ticket-history .st[data-status=Pending] { background: var(--st-pending-bg); color: var(--st-pending-fg); }
  .ticket-history .st[data-status=Ready] { background: var(--st-ready-bg); color: var(--st-ready-fg); }
  .ticket-history .st[data-status=Coding] { background: var(--st-coding-bg); color: var(--st-coding-fg); }
  .ticket-history .st[data-status="In Review"] { background: var(--st-in-review-bg); color: var(--st-in-review-fg); }
  .ticket-history .st[data-status=Complete] { background: var(--st-complete-bg); color: var(--st-complete-fg); }
  .ticket-history .st[data-status=Blocked] { background: var(--st-blocked-bg); color: var(--st-blocked-fg); }
  .ticket-history .st[data-status=Superseded] { background: var(--st-superseded-bg); color: var(--st-superseded-fg); }
  .ticket-history .st[data-status=Canceled] { background: var(--st-canceled-bg); color: var(--st-canceled-fg); }
  .ticket-history .st[data-status="Draft"] { background: var(--st-draft-bg); color: var(--st-draft-fg); }
  .ticket-history .st[data-status="Epic"] { background: var(--st-epic-bg); color: var(--st-epic-fg); }
  .ticket-history .st[data-status="Doc"] { background: var(--st-doc-bg); color: var(--st-doc-fg); }
  .ticket-history .empty { margin: 0; padding: 8px 6px; font-size: 13px; color: var(--muted); }
  .ticket-history .refused { margin: 4px 0; font-size: 13px; color: var(--warn); }
  .ticket-history .bone { display: block; height: 10px; margin: 6px 0; background: var(--skeleton); border-radius: var(--radius-sm); }
  @media (prefers-reduced-motion: reduce) {
    .ticket-history .item { transition: none; }
  }
</style>

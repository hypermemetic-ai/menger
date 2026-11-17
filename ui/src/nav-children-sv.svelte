<!-- FRAME-25: an open node of the nav in real Svelte (svelte/1) — v1's
     tree (AGS-20, SCALE-24) — one page of its children, asked once when it
     opens (`list { parent, limit: 200 }`; a shortcode with no root, `list
     { epic }`) — the one call an open costs (a watch per open node would be
     a stream of the whole store each; the roll-ups above stay live on the
     tree's one `group_changed`). Each child is a row (nav-row-sv)
     that opens in turn, at any depth, to its own children — this component
     again — and after a ticket's children come the shortcodes hosted under
     it (AGS-20: a sub-shortcode nests under its host), each a nav-group-sv —
     in its root's place when its root is one of the children (AGS-23).
     A node of more than a page says how many more and asks for the next
     when told. nav-tree-sv imports it; it is a component in its own right
     too. What is open is the nav's (nav-tree-sv's context), kept across
     reloads. SHELL.176-4: the row of the ticket open beside the nav is
     marked (`nav.current`), and a node the way to it runs through
     (`nav.want(node)`, the child it leads to) asks its next page while that
     child is not among its rows and the last page came back full — twice
     as many each time, so a child 3,000 down costs five asks, not fifteen.
     FRAME-67: once its page is in and it asks no more, it tells the nav
     (`nav.reached(node, child, found)`) whether it holds that child: the
     nav pins the open ticket from that, never from a wait. -->
<script module>
  // PERF-15: a row is the fields drawn, not the whole summary row.
  const FIELDS = ["id", "uid", "title", "kind", "status", "child_count", "parent"];
  const PAGE = 200;
  export const uses = ["tickets.list"];

  /** SHELL.176-7: what the nav reads of the open ticket and each ancestor — a summary row thinned to these,
   *  never a whole ticket with its body (the walk was a `get` a level, the body each time). */
  const WAY = ["id", "uid", "uid_of", "title", "kind", "status", "frozen", "archived", "hidden", "parent", "epic", "shortcode"];
  /** The ticket `id` names, archived or hidden, as one thinned row; null when it names none, or two (a bare
   *  name two organizations hold — as `get` answers no ticket for it). */
  async function one(b, id) {
    const r = await b.call("tickets.list", { filter: `ticket ${id} and (archived or not archived) and (hidden or not hidden)`, fields: WAY, limit: 2 });
    if (!r?.ok) return null;
    const rows = (r.events ?? []).flatMap((e) => (e?.type === "rows" ? e.items ?? [] : [e])).map((e) => e?.summary).filter(Boolean);
    return rows.length === 1 ? rows[0] : null;
  }
  /** SHELL.176-4's walk up from `id` (nav-tree-sv's): the ticket, then its parent, …, each a thinned row, one
   *  call a level (the service answers no ancestors in one), each parent asked by its uid (`uid_of`), so a
   *  bare name two organizations share never stops the way. `stop()` ends it early. */
  export async function lineage(b, id, stop = () => false) {
    const chain = [];
    for (let at = id; at && chain.length < 32 && !stop();) {
      const t = await one(b, at);
      if (!t) break;
      chain.push(t);
      at = t.parent == null ? null : (t.uid_of?.[t.parent] ?? t.parent);
    }
    return chain;
  }
</script>

<script>
  import { getContext, setContext } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";
  import Row from "./nav-row-sv.svelte";
  import NavChildren from "./nav-children-sv.svelte";
  import NavGroup from "./nav-group-sv.svelte";

  let { parent = null, epic = null, count = null } = $props();
  // STUDIO-24: alone (no nav-tree-sv above it, as on the studio's canvas) it keeps
  // its own open set and hands it down, so its arrows open and close.
  const nav = getContext("menger.nav") ?? ownNav();
  function ownNav() {
    const open = new SvelteSet();
    const n = { isOpen: (id) => open.has(id), toggle: (id) => (open.has(id) ? open.delete(id) : open.add(id)), hosted: () => [] };
    setContext("menger.nav", n);
    return n;
  }
  const base = location.hash.startsWith("#/sv/") ? "#/sv/" : "#/";
  let pages = $state(1);
  const kids = live({ snapshot: "tickets.list",
                      params: () => ({ ...(parent != null ? { parent } : { epic }), summary: true, limit: PAGE * pages, fields: FIELDS }),
                      key: "id" });
  const list = $derived($kids.rows);
  // SHELL.176-8: a node asks its page once and watches nothing, so a write made from the right-click
  // menu (ticket-menu) is told on the bus — `ticket.changed { ticket }`, the write's answer — and the
  // row it names draws it at once.
  const b = bus();
  let changed = $state({});
  b.on("ticket.changed", (d) => {
    const x = d?.ticket;
    if (x?.id && list.some((c) => c.id === x.id)) changed[x.id] = { title: x.title, kind: x.kind, status: x.status, frozen: x.frozen };
  });
  const hosted = $derived(parent != null ? nav.hosted(parent) : []);
  // AGS-23: a child that roots a shortcode hosted here is that shortcode's row, in its place.
  const rooted = $derived(new Map(hosted.filter((g) => g.root != null).map((g) => [g.root, g])));
  const listed = $derived(new Set(list.map((c) => c.id)));
  const more = $derived(count != null ? Math.max(0, count - list.length) : 0);
  const expandable = (c) => (c.child_count ?? 0) > 0 || nav.hosted(c.id).length > 0;
  // FRAME-67: a page asked is outstanding until its rows are in — the collection has left `live` and come
  // back, or holds more rows than when it was asked; the rows before it are still `live` as it is asked.
  let paging = $state(false);
  let left = false;
  let had = 0;
  function ask(n) { paging = true; left = false; had = list.length; pages = n; }
  $effect(() => {
    const st = $kids.status;
    const n = list.length;
    if (!paging) return;
    if (st !== "live") left = true;
    else if (left || n > had) paging = false;
  });
  // SHELL.176-4: the way to the open ticket runs through this node: page until its child is drawn.
  const wanted = $derived(nav.want?.(parent ?? epic) ?? null);
  $effect(() => {
    if (wanted != null && !paging && $kids.status === "live" && !listed.has(wanted) && list.length >= PAGE * pages && pages < 64) ask(pages * 2);
  });
  // FRAME-67: the nav pins the open ticket from what was read — so this node says whether it holds the child
  // the way leads to (a row, or a sub-shortcode's in its place), once its page is in and it asks no more.
  $effect(() => {
    if (wanted == null || !nav.reached || paging || $kids.status !== "live") return;
    const found = listed.has(wanted) || hosted.some((g) => g.root === wanted);
    if (found || list.length < PAGE * pages || pages >= 64) nav.reached(parent ?? epic, wanted, found);
  });
</script>

<ul class="nav-children" role="group" data-nav-children={parent ?? epic}>
  {#each list as c (c.id)}
    {@const open = nav.isOpen(c.id)}
    {@const sub = rooted.get(c.id)}
    {#if sub}
      <NavGroup g={sub}/>
    {:else}
    {@const now = changed[c.id] ? { ...c, ...changed[c.id] } : c}
    <li class="nav-item" role="treeitem" aria-selected="false" aria-expanded={expandable(c) ? (open ? "true" : "false") : undefined}>
      <Row id={c.id} href={ticketHref(now, base)} title={now.title} kind={now.kind} status={now.status} frozen={now.frozen}
           expandable={expandable(c)} {open} children={c.child_count || null} current={nav.current?.() === c.id} ontoggle={() => nav.toggle(c.id)}/>
      {#if open && expandable(c)}
        <NavChildren parent={c.id} count={c.child_count}/>
      {/if}
    </li>
    {/if}
  {/each}
  {#each hosted.filter((g) => !listed.has(g.root)) as g (g.shortcode)}
    <NavGroup {g}/>
  {/each}
  {#if more > 0 && $kids.status === "live" && list.length >= PAGE * pages}
    <li class="nav-item more"><button class="more-btn" onclick={() => ask(pages + 1)}>{more} more</button></li>
  {/if}
  {#if $kids.status === "live" && list.length === 0 && hosted.length === 0}<li class="nav-item empty">nothing under it</li>{/if}
</ul>

<style>
  .nav-children { list-style: none; margin: 0 0 0 9px; padding: 0 0 0 12px; }
  .nav-item { position: relative; }
  /* v1's connectors: ├─ for a row with a sibling after it, └─ for the last. */
  .nav-item::before { content: ""; position: absolute; left: -12px; top: 0; bottom: 0; border-left: var(--border) solid var(--tree-line); }
  .nav-item:last-child::before { bottom: auto; height: calc(var(--pitch) / 2); }
  .nav-item::after { content: ""; position: absolute; left: -12px; top: calc(var(--pitch) / 2); width: 10px; border-top: var(--border) solid var(--tree-line); }
  .empty { padding: 4px 6px; color: var(--muted); font-size: 11px; }
  .more-btn { margin: 2px 0; padding: 1px 9px; font-size: 11px; color: var(--muted); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .more-btn:hover, .more-btn:global([data-sheet~=hover]) { color: var(--ink); }
</style>

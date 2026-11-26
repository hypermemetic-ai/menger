<!-- FRAME-14: nav-tree in real Svelte (svelte/1). Tree is v1's tree
     (AGS-12, AGS-18, AGS-20, AGS-23, AGS-25, AGS-29; v1's frontend/src/nav.rs
     at v0.0.1): `nav groups` — a shortcode a row, drawn as its root ticket's
     (nav-group-sv) with its roll-up live on `group_changed` — and any node
     opens, at any depth, to one page of its children (nav-children-sv); a
     sub-shortcode nests under its host ticket, and is at the top only when
     its host's shortcode is not in the reader's view. Rows (nav-row-sv) carry
     the kind's glyph, the id and title, a count and the status's tag, on
     v1's connectors. What is open persists in localStorage (AGS-12: a new
     shortcode opens closed). The tree is a WAI-ARIA tree (AGS-18): Up/Down
     (k/j) move, Right/Left (l/h) open a node or step between it and its
     children, Home/End jump, Enter opens the ticket. Flat pages through all
     matches in the selected order. Tree orders tickets within each parent.
     Under a filter each shortcode says how many match. FRAME-25: the
     siblings are imported from ui/src (FRAME-19), bundled into this module
     and on its bus.

     SHELL.176-4 (the owner, 2026-11-14: "I want the nav to always show the
     ticket i'm open on"): `current`, the ticket open beside the nav (the
     ticket page's `data-current` on its section). The nav walks its
     ancestors (parent by parent, SHELL.176-7: thinned rows, no body), opens each one's node — a ticket
     that roots a shortcode is that shortcode's row — and the shortcode it is
     in, adding to what is open and taking nothing away; a node on the way
     pages until the child it leads to is drawn (nav-children-sv,
     `want`). The open ticket's row is marked (`[data-nav-current]`,
     `aria-current="page"`) in Tree and in Flat, and scrolled into the nav's
     column once per ticket and mode, a third of the way down — never when
     the person has wheeled, touched, clicked or pressed a key in the nav
     since, never when it is in view already (nor while the engine still
     holds the section unlaid, FRAME-50). FRAME-67 (the owner, 2026-11-14:
     "pin from the data"): the ticket is pinned above the rows
     (`[data-nav-pinned]`), marked, saying why (`[data-nav-pinned-why]`), at
     once from what was read, with no wait: in Flat once its page is read
     without it — archived, past the first 200, or outside the filter (asked
     by `nav member`); in Tree when it is archived or hidden, when the
     shortcode the way begins in is not drawn or a node on the way is closed,
     or when a node on the way has read every page it will ask without the
     child it leads to (nav-children-sv's `nav.reached`) — not in the tree.
     While a node still has a page outstanding nothing is pinned. -->
<script module>
  export const uses = ["tickets.nav.groups", "tickets.watch", "tickets.nav.counts", "tickets.nav.member", "tickets.filters.list", "tickets.list"];
  const CHOICE = "menger.nav.filter";
  const OPEN = "menger.nav.open";
  /** The nearest ancestor that scrolls (`full`: and is taller than its box now). */
  function scroller(el, full = true) {
    for (let p = el.parentElement; p; p = p.parentElement) {
      const o = getComputedStyle(p).overflowY;
      if ((o === "auto" || o === "scroll") && (!full || p.scrollHeight > p.clientHeight)) return p;
    }
    return null;
  }
  const MOVES = ["wheel", "touchstart", "pointerdown", "keydown"];
</script>

<script>
  import { setContext, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref, inOrg, activeOrg, splitTop } from "./ticket-links.svelte";
  import Row from "./nav-row-sv.svelte";
  import { RECENT } from "./filter-chips.svelte";
  import NavFlat from "./nav-flat-sv.svelte";
  import NavChildren, { lineage } from "./nav-children-sv.svelte";
  import NavGroup from "./nav-group-sv.svelte";

  let { filter: routed = null, current = null } = $props();
  const b = bus();
  const organization = activeOrg(b);
  const all = "· order code";
  const saved = live({ snapshot: "tickets.filters.list", params: {}, changes: "tickets.watch", key: "name",
    on: { filter_saved: "upsert:filter", filter_deleted: "remove:name" } });
  function readChoice() {
    try { return JSON.parse(sessionStorage.getItem(CHOICE)); } catch { return null; }
  }
  let choice = $state(readChoice());
  const routeKey = $derived(routed ?? RECENT);
  const selection = $derived(choice?.route === routeKey ? choice.value : "route");
  function select(value, order = null) {
    choice = { route: routeKey, value, order };
    try { sessionStorage.setItem(CHOICE, JSON.stringify(choice)); } catch { /* available for this view */ }
  }
  const picked = $derived(saved.rows.find(row => "saved:" + row.name === selection));
  const expression = $derived(picked?.filter ?? (selection === "all" ? all : selection === "recent" ? RECENT : routed ?? RECENT));
  const ordered = $derived.by(() => {
    if (choice?.route !== routeKey || !choice.order || (selection.startsWith("saved:") && !picked)) return expression;
    const [body, ...display] = splitTop(expression, /^·/);
    return [body, ...display.filter(p => !/^order /i.test(p)), "order " + choice.order].join(" · ").trim();
  });
  const filter = $derived(inOrg(ordered === all ? null : ordered, organization.name));
  const recent = $derived(splitTop(ordered, /^·/).slice(1).some(part => /^order changed$/i.test(part)));
  const menuValue = $derived(picked ? selection : expression === RECENT ? "recent" : expression === all ? "all" : "route");

  // One subscription for the tree, including clock-relative membership changes.
  let revision = $state(0);
  $effect(() => {
    let timer;
    const stream = b.stream("tickets.watch", { filter }, item => {
      if (item.type !== "data" || !item.content?.type || ["watching", "error"].includes(item.content.type)) return;
      if (timer == null) timer = setTimeout(() => { timer = null; revision++; }, 100);
    });
    return () => { clearTimeout(timer); stream.stop(); };
  });
  const base = location.hash.startsWith("#/sv/") ? "#/sv/" : "#/";
  // EDITOR-4: the board itself is #/board (#/ is the editor); under #/sv/ the alias stays.
  const board = base === "#/" ? "#/board" : base;

  const groups = live({ snapshot: "tickets.nav.groups", params: {}, changes: "tickets.watch", key: "shortcode", on: { group_changed: "upsert:group" } });
  let flat = $state(false);
  let optionsOpen = $state(false);
  const scopeLabel = $derived(picked?.name ?? (menuValue === "recent" ? "Last 24h" : menuValue === "all" ? "All tickets" : "Filtered"));
  let activity = $state(null);
  let loadedFilter;
  let issue = $state("");
  $effect(() => {
    if (flat) return;
    const f = filter;
    const byTime = recent;
    void revision;
    let stopped = false;
    if (loadedFilter !== f) { activity = null; loadedFilter = f; }
    issue = "";
    async function load() {
      const byCode = new Map();
      const res = await b.call("tickets.nav.counts", { filter: f });
      if (stopped) return;
      if (!res.ok) throw new Error(res.message || "Could not read filter counts.");
      for (const event of res.events) for (const row of event.items ?? [event]) {
        if (row.type === "count" && row.held) byCode.set(row.shortcode, { held: row.held, time: 0 });
      }
      if (byTime && byCode.size) {
        // The first hit in each shortcode is its latest. Stop as soon as each
        // group is ranked, retaining only counts and timestamps between pages.
        const outstanding = new Set(byCode.keys());
        let after = null;
        do {
          const page = await b.call("tickets.list", { filter: f, fields: ["shortcode", "updated_unix"], limit: 500, after });
          if (stopped) return;
          if (!page.ok) throw new Error(page.message || "Could not order ticket groups.");
          after = null;
          for (const event of page.events) {
            if (event.type === "page") after = event.next;
            for (const row of event.items ?? [event]) {
              if (row.summary && outstanding.delete(row.summary.shortcode)) byCode.get(row.summary.shortcode).time = row.summary.updated_unix;
            }
          }
        } while (outstanding.size && after);
      }
      if (!stopped) activity = byCode;
    }
    load().catch(e => { if (!stopped) issue = e.message; });
    return () => { stopped = true; };
  });

  const readOpen = () => { try { const v = JSON.parse(localStorage.getItem(OPEN) || "[]"); return Array.isArray(v) ? v.filter((x) => typeof x === "string") : []; } catch { return []; } };
  let open = $state(readOpen());
  const keep = () => { try { localStorage.setItem(OPEN, JSON.stringify(open)); } catch { /* a private window */ } };

  const drawn = (g) => g.total > 0 || g.docs > 0;
  const codeOf = (id) => String(id ?? "").replace(/^.*\//, "").replace(/-\d+(\.\d+)*$/, "");
  const shown = $derived.by(() => {
    if (!activity) return [];
    const groupsHere = groups.rows.filter(g => drawn(g) && (!organization.name || g.address?.startsWith(organization.name + ":")));
    const branches = new Map();
    for (const g of groupsHere) {
      const value = activity.get(g.shortcode);
      if (!value?.held) continue;
      let address = g.address;
      while (address) {
        branches.set(address, Math.max(branches.get(address) ?? 0, value.time));
        const slash = address.lastIndexOf("/");
        address = slash < 0 ? null : address.slice(0, slash);
      }
    }
    const visible = groupsHere.filter(g => branches.has(g.address));
    if (recent) visible.sort((a, b) => branches.get(b.address) - branches.get(a.address));
    return visible;
  });
  const codes = $derived(new Set(shown.map((g) => g.epic)));
  // AGS-20: a sub-shortcode nests under its host; at the top when its host's shortcode is out of view.
  const top = $derived(shown.filter((g) => g.host == null || !codes.has(codeOf(g.host))));

  // SHELL.176-4: the open ticket, its ancestors (up[0] the ticket, then its parent, …) and the way to it.
  let up = $state([]);
  let wants = $state({});
  // FRAME-67 (the owner, 2026-11-14: "pin from the data"): what was read on the way to the open ticket.
  let path = $state([]); // the nodes the way opens, each a key of `open`
  let head = $state(null); // the shortcode the way begins in
  let reads = $state({}); // node → { child, found }: a node on the way that has read every page it will ask
  let flatRead = $state(null); // { id, filter, found }: Flat's one page, read
  let member = $state(null); // { id, filter, matched }: `nav member`, asked when Flat's page lacks it under a filter
  const here = $derived(up[0]?.id ?? current);
  const groupsIn = $derived(groups.status === "live" || groups.rows.length > 0);
  // UI-20: its shortcodes answered (rows, none or a refusal), it says `nav.drawn` once — sticky (FRAME-53), for the board's loading tile.
  let navSaid = false;
  $effect(() => { if (groups.status !== "pending" && !navSaid) { navSaid = true; untrack(() => b.emit("nav.drawn", {}, { sticky: true })); } });

  setContext("menger.nav", {
    base, board, filter: () => filter, recent: () => recent, revision: () => revision,
    current: () => here,
    want: (node) => (node == null ? null : wants[node] ?? null),
    isOpen: (k) => open.includes(k),
    toggle: (k) => { open = open.includes(k) ? open.filter((x) => x !== k) : [...open, k]; keep(); },
    hosted: (id) => shown.filter((g) => g.host === id && codes.has(codeOf(g.host))),
    held: (sc) => filter == null ? null : activity?.get(sc)?.held ?? 0,
    // FRAME-67: a node on the way (nav-children-sv) says whether it holds the child the way leads to, once it
    // asks no more pages; Flat (nav-flat-sv) whether its page holds the open ticket, once it is read.
    reached: (node, child, found) => untrack(() => {
      const r = reads[node];
      if (wants[node] === child && (!r || r.child !== child || r.found !== found)) reads = { ...reads, [node]: { child, found } };
    }),
    flatRead: (id, f, found, size) => untrack(() => {
      if (flatRead?.id !== id || flatRead.filter !== f || flatRead.found !== found || flatRead.size !== size) flatRead = { id, filter: f, found, size };
    }),
  });

  // SHELL.176-4: the person's own moves in the nav; the nav never scrolls for a ticket after one.
  // Which came last is all that is asked of these, so a count orders them (no clock beside a live).
  let ticks = 0;
  let since = ++ticks;
  let touched = 0;
  let last = null;
  let root;
  let body;
  // The person's moves are heard on the column that scrolls the nav (the page's, around this section), so a
  // wheel over its empty foot counts too; on the nav itself when nothing around it scrolls. The column is
  // looked up at each move: at mount the section may not be in the page yet (FRAME-50's turns).
  const moved = (e) => { if ((scroller(root, false) ?? root)?.contains(e.target)) touched = ++ticks; };
  $effect(() => {
    for (const m of MOVES) document.addEventListener(m, moved, { capture: true, passive: true });
    return () => { for (const m of MOVES) document.removeEventListener(m, moved, { capture: true }); };
  });

  $effect(() => {
    const id = current;
    if (!id || !groupsIn) { up = []; wants = {}; reads = {}; path = []; head = null; return; }
    let stop = false;
    // The ticket's moment is when it changed, not when the shortcodes came: a wheel while they load counts.
    if (id !== last) { last = id; since = ++ticks; }
    up = [];
    (async () => {
      // SHELL.176-7: ids and parents as thinned rows (nav-children-sv's `lineage`), never whole tickets.
      const chain = await lineage(b, id, () => stop);
      if (stop || !chain.length) return;
      const gs = untrack(() => groups.rows);
      const keys = [];
      const way = {};
      for (let i = 1; i < chain.length; i++) {
        const g = gs.find((g) => g.root === chain[i].id);
        keys.push(g ? g.shortcode : chain[i].id);
        way[chain[i].id] = chain[i - 1].id;
      }
      // A shortcode with no root lists its tickets by epic: open it, and look there for the top.
      const high = chain.at(-1);
      const own = gs.find((g) => g.root === high.id) ? null : gs.find((g) => g.shortcode === high.shortcode || (g.root == null && g.epic === high.epic));
      if (own) { keys.push(own.shortcode); way[own.epic] = high.id; }
      up = chain;
      reads = {};
      wants = way;
      path = keys;
      head = gs.find((g) => g.root === high.id)?.shortcode ?? own?.shortcode ?? null;
      const add = keys.filter((k) => !untrack(() => open).includes(k));
      if (add.length) { open = [...untrack(() => open), ...add]; keep(); }
    })();
    return () => { stop = true; };
  });

  // Watch the nav's rows for the open ticket's: scroll to it once. A section the engine still holds
  // (FRAME-50: `content-visibility: hidden`) has no layout, so the row is not brought until it is drawn;
  // its release is a resize of the nav.
  let scrolled = false;
  $effect(() => {
    const id = here;
    if (!id || !body || up.length === 0) return;
    scrolled = false;
    let gone = false;
    const look = () => {
      if (gone || scrolled) return;
      const el = body.querySelector(`[data-nav-current="${CSS.escape(id)}"]`);
      if (!el || (el.checkVisibility && !el.checkVisibility())) return;
      scrolled = true;
      if (touched < since) bring(el);
    };
    const obs = new MutationObserver(look);
    obs.observe(body, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-nav-current"] });
    const sized = new ResizeObserver(look);
    sized.observe(body);
    untrack(look);
    return () => { gone = true; obs.disconnect(); sized.disconnect(); };
  });

  /** The row in view in the nav's column, a third of the way down; nothing when it is in view already. */
  function bring(el) {
    const sc = scroller(el);
    if (!sc) return;
    const r = el.getBoundingClientRect();
    const box = sc.getBoundingClientRect();
    if (r.top >= box.top && r.bottom <= box.bottom) return;
    sc.scrollTop += r.top - box.top - box.height / 3;
  }

  // FRAME-67: under a filter, whether the ticket Flat's page lacks matches it at all.
  $effect(() => {
    const t = up[0];
    const f = filter ?? null;
    if (!flat || !t || f == null || flatRead?.id !== t.id || flatRead.filter !== f || flatRead.found) return;
    if (untrack(() => member?.id === t.id && member.filter === f)) return;
    let stop = false;
    b.call("tickets.nav.member", { ids: [t.id], filter: f }).then((r) => {
      if (stop) return;
      const m = r?.ok ? r.events.find((e) => e?.type === "member") : null;
      member = { id: t.id, filter: f, matched: m?.matched !== false };
    });
    return () => { stop = true; };
  });

  // FRAME-67: the open ticket pinned above the rows, and why, from what was read — never from a wait: Flat once
  // its page is read without it; Tree when the ticket is archived or hidden, when the way's shortcode is not
  // drawn or a node on it is closed, or when a node on the way has asked every page it will without the child.
  const pin = $derived.by(() => {
    const t = up[0];
    if (!t) return null;
    const as = (why) => ({ t, why });
    if (flat) {
      const f = filter ?? null;
      if (flatRead?.id !== t.id || flatRead.filter !== f || flatRead.found) return null;
      if (t.archived != null) return as("archived");
      const past = "past the first " + flatRead.size;
      if (f == null) return as(past);
      if (member?.id !== t.id || member.filter !== f) return null;
      return as(member.matched ? past : "outside the filter");
    }
    if (t.archived != null) return as("archived");
    if (t.hidden) return as("hidden");
    if (!activity) return null;
    if (head == null || !shown.some((g) => g.shortcode === head)) return as("not in the tree");
    if (path.some((k) => !open.includes(k))) return as("not in the tree");
    for (const [node, child] of Object.entries(wants)) {
      const r = reads[node];
      if (r && r.child === child && !r.found) return as("not in the tree");
    }
    return null;
  });

  function mode(to) {
    flat = to;
    since = ++ticks;
  }

  // AGS-18: the tree's keys, over the rows that are mounted (a closed node mounts nothing).
  let tree;
  const rows = () => [...tree.querySelectorAll("[data-nav-focus]")];
  const itemOf = (el) => el?.closest("[role=treeitem]");
  const focusAt = (list, i) => list[Math.max(0, Math.min(list.length - 1, i))]?.focus();
  function keys(e) {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const list = rows();
    const i = list.indexOf(document.activeElement);
    if (i < 0) return;
    const item = itemOf(list[i]);
    const expanded = item?.getAttribute("aria-expanded");
    const toggle = () => item.querySelector("[data-nav-toggle]")?.click();
    switch (e.key) {
      case "ArrowDown": case "j": focusAt(list, i + 1); break;
      case "ArrowUp": case "k": focusAt(list, i - 1); break;
      case "Home": focusAt(list, 0); break;
      case "End": focusAt(list, list.length - 1); break;
      case "ArrowRight": case "l":
        if (expanded === "false") toggle(); else if (expanded === "true") focusAt(list, i + 1);
        break;
      case "ArrowLeft": case "h":
        if (expanded === "true") toggle();
        else itemOf(item?.parentElement)?.querySelector("[data-nav-focus]")?.focus();
        break;
      default: return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<nav class="nav-tree" data-nav aria-label="shortcodes" data-nav-here={here ?? undefined} bind:this={root}>
  <div class="nav-toolbar">
    <div class="nav-modes" role="group" aria-label="Ticket view">
      <button class="nav-mode" data-nav-mode="tree" aria-pressed={!flat} onclick={() => mode(false)}>Tree</button>
      <button class="nav-mode" data-nav-mode="flat" aria-pressed={flat} onclick={() => mode(true)}>Flat</button>
    </div>
    <button class="scope" aria-label="Filter and sort tickets" aria-expanded={optionsOpen} title={"Filter and sort tickets · " + scopeLabel} onclick={() => optionsOpen = !optionsOpen}>
      <span>{scopeLabel}</span><i aria-hidden="true"></i>
    </button>
  </div>
  {#if optionsOpen}
    <div class="nav-filter">
      <label>Filter<select aria-label="Ticket filter" value={menuValue} onchange={e => select(e.currentTarget.value)}>
        <option value="recent">Worked on in the last 24 hours</option>
        <option value="all">All tickets</option>
        {#if routed && routed !== RECENT && routed !== all}<option value="route">{routed}</option>{/if}
        {#if saved.rows.length}<optgroup label="Saved filters">
          {#each saved.rows as row (row.name)}<option value={"saved:" + row.name}>{row.name}</option>{/each}
        </optgroup>{/if}
      </select></label>
      <label>Sort<select aria-label="Sort tickets" value={recent ? "changed" : "code"} onchange={e => select(menuValue, e.currentTarget.value)}>
        <option value="changed">Most recently changed first</option>
        <option value="code">Ticket code order</option>
      </select></label>
      <a href={"#/filters/" + encodeURIComponent(ordered)}>Manage saved filters</a>
    </div>
  {/if}
  {#if pin}
    <div class="nav-pin" data-nav-pinned={pin.t.id}>
      <Row id={pin.t.id} href={ticketHref(pin.t, base)} title={pin.t.title} kind={pin.t.kind} status={pin.t.status} frozen={pin.t.frozen} current={true}/>
      <span class="nav-pin-why" data-nav-pinned-why>{pin.why}</span>
    </div>
  {/if}
  <div class="nav-body" bind:this={body}>
  {#if flat}
    <NavFlat {filter} current={here}/>
  {:else}
    {#if issue}<p data-refused>{issue}</p>{:else if activity && groups.status === "live" && !top.length}<p data-empty>No ticket matches this filter.</p>{/if}
    <ul class="nav-groups" role="tree" aria-label="tickets" bind:this={tree} onkeydown={keys}>
      {#each top as g (g.shortcode)}
        <NavGroup {g}/>
      {/each}
    </ul>
  {/if}
  </div>
</nav>

<style>
  .nav-tree { container: nav-tree / inline-size; display: flex; flex-direction: column; min-height: 100%; padding: 8px 0; background: var(--panel); font-size: var(--text-size); }
  .nav-toolbar { display:flex; align-items:center; justify-content:space-between; gap:8px; margin:0 10px 6px; border-bottom:1px solid var(--line); }
  .nav-modes { display:flex; gap:2px; }
  .nav-mode,.scope { min-height:30px; padding:0 7px; color:var(--muted); font:inherit; font-size:12px; background:none; border:0; cursor:pointer; }
  .nav-mode { border-bottom:2px solid transparent; }
  .nav-mode[aria-pressed=true], .nav-mode:global([data-sheet~=checked]) { color:var(--ink); border-bottom-color:var(--accent); font-weight:var(--weight-strong); }
  .scope { display:flex; align-items:center; gap:7px; min-width:0; }
  .scope span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .scope i { flex:none; width:5px; height:5px; border:solid currentColor; border-width:0 1px 1px 0; transform:translateY(-1px) rotate(45deg); }
  .scope[aria-expanded=true] i { transform:translateY(2px) rotate(225deg); }
  .nav-toolbar button:hover, .nav-toolbar button:global([data-sheet~=hover]) { color:var(--ink); background:var(--hover); }
  .nav-toolbar button:focus-visible,.nav-filter :is(select,a):focus-visible,.nav-toolbar button:global([data-sheet~=focus]),.nav-filter :is(select,a):global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:-2px; }
  .nav-filter { display:grid; gap:6px; padding:3px 12px 10px; font:12px/1.4 var(--sans); }
  .nav-filter label { display:grid; grid-template-columns:4ch minmax(0,1fr); align-items:center; gap:6px; color:var(--muted); }
  .nav-filter select { width:100%; min-width:0; padding:3px; font:inherit; background:var(--card); color:var(--ink); border:1px solid var(--line); border-radius:var(--radius); }
  .nav-filter a { justify-self:end; color:var(--accent); }
  .nav-groups { list-style: none; margin: 0; padding: 0 6px 0 18px; }
  .nav-pin { margin: 0 6px 8px 10px; padding-bottom: 6px; border-bottom: var(--border) dashed var(--line); }
  .nav-pin-why { display: block; padding: 0 8px 0 40px; font-size: 11px; color: var(--warn); }
  @media (max-width: 720px) {
    .nav-tree { --pitch: 40px; }
    .nav-toolbar button { min-height:40px; }
  }
</style>

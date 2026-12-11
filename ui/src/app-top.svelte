<!-- SURFACE-2: the app's top — app-frame's `top` section. V2-25: the epic
     switcher went with the `epics` activation (the board is the organization's
     whole set), and the `me` link with its page. SHELL.176-9: the health is
     a link to the board (owner, 2026-11-17: "we need the ticket count to open
     the tickets"). The health
     (`tickets.health`'s count, live by `tickets.watch {
     membership }`: one collection keeps what entered, one what left, so a
     ticket made and deleted counts once each way), a search box (enter →
     `#/search/:q`, or `#/search/:q/f/:filter` under the board's filter —
     SURFACE-8's routes), the links, and the palette's button (`palette.open` on
     the bus; the board's `ctrl+k` says the same). STUDIO-11: for an editor —
     `ui.author`'s roles (`auth.requires`) held on `*` (`auth.whoami`'s
     memberships) — the pencil and `ctrl+e`: this page in the studio,
     `#/studio/page/<the plain page hash, encodeURIComponent'd>`; a viewer has neither.
     STUDIO-30: the fixed links went — one dropdown ("pages", showing the page
     you are on) of every route that needs no argument: the live version's
     manifest routes (its hash the newest move of `ui.history`, kept by
     `ui.watch`'s `live`) with `ui.routes.list`'s rows over them (kept by
     `route_changed`, so a route the studio sets appears without a push),
     as the engine's router merges them. Aliases are left out (`#/alone/…`, `#/rhx/…`,
     `#/sv/…`, and a pattern whose component a listed one already shows);
     the board's pages first, then the rest by name. Click, Enter or Space
     opens it; the arrows move, typing filters, Enter goes, Escape closes.
     APP-119: the pages are worked out in page-list (`livePages`, `pagesOf`), which the palette's
     `>` reads too, so the two list the same pages from one subscription.
     The global keys (keys-global), the note window (note-quick) and, SHELL.176-8, the right-click
     menu (ticket-menu) ride here by their bound marks, so every page with the top bar has both; the
     bar's `note` and `jump` buttons emit what the keys emit (`note.open`,
     `palette.open`), and show the chord keys-global lists first.
     APP-126: on a phone (720 px or less) the bar says its own height (`--foot`, set on the root, so every
     page ends above it), is out of the way while a field outside it is typed in on a touch screen
     (`[data-typing]`, `--foot` 0), and, drawn alone in a frame (a ticket's drafts view), stands at the
     foot of an empty stage. Take A: on a phone the bar floats, inset from the edges with the page's ground around it, and its four places (Tickets, Notes, Queue, More) are icons alone; Search and Studio are under More (owner, 2026-12-04: "search can also be in the ..."). -->
<script module>
  export const suite = "core";
  export const uses = ["tickets.health", "tickets.watch", "auth.whoami", "ui.routes.list", "ui.watch", "ui.history", "orgs.list", "tickets.nav.groups", "tickets.nav.counts", "tickets.nav.member", "tickets.filters.list", "tickets.list", "tickets.queued", "threads.list", "threads.watch"];
  /** The page change in progress: one for the page. */
  const move = { now: null };
</script>

<script>
  import { organizationChoices } from "./orgs-list.svelte";
  import StudioOpen from "plexus-ui:studio-open";
  import SearchSelect from "./search-select.svelte";
  import NavTree from "plexus-ui:nav-tree-sv";
  import MotionWatch from "plexus-ui:motion-watch";
  import ErrorCopy from "plexus-ui:error-copy";
  import FaultWatch from "plexus-ui:fault-watch";
  import ThemePicker from "./theme-picker.svelte";
  import Navigation from "./app-navigation.svelte";
  import { bus, live } from "plexus-ui/host";
  import KeysGlobal from "plexus-ui:keys-global";
  import ImageZoom from "plexus-ui:image-zoom";
  import NoteQuick from "plexus-ui:note-quick";
  import MediaPicker from "plexus-ui:media-picker";
  import TicketMenu from "plexus-ui:ticket-menu";
  import WaitingNote from "plexus-ui:waiting-note";
  import { capsOf } from "./keys-global.svelte";
  import { livePages, pagesOf } from "./page-list.svelte";
  import { resolvePage } from "./app-frame.svelte";

  let { here = "board", filter = null } = $props();
  const b = bus();
  // What waits in the queue, for its icon's colour (app-navigation's `waiting`): the tickets queued and awake, and
  // the open page discussions — what the queue's page lists first. Counted at the start, each half minute, and when
  // a discussion changes; a count that cannot be read leaves the icon as it was.
  let waiting = $state(0);
  $effect(() => {
    let on = true, n = 0;
    const count = async () => {
      const k = ++n;
      try {
        const q = await b.call("tickets.queued", { limit: 1 });
        const end = (q.events ?? []).find((e) => e.type === "queue_end");
        let threads = 0, after;
        do {
          const rows = ((await b.call("threads.list", { after })).events ?? []).flatMap((e) => e.items ?? [e]);
          threads += rows.filter((e) => e.type === "thread").length;
          after = rows.find((e) => e.type === "page")?.next;
        } while (on && k === n && after);
        if (on && k === n && end) waiting = Math.max(0, (end.count ?? 0) - (end.snoozed ?? 0)) + threads;
      } catch { /* as it was */ }
    };
    const sub = b.stream("threads.watch", {}, ({ content: e }) => { if (e?.type === "changed") count(); });
    const timer = setInterval(count, 30_000);
    count();
    return () => { on = false; clearInterval(timer); sub?.stop?.(); };
  });
  // APP-126: alone in a frame the bar has no page above it: an empty stage gives it one to stand under.
  const framed = /^\/frame(\/|$)/.test(location.pathname);
  // APP-126: the bar's height on a phone, safe area apart; every page reads it as `--foot`.
  const FOOT = 60;
  let typing = $state(false);
  $effect(() => {
    const touch = matchMedia("(pointer: coarse)");
    const field = (n) => n instanceof HTMLElement && !n.closest(".app-top")
      && (n.isContentEditable || n.matches("textarea, select, input:not([type=button], [type=checkbox], [type=radio], [type=range], [type=file], [type=submit], [type=reset], [type=color])"));
    const read = () => (typing = touch.matches && field(document.activeElement));
    const later = () => setTimeout(read, 0);
    addEventListener("focusin", later); addEventListener("focusout", later); touch.addEventListener("change", read);
    read();
    return () => { removeEventListener("focusin", later); removeEventListener("focusout", later); touch.removeEventListener("change", read); };
  });
  $effect(() => {
    const phone = matchMedia("(max-width: 720px)"), root = document.documentElement.style;
    const foot = typing ? "0px" : FOOT ? `calc(${FOOT}px + env(safe-area-inset-bottom, 0px))` : "0px";
    const set = () => (phone.matches ? root.setProperty("--foot", foot) : root.removeProperty("--foot"));
    set();
    phone.addEventListener("change", set);
    return () => { phone.removeEventListener("change", set); root.removeProperty("--foot"); };
  });
  // The sidebar folds to its icons; kept in this browser, worn on the root so every page's width follows.
  let thin = $state(false);
  try { thin = localStorage.getItem("menger.side") === "thin"; } catch { /* kept for this page */ }
  $effect(() => { document.documentElement.classList.toggle("thin", thin); });
  // Going somewhere: the page leaves and the next arrives from the side it lies on; a ticket's title grows out of its row.
  $effect(() => {
    const still = matchMedia("(prefers-reduced-motion: reduce)");
    const click = (e) => {
      const a = e.composedPath().find((n) => n instanceof HTMLAnchorElement), to = a?.getAttribute("href");
      if (e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || !to?.startsWith("#/") || a.target || to === location.hash || !document.startViewTransition || still.matches) return;
      e.preventDefault();
      const title = a.querySelector(".row-title"), old = document.querySelector(".ticket-head .title");
      if (old && title) old.style.viewTransitionName = "none";
      if (title) title.style.viewTransitionName = "subject";
      document.documentElement.dataset.vt = a.classList.contains("side-link") ? "back" : "on";
      const want = title ? ".ticket-head .title" : null;
      move.now = document.startViewTransition(async () => {
        if (title) title.style.viewTransitionName = "";
        location.hash = to;
        // The next page is waited for, and only so long: past this it draws as it comes.
        const page = resolvePage(to)?.page, shown = () => document.querySelector("app-frame [data-slot=page]");
        const there = () => (!page || shown()?.dataset.component === page) && !document.querySelector("app-frame .frame-status") && (!want || document.querySelector(want));
        const until = performance.now() + 260;
        do { await new Promise((r) => setTimeout(r, 20)); } while (performance.now() < until && !there());
      });
      const mine = move.now;
      if(a.classList.contains("side-link") && matchMedia("(max-width:720px)").matches){
        mine.ready.then(()=>{
          // The outgoing snapshot covers the canvas until the incoming one has painted.
          for(const animation of document.documentElement.getAnimations({subtree:true})){
            if(animation.animationName==="vt-out")animation.effect.setKeyframes([{opacity:1},{opacity:1}]);
            if(animation.animationName==="vt-back")animation.effect.updateTiming({delay:0});
          }
        },()=>{});
      }
      mine.finished.finally(() => { if (move.now === mine) { move.now = null; delete document.documentElement.dataset.vt; } });
    };
    // While a page moves the browser gives a press to nothing: the move ends at once and what is under the press gets it.
    const pressed = (e) => {
      if (!move.now || e.target !== document.documentElement || e.button) return;
      move.now.skipTransition();
      const { clientX: x, clientY: y } = e;
      move.now.finished.finally(() => requestAnimationFrame(() => document.elementFromPoint(x, y)?.closest("a, button, summary, [role=button], [role=tab], label")?.click()));
    };
    addEventListener("click", click);
    addEventListener("pointerdown", pressed, true);
    return () => { removeEventListener("click", click); removeEventListener("pointerdown", pressed, true); };
  });
  function fold() { thin = !thin; try { localStorage.setItem("menger.side", thin ? "thin" : "wide"); } catch { /* this page only */ } }
  const born = live({ snapshot: "tickets.health", params: {}, changes: "tickets.watch", changes_params: { membership: true },
                      key: "id", on: { health: "upsert:.", entered: "upsert:." } });
  const gone = live({ snapshot: "tickets.health", params: {}, changes: "tickets.watch", changes_params: { membership: true },
                      key: "id", on: { health: "upsert:.", left: "upsert:." } });
  const loading = $derived(born.status === "pending" || gone.status === "pending");
  const base = $derived(born.rows.find((r) => r.ticket_count != null)?.ticket_count ?? 0);
  const count = $derived(base + born.rows.filter((r) => r.ticket_count == null).length - gone.rows.filter((r) => r.ticket_count == null).length);

  // STUDIO-30, APP-119: every page that takes no argument, from the live routes (page-list).
  const liveRoutes = livePages(live);
  const pages = $derived(pagesOf(liveRoutes.routes));

  const door = live({ snapshot: "auth.whoami", params: {}, key: "principal", on: {} });
  const organizations = live({ snapshot: "orgs.list", params: {}, key: "name", on: {} });
  const principal = $derived(door.rows[0]?.principal);
  // ACCESS-72: an organization renamed on this page (orgs-list says it) is drawn by its new name at once;
  // the shared `orgs.list` read has no watch to hear it by.
  let renamed = $state({});
  b.on("organization.renamed", (e) => {
    if (!e?.from || !e?.org?.name) return;
    const listed = organizations.rows.find(o => o.name === e.from || renamed[o.name]?.name === e.from)?.name ?? e.from;
    renamed = { ...renamed, [listed]: e.org };
  });
  const options = $derived(organizations.rows.filter(o => o.name).map(o => renamed[o.name] ?? o));
  const orgReady = $derived(organizations.status === "live" && !!principal);
  let picked = $state(null);
  const preference = $derived("menger.org." + principal);
  const rememberedOrg = $derived.by(() => {
    try { return localStorage.getItem(preference); } catch { return null; }
  });
  const chosen = $derived.by(() => {
    const name = picked?.principal === principal ? picked?.name : rememberedOrg;
    return options.find(o => o.name === name || o.aliases?.includes(name))?.name ?? "";
  });
  $effect(() => {
    if (orgReady) b.emit("organization.selected", { name: chosen }, { sticky: true });
  });
  function chooseOrg(name) {
    picked = { principal, name };
    try { localStorage.setItem(preference, name); } catch { /* usable for this page */ }
  }
  // Keep the page menu in step with the address.
  let threadsExpanded = $state(undefined);
  b.on("threads.sidebar.state", ({expanded}) => threadsExpanded = expanded ?? undefined, {last:true});
  let hash = $state(location.hash || "#/");
  let moves = $state(0);
  const hashMoved = (e) => { hash = location.hash || "#/"; if (e?.type === "hashchange") moves++; };
  // V2-42: an old link settled in place to the uid form (`menger.address`: no hashchange) names its ticket too.
  $effect(() => {
    addEventListener("hashchange", hashMoved);
    addEventListener("menger.address", hashMoved);
    return () => { removeEventListener("hashchange", hashMoved); removeEventListener("menger.address", hashMoved); };
  });
  // The tree: Tickets pressed again, on a page of tickets. Going anywhere closes it.
  const onTickets = $derived(/^#\/(board|f|ticket|t)\b/.test(hash));
  const ticketHere = $derived(hash.match(/^#\/ticket\/([A-Za-z0-9.]+-\d+)/)?.[1] ?? hash.match(/^#\/t\/[^/]+\/([A-Z][A-Z0-9.]*-\d+)/)?.[1] ?? null);
  let tree = $state(false);
  $effect(() => { void moves; tree = false; });
  $effect(() => { if (tree) return b.keys({ escape: { to: () => (tree = false), in_inputs: true, only: true, label: "close the tree" } }); });

</script>
{#if framed}<div class="frame-stage" aria-hidden="true"></div>{/if}
<Navigation route={hash} {here} {filter} {pages} {typing} {thin} {tree} {waiting}
  onfold={fold} ontickets={()=>tree=!tree} onnotes={()=>b.emit("notes.list", {})}
  {threadsExpanded} onthreads={()=>b.emit("threads.sidebar.toggle", {})}
  onnavigate={href=>b.navigate(href)} keys={bindings=>b.keys(bindings)}>
  {#snippet organization()}
    <SearchSelect label="Active organization" value={chosen} disabled={!orgReady} onpick={chooseOrg}
    options={organizationChoices(options, { value: "", label: "All organizations" }, principal)}/>
  {/snippet}
  {#snippet tools(hide)}
  <button class="top-jump" type="button" data-action="note.open" title={"write a note (" + capsOf("note.open").join("+") + ")"} onclick={() => { hide(false); b.emit("note.open", {}); }}>note {#each capsOf("note.open") as cap}<kbd class="top-kbd">{cap}</kbd>{/each}</button>
  <button class="top-jump" type="button" data-action="palette.open" onclick={() => { hide(false); b.emit("palette.open", {}); }}>jump {#each capsOf("palette.open") as cap}<kbd class="top-kbd">{cap}</kbd>{/each}</button>
  <StudioOpen/>
  <ThemePicker/>
  <a class="top-health" href="#/board" data-field="health" data-action="tickets.open" data-loading={loading ? "" : undefined} data-state={born.status === "live" ? "live" : "offline"} title={"open the tickets (" + born.status + ")"}><b data-health-count>{loading ? 0 : count}</b>tickets</a>

  {/snippet}
  {#snippet accessories()}
  <FaultWatch/>
  <MotionWatch/>
  <ErrorCopy/>
  <NoteQuick/>
  <MediaPicker/>
  <KeysGlobal/>
  <ImageZoom/>
  <TicketMenu/>
  {#if tree}
    <button class="tree-scrim" type="button" aria-label="Close the tree" tabindex="-1" onclick={() => (tree = false)}></button>
    <aside class="tree" data-surface="tree" aria-label="Ticket tree">
      <p class="tree-head"><a href="#/board">Recent</a><a href={"#/f/" + encodeURIComponent("· order code")}>All tickets</a></p>
      <NavTree filter={filter} current={ticketHere}/>
    </aside>
  {/if}
  {/snippet}
</Navigation>
<!-- ACCESS-73: someone who holds nothing is told so under the bar of every page, with a note for the admins. -->
<WaitingNote/>

<style>
  .frame-stage { height:420px; }
</style>

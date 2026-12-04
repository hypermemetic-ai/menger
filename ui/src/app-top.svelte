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
     foot of an empty stage. Take A: on a phone the bar floats, inset from the edges with the page's ground around it, and its four places (Tickets, Notes, Queue, More) are icons alone; Search and Studio are under More (owner, 2026-12-04: "search can also be in the ...").
     APP-132 (owner, 2026-12-04: "sidebars generally neex to be custom and really tiny or hidden"): above 721 px the
     sidebar is a 48 px rail of icons unless the reader pinned it (`menger.side` = `wide`, as the fold kept it
     before; anything else is the rail). Its control, or ctrl+\ (`side.toggle`, keys-global), opens it to its
     full width over the page (`[data-over]`: the body's padding does not change, so nothing moves); there
     `[data-action=side.pin]` keeps it open beside the page, and Escape, a press outside or going somewhere
     closes it. A page says its sidebar on the bus, `side.page` (sticky): `{ here, mode?: "rail" | "full" |
     "none", holds?: { label, component, props } }`, `here` the frame's word for the page, so what one page
     said is not read for the next. `none` draws no sidebar whatever the pin says, and one control at the top
     left corner (`[data-action=side.show]`) that opens it over the page; `full` draws it wide for a reader who
     has not folded it by hand; `holds` names a bundle component placed under the places while the bar is open
     (`[data-field=own]`, a bound mark: the board its tree, a ticket its sections). Its desktop mode sets the frame’s existing `--side` width. Marks: `[data-side=rail|wide|none]`,
     `[data-over]`, `[data-thin]` (the words are not shown). The phone's bar is not changed. -->
<script module>
  export const suite = "core";
  export const uses = ["tickets.health", "tickets.watch", "auth.whoami", "ui.routes.list", "ui.watch", "ui.history", "orgs.list", "tickets.nav.groups", "tickets.nav.counts", "tickets.nav.member", "tickets.filters.list", "tickets.list"];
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
  import { tick } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import KeysGlobal from "plexus-ui:keys-global";
  import ImageZoom from "plexus-ui:image-zoom";
  import NoteQuick from "plexus-ui:note-quick";
  import MediaPicker from "plexus-ui:media-picker";
  import TicketMenu from "plexus-ui:ticket-menu";
  import WaitingNote from "plexus-ui:waiting-note";
  import { capsOf, sidebarMedia } from "./keys-global.svelte";
  import { livePages, pagesOf } from "./page-list.svelte";
  import { resolvePage } from "./app-frame.svelte";

  let { here = "board", filter = null, frametop = null } = $props();
  const b = bus();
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
  // APP-132: the sidebar is a rail of icons unless the reader pinned it wide; kept in this browser, worn on the
  // root so every page's width follows. A page may say its own (`side.page`): none at all, or what it holds.
  let kept = $state(null);
  try { kept = localStorage.getItem("menger.side"); } catch { /* kept for this page */ }
  let over = $state(false);
  let said = $state(null);
  b.on("side.page", (d) => (said = d ?? null), { last: true });
  const want = $derived(said?.here === here ? said : null);
  const desk = matchMedia(sidebarMedia);
  let desktop = $state(desk.matches);
  $effect(() => {
    const resize = () => { desktop = desk.matches; if (!desktop) over = false; };
    desk.addEventListener("change", resize);
    return () => desk.removeEventListener("change", resize);
  });
  const embedded = window.parent !== window && !framed;
  const mode = $derived.by(() => {
    if (embedded || want?.mode === "none") return "none";
    if (kept === "wide" || (want?.mode === "full" && kept !== "thin")) return "wide";
    return "rail";
  });
  const lies = $derived(desktop && over && mode !== "wide");
  // The words are not shown: the rail, or nothing at all.
  const thin = $derived(mode !== "wide" && !over);
  const own = $derived(desktop && !thin && want?.holds?.component ? want.holds : null);
  const ownProps = $derived.by(() => {
    const attrs = {};
    for (const [key, value] of Object.entries(own?.props ?? {})) {
      if (value != null) attrs["data-" + key.toLowerCase()] = String(value);
    }
    return attrs;
  });
  let top = $state(null);
  // The frame owns the page's reserved space. A sample top on the sheet cannot resize the real page.
  $effect(() => {
    if (!frametop && !framed) return;
    const root = document.documentElement.style;
    const phone = matchMedia("(max-width: 721px)");
    const landscape = matchMedia("(max-height: 520px) and (orientation: landscape)");
    const width = { rail: "48px", wide: "224px", none: "0px" }[mode];
    const foot = typing ? "0px" : `calc(${FOOT}px + env(safe-area-inset-bottom, 0px))`;
    function size() {
      if (desk.matches && !framed) root.setProperty("--side", width);
      else if (phone.matches && !landscape.matches) root.setProperty("--side", "0px");
      else root.removeProperty("--side");
      if (phone.matches) root.setProperty("--foot", foot);
      else root.removeProperty("--foot");
    }
    const queries = [desk, phone, landscape];
    size();
    for (const query of queries) query.addEventListener("change", size);
    return () => {
      for (const query of queries) query.removeEventListener("change", size);
      root.removeProperty("--side");
      root.removeProperty("--foot");
    };
  });
  b.on("palette.open", () => { over = false; });
  b.on("note.open", () => { over = false; });
  b.on("side.toggle", () => { if (desktop && frametop) fold(); });
  $effect(() => {
    if (!lies) return;
    const away = e => { if (!e.composedPath().includes(top)) over = false; };
    // A press inside the canvas iframe lands in its own document.
    let timer;
    const intoFrame = () => { timer = setTimeout(() => { if (document.activeElement instanceof HTMLIFrameElement) over = false; }, 0); };
    addEventListener("pointerdown", away, true);
    addEventListener("blur", intoFrame);
    const off = b.keys({ escape: { to: closeSidebar, in_inputs: true, only: true, label: "close the sidebar" } });
    return () => {
      removeEventListener("pointerdown", away, true);
      removeEventListener("blur", intoFrame);
      clearTimeout(timer);
      off();
    };
  });
  // Where the page hides the places, each still has a single key. Use their rail order.
  // The engine leaves plain digits to a field or editor and lists these bindings under ?.
  $effect(() => {
    if (!desktop || mode !== "none" || lies || !frametop || !top) return;
    const keys = {};
    for (const [i, place] of [...top.querySelectorAll(".side-link, .top-pages-toggle")].entries()) {
      keys[String(i + 1)] = {
        label: place.title || place.textContent.trim(),
        to: () => {
          if (place === toggle || (onTickets && place.getAttribute("href") === "#/board")) over = true;
          place.click();
        },
      };
    }
    return b.keys(keys);
  });
  // The mark of where you are slides to it; it never jumps.
  let sideNav = $state(null), mark = $state("none"), markOn = $state(false);
  $effect(() => {
    void hash; void thin; void own;
    const place = () => {
      const a = sideNav?.querySelector("[aria-current=page]"), n = sideNav?.getBoundingClientRect();
      markOn = !!a;
      if (!a) return;
      const r = a.getBoundingClientRect(), row = getComputedStyle(sideNav).flexDirection === "row";
      // In a row the mark is centred on its place, whatever its own width.
      mark = row ? `translateX(${r.left - n.left + (r.width - (sideNav.querySelector(".side-mark")?.offsetWidth ?? 0)) / 2}px)` : `translateY(${r.top - n.top + (r.height - 46) / 2}px)`;
    };
    tick().then(place);
    addEventListener("resize", place);
    return () => removeEventListener("resize", place);
  });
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
  const keep = (v) => { kept = v; try { localStorage.setItem("menger.side", v); } catch { /* this page only */ } };
  /** The control and its key: pinned, it folds to the rail; else it opens over the page, and closes. */
  function closeSidebar() {
    over = false;
    open = false;
    tree = false;
    tick().then(() => top?.querySelector(".side-fold")?.focus({ preventScroll: true }));
  }
  function fold() {
    if (!over && mode !== "wide") {
      over = true;
      tick().then(() => top?.querySelector(".side-fold")?.focus({ preventScroll: true }));
      return;
    }
    if (mode === "wide") keep("thin");
    closeSidebar();
  }
  function pin() { keep("wide"); closeSidebar(); }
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
  let hash = $state(location.hash || "#/");
  const hashMoved = () => (hash = location.hash || "#/");
  $effect(() => {
    addEventListener("hashchange", hashMoved);
    return () => removeEventListener("hashchange", hashMoved);
  });
  // The tree: Tickets pressed again, on a page of tickets. Going anywhere closes it.
  const onTickets = $derived(/^#\/(board|f|ticket|t)\b/.test(hash));
  const ticketHere = $derived(hash.match(/^#\/ticket\/([A-Za-z0-9.]+-\d+)/)?.[1] ?? hash.match(/^#\/t\/[^/]+\/([A-Z][A-Z0-9.]*-\d+)/)?.[1] ?? null);
  let tree = $state(false);
  $effect(() => { void hash; tree = false; open = false; over = false; });
  $effect(() => { if (tree) return b.keys({ escape: { to: () => (tree = false), in_inputs: true, only: true, label: "close the tree" } }); });
  // The page you are on: the listed one the hash names, else the page's own word (`here`).
  const current = $derived(pages.find((p) => p.href === hash.split("?")[0])?.name ?? (pages.some((p) => p.name === here) ? here : null) ?? here);

  // The dropdown: open, what is typed, the option the arrows are on.
  let open = $state(false);
  let typed = $state("");
  let at = $state(0);
  let toggle = $state(null);
  let field = $state(null);
  let menu = $state(null);
  const shown = $derived.by(() => {
    const q = typed.trim().toLowerCase();
    return q === "" ? pages : pages.filter((p) => p.name.toLowerCase().includes(q) || p.href.toLowerCase().includes(q));
  });
  function show() {
    typed = "";
    at = Math.max(0, pages.findIndex((p) => p.name === current));
    open = true;
    tick().then(() => field?.focus());
  }
  function hide(refocus) {
    open = false;
    if (refocus) toggle?.focus();
  }
  function openTool(topic) {
    hide(false);
    over = false;
    b.emit(topic, {});
  }
  function go(p) {
    if (!p) return;
    hide(false);
    b.navigate(p.href);
  }
  function toggled(ev) {
    if (ev.key === "Enter" || ev.key === " " || ev.key === "ArrowDown") {
      ev.preventDefault();
      show();
    }
  }
  const step = (d) => { const n = shown.length; if (n) at = (at + d + n) % n; };
  // The open dropdown's keys, the host's while it is open (as the palette's): they run alone, in its filter too.
  $effect(() => {
    if (!open) return;
    return b.keys({
      "arrowdown": { to: () => step(1), in_inputs: true, only: true, label: "the next page" },
      "arrowup": { to: () => step(-1), in_inputs: true, only: true, label: "the page before" },
      "enter": { to: () => go(shown[at]), in_inputs: true, only: true, label: "go to the page" },
      "escape": { to: () => hide(true), in_inputs: true, only: true, label: "close the pages" },
    });
  });
  $effect(() => {
    if (shown.length && at >= shown.length) at = shown.length - 1;
  });
  $effect(() => {
    if (!open) return;
    menu?.querySelector("[data-active]")?.scrollIntoView?.({ block: "nearest" });
  });
  // A press outside closes it.
  $effect(() => {
    if (!open) return;
    // APP-130: the tools drawn under the open menu on a phone are its own: a press on one is not a press away
    // (closed at the press, the tool was gone before its click landed); the tool's own action closes the menu.
    const away = (e) => { if (!e.composedPath().some((n) => n === menu || n === toggle || n?.classList?.contains("side-tools"))) hide(false); };
    addEventListener("pointerdown", away, true);
    return () => removeEventListener("pointerdown", away, true);
  });
  const enc = (t) => t.trim().replaceAll("%", "%25").replaceAll("/", "%2F").replaceAll("#", "%23");
  function searched(ev) {
    if (ev.key !== "Enter") return;
    const t = enc(ev.currentTarget.value);
    if (t !== "") b.navigate("#/search/" + t + (filter ? "/f/" + enc(filter) : ""));
  }
</script>

{#if framed}<div class="frame-stage" aria-hidden="true"></div>{/if}
<header class="app-top" data-surface="app-top" bind:this={top} data-side={mode} data-over={lies ? "" : undefined} data-thin={thin ? "" : undefined} data-open={open ? "" : undefined} data-typing={typing ? "" : undefined}>
  <div class="side-head">
    <button class="side-fold" type="button" data-action={desktop && mode === "none" && !lies ? "side.show" : "side.fold"} aria-expanded={!thin} aria-label={thin ? "Open sidebar" : lies ? "Close sidebar" : "Fold sidebar"} title={mode === "none" && thin ? "Open sidebar (" + capsOf("side.toggle").join("+") + "). Keys 1–6 open its places." : "Toggle sidebar (" + capsOf("side.toggle").join("+") + ")"} onclick={fold}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v14H4z"/><path class="fold-bar" d="M9 5v14"/></svg></button>
    <a class="brand" href="#/">menger</a>
    {#if lies && mode === "rail"}<button class="side-pin" type="button" data-action="side.pin" aria-label="Keep the sidebar open" title="Keep the sidebar open beside the page" onclick={pin}>Keep open</button>{/if}
  </div>
  <div class="top-org"><SearchSelect label="Active organization" value={chosen} disabled={!orgReady} onpick={chooseOrg}
    options={organizationChoices(options, { value: "", label: "All organizations" }, principal)}/></div>
  <div class="top-search" data-form="search" role="search">
    <input type="search" name="q" placeholder="search titles and bodies" aria-label="search" spellcheck="false" autocomplete="off" onkeydown={searched}/>
  </div>
  <nav class="side-main" aria-label="Main" bind:this={sideNav}>
    <i class="side-mark" aria-hidden="true" style:transform={mark} style:opacity={markOn ? 1 : 0}></i>
    <a class="side-link" href="#/board" aria-expanded={onTickets ? tree : undefined} onclick={(e) => { if (onTickets && !e.metaKey && !e.ctrlKey) { e.preventDefault(); tree = !tree; } }} aria-current={/^#\/(board|f|ticket|t)\b/.test(hash) ? "page" : undefined} title={thin ? "Tickets" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h10"/></svg><span>Tickets</span></a>
    <a class="side-link" href="#/" onclick={(e) => { if (!e.metaKey && !e.ctrlKey && (want?.notes || /^#\/note\b/.test(hash))) { e.preventDefault(); over = false; b.emit("notes.list", {}); } }} aria-current={hash === "#/" || /^#\/(note|edit|doc)\b/.test(hash) ? "page" : undefined} title={thin ? "Notes" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h9l4 4v14H6zM9 11h7M9 15h7"/></svg><span>Notes</span></a>
    <a class="side-link" href="#/queue" aria-current={hash === "#/queue" || hash.startsWith("#/queue") ? "page" : undefined} title={thin ? "Queue" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v11H9l-5 4z"/></svg><span>Queue</span></a>
    <a class="side-link" href="#/search" aria-current={hash === "#/search" || hash.startsWith("#/search") ? "page" : undefined} title={thin ? "Search" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM16 16l5 5"/></svg><span>Search</span></a>
    <a class="side-link" href="#/studio" aria-current={hash === "#/studio" || hash.startsWith("#/studio") ? "page" : undefined} title={thin ? "Studio" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h7v7H4zM13 4h7v4h-7zM13 11h7v9h-7zM4 14h7v6H4z"/></svg><span>Studio</span></a>
  <nav class="top-pages" aria-label="pages" data-pages>
    <button class="top-pages-toggle" type="button" bind:this={toggle} data-action="pages.open" aria-haspopup="listbox" aria-expanded={open ? "true" : "false"}
            title="Every page" onclick={() => (open ? hide(true) : show())} onkeydown={toggled}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 11h2v2H4zM11 11h2v2h-2zM18 11h2v2h-2z"/></svg><span class="top-pages-lbl">More</span><b class="sr" data-pages-here>{current}</b>
    </button>
    {#if open}
      <div class="top-pages-menu" bind:this={menu} data-pages-menu>
        <input type="text" bind:this={field} bind:value={typed} oninput={() => (at = 0)} onkeydown={(e) => e.key === "Tab" && hide(false)} placeholder="filter pages" aria-label="filter pages"
               spellcheck="false" autocomplete="off" role="combobox" aria-expanded="true" aria-controls="top-pages-list" aria-activedescendant={shown[at] ? "top-page-" + shown[at].name : undefined} data-pages-filter/>
        <div class="top-pages-list" id="top-pages-list" role="listbox" aria-label="pages">
          {#each shown as p, i (p.href)}
            <a id={"top-page-" + p.name} href={p.href} role="option" aria-selected={i === at ? "true" : "false"} data-page={p.name} data-active={i === at ? "" : undefined}
               aria-current={p.name === current ? "page" : undefined} tabindex="-1" onmousemove={() => (at = i)} onclick={(e) => { e.preventDefault(); go(p); }}>
              <span class="top-page-name">{p.name}</span><code class="top-page-href">{p.href}</code>
            </a>
          {:else}
            <p class="top-pages-none" data-pages-none>{pages.length ? "no page matches" : "no pages yet"}</p>
          {/each}
        </div>
      </div>
    {/if}
  </nav>
  </nav>
  {#if own}
    <section class="side-own" data-field="own" aria-label={own.label ?? "This page"}>
      {#if own.label}<p class="side-own-head">{own.label}</p>{/if}
      {#key own.component + JSON.stringify(ownProps)}<div class="side-own-mark" data-slot="own" data-component={own.component} {...ownProps}></div>{/key}
    </section>
  {/if}
  <div class="side-tools">
  <button class="top-jump" type="button" data-action="note.open" title={"write a note (" + capsOf("note.open").join("+") + ")"} onclick={() => openTool("note.open")}>note {#each capsOf("note.open") as cap}<kbd class="top-kbd">{cap}</kbd>{/each}</button>
  <button class="top-jump" type="button" data-action="palette.open" onclick={() => openTool("palette.open")}>jump {#each capsOf("palette.open") as cap}<kbd class="top-kbd">{cap}</kbd>{/each}</button>
  <StudioOpen/>
  <ThemePicker/>
  <a class="top-health" href="#/board" data-field="health" data-action="tickets.open" data-loading={loading ? "" : undefined} data-state={born.status === "live" ? "live" : "offline"} title={"open the tickets (" + born.status + ")"}><b data-health-count>{loading ? 0 : count}</b>tickets</a>
  </div>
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
</header>
<!-- ACCESS-73: someone who holds nothing is told so under the bar of every page, with a note for the admins. -->
<WaitingNote/>

<style>
  /* Taller than wide: the frame is a phone held upright, not on its side. */
  .frame-stage { height: 420px; }
  .app-top { view-transition-name: side; position: fixed; z-index: 20; inset: 0 auto 0 0; width: var(--side); box-sizing: border-box; display: flex; flex-direction: column; overflow: hidden; background: var(--panel); border-right: var(--border) solid var(--line); white-space: nowrap; font-size: 16px; transition: width var(--m-panel) cubic-bezier(.2,.7,.1,1); }
  .side-head { display: flex; align-items: center; flex: none; height: 62px; }
  .side-fold { flex: none; width: 72px; height: 46px; display: grid; place-items: center; background: none; border: 0; }
  .app-top svg { width: 22px; height: 22px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; }
  .fold-bar { transition: transform var(--m-panel) cubic-bezier(.2,.7,.1,1); transform-origin: 9px 12px; }
  .app-top[data-thin] .fold-bar { transform: translateX(-2px); }
  .brand { font-size: 23px; line-height: 1; font-family: var(--font-display); font-stretch: var(--title-stretch); font-weight: var(--title-weight); letter-spacing: var(--title-track); color: var(--ink); margin-left: -10px; }
  .top-org { margin: 0 20px 10px 22px; }
  .top-search { margin: 0 20px 16px 22px; }
  .top-search input { width: 100%; height: 38px; padding: 0 2px; background: none; border: 0; border-bottom: 2px solid var(--ink); }
  .side-main { position: relative; display: flex; flex-direction: column; flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: none; }
  .side-link, .top-pages-toggle { position: relative; flex: none; display: flex; align-items: center; gap: 14px; height: 46px; padding: 0 0 0 25px; color: var(--muted); background: none; border: 0; text-align: left; transition: color var(--motion-fast) var(--ease), background-color var(--motion-fast) var(--ease); }
  .side-link[aria-current=page] { color: var(--ink); font-weight: 640; }
  .side-link:hover, .top-pages-toggle:hover { color: var(--ink); background: var(--hover); }
  .side-link span, .top-pages-lbl, .brand, .top-org, .top-search, .side-tools { transition: opacity var(--m-small) linear; }
  .top-pages { display: flex; flex-direction: column; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .side-tools { flex: none; display: flex; flex-direction: column; align-items: stretch; gap: 2px; padding: 10px 14px 16px; }
  .top-jump, .side-tools :global(.top-edit), .side-tools :global(.tp-toggle), .top-health { display: flex; align-items: center; gap: 6px; min-height: 36px; padding: 0 11px; font-size: 14px; color: var(--muted); background: none; border: 0; text-align: left; }
  .side-tools :global(.top-edit) { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .side-tools :global(.tp-toggle) { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .top-jump:hover, .side-tools :global(.top-edit:hover), .side-tools :global(.tp-toggle:hover) { color: var(--ink); background: var(--hover); }
  .side-tools :global(.top-tip) { display: none !important; }
  .side-tools :global(.tp-panel) { position: fixed; left: calc(var(--side) + 8px); right: auto; top: auto; bottom: 12px; }
  .top-kbd { margin-left: 2px; padding: 0 4px; font: 12px/18px var(--font-text); color: var(--muted); border: var(--border) solid var(--line); }
  .top-jump .top-kbd:first-of-type { margin-left: auto; }
  .top-health b { color: var(--ink); font-weight: 640; font-variant-numeric: tabular-nums; }
  .top-health::before { content: ""; width: 7px; height: 7px; background: var(--live); margin: 0 4px 0 2px; }
  .top-health[data-state=offline]::before { background: var(--warn); }
  .app-top > :global([data-slot=note-quick]), .app-top > :global([data-slot=keys-global]), .app-top > :global([data-slot=image-zoom]), .app-top > :global([data-slot=ticket-menu]) { display: contents; }
  .side-link:focus-visible, .side-fold:focus-visible, .top-pages-toggle:focus-visible, .brand:focus-visible, .top-jump:focus-visible { outline: 2px solid var(--focus); outline-offset: -3px; }
  .top-pages-menu { animation: menu-in var(--m-small) var(--e-enter); transform-origin: 0 30%; position: fixed; left: calc(var(--side) + 8px); top: 72px; z-index: 40; display: flex; flex-direction: column; gap: 4px; width: 320px; padding: 10px; background: var(--card); border: var(--border) solid var(--line); box-shadow: 0 10px 30px var(--shadow); }
  .side-tools :global(.tp-panel) { animation: menu-in var(--m-small) var(--e-enter); transform-origin: 0 100%; }
  @keyframes menu-in { from { opacity: 0; transform: scale(.97) translateX(-8px); } }
  .tree { position: fixed; z-index: 30; left: var(--side); top: 0; bottom: var(--foot); width: min(380px, calc(100vw - var(--side))); box-sizing: border-box; overflow: auto; padding: 18px 12px 28px; white-space: normal; background: var(--bg); border-right: var(--border) solid var(--line); animation: tree-in var(--m-panel) var(--e-enter); }
  .tree-scrim { position: fixed; z-index: 29; inset: 0 0 var(--foot) var(--side); padding: 0; background: var(--shadow); border: 0; animation: scrim-in var(--m-panel) linear; }
  .tree-head { display: flex; gap: 4px; margin: 0 0 8px; }
  .tree-head a { display: flex; align-items: center; min-height: 44px; padding: 0 12px; font-size: 15px; color: var(--ink); }
  .tree-head a:hover { background: var(--hover); }
  @keyframes tree-in { from { opacity: 0; translate: -14px 0; } }
  @keyframes scrim-in { from { opacity: 0; } }
  .side-mark { position: absolute; left: 0; top: 0; width: 3px; height: 20px; margin-top: 13px; background: var(--ink); transition: transform var(--m-panel) var(--e-move), opacity var(--m-small) linear; }
  .top-pages-menu input { padding: 4px 8px; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .top-pages-menu input:focus-visible { outline: none; border-color: var(--focus); box-shadow: 0 0 0 2px var(--sel); }
  .top-pages-list { display: flex; flex-direction: column; max-height: min(60vh, 420px); overflow-y: auto; }
  .top-pages-list a { display: flex; gap: 10px; justify-content: space-between; align-items: baseline; padding: 4px 8px; color: var(--ink); text-decoration: none; border-radius: var(--radius-sm); }
  .top-pages-list a[data-active] { background: var(--sel); }
  .top-pages-list a[aria-current=page] .top-page-name { font-weight: var(--weight-bold); }
  .top-page-href { font-size: 13px; color: var(--muted); }
  .top-pages-none { margin: 4px 8px; font-size: 13px; color: var(--muted); }
  .side-pin, .side-own { display: none; }
  @media (width > 721px) and (min-height: 521px) {
    .app-top { --w: 48px; width: var(--w); overflow-y: auto; scrollbar-width: none; }
    .app-top[data-side=wide], .app-top[data-over] { --w: 224px; }
    .app-top[data-over] { box-shadow: 10px 0 30px var(--shadow); }
    .app-top[data-side=none]:not([data-over]) { --w: 0px; border: 0; overflow: visible; }
    .app-top[data-side=none]:not([data-over]) .side-main { display: none; }
    .app-top[data-thin] :is(.brand, .top-org, .top-search, .side-tools) { display: none; }
    .app-top[data-thin] :is(.side-link span, .top-pages-lbl) { position: absolute; width: 1px; clip-path: inset(50%); opacity: 0; }
    .side-fold { width: 46px; }
    .side-fold[data-action="side.show"] { position: fixed; left: 0; top: 0; width: 44px; height: 44px; color: var(--muted); background: var(--panel); }
    .brand { flex: 1; margin-left: 2px; }
    .side-pin { display: grid; place-items: center; flex: none; min-width: 44px; height: 44px; margin-right: 4px; padding: 0 8px; font-size: 14px; color: var(--muted); background: none; border: 0; }
    .side-pin:hover, .side-fold:hover { color: var(--ink); background: var(--hover); }
    .side-pin:focus-visible { outline: 2px solid var(--focus); outline-offset: -3px; }
    .top-org { margin: 0 14px 10px; }
    .top-search { margin: 0 14px 16px; }
    .side-link, .top-pages-toggle { padding-left: 13px; }
    .side-tools { padding: 10px 6px 16px; }
    .side-tools :global(.tp-panel), .top-pages-menu { left: calc(var(--w) + 8px); }
    .tree { left: var(--w); width: min(380px, calc(100vw - var(--w))); }
    .tree-scrim { left: var(--w); }
    /* What the page says is its own: under the places, scrolling by itself. */
    .side-main { flex: 1 0 auto; }
    .app-top:has(.side-own) .side-main { flex: none; }
    .side-own { display: flex; flex-direction: column; flex: 1 0 112px; min-height: 112px; margin-top: 6px; border-top: var(--border) solid var(--line); white-space: normal; font-size: 14px; }
    .side-own-head { flex: none; margin: 10px 14px 4px; font-size: 12px; letter-spacing: .06em; text-transform: uppercase; color: var(--muted); }
    .side-own-mark { flex: 1; min-height: 0; overflow: auto; padding: 0 8px 12px; }
    .side-own-mark > :global(*) { display: block; }
    /* In the narrow sidebar, titles and counts each have their own line. */
    .side-own :global(.spec :is(.spec-group, .spec-req)) { display: grid; grid-template-columns: 6px minmax(0, 1fr); gap: 0 6px; }
    .side-own :global(.spec :is(.spec-name, .spec-count)) { grid-column: 2; margin: 0; overflow-wrap: anywhere; }
    .side-own :global(.nav-row) { grid-template-columns: var(--toggle-width, 16px) 14px auto auto minmax(0, 1fr) auto; height: auto; padding-block: 4px; row-gap: 0; }
    .side-own :global(.nav-row .link) { grid-column: 3 / -1; flex-wrap: wrap; }
    .side-own :global(.nav-row .title) { flex-basis: 100%; white-space: normal; overflow-wrap: anywhere; }
    .side-own :global(.nav-row .held) { grid-column: 3; }
    .side-own :global(.nav-row .count) { grid-column: 4; }
    .side-own :global(.nav-row .tag) { grid-column: 6; }
  }
  @media (max-width: 721px), (max-height: 520px) and (orientation: landscape) {
    .side-head, .top-org, .top-search, .side-tools { display: none; }
    .app-top[data-open] .side-tools { display: flex; position: fixed; z-index: 41; left: 0; right: 0; bottom: var(--foot); background: var(--card); border-top: var(--border) solid var(--line); }
    .app-top[data-open] .top-org { display: block; position: fixed; z-index: 42; left: 0; right: 0; top: 0; margin: 0; padding: 12px 16px; background: var(--card); }
    .top-kbd { display: none; }
  }
  @media (width > 721px) and (min-height: 521px) and (any-pointer: coarse) {
    .side-own :global(.nav-row) { --toggle-width: 44px; min-height: 44px; }
    .side-own :global(.nav-row .link) { align-items: center; }
    .brand, .top-search input, .top-pages-menu input, .top-pages-list a,
    .app-top :global(:is(.side-own, .side-tools, .top-org) :is(a, button, input, select, summary)) { min-height: 44px; min-width: 44px; }
    .brand { display: flex; align-items: center; }
  }
  @media (max-width: 721px) {
    .app-top { inset: auto 10px calc(6px + env(safe-area-inset-bottom, 0px)) 10px; width: auto; height: 48px; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-lg); box-shadow: 0 6px 20px var(--shadow); }
    .app-top[data-typing] { height: 0; border-width: 0; box-shadow: none; }
    .side-main { flex-direction: row; overflow: hidden; }
    .side-link, .top-pages { flex: 1 1 0; min-width: 0; }
    .side-link, .top-pages-toggle { height: 46px; justify-content: center; gap: 0; padding: 0; }
    .side-link span, .top-pages-lbl { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    .side-link[href="#/search"], .side-link[href="#/studio"] { display: none; }
    .side-mark { left: 0; top: auto; bottom: 0; width: 28px; height: 3px; margin: 0; }
    .top-pages-menu { left: 0; right: 0; width: auto; top: 64px; bottom: calc(var(--foot) + 168px); }
    .top-pages-list { max-height: none; }
    .top-pages-list a { min-height: 44px; align-items: center; }
  }
  @media (max-height: 520px) and (orientation: landscape) {
    .side-link, .top-pages-toggle { flex: 1 1 44px; height: auto; min-height: 44px; padding: 0; justify-content: center; }
    .side-link span, .top-pages-lbl { position: absolute; clip-path: inset(50%); }
    .top-pages-menu { top: 8px; bottom: 8px; }
  }
  @media (prefers-reduced-motion: reduce) { .app-top, .fold-bar, .side-link, .top-pages-toggle, .side-mark { transition: none; } .top-pages-menu { animation: none; } }
</style>

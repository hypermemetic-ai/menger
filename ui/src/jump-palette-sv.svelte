<!-- FRAME-14: jump-palette in real Svelte (svelte/1), jump-palette.rhx's twin
     — `find` after 80 ms of quiet, the newest query only, its hits first and
     `search`'s best below. FRAME-25: on FRAME-19's bus, as rhx's — nothing
     asked while there is no query (`when`), the typing coalesced by
     `debounce_ms` in the host's registry; no timer of its own.
     SURFACE-8: FRAME-36's keys, the host's alone — `ctrl+k` opens it (`/` is
     the board's filter line's, SURFACE-2), and so does `palette.open` on the
     bus (`palette.close` closes it). The open palette's keys — escape, the arrows, enter — are
     bound only while it is open (registered on open, let go on close), so a
     closed palette leaves Enter and the arrows to the page and the browser.
     The arrows move `[data-selected]` over the find hits, then the search
     hits; enter opens the selected (the first when none was moved to).
     A `>` prefix finds a page (APP-119; the owner, 2026-12-01: "make sure
     search can also find arbitrary pages using >"): every page of the live
     interface, as the top bar's pages menu lists them — page-list's
     `everyPage`, the live version's routes with the rows set at run time
     over them, so a route set with `ui routes set` is offered with no
     reload. A page is found by any part of its name or its address, or of
     an alias's (`>miss` offers the permissions page, page-orgs' other
     address), whatever the case: the pages whose name starts with what is
     typed first, then those that take the rest as their argument (the
     longest name first), then the rest by name; `>` alone lists every page.
     A page whose address ends in one `:param` takes what is typed after its
     name as it, encoded whole (`>gantt under ACCESS` → `#/gantt/under%20ACCESS`,
     `>waves to GLAZE-12`), and Enter on one that needs it and has none says
     what it needs and stays open. Kept by hand only what a route cannot
     say: `waves under` and `new under` (page-list's `NAMED`), and `>search`
     with the archive switch on. A page asks no ticket and no note.
     SURFACE-10: `sheet`, a query, draws it open on that query for the sheet
     (#/sheet) — its field not focused, its keys not bound.
     ARCHIVE-9 (the owner, 2026-11-13: "we need it on the quick search
     too"): the archive switch, as the search page's (ARCHIVE-8) — on, both
     lists ask under `archived or not archived` (a filter that names the
     archive admits it) and an archived row says so; off, as before. It sits
     beside the field (Tab from the field reaches it), and ctrl+i flips it
     while the palette is open, the caret staying in the field. Off at every
     page load; kept for the page's life (`kept`, the module's), through the
     palette's closes and remounts. `>search words` with it on routes to
     #/search/words/include/archived.
     SHELL.176-5 (the owner, 2026-11-14: "the quick search should show the
     siblings and recents before any typing"): `current`, the ticket open on
     the page (page-ticket's `data-current` on its `palette` section). With
     nothing typed the palette lists two groups: *beside it*, the open
     ticket's siblings under its parent in the parent's order (`list {
     parent }`, subtasks left out), at most nine, a window around the open
     one, which is marked `open` (`[data-current]`), with how many come
     before and after; then *recent*, the tickets opened in this browser
     most recently, newest first, the open one left out, at most eight —
     read from the service by uid (`list { filter: (ticket <uid> or …) and
     (archived or not archived) }`), so each title and status is current and
     one the reader cannot reach is not listed. With no ticket open (or a
     root), recent alone. The arrows and enter move over these rows as over
     hits, the first row that is not the open ticket selected first; typing
     replaces both groups with the hits, and clearing the box brings them
     back. Recent is this browser's record, `menger.recent` in
     localStorage (`{ id, uid, at }`, newest first, at most 20), written
     here when the page hands the palette a ticket. Marks:
     `[data-palette-siblings]` (`[data-palette-sibling=<id>]`),
     `[data-palette-recent]` (`[data-palette-recent-hit=<id>]`),
     `[data-palette-more=before|after]`.
     SHELL.176-6 (the owner, 2026-11-17: "I also want the search to
     prioritize number entries and recency"): both lists ask `order:
     recent` — the ticket the query names as an id (`ui 20` too) first,
     then, for digits, the tickets of that number, then the rest, each
     group the most recently changed first; `search`'s, newest first.
     SHELL.176-12 (the owner, 2026-12-01: "can you add notes to the ctrl k
     search"): with a query typed, the notes whose title or body holds it
     (`notes.search`: best first, the caller's reach, the organization the
     bar has chosen as the notes drawer keeps to it, at most six) are a
     group of their own, *notes*, between the tickets found by id and title
     and those found in titles and bodies. A row says it is a note, then its
     title, then the passage that matched with the words found marked. The
     arrows move over the notes in that place, and enter or a click opens
     one at `#/note/<id>`. The empty box and a command ask the notes service
     nothing, and the archive switch does not reach it (a note has no
     archive). Notes were first listed here on 2026-11-23 (`fa81d81e`, below
     the tickets' two lists) and went with the merge that made v2's
     interface prod's (`1aa1e1c8`, 2026-12-01); the mark is that build's.
     Marks: `[data-palette-notes]`, `[data-note-hit=<id>]`.
     APP-130 (the owner, 2026-12-04: "the search option should also include a
     pages search. we should only have one search box across the application
     and it should be a unified search"): this is the app's one search. One
     field, a row of kind chips under it (All, Pages, Tickets, Notes; and the
     archive switch), and ONE list in which every row says what it is
     (`[data-kind=page|ticket|note]`, a `.row-kind` word first). A page is
     found by its name with no `>` typed; `>` still says pages only, as the
     Pages chip does. The order, the same wherever it is opened: the ticket
     the words name as an id (`app 126`); the pages whose name starts with
     the words, or takes the rest as its argument (five at most); the tickets
     found by id and title (`find`, order recent); the notes (`notes.search`,
     best first); the pages that hold the words elsewhere (three at most);
     the tickets found in titles and bodies (`search`, order recent, each
     with its passage), those already listed left out. `more` asks each list
     for more. Tickets are asked under the organization the bar has chosen,
     as the notes are. `place="page"` (page-search's `palette` section, at
     #/search) draws it in the page, always open, the field at the top and
     the route's `q`, `filter` and `include` its start; what is typed is kept
     in the address (`history.replaceState`, so back from a result returns to
     the results) and its keys are bound only while its field has the caret.
     There `palette.open` (ctrl+k, the bar's button) puts the caret in the
     field. `/` opens it on every page that does not bind `/` itself (the
     board's filter line and the notes' list say `only`). At 720 px or less
     the opened one fills the screen, its rows two lines and 48 px or more,
     with a close button. Marks: `[data-results]` the one list,
     `[data-kind-chip=all|page|ticket|note]`, `[data-action=more]`,
     `[data-action=clear]`, `[data-action=close]`, `[data-place=page]`. -->
<script module>
  import { everyPage } from "./page-list.svelte";
  // PERF-15: a row is the four fields drawn, not the whole summary row.
  // ARCHIVE-9: and `archived`, the mark (a live row carries none).
  const FIELDS = ["id", "uid", "title", "kind", "status", "archived"];
  /** ARCHIVE-9: the archive's filter — every ticket, archived or not. */
  const EITHER = "archived or not archived";
  /** ARCHIVE-9: the switch, kept while the page stays loaded (off at each load). */
  const kept = { archived: false };
  export const uses = ["tickets.find", "tickets.search", "tickets.get", "tickets.watch", "tickets.list", "notes.search", "ui.history", "ui.routes.list", "ui.watch"];
  /** SHELL.176-12: how many notes a query lists; APP-130: and how many tickets each way, each time `more` is pressed. */
  const NOTES_SHOWN = 6;
  const FIND_SHOWN = 12;
  const SEARCH_SHOWN = 8;
  /** APP-130: the pages a mixed list holds — those named by the words, then those that only hold them. */
  const PAGES_FIRST = 5;
  const PAGES_REST = 3;
  /** APP-130: the kinds, as the chips say them. */
  const KINDS = [["all", "All"], ["page", "Pages"], ["ticket", "Tickets"], ["note", "Notes"]];
  const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  /** A text cut where the query's words are, each part `{ s, hit }` (as the notes drawer marks its hits). */
  const marked = (text, ws) => {
    if (!text || !ws.length) return [{ s: text ?? "", hit: false }];
    return text.split(new RegExp("(" + ws.map(esc).join("|") + ")", "gi")).map((s, i) => ({ s, hit: i % 2 === 1 })).filter((p) => p.s);
  };
  /** A snippet as one plain line: markdown's marks and runs of space out. */
  const plain = (s) => (s ?? "").replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[`*#>_~|]+/g, " ").replace(/\s+/g, " ").trim();
  /** SHELL.176-7: the folds page-ticket (and ticket-head, ticket-body, …) read the open ticket by — the same
   *  spec, so one subscription. Kept equal to theirs: a fold that differs is a second `tickets.get`. */
  const TICKET_ON = { amended: "upsert:ticket", status_changed: "upsert:ticket", kind_changed: "upsert:ticket", updated: "upsert:ticket",
                      labels_changed: "upsert:ticket", severity_changed: "upsert:ticket", frozen_changed: "upsert:ticket", hidden_changed: "upsert:ticket",
                      blockers_changed: "upsert:ticket", unlocks_changed: "upsert:ticket", unlocks_removed: "upsert:ticket", parent_changed: "upsert:ticket",
                      commits_linked: "upsert:ticket", commits_unlinked: "upsert:ticket", revision_restored: "upsert:ticket", deleted: "upsert:." };
  /** SHELL.176-5: this browser's record of the tickets opened, newest first. */
  const RECENT = "menger.recent";
  const RECENT_KEPT = 20;
  const RECENT_SHOWN = 8;
  const SIBLINGS_SHOWN = 9;
  /** A subtask (`KILN-2.1`) is left out of the siblings, as the nav leaves it out. */
  const SUBTASK = /-\d+\.\d+$/;
  const readRecent = () => { try { const v = JSON.parse(localStorage.getItem(RECENT) || "[]"); return Array.isArray(v) ? v.filter((r) => r && typeof r.id === "string" && typeof r.uid === "string") : []; } catch { return []; } };
  /** The ticket `t` opened now: first in the record. */
  function remember(t) {
    const next = [{ id: t.id, uid: t.uid }, ...readRecent().filter((r) => r.uid !== t.uid)].slice(0, RECENT_KEPT);
    try { localStorage.setItem(RECENT, JSON.stringify(next)); } catch { /* a private window */ }
  }
  /** SHELL.176-6, APP-130: words that name a ticket — an id, its dash a space or not (`app 126`). */
  const ID = /^[a-z][a-z0-9._]*[\s-]+\d+(\.\d+)*$/i;
  const namedBy = (id, w) => ID.test(w) && id.toLowerCase() === w.split(/[\s-]+/).join("-").toLowerCase();

  /** APP-119: a name cut where what was typed is in it, `{ pre, hit, post }`. */
  const cut = (text, at, n) => ({ pre: text.slice(0, at), hit: text.slice(at, at + n), post: text.slice(at + n) });
  const longest = (a, b) => b.name.length - a.name.length;
  const byName = (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

  /** The pages the words `w` find: each { key, name, pre, hit, post, arg, needs, route, shown, ready, group } —
   *  `group` "starts" (its name starts with them), "taking" (it takes the rest as its argument) or "holds". */
  function commands(w, pages) {
    const lw = w.toLowerCase();
    const row = (p, e, arg, part, group) => {
      const ready = e.href != null || arg !== "";
      // The argument is one segment, encoded whole: an address holds `/`
      // (MENGER/ORG-3), and the router cuts at `?` and `#`; it decodes it.
      const route = arg !== "" ? p.to + encodeURIComponent(arg) : e.href;
      return { key: p.name, name: e.name, ...part, arg, needs: p.needs, route, ready, group,
               shown: arg !== "" ? p.to + arg : (e.href ?? `${p.to}‹${p.needs}›`) };
    };
    if (lw === "") return pages.map((p) => row(p, p, "", cut(p.name, 0, 0), "starts"));
    const starts = [], taking = [], holds = [];
    for (const p of pages) {
      const all = [p, ...p.aka];
      const first = all.find((e) => e.name.toLowerCase().startsWith(lw));
      if (first) { starts.push(row(p, first, "", cut(first.name, 0, lw.length), "starts")); continue; }
      if (p.to && lw.startsWith(p.name.toLowerCase() + " ")) { taking.push(row(p, p, w.slice(p.name.length + 1).trim(), cut(p.name, 0, p.name.length), "taking")); continue; }
      const named = all.find((e) => e.name.toLowerCase().includes(lw));
      if (named) { holds.push(row(p, named, "", cut(named.name, named.name.toLowerCase().indexOf(lw), lw.length), "holds")); continue; }
      const addressed = all.find((e) => (e.href ?? p.to).toLowerCase().includes(lw));
      if (addressed) holds.push(row(p, addressed, "", cut(addressed.name, 0, 0), "holds"));
    }
    return [...starts.sort(byName), ...taking.sort(longest), ...holds.sort(byName)];
  }
  const enc = (t) => encodeURIComponent(t);
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  import { activeOrg, inOrg, ticketHref } from "./ticket-links.svelte";
  import { livePages } from "./page-list.svelte";
  import { appControls } from "./app-frame.svelte";

  let { sheet = null, current = null, place = null, q: routed = null, filter = null, include = null } = $props();
  const b = bus();
  const base = location.hash.startsWith("#/sv/") ? "#/sv/" : "#/";
  // APP-130: drawn in the page (#/search): always open, no scrim, the route's words its start.
  const inline = place === "page";

  let open = $state(sheet != null || inline);
  let q = $state(sheet ?? (inline ? (routed ?? "") : ""));
  let sel = $state(""); // "f:ID", "s:ID", "n:ID", "c:PAGE"; "" the first
  let need = $state("");
  let kind = $state("all");
  let depth = $state(1);
  let focused = $state(false);
  let archived = $state(inline ? include === "archived" : kept.archived);
  let field = $state(null);
  // The route's words, when the route (not the typing) moves them: back to #/search/kiln types kiln.
  let wrote = inline ? (routed ?? "") + "\n" + (include === "archived") : null;
  $effect(() => {
    if (!inline) return;
    const r = (routed ?? "") + "\n" + (include === "archived");
    if (r !== wrote) { wrote = r; q = routed ?? ""; archived = include === "archived"; sel = ""; depth = 1; }
  });

  const command = $derived(q.startsWith(">"));
  const pagesOnly = $derived(command || kind === "page");
  /** The words, the `>` apart. */
  const w = $derived((command ? q.slice(1) : q).trim());
  const fq = $derived(pagesOnly || kind === "note" ? "" : q);
  const organization = activeOrg(b);
  const asks = $derived.by(() => {
    const f = inOrg(archived ? (filter ? `(${EITHER}) and ${filter}` : EITHER) : filter, organization.name);
    return f ? { filter: f } : {};
  });
  const found = live({ snapshot: "tickets.find", params: () => ({ query: fq, limit: FIND_SHOWN * depth, fields: FIELDS, order: "recent", ...asks }), key: "id", when: () => fq.trim().length > 0, debounce_ms: 80 });
  // Each row a whole event (`upsert:.`): a `hit` (its row at `summary`, its title and passage marked) or the one `searched` (matched, next, words).
  const searched = live({ snapshot: "tickets.search", params: () => ({ query: fq, limit: SEARCH_SHOWN * depth, order: "recent", ...asks }), key: "id",
                          on: { hit: "upsert:.", searched: "upsert:." }, when: () => fq.trim().length > 0, debounce_ms: 80 });
  // Read through the stores, held from the start (as before SURFACE-8): a
  // getter read only while there is a query would let the collection go
  // between queries, and the next key would ask at once, past the debounce.
  const hits = $derived($found.rows.filter((r) => r.id && r.title != null));
  const events = $derived($searched.rows);
  const best = $derived(events.filter((h) => h.summary));
  const pager = $derived(events.find((h) => h.matched !== undefined));
  // SEARCH-2: a word the index does not know also matched the words a typo away — said.
  const corrected = $derived((pager?.words ?? []).filter((x) => x.also?.length));
  // SHELL.176-12: the notes that hold the query, title or body, best first; asked as the tickets are, after the same quiet.
  const nq = $derived(pagesOnly || kind === "ticket" ? "" : q.trim());
  const noted = live({ snapshot: "notes.search", params: () => ({ query: nq, org: organization.name || null, limit: NOTES_SHOWN * depth }), on: { search_hit: "upsert:." }, key: "id",
                       when: () => nq.length > 0, debounce_ms: 80 });
  const noteRows = $derived($noted.rows);
  const notes = $derived(nq ? noteRows.filter((r) => r.id && r.title != null).slice(0, NOTES_SHOWN * depth) : []);
  const words = $derived(q.trim().toLowerCase().split(/\s+/).filter(Boolean));

  // SHELL.176-5: the open ticket, its siblings and the recent tickets, for the empty box.
  const empty = $derived(q === "" && kind !== "page");
  // SHELL.176-7: page-ticket's own read of the open ticket, the spec as it writes it, so the engine shares the one
  // subscription (it keys a collection by the whole spec) and the body is not fetched a second time.
  const opened = live({ snapshot: "tickets.get", params: () => ({ id: current }), changes: "tickets.watch", key: "id", on: TICKET_ON,
                        when: () => current != null });
  const here = $derived(current == null ? null : (opened.rows.find((r) => r.title != null && r.uid != null) ?? null));
  $effect(() => { if (here) remember(here); });
  const parent = $derived(here?.parent ?? null);
  const kin = live({ snapshot: "tickets.list", params: () => ({ parent, summary: true, limit: 1000, fields: FIELDS }), key: "id",
                     when: () => open && parent != null });
  const sibs = $derived(parent == null ? [] : $kin.rows.filter((r) => !SUBTASK.test(r.id)));
  // A window of at most nine around the open ticket.
  const at = $derived(Math.max(0, sibs.findIndex((r) => r.id === here?.id)));
  const from = $derived(Math.max(0, Math.min(at - Math.floor(SIBLINGS_SHOWN / 2), sibs.length - SIBLINGS_SHOWN)));
  const sibShown = $derived(sibs.slice(from, from + SIBLINGS_SHOWN));
  let recentIds = $state(inline ? readRecent() : []);
  const wanted = $derived(recentIds.filter((r) => r.uid !== here?.uid).slice(0, RECENT_SHOWN));
  const back = live({ snapshot: "tickets.list",
                      params: () => ({ filter: `(${wanted.map((r) => "ticket " + r.uid).join(" or ")}) and (archived or not archived)`, summary: true, limit: RECENT_SHOWN, fields: FIELDS }),
                      key: "id", when: () => open && wanted.length > 0 });
  const recent = $derived(wanted.length === 0 ? [] : wanted.map((x) => $back.rows.find((r) => r.uid === x.uid)).filter(Boolean));
  // APP-119: the app's pages, as the top bar has them (page-list: the same spec, so one subscription).
  const liveRoutes = livePages(live);
  const pages = $derived(everyPage(liveRoutes.routes));
  const cmds = $derived(pagesOnly ? commands(w, pages) : kind === "all" && w ? commands(w, pages).filter((c) => c.key !== "search") : []);

  // APP-130: the one list. Each row { key, kind: page | ticket | note, … }, in the order every opening of the search shares.
  const rows = $derived.by(() => {
    const page = (c) => ({ key: "c:" + c.key, kind: "page", c });
    if (pagesOnly) return cmds.map(page);
    if (q.trim() === "") return [];
    const out = [], seen = new Set();
    const ticket = (t, how, h) => { if (!seen.has(t.id)) { seen.add(t.id); out.push({ key: how + ":" + t.id, kind: "ticket", how, t, h }); } };
    // A list not asked for keeps what it last answered: the chip, not the store, says which kinds are drawn.
    const tickets = kind !== "note", noting = kind !== "ticket";
    if (tickets) for (const f of hits) if (namedBy(f.id, w)) ticket(f, "f");
    for (const c of cmds.filter((c) => c.group !== "holds").slice(0, PAGES_FIRST)) out.push(page(c));
    if (tickets) for (const f of hits) ticket(f, "f");
    if (noting) for (const n of notes) out.push({ key: "n:" + n.id, kind: "note", n });
    for (const c of cmds.filter((c) => c.group === "holds").slice(0, PAGES_REST)) out.push(page(c));
    if (tickets) for (const h of best) ticket(h.summary, "s", h);
    return out;
  });
  const counts = $derived({ all: rows.length, page: rows.filter((r) => r.kind === "page").length, ticket: rows.filter((r) => r.kind === "ticket").length, note: rows.filter((r) => r.kind === "note").length });
  const asking = $derived((fq.trim() !== "" && ($found.status === "pending" || $searched.status === "pending")) || (nq !== "" && $noted.status === "pending"));
  const refused = $derived(fq.trim() === "" ? null : $found.status === "error" || $found.status === "refused" ? ($found.message ?? "this search is not taken")
    : $searched.status === "error" || $searched.status === "refused" ? ($searched.message ?? "this search is not taken") : null);
  const moreThere = $derived(!pagesOnly && q.trim() !== "" && ((kind !== "note" && (pager?.next != null || hits.length >= FIND_SHOWN * depth)) || (kind !== "ticket" && notes.length >= NOTES_SHOWN * depth)) && depth < 8);
  // What the arrows move over, in order; the selected one ("" is the first).
  const order = $derived(pagesOnly || !empty ? rows.map((r) => r.key) : [...sibShown.map((r) => "b:" + r.id), ...recent.map((r) => "r:" + r.id)]);
  const chosen = $derived(order.includes(sel) ? sel : (order.find((k) => k !== "b:" + here?.id) ?? order[0] ?? ""));

  /** APP-130: in the page, what is typed is the address's: back from a result returns to the results. */
  function keep() {
    if (!inline || sheet != null) return;
    const t = q.trim();
    window.dispatchEvent(new CustomEvent("menger:search-page",{detail:q}));
    wrote = t + "\n" + archived;
    const to = t === "" ? "#/search" : "#/search/" + enc(t) + (archived ? "/include/archived" : "") + (filter ? "/f/" + enc(filter) : "");
    try { if (location.hash !== to) history.replaceState(history.state, "", to); } catch { /* a browser that rations it: the address lags, the list does not */ }
  }
  function show() {
    if (inline) { field?.focus(); field?.select(); return; }
    recentIds = readRecent();
    open = true;
    // Already open (the caret went elsewhere): the key brings it back to the field.
    field?.focus();
  }
  function close() {
    if (inline) return;
    open = false;
    q = "";
    sel = "";
    need = "";
    kind = "all";
    depth = 1;
  }
  function typed() {
    sel = "";
    need = "";
    depth = 1;
    keep();
  }
  function clear() {
    q = "";
    typed();
    field?.focus();
  }
  function pick(k) {
    kind = k;
    sel = "";
    need = "";
    depth = 1;
    field?.focus();
  }
  /** ARCHIVE-9: the archive switch, flipped (ctrl+i) or set (the box); the caret back in the field. */
  function includeArchived(on = !archived) {
    archived = on;
    if (!inline) kept.archived = on;
    need = "";
    keep();
    field?.focus();
  }
  function everything() { depth = 1; b.navigate("#/search/" + enc(q.trim()) + (archived ? "/include/archived" : "")); }
  function step(by) {
    if (!order.length) return;
    const at = Math.max(0, order.indexOf(chosen));
    sel = order[Math.min(order.length - 1, Math.max(0, at + by))];
    need = "";
  }
  /** A page: its route, or — still wanting its argument — say so and stay. */
  function run(c) {
    if (!c.ready) {
      sel = "c:" + c.key;
      need = `${command ? ">" : ""}${c.name} needs ${c.needs}: type it after the name`;
      return;
    }
    b.navigate(c.key === "search" && archived && c.arg !== "" ? c.route + "/include/archived" : c.route);
    close();
  }
  function clicked(ev, c) {
    ev.preventDefault();
    run(c);
  }
  function choose() {
    if (!chosen) return;
    const r = rows.find((r) => r.key === chosen);
    if (r?.kind === "page") { run(r.c); return; }
    if (r?.kind === "note") { b.navigate("#/note/" + r.n.id); close(); return; }
    b.navigate(ticketHref(r?.t ?? [...sibShown, ...recent].find((t) => t.id === chosen.slice(2)) ?? { id: chosen.slice(2) }, base));
    close();
  }
  function escaped() {
    if (!inline) { close(); return; }
    if (q !== "") clear(); else field?.blur();
  }

  // ctrl+k is keys-global's: it emits `palette.open`, as the bar's button does.
  b.on("palette.open", show);
  b.on("palette.close", close);
  // The open search's keys: bound while it is open (in the page: while its field has the caret), let go after.
  $effect(() => {
    if (!open || sheet != null || (inline && !focused)) return;
    return b.keys({
      "escape": { to: escaped, in_inputs: true, label: "close the search" },
      "arrowdown": { to: () => step(1), in_inputs: true, label: "the next result" },
      "arrowup": { to: () => step(-1), in_inputs: true, label: "the result before" },
      "enter": { to: choose, in_inputs: true, label: "open the selected" },
      "ctrl+i": { to: () => includeArchived(), in_inputs: true, label: "include archived tickets, or not" },
    });
  });
  // APP-130: `/` opens the search wherever the page keeps `/` for no list of its own (those say `only`).
  // On the app's own page only (as the global keys): drawn in a studio frame it binds nothing.
  const onApp = appControls();
  $effect(() => {
    if (sheet != null || !onApp) return;
    return b.keys({ "/": { to: show, label: "search" } });
  });
  function focus(node) {
    if(sheet!=null)return;
    if(!inline){node.focus();return;}
    const side=document.querySelector(".top-search input");
    const change=e=>{q=e.detail;typed();};
    window.addEventListener("menger:search-nav",change);
    if(side && side===document.activeElement){q=side.value;typed();}
    else node.focus();
    return {destroy:()=>window.removeEventListener("menger:search-nav",change)};
  }
</script>

{#snippet ticketRow(r)}
  <li><a class="palette-hit" data-kind="ticket" data-palette-hit={r.how === "f" ? r.t.id : undefined} data-search-hit={r.how === "s" ? r.t.id : undefined} data-selected={chosen === r.key ? "" : undefined}
         data-archived={r.t.archived ? "" : undefined} data-status={r.t.status} data-corrected={r.h?.corrected ? "" : undefined} href={ticketHref(r.t, base)} onclick={close}>
    <span class="row-kind">ticket</span> <span class="row-id">{r.t.id}</span>
    <span class="row-title" data-field="title">{#if r.h?.title}{#each r.h.title as m, i (i)}{#if m.hit}<mark>{m.text}</mark>{:else}{m.text}{/if}{/each}{:else}{#each marked(r.t.title, words) as p}{#if p.hit}<mark>{p.s}</mark>{:else}{p.s}{/if}{/each}{/if}</span>
    {#if r.t.archived}<span class="arch" data-field="archived">archived</span>{/if}
    {#if r.t.status}<span class="row-status" data-field="status">{r.t.status}</span>{/if}
    {#if r.h?.snippet?.length}<span class="row-snip" data-field="snippet">{#each r.h.snippet as m, i (i)}{#if m.hit}<mark>{m.text}</mark>{:else}{m.text}{/if}{/each}</span>{/if}
  </a></li>
{/snippet}

<div class="jump-palette" data-palette data-surface="jump-palette-sv" data-sheet-open={sheet != null ? "" : undefined} data-place={inline ? "page" : undefined}>
  {#if open}
    {#if !inline}<div class="scrim" data-scrim onclick={close} aria-hidden="true"></div>{/if}
    <div class="palette-sheet" role={inline ? "search" : "dialog"} aria-label="search pages, tickets and notes">
      <div class="palette-head">
        <input class="palette-input" data-palette-input type="text" inputmode="search" enterkeyhint="search" spellcheck="false" autocomplete="off" autocapitalize="off" use:focus bind:this={field}
               aria-label="search pages, tickets and notes" placeholder="search pages, tickets and notes" bind:value={q} oninput={typed}
               onfocus={() => (focused = true)} onblur={() => (focused = false)}/>
        {#if q !== ""}<button type="button" class="palette-btn" data-action="clear" tabindex="-1" aria-label="clear the field" onclick={clear}>clear</button>{/if}
        {#if !inline}<button type="button" class="palette-btn palette-close" data-action="close" tabindex="-1" onclick={close}>close</button>{/if}
      </div>
      <div class="palette-kinds" data-kinds>
        <!-- First in the document, so Tab from the field reaches it (ARCHIVE-9); drawn last in the row. -->
        <label class="palette-arch" data-field="include" title="include archived tickets (ctrl+i)">
          <input type="checkbox" data-action="archived" aria-keyshortcuts="Control+I" checked={archived} onchange={(e) => includeArchived(e.currentTarget.checked)}/>
          include archived
        </label>
        {#each KINDS as [k, label] (k)}
          <button type="button" class="palette-chip" data-kind-chip={k} aria-pressed={(command ? "page" : kind) === k ? "true" : "false"} onclick={() => pick(k)}>{label}{#if q.trim() !== "" && !command && (kind === "all" || kind === k) && counts[k]}<b>{counts[k]}</b>{/if}</button>
        {/each}
      </div>
      {#if inline && filter}<p class="palette-filter" data-field="filter">tickets under the filter <code>{filter}</code> <button type="button" data-action="everything" onclick={everything}>search everything</button></p>{/if}
      {#if refused}<p class="palette-need" data-refused role="alert">{refused}</p>{/if}
      {#if corrected.length && !pagesOnly}<p class="palette-corrected" data-corrected>also read as {#each corrected as x, i (i)}{i ? "; " : ""}“{x.word}” → {x.also.join(", ")}{/each}</p>{/if}
      {#if pagesOnly || q.trim() !== ""}
        <ul class="palette-hits" data-results data-palette-hits data-palette-commands={pagesOnly ? "" : undefined}>
          {#each rows as r (r.key)}
            {#if r.kind === "page"}
              <li><a class="palette-cmd" data-kind="page" data-command={r.c.name} data-page={r.c.key} data-selected={chosen === r.key ? "" : undefined} href={r.c.ready ? r.c.route : undefined} onclick={(ev) => clicked(ev, r.c)}><span class="row-kind">page</span> <span class="cmd">{r.c.pre}<b>{r.c.hit}</b>{r.c.post}</span><span class="arg">{r.c.arg}</span><span class="to">{r.c.shown}</span></a></li>
            {:else if r.kind === "note"}
              <li><a class="palette-hit note" data-kind="note" data-note-hit={r.n.id} data-selected={chosen === r.key ? "" : undefined} href={"#/note/" + r.n.id} onclick={close}><span class="row-kind">note</span> <span class="row-title" data-field="title">{r.n.title || "Untitled"}</span>{#if plain(r.n.snippet)}<span class="row-snip" data-field="snippet">{#each marked(plain(r.n.snippet), words) as p}{#if p.hit}<mark>{p.s}</mark>{:else}{p.s}{/if}{/each}</span>{/if}</a></li>
            {:else}
              {@render ticketRow(r)}
            {/if}
          {/each}
        </ul>
        {#if asking && rows.length === 0}<div class="palette-loading" data-loading><i></i><i></i></div>{/if}
        {#if pagesOnly && rows.length === 0}<p class="palette-empty" data-empty>{pages.length ? `No page holds “${w}”.` : "No pages yet."}</p>
        {:else if !pagesOnly && !asking && !refused && rows.length === 0}<p class="palette-empty" data-empty>Nothing says “{q}”.</p>{/if}
        {#if moreThere}<button type="button" class="palette-more-btn" data-action="more" onclick={() => (depth += 1)}>more</button>{/if}
        {#if need}<p class="palette-need" data-palette-need role="alert">{need}</p>{/if}
      {:else}
        {#if sibShown.length}
          <p class="palette-label">beside it · under <span class="palette-parent">{parent}</span></p>
          {#if from > 0}<p class="palette-more" data-palette-more="before">{from} before</p>{/if}
          <ul class="palette-hits" data-palette-siblings>
            {#each sibShown as r (r.id)}
              <li><a class="palette-hit" data-palette-sibling={r.id} data-current={r.id === here?.id ? "" : undefined} aria-current={r.id === here?.id ? "page" : undefined} data-selected={chosen === "b:" + r.id ? "" : undefined} data-status={r.status} href={ticketHref(r, base)} onclick={close}><span class="row-id">{r.id}</span> <span class="row-title">{r.title}</span>{#if r.id === here?.id}<span class="here" data-field="open">open</span>{/if}</a></li>
            {/each}
          </ul>
          {#if sibs.length - from - sibShown.length > 0}<p class="palette-more" data-palette-more="after">{sibs.length - from - sibShown.length} more</p>{/if}
        {/if}
        {#if recent.length}
          <p class="palette-label">recent</p>
          <ul class="palette-hits" data-palette-recent>
            {#each recent as r (r.id)}
              <li><a class="palette-hit" data-palette-recent-hit={r.id} data-selected={chosen === "r:" + r.id ? "" : undefined} data-archived={r.archived ? "" : undefined} data-status={r.status} href={ticketHref(r, base)} onclick={close}><span class="row-id">{r.id}</span> <span class="row-title">{r.title}</span>{#if r.archived}<span class="arch" data-field="archived">archived</span>{/if}</a></li>
            {/each}
          </ul>
        {/if}
        {#if inline && !sibShown.length && !recent.length}<p class="palette-empty" data-empty>Type to find a page, a ticket or a note.</p>{/if}
      {/if}
      <div class="palette-foot"><span><kbd>↑</kbd><kbd>↓</kbd> move</span><span><kbd>enter</kbd> {pagesOnly ? "go" : "open"}</span><span><kbd>esc</kbd> {inline ? "clear" : "close"}</span><span><kbd>{">"}</kbd> pages only</span><span class="foot-arch"><kbd>ctrl</kbd><kbd>i</kbd> archived {archived ? "on" : "off"}</span></div>
    </div>
  {/if}
</div>

<style>
  .jump-palette .scrim { position: fixed; inset: 0; z-index: 9; background: var(--shadow); }
  .jump-palette .palette-sheet { position: fixed; z-index: 10; top: 12vh; left: 50%; transform: translateX(-50%); display: flex; flex-direction: column; width: min(640px, calc(100vw - 32px)); max-height: 70vh; overflow: hidden; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-xl); box-shadow: 0 10px 30px var(--shadow); }
  .jump-palette[data-sheet-open] .palette-sheet { top: 8px; left: 8px; right: 8px; width: auto; max-height: calc(100% - 16px); transform: none; }
  /* APP-130: in the page — the search is the page's own, its field and chips kept at the top while the list scrolls under them. */
  .jump-palette[data-place=page] .palette-sheet { position: static; transform: none; width: auto; max-width: 860px; max-height: none; margin: 0 auto; overflow: visible; background: none; border: 0; border-radius: 0; box-shadow: none; padding: 12px 20px 40px; }
  .jump-palette[data-place=page] .palette-head { position: sticky; top: 0; z-index: 2; background: var(--bg); border-bottom: 2px solid var(--ink); }
  .jump-palette[data-place=page] .palette-input { padding: 12px 2px; font-size: 18px; }
  .jump-palette[data-place=page] .palette-kinds { position: sticky; top: 49px; z-index: 2; background: var(--bg); padding-left: 0; padding-right: 0; }
  .jump-palette[data-place=page] .palette-hits { padding: 4px 0; overflow: visible; }
  .jump-palette[data-place=page] .palette-foot { margin-top: 12px; padding-left: 0; }
  .jump-palette .palette-head { display: flex; align-items: center; border-bottom: var(--border) solid var(--line); }
  .jump-palette .palette-input { flex: 1; min-width: 0; padding: 12px 14px; font-size: 14px; color: var(--ink); background: none; border: 0; outline: none; }
  .jump-palette .palette-input:focus-visible, .jump-palette .palette-input:global([data-sheet~=focus]) { box-shadow: inset 0 -2px 0 var(--focus); }
  .jump-palette .palette-btn { flex: none; align-self: stretch; min-width: 44px; padding: 0 12px; font: inherit; font-size: 13px; color: var(--muted); background: none; border: 0; cursor: pointer; }
  .jump-palette .palette-btn:hover { color: var(--ink); background: var(--hover); }
  .jump-palette .palette-btn:focus-visible, .jump-palette .palette-chip:focus-visible, .jump-palette .palette-more-btn:focus-visible { outline: 2px solid var(--focus); outline-offset: -2px; }
  .jump-palette .palette-close { display: none; }
  /* APP-130: the kinds — a row of chips under the field, never another box; it scrolls sideways before it wraps. */
  .jump-palette .palette-kinds { flex: none; display: flex; align-items: center; gap: 6px; padding: 6px 10px; overflow-x: auto; scrollbar-width: none; border-bottom: var(--border) solid var(--line); }
  .jump-palette .palette-chip { flex: none; display: inline-flex; align-items: center; gap: 6px; min-height: 28px; padding: 0 10px; font: inherit; font-size: 13px; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-pill); cursor: pointer; white-space: nowrap; transition: color var(--motion-fast) var(--ease), background-color var(--motion-fast) var(--ease), border-color var(--motion-fast) var(--ease); }
  .jump-palette .palette-chip:hover { color: var(--ink); background: var(--hover); }
  .jump-palette .palette-chip[aria-pressed=true], .jump-palette .palette-chip:global([data-sheet~=checked]) { color: var(--bg); background: var(--ink); border-color: var(--ink); }
  .jump-palette .palette-chip b { font-weight: var(--weight-medium); font-variant-numeric: tabular-nums; opacity: .75; }
  .jump-palette .palette-hits { list-style: none; margin: 0; padding: 4px; overflow: auto; }
  .jump-palette .palette-hit, .jump-palette .palette-cmd { cursor: pointer; display: flex; gap: 10px; align-items: center; height: var(--pitch); padding: 0 10px; overflow: hidden; white-space: nowrap; color: var(--ink); text-decoration: none; border-radius: var(--radius); transition: background-color var(--motion-fast) var(--ease); }
  .jump-palette .palette-hit:hover, .jump-palette .palette-cmd:hover, .jump-palette .palette-hit:global([data-sheet~=hover]), .jump-palette .palette-cmd:global([data-sheet~=hover]) { background: var(--hover); }
  .jump-palette .palette-hit[data-selected], .jump-palette .palette-cmd[data-selected], .jump-palette .palette-hit:global([data-sheet~=selected]), .jump-palette .palette-cmd:global([data-sheet~=selected]) { background: var(--row-sel); box-shadow: inset 3px 0 0 var(--accent); }
  .jump-palette .palette-hit:focus-visible, .jump-palette .palette-cmd:focus-visible, .jump-palette .palette-hit:global([data-sheet~=focus]), .jump-palette .palette-cmd:global([data-sheet~=focus]) { outline: none; background: var(--row-sel); box-shadow: inset 0 0 0 2px var(--focus); }
  .jump-palette .row-id { flex: none; color: var(--accent); font-variant-numeric: tabular-nums; }
  .jump-palette .row-title { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .jump-palette .row-status { flex: none; margin-left: auto; font-size: 13px; color: var(--muted); }
  .jump-palette .arch + .row-status { margin-left: 0; }
  /* ARCHIVE-9: the switch (APP-130: at the end of the chips' row), and the archived mark as the search page drew it (ARCHIVE-8). */
  .jump-palette .palette-arch { flex: none; display: inline-flex; gap: 5px; align-items: center; order: 9; margin-left: auto; padding: 0 4px 0 6px; min-height: 28px; font-size: 13px; color: var(--muted); white-space: nowrap; cursor: pointer; }
  .jump-palette .palette-arch input { margin: 0; accent-color: var(--accent); cursor: pointer; }
  .jump-palette .palette-arch input:focus-visible { outline: 2px solid var(--focus); outline-offset: 1px; }
  .jump-palette .palette-arch:hover { color: var(--ink); }
  .jump-palette .arch { flex: none; margin-left: auto; padding: 0 6px; font-size: 13px; line-height: 16px; color: var(--muted); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); white-space: nowrap; }
  .jump-palette .palette-hit[data-archived] .row-title { color: var(--muted); }
  /* APP-130: every row says what it is, first: page, ticket or note, in a column of its own so the names line up. */
  .jump-palette .row-kind { flex: none; box-sizing: border-box; width: 52px; padding: 0 6px; font-size: 12px; line-height: 16px; text-align: center; color: var(--muted); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); }
  .jump-palette .palette-hit.note .row-title, .jump-palette .palette-hit[data-search-hit] .row-title { flex: 0 1 auto; }
  .jump-palette .row-snip { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: 13px; color: var(--muted); }
  .jump-palette .palette-hit[data-search-hit] .row-snip { order: 9; }
  .jump-palette .palette-hit[data-search-hit] .row-status, .jump-palette .palette-hit[data-search-hit] .arch { margin-left: 0; }
  .jump-palette mark { color: inherit; background: none; font-weight: var(--weight-bold); }
  .jump-palette .cmd b { color: var(--accent); font-weight: var(--weight-bold); }
  .jump-palette .arg { color: var(--muted); }
  .jump-palette .to { margin-left: auto; font-size: 13px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; }
  .jump-palette .palette-label { margin: 6px 14px 2px; font-size: 13px; color: var(--muted); text-transform: uppercase; letter-spacing: .06em; }
  .jump-palette .palette-empty { margin: 6px 14px; color: var(--muted); }
  .jump-palette .palette-corrected, .jump-palette .palette-filter { margin: 6px 14px 0; font-size: 13px; color: var(--muted); }
  .jump-palette .palette-filter code { padding: 0 6px; color: var(--ink); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); }
  .jump-palette .palette-filter button { padding: 0 6px; font: inherit; font-size: 13px; color: var(--muted); background: none; border: 0; cursor: pointer; text-decoration: underline; }
  .jump-palette[data-place=page] .palette-label, .jump-palette[data-place=page] .palette-empty, .jump-palette[data-place=page] .palette-corrected, .jump-palette[data-place=page] .palette-filter, .jump-palette[data-place=page] .palette-need, .jump-palette[data-place=page] .palette-more { margin-left: 0; margin-right: 0; }
  .jump-palette .palette-more-btn { flex: none; align-self: flex-start; min-height: 32px; margin: 2px 14px 8px; padding: 0 12px; font: inherit; font-size: 13px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .jump-palette .palette-more-btn:hover { background: var(--hover); border-color: var(--muted); }
  .jump-palette[data-place=page] .palette-more-btn { margin-left: 0; }
  /* SHELL.176-5: the empty box's groups — the parent named, the open sibling marked, how many more. */
  .jump-palette .palette-parent { color: var(--accent); text-transform: none; letter-spacing: 0; font-family: var(--mono); }
  .jump-palette .palette-more { margin: 0 14px; font-size: 13px; color: var(--muted); }
  .jump-palette .palette-hit[data-current] .row-title { font-weight: var(--weight-bold); }
  .jump-palette .here { flex: none; margin-left: auto; padding: 0 6px; font-size: 13px; line-height: 16px; color: var(--accent); border: var(--border) solid var(--accent); border-radius: var(--radius-pill); }
  .jump-palette .palette-need { margin: 4px 14px 8px; font-size: 13px; color: var(--warn); }
  .jump-palette .palette-loading { display: flex; flex-direction: column; gap: 6px; padding: 6px 14px; }
  .jump-palette .palette-loading i { display: block; height: 12px; border-radius: var(--radius-sm); background: var(--skeleton); }
  .jump-palette .palette-foot { display: flex; flex-wrap: wrap; gap: 4px 14px; padding: 6px 14px; font-size: 13px; color: var(--muted); border-top: var(--border) solid var(--line); }
  .jump-palette kbd { display: inline-block; min-width: 18px; padding: 0 5px; font: 11px/17px var(--font-text); text-align: center; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-bottom-width: 2px; border-radius: var(--radius-sm); }
  /* APP-130: a phone. The opened search is the whole screen, the field first; a row is two lines (what it is and its name, then its
     passage or its address) and 48 px or more; the key hints go, a close button comes. The field's 16 px keeps iOS from zooming. */
  @media (max-width: 720px) {
    .jump-palette:not([data-place=page]):not([data-sheet-open]) .palette-sheet { top: 0; left: 0; right: 0; bottom: 0; width: auto; max-height: none; transform: none; border: 0; border-radius: 0; }
    .jump-palette:not([data-place=page]) .palette-close { display: block; }
    .jump-palette[data-place=page] .palette-sheet { padding: 0 12px 24px; }
    .jump-palette .palette-input, .jump-palette[data-place=page] .palette-input { padding: 14px 4px 14px 12px; font-size: 16px; }
    .jump-palette[data-place=page] .palette-input { padding-left: 2px; }
    .jump-palette[data-place=page] .palette-kinds { top: 51px; }
    .jump-palette .palette-kinds { gap: 6px; padding-top: 8px; padding-bottom: 8px; }
    .jump-palette .palette-chip { min-height: 36px; padding: 0 11px; font-size: 14px; }
    .jump-palette .palette-arch { min-height: 36px; margin-left: 4px; }
    .jump-palette .palette-hit, .jump-palette .palette-cmd { flex-wrap: wrap; align-content: center; gap: 2px 8px; height: auto; min-height: 48px; padding: 6px 8px; }
    .jump-palette .row-title, .jump-palette .palette-hit.note .row-title, .jump-palette .palette-hit[data-search-hit] .row-title { flex: 1 1 0; }
    .jump-palette .row-status { display: none; }
    .jump-palette .row-snip, .jump-palette .to { order: 9; flex: 0 0 100%; margin-left: 0; padding-left: 60px; box-sizing: border-box; font-size: 13px; }
    .jump-palette .arg:empty { display: none; }
    .jump-palette .cmd { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
    .jump-palette .palette-foot { display: none; }
    .jump-palette .palette-more-btn { min-height: 44px; padding: 0 18px; }
  }
  @media (prefers-reduced-motion: reduce) { .jump-palette .palette-chip, .jump-palette .palette-hit, .jump-palette .palette-cmd { transition: none; } }
</style>

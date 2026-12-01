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
     Marks: `[data-palette-notes]`, `[data-note-hit=<id>]`. -->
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
  /** SHELL.176-12: how many notes a query lists. */
  const NOTES_SHOWN = 6;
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

  /** APP-119: a name cut where what was typed is in it, `{ pre, hit, post }`. */
  const cut = (text, at, n) => ({ pre: text.slice(0, at), hit: text.slice(at, at + n), post: text.slice(at + n) });
  const longest = (a, b) => b.name.length - a.name.length;
  const byName = (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

  /** The pages `>…` finds: each { key, name, pre, hit, post, arg, needs, route, shown, ready }. */
  function commands(q, pages) {
    const w = q.slice(1).trim();
    const lw = w.toLowerCase();
    const row = (p, e, arg, part) => {
      const ready = e.href != null || arg !== "";
      // The argument is one segment, encoded whole: an address holds `/`
      // (MENGER/ORG-3), and the router cuts at `?` and `#`; it decodes it.
      const route = arg !== "" ? p.to + encodeURIComponent(arg) : e.href;
      return { key: p.name, name: e.name, ...part, arg, needs: p.needs, route, ready,
               shown: arg !== "" ? p.to + arg : (e.href ?? `${p.to}‹${p.needs}›`) };
    };
    if (lw === "") return pages.map((p) => row(p, p, "", cut(p.name, 0, 0)));
    const starts = [], taking = [], holds = [];
    for (const p of pages) {
      const all = [p, ...p.aka];
      const first = all.find((e) => e.name.toLowerCase().startsWith(lw));
      if (first) { starts.push(row(p, first, "", cut(first.name, 0, lw.length))); continue; }
      if (p.to && lw.startsWith(p.name.toLowerCase() + " ")) { taking.push(row(p, p, w.slice(p.name.length + 1).trim(), cut(p.name, 0, p.name.length))); continue; }
      const named = all.find((e) => e.name.toLowerCase().includes(lw));
      if (named) { holds.push(row(p, named, "", cut(named.name, named.name.toLowerCase().indexOf(lw), lw.length))); continue; }
      const addressed = all.find((e) => (e.href ?? p.to).toLowerCase().includes(lw));
      if (addressed) holds.push(row(p, addressed, "", cut(addressed.name, 0, 0)));
    }
    return [...starts.sort(byName), ...taking.sort(longest), ...holds.sort(byName)];
  }
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  import { activeOrg, ticketHref } from "./ticket-links.svelte";
  import { livePages } from "./page-list.svelte";

  let { sheet = null, current = null } = $props();
  const b = bus();
  const base = location.hash.startsWith("#/sv/") ? "#/sv/" : "#/";

  let open = $state(sheet != null);
  let q = $state(sheet ?? "");
  let sel = $state(""); // "f:ID", "s:ID", "n:ID", "c:PAGE"; "" the first
  let need = $state("");
  const command = $derived(q.startsWith(">"));
  const fq = $derived(command ? "" : q);
  let archived = $state(kept.archived);
  let field = $state(null);
  const asks = () => (archived ? { filter: EITHER } : {});
  const found = live({ snapshot: "tickets.find", params: () => ({ query: fq, limit: 12, fields: FIELDS, order: "recent", ...asks() }), key: "id", when: () => fq.length > 0, debounce_ms: 80 });
  const searched = live({ snapshot: "tickets.search", params: () => ({ query: fq, limit: 8, order: "recent", ...asks() }), key: "id", when: () => fq.length > 0, debounce_ms: 80 });
  // Read through the stores, held from the start (as before SURFACE-8): a
  // getter read only while there is a query would let the collection go
  // between queries, and the next key would ask at once, past the debounce.
  const hits = $derived($found.rows);
  const best = $derived($searched.rows);
  // SHELL.176-12: the notes that hold the query, title or body, best first; asked as the tickets are, after the same quiet.
  const nq = $derived(fq.trim());
  const organization = activeOrg(b);
  const noted = live({ snapshot: "notes.search", params: () => ({ query: nq, org: organization.name || null, limit: NOTES_SHOWN }), on: { search_hit: "upsert:." }, key: "id",
                       when: () => nq.length > 0, debounce_ms: 80 });
  const notes = $derived(nq ? $noted.rows.filter((r) => r.id && r.title != null).slice(0, NOTES_SHOWN) : []);
  const words = $derived(nq.toLowerCase().split(/\s+/).filter(Boolean));

  // SHELL.176-5: the open ticket, its siblings and the recent tickets, for the empty box.
  const empty = $derived(q === "");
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
  let recentIds = $state([]);
  const wanted = $derived(recentIds.filter((r) => r.uid !== here?.uid).slice(0, RECENT_SHOWN));
  const back = live({ snapshot: "tickets.list",
                      params: () => ({ filter: `(${wanted.map((r) => "ticket " + r.uid).join(" or ")}) and (archived or not archived)`, summary: true, limit: RECENT_SHOWN, fields: FIELDS }),
                      key: "id", when: () => open && wanted.length > 0 });
  const recent = $derived(wanted.length === 0 ? [] : wanted.map((w) => $back.rows.find((r) => r.uid === w.uid)).filter(Boolean));
  // APP-119: the app's pages, as the top bar has them (page-list: the same spec, so one subscription).
  const liveRoutes = livePages(live);
  const pages = $derived(everyPage(liveRoutes.routes));
  const cmds = $derived(command ? commands(q, pages) : []);
  // What the arrows move over, in order; the selected one ("" is the first).
  const order = $derived(command ? cmds.map((c) => "c:" + c.key) : fq ? [...hits.map((f) => "f:" + f.id), ...notes.map((n) => "n:" + n.id), ...best.map((h) => "s:" + h.id)]
                        : [...sibShown.map((r) => "b:" + r.id), ...recent.map((r) => "r:" + r.id)]);
  const chosen = $derived(order.includes(sel) ? sel : (order.find((k) => k !== "b:" + here?.id) ?? order[0] ?? ""));

  function show() {
    recentIds = readRecent();
    open = true;
  }
  function close() {
    open = false;
    q = "";
    sel = "";
    need = "";
  }
  function typed() {
    sel = "";
    need = "";
  }
  /** ARCHIVE-9: the archive switch, flipped (ctrl+i) or set (the box); the caret back in the field. */
  function include(on = !archived) {
    archived = kept.archived = on;
    need = "";
    field?.focus();
  }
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
      need = `>${c.name} needs ${c.needs}: type it after the name`;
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
    if (command) {
      const c = cmds.find((c) => "c:" + c.key === chosen);
      if (c) run(c);
      return;
    }
    if (!chosen) return;
    if (chosen.startsWith("n:")) { b.navigate("#/note/" + chosen.slice(2)); close(); return; }
    b.navigate(ticketHref([...hits, ...best, ...sibShown, ...recent].find((r) => r.id === chosen.slice(2)) ?? { id: chosen.slice(2) }, base));
    close();
  }

  // ctrl+k is keys-global's: it emits `palette.open`, as the bar's button does.
  b.on("palette.open", show);
  b.on("palette.close", close);
  // The open palette's keys: bound while it is open, let go when it closes.
  $effect(() => {
    if (!open || sheet != null) return;
    return b.keys({
      "escape": { to: close, in_inputs: true, label: "close the palette" },
      "arrowdown": { to: () => step(1), in_inputs: true, label: "the next hit" },
      "arrowup": { to: () => step(-1), in_inputs: true, label: "the hit before" },
      "enter": { to: choose, in_inputs: true, label: "open the selected" },
      "ctrl+i": { to: () => include(), in_inputs: true, label: "include archived tickets, or not" },
    });
  });
  function focus(node) {
    if (sheet == null) node.focus();
  }
</script>

<div class="jump-palette" data-palette data-surface="jump-palette-sv" data-sheet-open={sheet != null ? "" : undefined}>
  {#if open}
    <div class="scrim" data-scrim onclick={close} aria-hidden="true"></div>
    <div class="palette-sheet" role="dialog" aria-label="jump to a ticket or a note">
      <div class="palette-head">
        <input class="palette-input" data-palette-input spellcheck="false" autocomplete="off" use:focus bind:this={field}
               aria-label="jump to a ticket or a note" placeholder="jump to a ticket or a note — an id or words; > for a page" bind:value={q} oninput={typed}/>
        <label class="palette-arch" data-field="include" title="include archived tickets (ctrl+i)">
          <input type="checkbox" data-action="archived" aria-keyshortcuts="Control+I" checked={archived} onchange={(e) => include(e.currentTarget.checked)}/>
          include archived
        </label>
      </div>
      {#if command}
        <p class="palette-label">pages</p>
        <ul class="palette-hits" data-palette-commands>
          {#each cmds as c (c.key)}
            <li><a class="palette-cmd" data-command={c.name} data-page={c.key} data-selected={chosen === "c:" + c.key ? "" : undefined} href={c.ready ? c.route : undefined} onclick={(ev) => clicked(ev, c)}><span class="gt">{">"}</span><span class="cmd">{c.pre}<b>{c.hit}</b>{c.post}</span><span class="arg">{c.arg}</span><span class="to">{c.shown}</span></a></li>
          {/each}
        </ul>
        {#if cmds.length === 0}<p class="palette-empty" data-empty>{pages.length ? `No page holds “${q.slice(1).trim()}”.` : "No pages yet."}</p>{/if}
        {#if need}<p class="palette-need" data-palette-need role="alert">{need}</p>{/if}
      {:else if q !== ""}
        <ul class="palette-hits" data-palette-hits>
          {#each hits as f (f.id)}
            <li><a class="palette-hit" data-palette-hit={f.id} data-selected={chosen === "f:" + f.id ? "" : undefined} data-archived={f.archived ? "" : undefined} href={ticketHref(f, base)} onclick={close}><span class="row-id">{f.id}</span> <span class="row-title">{f.title}</span>{#if f.archived}<span class="arch" data-field="archived">archived</span>{/if}</a></li>
          {/each}
        </ul>
        {#if $found.status === "pending"}<div class="palette-loading" data-loading><i></i><i></i></div>{/if}
        {#if $found.status === "error" || $found.status === "refused"}<p class="palette-need" data-refused role="alert">{$found.message}</p>{/if}
        {#if notes.length}
          <p class="palette-label">notes</p>
          <ul class="palette-hits" data-palette-notes>
            {#each notes as n (n.id)}
              <li><a class="palette-hit note" data-note-hit={n.id} data-selected={chosen === "n:" + n.id ? "" : undefined} href={"#/note/" + n.id} onclick={close}><span class="row-kind">note</span> <span class="row-title">{n.title || "Untitled"}</span>{#if plain(n.snippet)}<span class="row-snip" data-field="snippet">{#each marked(plain(n.snippet), words) as p}{#if p.hit}<mark>{p.s}</mark>{:else}{p.s}{/if}{/each}</span>{/if}</a></li>
            {/each}
          </ul>
        {/if}
        <p class="palette-label">in titles and bodies</p>
        <ul class="palette-hits search" data-search-hits>
          {#each best as h (h.id)}
            <li><a class="palette-hit" data-search-hit={h.id} data-selected={chosen === "s:" + h.id ? "" : undefined} data-archived={h.archived ? "" : undefined} href={ticketHref(h, base)} onclick={close}><span class="row-id">{h.id}</span> <span class="row-title">{h.title}</span>{#if h.archived}<span class="arch" data-field="archived">archived</span>{/if}</a></li>
          {/each}
        </ul>
        {#if $found.status === "live" && $searched.status === "live" && $noted.status !== "pending" && hits.length === 0 && best.length === 0 && notes.length === 0}<p class="palette-empty" data-empty>Nothing says “{q}”.</p>{/if}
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
      {/if}
      <div class="palette-foot"><span><kbd>↑</kbd><kbd>↓</kbd> move</span><span><kbd>enter</kbd> {command ? "go" : "open"}</span><span><kbd>esc</kbd> close</span><span><kbd>{">"}</kbd> pages</span><span class="foot-arch"><kbd>ctrl</kbd><kbd>i</kbd> archived {archived ? "on" : "off"}</span></div>
    </div>
  {/if}
</div>

<style>
  .jump-palette .scrim { position: fixed; inset: 0; z-index: 9; background: var(--shadow); }
  .jump-palette .palette-sheet { position: fixed; z-index: 10; top: 12vh; left: 50%; transform: translateX(-50%); display: flex; flex-direction: column; width: min(640px, calc(100vw - 32px)); max-height: 70vh; overflow: hidden; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-xl); box-shadow: 0 10px 30px var(--shadow); }
  .jump-palette[data-sheet-open] .palette-sheet { top: 8px; left: 8px; right: 8px; width: auto; max-height: calc(100% - 16px); transform: none; }
  .jump-palette .palette-head { display: flex; align-items: center; border-bottom: var(--border) solid var(--line); }
  .jump-palette .palette-input { flex: 1; min-width: 0; padding: 12px 14px; font-size: 14px; color: var(--ink); background: none; border: 0; outline: none; }
  .jump-palette .palette-input:focus-visible, .jump-palette .palette-input:global([data-sheet~=focus]) { box-shadow: inset 0 -2px 0 var(--focus); }
  .jump-palette .palette-hits { list-style: none; margin: 0; padding: 4px; overflow: auto; }
  .jump-palette .palette-hit, .jump-palette .palette-cmd { cursor: pointer; display: flex; gap: 10px; align-items: center; height: var(--pitch); padding: 0 10px; overflow: hidden; white-space: nowrap; color: var(--ink); text-decoration: none; border-radius: var(--radius); transition: background-color var(--motion-fast) var(--ease); }
  .jump-palette .palette-hit:hover, .jump-palette .palette-cmd:hover, .jump-palette .palette-hit:global([data-sheet~=hover]), .jump-palette .palette-cmd:global([data-sheet~=hover]) { background: var(--hover); }
  .jump-palette .palette-hit[data-selected], .jump-palette .palette-cmd[data-selected], .jump-palette .palette-hit:global([data-sheet~=selected]), .jump-palette .palette-cmd:global([data-sheet~=selected]) { background: var(--row-sel); box-shadow: inset 3px 0 0 var(--accent); }
  .jump-palette .palette-hit:focus-visible, .jump-palette .palette-cmd:focus-visible, .jump-palette .palette-hit:global([data-sheet~=focus]), .jump-palette .palette-cmd:global([data-sheet~=focus]) { outline: none; background: var(--row-sel); box-shadow: inset 0 0 0 2px var(--focus); }
  .jump-palette .row-id { flex: none; color: var(--accent); font-variant-numeric: tabular-nums; }
  .jump-palette .row-title { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  /* ARCHIVE-9: the switch beside the field, and the archived mark as the search page draws it (ARCHIVE-8). */
  .jump-palette .palette-arch { flex: none; display: inline-flex; gap: 5px; align-items: center; padding: 0 14px 0 6px; font-size: 12px; color: var(--muted); white-space: nowrap; cursor: pointer; }
  .jump-palette .palette-arch input { margin: 0; accent-color: var(--accent); cursor: pointer; }
  .jump-palette .palette-arch input:focus-visible { outline: 2px solid var(--focus); outline-offset: 1px; }
  .jump-palette .palette-arch:hover { color: var(--ink); }
  .jump-palette .arch { flex: none; margin-left: auto; padding: 0 6px; font-size: 10px; line-height: 16px; color: var(--muted); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); white-space: nowrap; }
  .jump-palette .palette-hit[data-archived] .row-title { color: var(--muted); }
  /* SHELL.176-12: a note's row — what it is where a ticket has its id, its title, then the passage that matched. */
  .jump-palette .row-kind { flex: none; padding: 0 6px; font-size: 10px; line-height: 16px; color: var(--muted); background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); }
  .jump-palette .palette-hit.note .row-title { flex: 0 1 auto; }
  .jump-palette .row-snip { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: 12px; color: var(--muted); }
  .jump-palette .row-snip mark { color: inherit; background: none; font-weight: var(--weight-bold); }
  .jump-palette .gt { color: var(--muted); }
  .jump-palette .cmd b { color: var(--accent); font-weight: var(--weight-bold); }
  .jump-palette .arg { color: var(--muted); }
  .jump-palette .to { margin-left: auto; font-size: 11px; color: var(--muted); }
  .jump-palette .palette-label { margin: 6px 14px 2px; font-size: 11px; color: var(--muted); text-transform: uppercase; letter-spacing: .06em; }
  .jump-palette .palette-empty { margin: 6px 14px; color: var(--muted); }
  /* SHELL.176-5: the empty box's groups — the parent named, the open sibling marked, how many more. */
  .jump-palette .palette-parent { color: var(--accent); text-transform: none; letter-spacing: 0; font-family: var(--mono); }
  .jump-palette .palette-more { margin: 0 14px; font-size: 11px; color: var(--muted); }
  .jump-palette .palette-hit[data-current] .row-title { font-weight: var(--weight-bold); }
  .jump-palette .here { flex: none; margin-left: auto; padding: 0 6px; font-size: 10px; line-height: 16px; color: var(--accent); border: var(--border) solid var(--accent); border-radius: var(--radius-pill); }
  .jump-palette .palette-need { margin: 4px 14px 8px; font-size: 11px; color: var(--warn); }
  .jump-palette .palette-loading { display: flex; flex-direction: column; gap: 6px; padding: 6px 14px; }
  .jump-palette .palette-loading i { display: block; height: 12px; border-radius: var(--radius-sm); background: var(--skeleton); }
  .jump-palette .palette-foot { display: flex; flex-wrap: wrap; gap: 4px 14px; padding: 6px 14px; font-size: 11px; color: var(--muted); border-top: var(--border) solid var(--line); }
  .jump-palette kbd { display: inline-block; min-width: 18px; padding: 0 5px; font: 11px/17px var(--font-text); text-align: center; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-bottom-width: 2px; border-radius: var(--radius-sm); }
</style>

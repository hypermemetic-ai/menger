<!-- EDITOR-8: the writing screen (svelte/1) — one note or ticket on one
     surface, and the notes beside it. The surface is editor-body (the body
     drawn as ticket-view draws it, edited in place), ticket-questions (V2-20)
     under it for a ticket; nothing is drawn twice. V2-29: the notes are the
     notes service's (NOTES-3: the docs service renamed; the owner, 2026-11-15:
     "we need documents renamed to notes"). The list, a narrow column (a
     drawer under 1024 px, `notes` in the bar): a search (`notes.list
     { query }`, by title), the notes opened here lately
     (`menger.editor.recent`, this browser's) and the notes you read, newest
     first (`notes.list`, live by `notes.watch`). NOTES-9 (the owner,
     2026-11-17: "I want the notes viewer not to render tickets. I want it to
     show only docs"): the list holds notes and nothing else — a ticket
     opened here is not kept among the recent, and one a browser kept before
     is not listed. `#/` is an empty note with the list open (owner, 2026-12-09: "the page should open to an
     empty thread and the side panel open (same for notes)"); it is made (`notes.create`) by the first keystroke,
     and its address, `#/note/<id>`, takes the place of `#/`. `+ new` opens that empty note.
     `#/note/:note` opens a note on the surface (`#/doc/:doc`, its link before
     NOTES-3, the same), `#/edit/:id` a ticket, as before. Switching keeps
     autosave: the editor is keyed by what it edits, and the one left sends
     what it holds as it goes. The note last opened in this browser is still
     kept (`menger.editor.last`), and leads the list's recent; `#/` no longer
     opens it. Keys: the bar's *board*
     goes to `#/board` (`escape` closes the notes drawer and goes nowhere: owner, 2026-12-06); `n` is *new*; `/` the
     search. NOTES-4: a note's page is the note on the left and its slot
     on the right (APP-122: a canvas note places its live pages and marker here, in the reader’s origin;
     each is a section of this layout, `live-canvas` and `note-marker` in slots.json, not a bound mark, so
     an admin may set it to follow a bundle the component is being authored into: `ui slots set --layout
     editor-screen --slot live-canvas --component live-canvas --follow NAME`, and `ui slots clear` after).
     The ordinary slot is note-slot, placed by its bound mark, each scrolling on its
     own; under 760 px the two are tabs, the note first; the list of notes is
     a drawer at every width on a note. A ticket is drawn as before, with no
     slot. The page is flat on a note: hairlines, no shadow. NOTES-17 (the
     owner: "Between the slot note I need to be allowed to resize"): a
     divider between the two (`[data-field=divider]`, role separator) is
     dragged, or moved by the arrow keys (shift: further; home, end: the
     stops), each side kept 280 px at least; enter or a double-click puts
     back 42 and 58. The share is this browser's, every note's
     (`menger.editor.split`: the note's fraction of the page's width), the
     columns set inline by the page; in one column there is no divider and
     the share is not used. UI-20: once
     what is on the surface is drawn it says `editor.ready { id }` (sticky)
     for page-editor's loading tile.
     APP-125 (the owner, 2026-12-04, of a note's slot at 390 px: "the size of the slot here show be the full
     screen by default on mobile. the slot should be considered a micro application living inside the note"):
     at 760 px or less a note whose slot is filled opens on its slot, and the slot is the whole page: no tab
     row, no padding (note-slot, placed `whole`, draws the component alone and a capsule over its corner, whose
     `note` says `note.side` on the bus). The note's text is that one press away, and over it a row names what
     is built — the component, its version, when and by whom — and is the press back. The side a reader left a
     note on is this tab's (`menger.note.sides`, session storage): the note opens there again until the tab is
     closed, and on its slot in a new one. A fill that arrives while a note is read moves nobody. A note with
     no fill, a text-only note and a note of live pages keep the two tabs, the note first. The page's loading
     tile stays until the side is known, so the text is never shown first and taken away.
     APP-150 (the owner, 2026-12-09, page discussion bdk5yypv: "on mobile drawers should take up the whole page and
     slide from the right. the ux is like we are sliding to the right and then sliding back to the left"): at 760 px
     or less the list is the whole page, above the app's bar, with no scrim: it comes in from the right edge (going
     on to the list) and leaves to the right (back to the note), a back button at its top (`close the notes`).
     Closed it is out of the layout, so nothing stands past the right edge; while it slides out it is held in it
     (`data-leaving`, until its transform's transition ends: every engine alike, Firefox does not transition
     `display`). A page opened on it does not slide it in (`data-settled`: set once it has been closed, or at once
     if the page opened without it). -->
<script module>
  export const uses = ["tickets.get", "tickets.watch", "notes.list", "notes.watch", "notes.create", "notes.save", "notes.rename", "notes.search", "notes.slot", "members.mine"];
  export const LAST = "menger.editor.last";
  export const RECENT = "menger.editor.recent";
  /** What `menger.editor.last` names: `note:<id>` a note (`doc:<id>` before NOTES-3), anything else a ticket's id. */
  export const lastOf = (v) => (!v ? null : /^(note|doc):/.test(v) ? { kind: "note", id: v.slice(v.indexOf(":") + 1) } : { kind: "ticket", id: v });
  /** A kind a browser kept: `doc` (before NOTES-3) is a note; none, a ticket. */
  export const kindOf = (k) => (k === "doc" || k === "note" ? "note" : "ticket");
  /** NOTES-17: the reader's share of a note's page, this browser's and every note's: the note's column as a fraction of the page's width. */
  export const SPLIT = "menger.editor.split";
  export const SPLIT_DEFAULT = 0.42;
  export const SPLIT_MIN = 280;
  /** A kept share: a number strictly between 0 and 1, else none. */
  /** APP-125: the side of each note a reader chose on a phone, this tab's: `{ <note>: "note" | "slot" }`. */
  export const SIDES = "menger.note.sides";
  export const splitOf = (v) => { if (typeof v !== "string" || !v.trim()) return null; const n = Number(v); return Number.isFinite(n) && n > 0 && n < 1 ? n : null; };
</script>

<script>
  import { tick, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref, settle, activeOrg } from "./ticket-links.svelte";
  import Pins from "./comment-pin.svelte"; // the comments left on a row, drawn in the row (APP-153)
  import Editor from "plexus-ui:editor-body";
  import Questions from "plexus-ui:ticket-questions";
  import NoteSlot from "plexus-ui:note-slot";
  import ShareControl from "plexus-ui:share-control";

  let { id = null, note = null, uid = null, sheet = null, given = null } = $props();
  const b = bus();
  // The owner, 2026-12-09 (thread bdk5yypv): "the share page … should be EXACTLY the same" as the notes page. `given`
  // is a shared note as its public address answers it (`{ id, title, body, files, slot }`, JSON text; shared-thing
  // hands it to a visitor, signed out): this page, its note on the left drawn by editor-body and its slot on the
  // right by note-slot, each handed its part, read-only. Nothing is asked or written (no `live`, no call, no keys),
  // and nothing a visitor cannot use is drawn: no list of notes, no share, no versions. Fixed at mount.
  const visiting = untrack(() => given != null);
  const seen = $derived(visiting && given ? JSON.parse(given) : null);
  const handedWords = $derived(seen ? JSON.stringify({ title: seen.title, body: seen.body, files: seen.files ?? {} }) : null);
  const organization = activeOrg(b);
  // V2-42: `#/t/<uid>/<ID>-<slug>/edit` names the ticket by its uid — `get`
  // takes it and answers the ticket whatever its id is now; the surface is
  // then the ticket by the key it answered, as `#/edit/<id>` is.
  const byUid = live({ snapshot: "tickets.get", params: () => ({ id: uid }), key: "id", when: () => !visiting && uid != null && id == null && note == null });
  const resolved = $derived(uid != null && id == null && note == null ? (byUid.rows.find((r) => r.id && r.title != null)?.id ?? null) : null);
  const remember = (v) => { try { if (window.self === window.top) localStorage.setItem(LAST, v); } catch { /* a private window */ } };
  // NOTES-9: the recent are notes alone — a ticket a browser kept there before is left out.
  const readRecent = () => { try { const r = JSON.parse(localStorage.getItem(RECENT) || "[]"); return Array.isArray(r) ? r.filter((x) => x && typeof x.id === "string" && kindOf(x.kind) === "note") : []; } catch { return []; } };
  const notes = live({ snapshot: "notes.list", params: { limit: 200 }, changes: "notes.watch", changes_params: {}, key: "id", when: () => !visiting,
                      on: { created: "upsert:note", updated: "upsert:note", renamed: "upsert:note", deleted: "remove:id" } });
  const belongs = (row) => !organization.name || row.org === organization.name;
  const theirs = $derived(notes.rows.filter((r) => r.id && r.title != null && belongs(r)).slice().sort((a, b) => (b.created_at ?? 0) - (a.created_at ?? 0)));
  // What is on screen: the route's (a note, or a ticket). With none (`#/`) it is an empty note, not yet made, with
  // the list open beside it (owner, 2026-12-09, page discussion bdk5yypv, of Threads: "there should be no threads
  // page; the page should open to an empty thread and the side panel open (same for notes)"). It was the note last
  // opened in this browser before (NOTES-9); that note is now the first of the list's recent. Nothing is made by
  // opening it: the note is made by the first keystroke (`notes.create` with what was typed), and its address,
  // `#/note/<id>`, takes the place of `#/`.
  const route = $derived(note ? { kind: "note", id: note } : id ? { kind: "ticket", id } : resolved ? { kind: "ticket", id: resolved } : null);
  const cur = $derived(route);
  const blank = $derived(note == null && id == null && uid == null);
  const current = $derived(cur?.id ?? null);
  const isNote = $derived(cur?.kind === "note");
  const slot = live({ snapshot: "notes.slot", params: () => ({ id: current }), changes: "notes.watch",
    changes_params: () => ({ id: current }), key: "id", when: () => !!current && isNote && !visiting,
    on: { slot_changed: "upsert:slot", props_changed: "upsert:slot" } });
  const slotRow = $derived(visiting ? (seen?.slot ?? null) : (slot.rows.find(r => r.id === current) ?? null));
  const slotProps = $derived(slotRow?.props ?? {});
  const canvas = $derived(slotProps["menger.canvas"]);
  const nested = window.self !== window.top;
  // How many pages a reader may have loaded: the server holds a person to four sockets unless they are an
  // admin of `*`. Read here and handed to the section, so live-canvas itself calls nothing but notes.props.
  const me = live({ snapshot: "members.mine", key: "principal", when: () => !!canvas && !visiting });
  const seats = $derived(me.rows.some((r) => r.admin_everywhere) ? 24 : 3);
  // APP-131 (owner, 2026-12-04: "my name should be a commenter"): the reader's name as the server says it,
  // handed to both sections, which write it as `by` on what the reader pins, answers and resolves.
  const reader = $derived(me.rows.find((r) => typeof r.name === "string" && r.name)?.name ?? "");
  $effect(() => { if (route?.kind === "note" && !visiting) remember("note:" + route.id); });

  // A ticket on the surface: its kind for the bar (the editor holds the same get and watch).
  const ticket = live({ snapshot: "tickets.get", params: () => ({ id: current }), changes: "tickets.watch", key: "id", when: () => current != null && !isNote && !visiting,
                        on: { amended: "upsert:ticket", kind_changed: "upsert:ticket", updated: "upsert:ticket", deleted: "upsert:." } });
  const t = $derived(isNote ? null : ticket.rows.find((r) => r.id === current && r.title != null));
  // V2-42: `#/edit/<id>` becomes `#/t/<uid>/<ID>-<slug>/edit` in place (`#/` stays `#/`).
  $effect(() => { if (route && t?.uid) settle(t); });

  // ── the notes ────────────────────────────────────────────────────────────
  const titled = $derived(new Map(notes.rows.filter((r) => r.id && r.title != null).map((r) => [r.id, r.title])));
  let recent = $state(readRecent());
  const visibleRecent = $derived(recent.filter(r => !organization.name || theirs.some(n => n.id === r.id)));
  /** The note on the surface goes first in recent, by its title now (NOTES-9: a ticket is not kept there). */
  $effect(() => {
    const title = isNote ? titled.get(current) : null;
    if (nested || !cur || title == null) return;
    const row = { id: cur.id, title, kind: "note" };
    const next = [row, ...recent.filter((r) => r.id !== row.id)].slice(0, 12);
    if (JSON.stringify(next) === JSON.stringify(recent)) return;
    recent = next;
    try { localStorage.setItem(RECENT, JSON.stringify(next)); } catch { /* a private window */ }
  });
  let q = $state("");
  const found = live({ snapshot: "notes.search", params: () => ({ query: q.trim(), org: organization.name || null, limit: 20 }),
                       on: { search_hit: "upsert:." }, key: "id", when: () => !visiting && q.trim().length > 0, debounce_ms: 150 });
  // The search is live and reads the notes' words: the titles you read that hold every word show at
  // once, and `notes.search`'s hits (title and body, best first) replace them as it answers, each with
  // the passage it matched and the words found marked in it.
  const words = $derived(q.trim().toLowerCase().split(/\s+/).filter(Boolean));
  const quick = $derived(words.length ? theirs.filter((r) => words.every((w) => r.title.toLowerCase().includes(w))).slice(0, 20) : []);
  const served = $derived(q.trim() && found.status !== "pending" ? found.rows.filter((r) => r.id && r.title != null && belongs(r)) : []);
  const hits = $derived.by(() => {
    const seen = new Set(served.map((r) => r.id));
    return [...served.map((r) => ({ ...r, title: titled.get(r.id) ?? r.title })), ...quick.filter((r) => !seen.has(r.id))];
  });
  const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  /** A text cut where the query's words are, each part `{ s, hit }`. */
  const marked = (text, ws) => {
    if (!text || !ws.length) return [{ s: text ?? "", hit: false }];
    return text.split(new RegExp("(" + ws.map(esc).join("|") + ")", "gi")).map((s, i) => ({ s, hit: i % 2 === 1 })).filter((p) => p.s);
  };
  /** A snippet as one plain line: markdown's marks and runs of space out. */
  const plain = (s) => (s ?? "").replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[`*#>_~|]+/g, " ").replace(/\s+/g, " ").trim();
  let listBox = $state(null);
  function findKey(e) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      drawer = false;
      const toggle = e.currentTarget.closest("app-frame")?.querySelector('.side-link[href="#/"]');
      if (toggle) toggle.focus();
      else e.currentTarget.blur();
    }
    else if (e.key === "Enter" && hits.length) { e.preventDefault(); openHit(hits[0]); }
    else if (e.key === "ArrowDown") { const first = listBox?.querySelector("[data-hit]"); if (first) { e.preventDefault(); first.focus(); } }
  }
  function hitKey(e) {
    const go = e.key === "ArrowDown" ? e.currentTarget.nextElementSibling : e.key === "ArrowUp" ? e.currentTarget.previousElementSibling : null;
    if (go?.matches?.("[data-hit]")) { e.preventDefault(); go.focus(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); searchBox?.focus(); }
  }
  let drawer = $state(blank && !sheet);
  // APP-150: a page opened on the list does not slide it in; once it has been closed (or if the page opened
  // without it) every opening slides. No timer of its own (FRAME-25): the list leaves on its transition's end.
  let settled = $state(!drawer);
  let leaving = $state(false), wasOpen = drawer;
  // Before the DOM is updated, so the list's box is read as it was while open.
  $effect.pre(() => {
    const open = drawer;
    untrack(() => {
      const moves = typeof matchMedia === "function" && matchMedia("(max-width: 760px)").matches && !matchMedia("(prefers-reduced-motion: reduce)").matches;
      // Only a list that is drawn slides out (one never drawn has no transition to end).
      leaving = !open && wasOpen && moves && !!listBox?.getClientRects().length;
      if (!open) settled = true;
      wasOpen = open;
    });
  });
  const listLeft = (e) => { if (e.target === listBox && e.propertyName === "transform" && !drawer) leaving = false; };
  /** The list's back button (a phone's): the list goes, and the focus to what opens it again. */
  function closeList(e) {
    drawer = false;
    const toggle = e.currentTarget.closest("app-frame")?.querySelector('.side-link[href="#/"]') ?? e.currentTarget.closest(".editor-screen")?.querySelector("[data-action=notes]");
    toggle?.focus({ preventScroll: true });
  }
  // NOTES-4: at 760 px or less the note and its slot are two tabs, the note first.
  let tab = $state("note");
  $effect(() => {
    const target = current;
    tab = "note";
    if (!target || !isNote || sheet) return;
    try { if (sessionStorage.getItem("menger.session.work.open") === target) tab = "slot"; }
    catch { /* Storage is optional. */ }
    const openComment=()=>{if(new URLSearchParams(location.hash.split("?")[1]).has("comment")) tab="slot";};
    openComment();window.addEventListener("hashchange",openComment);
    const reveal = event => { if (event.detail?.note === target) tab = "slot"; };
    window.addEventListener("menger.open-work", reveal);
    return () => {window.removeEventListener("menger.open-work",reveal);window.removeEventListener("hashchange",openComment);};
  });
  // APP-125: a filled note opens on its slot, unless the reader left it on its text in this tab. Chosen once
  // a note, when its slot is first known; a fill that arrives later moves nobody.
  const fill = $derived(slotRow?.fill ?? null);
  const textOnly = $derived(slotProps["menger.noteLayout"] === "text");
  const slotKnown = $derived(visiting ? !!seen : (!!slotRow || ["error", "refused", "closed"].includes(slot.status)));
  const sides = () => { try { const v = JSON.parse(sessionStorage.getItem(SIDES) || "{}"); return v && typeof v === "object" && !Array.isArray(v) ? v : {}; } catch { return {}; } };
  let sideOf = $state(null);
  $effect(() => {
    const target = current;
    if (!target || !isNote || sheet || sideOf === target || !slotKnown) return;
    const opensOnSlot = !!fill && !canvas && !textOnly;
    untrack(() => {
      if (opensOnSlot && (nested || sides()[target] !== "note")) tab = "slot";
      sideOf = target;
    });
  });
  /** A reader's press: the side shown, and kept for this note while the tab lives. */
  function side(to) {
    tab = to;
    if (!current || !isNote || nested) return;
    try { const kept = sides(); if (to === "note") kept[current] = "note"; else delete kept[current]; sessionStorage.setItem(SIDES, JSON.stringify(kept)); }
    catch { /* Storage is optional. */ }
  }
  b.on("note.side", (d) => { if (d?.note === current && (d.side === "note" || d.side === "slot")) side(d.side); });
  const hm = (ms) => new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  let searchBox = $state(null);

  // NOTES-17: the divider between the note and its slot. The page sets its own columns inline, so a rule a
  // slot's component injects does not beat them; the share kept is a fraction, refitted to the 280 px stops
  // at every width; one column (under 760 px) draws no divider and takes no share.
  let split = $state(splitOf((() => { try { return localStorage.getItem(SPLIT); } catch { return null; } })()));
  let pageBox = $state(null);
  const pageW = $derived(pageBox?.width ?? 0);
  const narrowQuery = typeof matchMedia === "function" ? matchMedia("(max-width: 760px)") : null;
  let narrow = $state(narrowQuery?.matches ?? false);
  $effect(() => {
    if (!narrowQuery) return;
    const on = (e) => (narrow = e.matches);
    narrowQuery.addEventListener("change", on);
    return () => narrowQuery.removeEventListener("change", on);
  });
  let dragW = $state(null);
  const sideBySide = $derived(!!(current && isNote) && !narrow);
  // APP-125: on a phone a filled slot is the whole page, and the tabs are gone.
  const whole = $derived(narrow && !!(current && isNote) && !!fill && !canvas && !textOnly);
  // APP-149: a visitor with nothing to draw in the slot (none filled, or one the public address does not carry,
  // as a canvas of live pages) is shown no slot at all: the author's empty slot is the author's instructions.
  // The note takes the page as a text-only note does.
  const alone = $derived(visiting && !fill);
  const showing = $derived(textOnly || alone ? "note" : tab);
  const fit = (w) => (pageW < 2 * SPLIT_MIN ? pageW / 2 : Math.min(pageW - SPLIT_MIN, Math.max(SPLIT_MIN, w)));
  const noteW = $derived(dragW ?? fit((split ?? SPLIT_DEFAULT) * pageW));
  const cols = $derived(!sideBySide ? undefined
    : canvas && pageW > 0 ? Math.round(noteW * devicePixelRatio) / devicePixelRatio + "px minmax(0, 1fr)"
    : split == null && dragW == null ? "minmax(0, 42fr) minmax(0, 58fr)"
    : pageW > 0 ? `${noteW}px minmax(0, 1fr)` : `minmax(0, ${split}fr) minmax(0, ${1 - split}fr)`);
  // A component in the slot is laid out at its new width by the layout itself (a ResizeObserver hears it, a
  // sandboxed frame's window gets its own `resize`); one that listens on the window hears a `resize` too, once
  // the columns have moved — Svelte's tick(), one for every move of the same flush (no timer kept by hand: FRAME-25).
  let telling = false;
  const tell = () => { if (telling) return; telling = true; tick().then(() => { telling = false; window.dispatchEvent(new Event("resize")); }); };
  function keep(w) {
    if (pageW <= 0) return;
    split = fit(w) / pageW;
    try { localStorage.setItem(SPLIT, String(Math.round(split * 10000) / 10000)); } catch { /* a private window */ }
    tell();
  }
  function reset() {
    dragW = null;
    split = null;
    try { localStorage.removeItem(SPLIT); } catch { /* a private window */ }
    tell();
  }
  function grab(ev) {
    if (ev.button !== 0 || pageW <= 0) return;
    const el = ev.currentTarget, x0 = ev.clientX, w0 = noteW;
    let moved = false, done = false;
    el.setPointerCapture(ev.pointerId);
    ev.preventDefault();
    const move = (e) => { if (e.clientX !== x0) moved = true; if (moved) { dragW = fit(w0 + e.clientX - x0); tell(); } };
    const end = () => {
      if (done) return;
      done = true;
      for (const [t, f] of [["pointermove", move], ["pointerup", end], ["pointercancel", end], ["lostpointercapture", end]]) el.removeEventListener(t, f);
      if (moved && dragW != null) keep(dragW);
      dragW = null;
    };
    el.addEventListener("pointermove", move);
    for (const t of ["pointerup", "pointercancel", "lostpointercapture"]) el.addEventListener(t, end);
  }
  function nudge(e) {
    if (e.key === "Enter") { e.preventDefault(); reset(); return; }
    const step = e.shiftKey ? 64 : 16;
    const to = { ArrowLeft: noteW - step, ArrowRight: noteW + step, Home: 0, End: pageW }[e.key];
    if (to == null) return;
    e.preventDefault();
    keep(to);
  }
  const pct = (w) => (pageW > 0 ? Math.round((w / pageW) * 100) : 0);
  // The list opens notes alone (NOTES-9).
  // NOTES-28: a hit in a note's words opens at them (`?find=`): on its page, if the note has pages.
  const open = (to) => {
    const where = "#/note/" + to.id + (to.find ? "?find=" + encodeURIComponent(to.find) : "");
    drawer = false; q = "";
    if (to.id !== current || !isNote || to.find) b.navigate(where);
  };
  const openHit = (r) => open({ kind: "note", id: r.id, find: plain(r.snippet) ? q.trim() : null });

  let making = $state(false);
  let refused = $state("");
  // ── the empty note at `#/` ───────────────────────────────────────────────
  let blankTitle = $state(""), blankText = $state(""), wanted = $state(false), focusBlank = $state(false), handoff = $state(null);
  let blankTitleEl = $state(null), blankBodyEl = $state(null);
  // Arriving on it opens the list; leaving it lets go of what it held.
  $effect(() => { const on = blank; untrack(() => { if (on) { if (!sheet && !(focusBlank && innerWidth < 1024)) drawer = true; } else { blankTitle = ""; blankText = ""; wanted = false; } }); });
  $effect(() => { if (focusBlank && blankBodyEl) untrack(() => { focusBlank = false; blankBodyEl.focus(); }); });
  function begin() { if (blankTitle.trim() || blankText.trim()) wanted = true; }
  $effect(() => { if (wanted && blank && !making && organization.name !== undefined) untrack(make); });
  const titleOf = () => blankTitle.trim().replace(/\s+/g, " ") || "Untitled";
  /** The first keystroke makes the note with what is written; what is typed while it is made is saved after it. */
  async function make() {
    making = true;
    refused = "";
    let title = titleOf(), body = blankText;
    const r = await b.call("notes.create", { title, body, org: organization.name || null });
    const made = r.events?.find((e) => e.type === "created")?.note;
    if (!r.ok || !made) {
      making = false; wanted = false;
      refused = String(r.message ?? r.events?.[0]?.message ?? "refused").replace(/^Invalid params: /, "");
      return;
    }
    // Nobody else has the new note yet: each body is saved whole, against what it holds now (no base).
    while (blankText !== body || titleOf() !== title) {
      if (blankText !== body) { body = blankText; await b.call("notes.save", { id: made.id, body }); }
      if (titleOf() !== title) { title = titleOf(); await b.call("notes.rename", { id: made.id, title }); }
    }
    const focus = document.activeElement;
    handoff = { id: made.id, where: focus === blankTitleEl ? "title" : focus === blankBodyEl ? "body" : null, at: blankBodyEl?.selectionStart ?? body.length };
    if (handoff.where) holdKeys();
    remember("note:" + made.id);
    making = false; wanted = false;
    // location.replace, not a new entry: the router and the top hear the hashchange, and Back leaves the note.
    location.replace("#/note/" + encodeURIComponent(made.id));
  }
  /** The caret goes on where it was, in the note's own editor once it is drawn. */
  // What is typed while the empty note gives way to the note's editor (no field has the focus for that moment) is
  // held, and written where the caret goes on.
  let held = "", holding = null;
  function holdKeys() {
    held = "";
    holding = (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
      if (e.key.length === 1) held += e.key;
      else if (e.key === "Enter") held += "\n";
      else if (e.key === "Backspace") held = held.slice(0, -1);
      else return;
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener("keydown", holding, true);
  }
  function letGo() { if (holding) window.removeEventListener("keydown", holding, true); holding = null; const text = held; held = ""; return text; }
  function carry(h) {
    if (!h.where) return;
    const placed = () => {
      const root = document.querySelector(`[data-surface=editor-body][data-ticket="${CSS.escape(h.id)}"]`);
      if (h.where === "title") {
        const t = root?.querySelector('[aria-label="the title"]');
        if (!t) return false;
        t.focus(); const s = window.getSelection(); s?.selectAllChildren(t); s?.collapseToEnd();
        const text = letGo().replace(/\s+/g, " ");
        if (text) document.execCommand("insertText", false, text);
        return true;
      }
      const v = root?.querySelector("[data-field=body]")?.editorView;
      if (!v) return false;
      const at = Math.min(h.at, v.state.doc.length), text = letGo();
      v.focus();
      v.dispatch(text ? { changes: { from: at, insert: text }, selection: { anchor: at + text.length } } : { selection: { anchor: at } });
      return true;
    };
    if (placed()) return;
    // Not drawn yet: tried again as the page draws, a few hundred changes at most.
    let left = 400;
    const watch = new MutationObserver(() => { if (placed()) watch.disconnect(); else if (--left <= 0) { watch.disconnect(); letGo(); } });
    watch.observe(document.body, { childList: true, subtree: true });
  }
  /** `+ new note` and `n`: the empty note — made only once something is written in it. */
  function create() {
    if (typeof innerWidth === "number" && innerWidth < 1024) drawer = false;
    focusBlank = true;
    if (!blank) b.navigate("#/");
  }
  // UI-20: what is on the surface is drawn — nothing to open (the welcome), or the editor said
  // `editor.drawn` for it — said as `editor.ready { id }`, sticky, for the page's loading tile (page-editor).
  let drawnId = $state(undefined);
  // The sidebar's Notes, pressed on a note, opens and closes the list.
  b.on("notes.list", () => (drawer = !drawer));
  b.on("editor.drawn", (d) => (drawnId = d?.id), { last: true });
  $effect(() => {
    const h = handoff;
    if (h && drawnId === h.id && current === h.id) untrack(() => { handoff = null; tick().then(() => carry(h)); });
    else if (h && current && current !== h.id) untrack(() => { handoff = null; letGo(); }); // gone elsewhere first
  });
  $effect(() => () => letGo());
  let readySaid = undefined;
  $effect(() => {
    const c = current;
    // APP-125: on a phone a note's side is chosen before the tile lifts.
    const sided = c == null || !isNote || !narrow || !!sheet || sideOf === c;
    if ((c == null || drawnId === c) && sided && readySaid !== c) { readySaid = c; untrack(() => b.emit("editor.ready", { id: c }, { sticky: true })); }
  });
  if (!visiting) b.keys({
    // Escape closes the notes drawer and goes nowhere (owner, 2026-12-06: "need to remove the esc taking us
    // back to the tickets page").
    escape: { to: () => { if (drawer) drawer = false; }, label: "close the notes" },
    n: { to: create, label: "a new note" },
    "/": { to: () => { drawer = true; searchBox?.focus(); }, only: true, label: "find a note" },
  });
</script>

<div class="editor-screen" data-surface="editor-screen" data-ticket={current ?? undefined} data-kind={blank ? "note" : cur?.kind} data-blank={blank ? "" : undefined} data-drawer={drawer ? "open" : undefined} data-settled={settled ? "" : undefined} data-leaving={leaving ? "" : undefined} data-visiting={visiting ? "" : undefined}>
  {#if refused}<p class="refused" data-refused role="alert">{refused}</p>{/if}
  {#if !(current && isNote) && !blank}
  <div class="bar">
    <button type="button" class="btn notes" data-action="notes" aria-expanded={drawer} onclick={() => (drawer = !drawer)}>notes</button>
    {#if current && isNote}
      <span class="kind" data-field="kind"><i class="kmark" data-kind="note" aria-hidden="true"></i>note</span>
      <span class="id" data-field="current">{current}</span>
    {:else if current}
      <a class="id" href={ticketHref(t ?? { id: current })} data-field="current">{current}</a>
      {#if t}<span class="kind" data-field="kind"><i class="kmark" data-kind={t.kind} aria-hidden="true"></i>{t.kind}</span>{/if}
    {:else}
      <span class="none" data-empty>nothing open yet</span>
    {/if}
    <span class="right">
      <a class="board" href="#/board" data-action="board">board</a>
    </span>
  </div>
  {/if}
  <div class="main">
    {#if !visiting}
    <nav class="list" data-field="notes" aria-label="notes" bind:this={listBox} ontransitionend={listLeft} ontransitioncancel={listLeft}>
      <div class="list-top"><button type="button" class="back" data-action="close-notes" aria-label="close the notes" onclick={closeList}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m14.5 6-6 6 6 6"/></svg></button><span class="list-name">Notes</span></div>
      <button type="button" class="btn primary new" data-action="new" disabled={making || sheet === "loading"} onclick={create}>+ new note <kbd>n</kbd></button>
      <input class="find" data-field="find" type="search" placeholder="search titles and text…" aria-label="find a note" autocomplete="off" spellcheck="false" bind:value={q} bind:this={searchBox} onkeydown={findKey}/>
      {#if q.trim()}
        <p class="head">found{#if hits.length} · {hits.length}{/if}{#if found.status === "pending"}<span class="finding" data-finding> · searching the text…</span>{/if}</p>
        {#each hits as r (r.id)}
          <button type="button" class="note hit" data-note={r.id} data-hit data-current={r.id === current ? "" : undefined} onclick={() => openHit(r)} onkeydown={hitKey}>
            <span class="title">{#each marked(r.title, words) as p}{#if p.hit}<mark>{p.s}</mark>{:else}{p.s}{/if}{/each}</span>
            {#if plain(r.snippet)}<span class="snip" data-field="snippet">{#each marked(plain(r.snippet), words) as p}{#if p.hit}<mark>{p.s}</mark>{:else}{p.s}{/if}{/each}</span>{/if}
            <Pins/>
          </button>
        {:else}
          <p class="none">{found.status === "pending" ? "finding…" : "nothing found"}</p>
        {/each}
      {:else}
        {#if visibleRecent.length}
          <p class="head">recent</p>
          {#each visibleRecent as r (r.id)}
            <button type="button" class="note" data-note={r.id} data-recent data-current={r.id === current && isNote ? "" : undefined} onclick={() => open({ kind: "note", id: r.id })}>{r.title}<Pins/></button>
          {/each}
        {/if}
        <p class="head">notes</p>
        {#each theirs as r (r.id)}
          <button type="button" class="note" data-note={r.id} data-current={r.id === current ? "" : undefined} onclick={() => open({ kind: "note", id: r.id })}>{r.title}<Pins/></button>
        {:else}
          <p class="none">{notes.status === "pending" ? "…" : "none yet"}</p>
        {/each}
      {/if}
    </nav>
    <button type="button" class="scrim" aria-label="close the notes" tabindex="-1" onclick={() => (drawer = false)}></button>
    {/if}
    <div class="page" data-two={current && isNote ? "" : undefined} data-tab={current && isNote ? showing : undefined} data-whole={whole ? "" : undefined} data-alone={alone ? "" : undefined} data-dragging={dragW != null ? "" : undefined} style:grid-template-columns={cols} bind:contentRect={pageBox}>
      {#if current && isNote}
        {#if whole}
          {#if showing === "note"}
            <button type="button" class="to-slot" data-action="to-slot" aria-label={visiting ? `${fill.component}: show it` : `${fill.component}, v${fill.n} of ${slotRow.fills?.length ?? fill.n}, built ${hm(fill.at)} by ${fill.by}: show it`} onclick={() => side("slot")}>
              <span class="ts-name" data-field="component">{fill.component}</span>
              <!-- A visitor is told no version, time or hand: the public address names none. -->
              {#if !visiting}<span class="ts-meta" data-field="which">v{fill.n} of {slotRow.fills?.length ?? fill.n} · {hm(fill.at)} · {fill.by}</span>{:else}<span class="ts-meta"></span>{/if}
              <span class="ts-go" aria-hidden="true">›</span>
            </button>
          {/if}
        {:else if !alone}
        <div class="tabs" role="tablist" aria-label="the note and its slot">
          <button type="button" role="tab" class="tab" data-tab="note" aria-selected={showing === "note"} onclick={() => (tab = "note")}>note</button>
          <button type="button" role="tab" class="tab" data-tab="slot" aria-selected={showing === "slot"} onclick={() => (tab = "slot")}>{canvas ? "Live pages" : "slot"}</button>
        </div>
        {/if}
        <div class="col note-col" data-col="note">
          <div class="sheet" data-field={visiting ? "words" : undefined}>
            {#if sheet == null && !visiting}<div class="note-share">{#key current}<ShareControl note={current}/>{/key}</div>{/if}
            {#key `${cur.kind}:${current}`}{#if visiting}<Editor id={current} kind="note" given={handedWords}/>{:else}<Editor id={current} kind={cur.kind} {sheet}/>{/if}{/key}</div>
        </div>
        {#if !alone}
        <div class="col slot-col" data-col="slot" data-canvas={canvas ? "" : undefined}>
          {#key current}
            {#if visiting}<NoteSlot note={current} whole={whole ? "phone" : ""} given={JSON.stringify(slotRow ?? { id: current, fills: [], props: {} })}/>
            {:else if canvas && nested}<p class="canvas-message">Pages are not drawn inside a page.</p>
            {:else if canvas}<div data-slot="live-canvas" data-note={current} data-seats={seats} data-reader={reader} data-config={JSON.stringify(Object.fromEntries(Object.entries(slotProps).filter(([key]) => key === "menger.canvas" || key.startsWith("menger.canvas.frame."))))}></div>
            {:else}<NoteSlot note={current} whole={whole ? "phone" : ""}/>{/if}
          {/key}
        </div>
        {/if}
        {#if canvas && !nested && !visiting}
          {#key current}<div data-slot="note-marker" data-note={current} data-reader={reader} data-props={JSON.stringify(slotProps)}></div>{/key}
        {/if}
        {#if sideBySide && pageW > 0 && !alone}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
          <div class="divider" data-field="divider" role="separator" aria-orientation="vertical" aria-label="the note and its slot: drag, or the arrow keys, to share the width; enter or a double-click puts it back"
               tabindex="0" aria-valuemin={pct(fit(0))} aria-valuemax={pct(fit(pageW))} aria-valuenow={pct(noteW)} aria-valuetext={`the note ${pct(noteW)}%, its slot ${100 - pct(noteW)}%`}
               data-dragging={dragW != null ? "" : undefined} style:left="{noteW - 5}px"
               onpointerdown={grab} ondblclick={reset} onkeydown={nudge}></div>
        {/if}
      {:else if current}
        <div class="sheet">
          {#key `${cur.kind}:${current}`}<Editor id={current} kind={cur.kind} {sheet}/>{/key}
          {#key current}<Questions id={current}/>{/key}
        </div>
      {:else if blank}
        <div class="sheet blank" data-blank-note>
          <input class="blank-title" data-field="blank-title" aria-label="the title" placeholder="Untitled" autocomplete="off" spellcheck="false"
                 bind:value={blankTitle} bind:this={blankTitleEl} oninput={begin} onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); blankBodyEl?.focus(); } }}/>
          <textarea class="blank-body" data-field="blank-body" aria-label="the body" placeholder="Write here — # a heading, - a list, **bold**; it saves as you type"
                    bind:value={blankText} bind:this={blankBodyEl} oninput={begin}></textarea>
          <p class="blank-state" data-field="state" aria-live="polite">{making ? "saving…" : "a new note: made when you write in it"}</p>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .editor-screen { display: flex; flex-direction: column; flex: 1; min-height: 0; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .bar { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; flex: none; min-height: 56px; padding: 6px 20px 6px 24px; font-size: 13px; color: var(--muted); background: var(--bg); }
  .id { color: var(--accent); text-decoration: none; }
  .id:hover, .id:global([data-sheet~=hover]) { text-decoration: underline; }
  .id:focus-visible, .id:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; border-radius: var(--radius-sm); }
  .kind { display: inline-flex; gap: 5px; align-items: center; }
  .kmark { display: inline-block; width: 8px; height: 8px; flex: none; background: var(--kind-build); border-radius: 50%; }
  .kmark[data-kind="scope"] { background: var(--kind-scope); border-radius: var(--radius-xs); transform: rotate(45deg) scale(.85); }
  .kmark[data-kind="gap"] { background: var(--kind-gap); border-radius: 0; clip-path: polygon(50% 0, 100% 100%, 0 100%); }
  .kmark[data-kind="spike"] { background: none; border: 2px solid var(--kind-spike); }
  .kmark[data-kind="execution"] { background: var(--kind-execution); border-radius: var(--radius-xs); }
  .kmark[data-kind="note"] { width: 7px; height: 9px; background: none; border: var(--border) solid var(--kind-doc); border-radius: var(--radius-xs); }
  .right { margin-left: auto; display: flex; gap: 10px; align-items: center; }
  .board { display: inline-flex; gap: 5px; align-items: center; color: var(--muted); text-decoration: none; }
  .board:hover, .board:global([data-sheet~=hover]) { color: var(--ink); }
  .board:focus-visible, .board:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; border-radius: var(--radius-sm); }
  .btn { display: inline-flex; gap: 5px; align-items: center; padding: 1px 10px; font-size: 13px; line-height: 20px; white-space: nowrap; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; transition: background-color var(--motion-fast) var(--ease); }
  .btn:hover, .btn:global([data-sheet~=hover]) { background: var(--hover); border-color: var(--muted); }
  .btn:focus-visible, .btn:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .btn:disabled, .btn:global([data-sheet~=disabled]) { color: var(--disabled); background: var(--card); border-color: var(--line); cursor: not-allowed; }
  .btn.primary { color: var(--bg); background: var(--accent); border-color: var(--accent); }
  .btn.primary:disabled, .btn.primary:global([data-sheet~=disabled]) { color: var(--disabled); background: var(--card); border-color: var(--line); }
  .notes { display: none; }
  .refused { flex-basis: 100%; margin: 0; color: var(--warn); }
  .note-share { display: flex; justify-content: flex-end; height: 0; position: relative; top: -6px; z-index: 3; }
  .main { position: relative; flex: 1; min-height: 0; display: grid; grid-template-columns: 232px minmax(0, 1fr); }
  .list { display: flex; flex-direction: column; gap: 2px; min-height: 0; overflow: auto; padding: 12px 10px 24px; background: var(--panel); border-right: var(--border) solid var(--line); }
  .new { justify-content: center; margin-bottom: 8px; }
  .find { margin-bottom: 6px; padding: 4px 8px; font: inherit; font-size: 13px; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .find:focus-visible, .find:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 0; }
  .head { margin: 10px 4px 2px; font-size: 13px; letter-spacing: .06em; text-transform: uppercase; color: var(--muted); }
  .note { display: block; width: 100%; padding: 4px 6px; overflow: hidden; font: inherit; font-size: 13px; line-height: 1.35; text-align: left; text-overflow: ellipsis; white-space: nowrap; color: var(--ink); background: none; border: 0; border-radius: var(--radius-sm); cursor: pointer; }
  .note { position: relative; }
  .note > :global([data-comment-pins]) { right: 1px; }
  .note:has(> :global([data-comment-pins] > a)) { padding-right: 28px; }
  .note:hover, .note:global([data-sheet~=hover]) { background: var(--hover); }
  .note:focus-visible, .note:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .note[data-current], .note:global([data-sheet~=selected]) { background: var(--row-sel); }
  /* The list scrolls; its rows keep their height (a shrunk row clipped its title to a sliver). */
  .list > * { flex: none; }
  .note.hit { display: flex; flex-direction: column; gap: 3px; white-space: normal; }
  .hit .title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hit .snip { display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; font-size: 13px; line-height: 1.4; color: var(--muted); overflow-wrap: anywhere; }
  .hit mark { color: inherit; background: none; font-weight: 600; text-decoration: underline; text-decoration-color: var(--accent); text-decoration-thickness: 2px; text-underline-offset: 2px; }
  .hit .title mark { color: var(--accent); text-decoration: none; }
  .finding { text-transform: none; letter-spacing: 0; }
  .scrim { display: none; }
  .page { min-width: 0; min-height: 0; overflow: auto; }
  .sheet { max-width: 760px; margin: 0 auto; padding: 24px 28px 64px; }
  .none { margin: 2px 6px; font-size: 13px; color: var(--muted); }
  kbd { display: inline-block; min-width: 16px; padding: 0 4px; font-family: var(--font-text); font-size: 13px; line-height: 15px; text-align: center; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-bottom-width: 2px; border-radius: var(--radius-sm); }
  @media (max-width: 1023px) {
    .notes { display: inline-flex; }
    .main { grid-template-columns: minmax(0, 1fr); }
    .list { position: absolute; z-index: 4; top: 0; bottom: 0; left: 0; width: min(280px, 82vw); transform: translateX(-100%); transition: transform var(--motion-fast) var(--ease); box-shadow: 0 6px 18px var(--shadow); padding-bottom: calc(24px + env(safe-area-inset-bottom)); }
    .editor-screen[data-drawer=open] .list { transform: none; }
    .editor-screen[data-drawer=open] .scrim { display: block; position: absolute; inset: 0; z-index: 3; padding: 0; background: var(--shadow); border: 0; }
    .sheet { padding: 16px 16px calc(48px + env(safe-area-inset-bottom)); }
    .board kbd { display: none; }
  }
  /* EDITOR-12: on a phone the drawer's titles wrap (two lines) rather than run past its edge. */
  @media (max-width: 640px) {
    .note { display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; white-space: normal; overflow-wrap: anywhere; }
    .bar { padding: 4px 12px; }
    .sheet { padding-left: 12px; padding-right: 12px; }
  }
  /* NOTES-4: a note's page — the note on --panel, its slot on --bg, each scrolling alone; the list a drawer at every width. */
  .editor-screen[data-kind=note] .notes { display: inline-flex; }
  .editor-screen[data-kind=note] .main { grid-template-columns: minmax(0, 1fr); }
  .editor-screen[data-kind=note] .list { position: absolute; z-index: 4; top: 0; bottom: 0; left: 0; width: min(280px, 82vw); transform: translateX(-100%); transition: transform var(--m-panel) var(--e-enter); box-shadow: none; border-right: var(--border) solid var(--line); }
  .editor-screen[data-kind=note][data-drawer=open] .list { transform: none; }
  .editor-screen[data-kind=note][data-drawer=open] .scrim { display: block; position: absolute; inset: 0; z-index: 3; padding: 0; background: transparent; border: 0; }
  /* Wide enough for both, the open list is a column beside the note, not over it: the note it covered is written in. */
  @media (min-width: 1024px) {
    .editor-screen[data-kind=note][data-drawer=open] .main { grid-template-columns: 232px minmax(0, 1fr); }
    .editor-screen[data-kind=note][data-drawer=open] .list { position: static; width: auto; transform: none; transition: none; }
    .editor-screen[data-kind=note][data-drawer=open] .scrim { display: none; }
  }
  /* The empty note at `#/`: a note's page, its title and its text, written in before it is made. */
  .sheet.blank { display: flex; flex-direction: column; gap: 10px; box-sizing: border-box; min-height: 100%; max-width: 760px; margin: 0; padding: 34px 40px 90px clamp(20px, 5vw, 92px); font-size: 17px; line-height: 1.6; }
  /* As the note's editor draws a title and its text (editor-body), so the page does not jump when it is made. */
  .blank-title { box-sizing: border-box; width: 100%; margin: 28px 0 8px; padding: 0; font-family: var(--font-display); font-size: clamp(32px, 3.4vw, 52px); line-height: 1.04; font-stretch: var(--title-stretch); font-weight: var(--title-weight); letter-spacing: var(--title-track); color: var(--ink); background: none; border: 0; outline: 0; }
  .blank-body { box-sizing: border-box; flex: 1; width: 100%; min-height: 50vh; padding: 0; font-family: var(--font-text); font-size: var(--text-size); line-height: 1.6; color: var(--ink); background: none; border: 0; outline: 0; resize: none; }
  .blank-title::placeholder, .blank-body::placeholder { color: var(--muted); }
  .blank-title:focus-visible, .blank-body:focus-visible, :is(.blank-title, .blank-body):global([data-sheet~=focus]) { box-shadow: inset 2px 0 var(--focus); }
  .blank-state { margin: 0; font-size: 13px; color: var(--muted); }
  @media (max-width: 760px) { .sheet.blank { padding: 18px 16px calc(48px + env(safe-area-inset-bottom)); } .blank-title { margin-top: 8px; } .blank-body { font-size: 16px; } }
  .page[data-two] { display: grid; grid-template-columns: minmax(0, 42fr) minmax(0, 58fr); overflow: hidden; }
  .page[data-two] .col { min-width: 0; min-height: 0; overflow: auto; }
  .note-col { container: note-col / size; /* NOTES-11: its height too, a third of which caps a note's picture (editor-body) */ background: var(--bg); }
  .page[data-two] .slot-col[data-canvas] { overflow: hidden; padding: 0; }
  .slot-col > :global([data-slot=live-canvas]), .slot-col :global(live-canvas) { display: block; height: 100%; }
  /* The marker lies over the whole page and takes no row of it: its ink over both columns, its tools floating over the desk. */
  .page:has(> :global([data-slot=note-marker])) { isolation:isolate; }
  .page > :global([data-slot=note-marker]) { position:absolute; inset:0; pointer-events:none; }
  .page:has(:global([data-ink-layer][data-active=true])) .divider { pointer-events:none; }
  /* Above the ink only: a note with no marker keeps its column under the drawer and its scrim. */
  .page:has(> :global([data-slot=note-marker])) .note-col:has(:global([data-action=share][aria-expanded=true])),
  .page:has(> :global([data-slot=note-marker])) .note-col:has(:global(.ask)) { position:relative; z-index:4; }
  .canvas-message { margin: 24px; color: var(--muted); }
  .slot-col { background: var(--bg); padding: 22px 20px 22px 8px; }
  .slot-col:has(:global([data-field=slot][data-app])) { padding: 0; }
  /* NOTES-11: the slot's mark a column the column's height at least, so the slot's card can take the height left. */
  .slot-col > :global([data-slot=note-slot]) { display: flex; flex-direction: column; min-height: 100%; }
  .slot-col > :global([data-slot=note-slot] > note-slot) { display: flex; flex: 1; flex-direction: column; }
  .page[data-two] .sheet { max-width: 760px; margin: 0; padding: 34px 40px 90px clamp(20px, 5vw, 92px); font-size: 17px; line-height: 1.6; }
  /* NOTES-17: the divider — 9 px to grab, centred on the note's hairline; the line stronger under the pointer and while dragged. */
  .page[data-two] { position: relative; }
  .page[data-dragging] { cursor: col-resize; user-select: none; -webkit-user-select: none; }
  .divider { position: absolute; top: 0; bottom: 0; z-index: 2; width: 9px; cursor: col-resize; touch-action: none; outline: 0; }
  .divider::before { content: ""; position: absolute; top: 0; bottom: 0; left: 4px; width: 1px; background: transparent; transition: background-color var(--motion-fast) var(--ease); }
  .divider:hover::before, .divider:global([data-sheet~=hover])::before { background: var(--muted); }
  .divider[data-dragging]::before { background: var(--accent); }
  .divider:focus-visible::before, .divider:global([data-sheet~=focus])::before { left: 3px; width: 3px; background: var(--focus); }
  /* A text-only note spans both tracks, including a reader's saved split.
     Keep the slot mounted so clearing the note's layout prop restores it live. */
  .page[data-two]:has(> .slot-col :global([data-field=slot][data-text-only])) > .note-col, .page[data-two][data-alone] > .note-col {
    display: block;
    grid-area: 1 / 1 / -1 / -1;
    border-inline-end: 0;
  }
  .page[data-two]:has(> .slot-col :global([data-field=slot][data-text-only])) > :is(.tabs, .slot-col, .divider) {
    display: none;
  }
  .tabs, .to-slot { display: none; }
  @media (max-width: 760px) {
    .page[data-two] { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); }
    /* APP-125: a filled slot is the page, from its top to the app's bar; over the text, one row names it and goes back. */
    .page[data-two][data-whole][data-tab=slot] { grid-template-rows: minmax(0, 1fr); }
    .to-slot { display: flex; gap: 10px; align-items: center; box-sizing: border-box; width: 100%; min-height: 44px; padding: env(safe-area-inset-top, 0px) 12px 0 14px; font: inherit; font-family: var(--mono); font-size: 13px; text-align: left; color: var(--muted); background: var(--panel); border: 0; border-bottom: var(--border) solid var(--line); border-radius: 0; cursor: pointer; }
    .to-slot:hover, .to-slot:global([data-sheet~=hover]) { background: var(--hover); }
    .to-slot:focus-visible, .to-slot:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
    .ts-name { flex: none; max-width: 50%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--ink); }
    .ts-meta { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .ts-go { flex: none; font-size: 16px; line-height: 1; color: var(--ink); }
    .tabs { display: flex; gap: 0; margin: 8px 12px; padding: 2px; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); }
    .page:has(.slot-col[data-canvas]) .tab { min-height:44px; }
    .page:has(.slot-col[data-canvas]) .tab[aria-selected=true] { box-shadow:inset 0 -2px var(--ink); font-weight:var(--weight-strong); }
    .page[data-two] > :global([data-slot=note-marker]) { grid-area:2 / 1; }
    .page[data-tab=note] > :global([data-slot=note-marker]) { display:none; }
    .tab { flex: 1; padding: 3px 0; font: inherit; font-family: var(--mono); font-size: 13px; color: var(--muted); background: none; border: 0; border-radius: var(--radius-sm); cursor: pointer; }
    .tab[aria-selected=true] { color: var(--ink); background: var(--bg); }
    .tab:focus-visible, .tab:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
    .page[data-tab=note] .slot-col, .page[data-tab=slot] .note-col { display: none; }
    .note-col { border-right: 0; }
    .divider { display: none; }
  }
  /* APP-150: on a phone the list is the whole page, in from the right edge and back out to it; no scrim, nothing of
     the note beside it. Closed it is out of the layout (display none; held in it by `data-leaving` while it slides out);
     it slides in from where @starting-style puts it. */
  .list-top { display: none; }
  @media (max-width: 760px) {
    .editor-screen .list, .editor-screen[data-kind=note] .list { left: 0; right: 0; width: auto; border-right: 0; box-shadow: none; transition: transform var(--m-panel) var(--e-enter); }
    .editor-screen:not([data-drawer=open]) .list { transform: translateX(100%); transition: transform var(--m-panel) var(--e-leave); }
    .editor-screen:not([data-drawer=open]):not([data-leaving]) .list { display: none; }
    @starting-style { .editor-screen[data-settled][data-drawer=open] .list { transform: translateX(100%); } }
    .editor-screen[data-drawer=open] .scrim, .editor-screen[data-kind=note][data-drawer=open] .scrim { display: none; }
    /* While it slides it stands past the right edge: the list's frame clips it then (open or leaving), so the page
       never scrolls to it; closed, the note's frame is as it was. */
    .editor-screen:is([data-drawer=open], [data-leaving]) .main { overflow-x: clip; }
    .list-top { display: flex; align-items: center; gap: 4px; margin: -8px 0 6px -6px; }
    .back { display: inline-flex; align-items: center; justify-content: center; flex: none; width: 44px; height: 44px; padding: 0; color: var(--ink); background: transparent; border: 0; border-radius: var(--radius-sm); cursor: pointer; }
    .back:hover, .back:global([data-sheet~=hover]) { background: var(--hover); }
    .back:focus-visible, .back:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
    .back svg { width: 22px; height: 22px; fill: none; stroke: currentColor; stroke-width: 1.6; }
    .list-name { font-family: var(--font-display); font-size: 18px; font-weight: var(--weight-strong); color: var(--ink); }
    .new, .find { min-height: 44px; }
    .find { font-size: 16px; }
  }
  @media (prefers-reduced-motion: reduce) {
    .btn, .list, .divider::before { transition: none; }
    .editor-screen .list, .editor-screen[data-kind=note] .list, .editor-screen:not([data-drawer=open]) .list { transition: none; }
  }
</style>

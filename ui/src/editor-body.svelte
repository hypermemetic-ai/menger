<!-- EDITOR-8: the rendering is the editor — one surface, Obsidian's live
     preview. The ticket is drawn by ticket-view (a sibling, inlined), and its
     body's element holds a CodeMirror 6 editor whose document is the body
     byte for byte: every block the caret is not in is replaced by a widget
     that is ticket-view itself mounted on that block (its `blocks()` split and
     its one `{@html markdown(…)}`, the host's markdown through the engine's sanitizer, the house's marks as
     cards), so a block away from the caret is drawn exactly as `#/ticket/:id`
     draws it; the caret's block shows its markdown, formed in place (headings,
     emphasis, links, lists, fences; a mark hidden off the caret's line). A
     click on a drawn block puts the caret where it was clicked, in the source.
     Unfocused, every block is drawn. The title is ticket-view's, editable in
     place. Live on the page's `get` spec (the one ticket-head reads: one get,
     one watch, shared). Writes: 600 ms after the last key, or when the focus
     leaves, one `tickets.amend { id, body }`, the body whole; the title the
     same way, `{ id, title }`. The line under the canvas says saving · saved
     HH:MM · the service's refusal (`[data-refused]`) · whose hand an outside
     amend was. An outside amend (one that is not the body this editor last
     sent): with the draft clean it is applied as changes the editor maps the
     caret and the scroll through; with the draft dirty it waits for the
     pause, then is merged line by line with ours, ours winning where they
     overlap, and the merge is sent and said — the revision the service kept
     has theirs. EDITOR-5, EDITOR-10: what comes from outside is media-ingest's
     (a file of any kind and size, a URL alone, pasted HTML, an image from
     another tab), and a drawn block's lone file or URL is drawn by
     media-draw (a player, a PDF viewer, a file card, a link card). EDITOR-6: a selection and one line become a
     queued request. Keys: mod+b / mod+i bold and italic, mod+k a link,
     mod+z / mod+shift+z (and ctrl+y) undo and redo in every focus on the page (EDITOR-26), mod+s saves now, mod+enter asks an
     agent. CodeMirror comes from ../plexus-ui/package.json (the node_modules
     the svelte/1 build reads), bundled into this module by the tool.
     V2-29, NOTES-3: the same surface writes a note of the notes service (`kind:
     "note"`, `#/note/:note`) — one component, the store behind a small adapter
     (`isNote` below), never a fork. A note's body is a Yjs CRDT (the owner's
     `pairing`: live co-editing): the page holds a `Y.Doc` synced by
     `notes.state`, the editor bound to its text by y-codemirror.next's
     `yCollab` (its own undo), every local change sent as it happens (batched
     every 50 ms, `notes.update` with this page's session) and every other
     hand's arriving on `notes.watch { id, session }` (a gap in the `seq`s asks
     `notes.state` with this copy's state vector). Carets by Yjs awareness
     (`notes.here`), and who is here drawn above the canvas
     (`[data-field=present]`). The title saves by `notes.rename`, an image by
     `media.put { note }`; a `history` scrubber replays the note at any change
     (`notes.history`, `notes.replay`). The write-in (EDITOR-6) is a ticket's.
     V2-30: on a note, a selection and `ask` (mod+enter, or the button) keep a
     question on that range (`notes.ask`, to anyone or to an agent); the
     margin beside the text (note-margin, a sibling) holds each thread at its
     range's height, the range underlined in the caret's block, and follows
     the text as it changes (`marginTick`).
     EDITOR-24: the ticket's page placed this too until EDITOR-29 (page-ticket, `head={false}`: the page's head has the
     title, so none is drawn here) — one component wherever a body is written, so what it gains a
     ticket's page, `…/edit` and a note gain together. A tag that keeps its own state (tweet-writer)
     saves through it: it says `body.tag { kind, id, name, n, was, next, token }` on the bus; the editor
     of that body replaces its `n`th tag of that name alone — only while it is still `was` — and saves
     the body its own way (a ticket's amend, a note's CRDT), answering `body.tag.done { token, ok,
     message }`. The block is not drawn again (`Drawn.updateDOM`: the tag wrote this text, COMPS-23).
     NOTES-11: on a note, a picture is drawn while the caret is in its block too (above its line, its
     source hidden until the caret touches it), bordered and no taller than a third of the note's column,
     alone on its line (the line's words under it, drawn or not), and a click opens it large (image-zoom);
     a mark's line of state stands under the line its range ends on; a click on an underline is said on
     the bus, `note.mark.clicked { note, mark }` (note-margin's `markPressed`). -->
<script module>
  export const uses = ["tickets.get", "tickets.watch", "tickets.amend", "tickets.revisions.list", "tickets.inputs.ask", "tickets.queue", "tickets.inputs.close",
                       "notes.get", "notes.watch", "notes.state", "notes.update", "notes.rename", "notes.present", "notes.here", "notes.history", "notes.replay", "notes.ask", "notes.mark", "notes.may"];

  /** V2-29: bytes ↔ standard base64, as the notes service carries a Yjs update. */
  export const toB64 = (bytes) => { let s = ""; for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000)); return btoa(s); };
  export const fromB64 = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

  // NOTES-28: a note's pages. A page break is one reserved line of the note's own text,
  // `<!-- menger-page <uuid> <title> -->`, so agents, history, revisions and anchored threads all read the same
  // offsets ("Page breaks live in the shared text", 154e7eb7). The text before the first break is the first page,
  // "Page 1" until it is named (its `id` is then "first"). A reader of the markdown (ticket-view, the shared
  // page, a replay) draws a break as nothing: it is an HTML comment.
  const PAGE_LINE = /^\x3c!-- menger-page ([0-9a-f-]{36}) ([^\n]+?) -->$/gm;
  /** A page's name as its break may hold it: one line, at most 100 characters, nothing that ends the comment. */
  export function pageName(raw) {
    let s = String(raw ?? "").replace(/[\r\n\t\v\f\u2028\u2029]+/g, " ");
    while (/--!?>/.test(s)) s = s.replace(/--!?>/g, "");
    return [...s.replace(/\s+/g, " ").trim()].slice(0, 100).join("").trim();
  }
  /** The break line of a page. */
  export const pageLine = (id, title) => `\x3c!-- menger-page ${id} ${pageName(title)} -->`;
  /** The pages of a text: `{ id, title, marker?, markerEnd?, from, to }` each — `from..to` its own words, without
   *  its break and without the newline before the next one; none when the text holds no break. */
  export function pagesIn(text) {
    const pages = [];
    for (const m of text.matchAll(PAGE_LINE)) {
      if (!pages.length && m.index > 0) pages.push({ id: "first", title: "Page 1", from: 0 });
      if (pages.length) pages.at(-1).to = Math.max(pages.at(-1).from, m.index - 1);
      const end = m.index + m[0].length;
      pages.push({ id: m[1], title: m[2], marker: m.index, markerEnd: end, from: Math.min(text.length, end + 1) });
    }
    if (pages.length) pages.at(-1).to = text.length;
    return pages;
  }

  /** A line-level diff of `a` → `b`: hunks `{ a0, a1, b0, b1 }`, each "replace a[a0:a1] with b[b0:b1]",
   *  by the common prefix and suffix, then an LCS over what is left (one hunk past 4 M cells). */
  export function diffLines(a, b) {
    const n = a.length, m = b.length;
    let p = 0;
    while (p < n && p < m && a[p] === b[p]) p++;
    let s = 0;
    while (s < n - p && s < m - p && a[n - 1 - s] === b[m - 1 - s]) s++;
    const A = a.slice(p, n - s), B = b.slice(p, m - s);
    if (!A.length && !B.length) return [];
    if (!A.length || !B.length || A.length * B.length > 4_000_000) return [{ a0: p, a1: n - s, b0: p, b1: m - s }];
    const L = Array.from({ length: A.length + 1 }, () => new Uint32Array(B.length + 1));
    for (let i = A.length - 1; i >= 0; i--) for (let j = B.length - 1; j >= 0; j--) L[i][j] = A[i] === B[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
    const hunks = [];
    let i = 0, j = 0, ha = -1, hb = -1;
    const open = () => { if (ha < 0) { ha = i; hb = j; } };
    const close = () => { if (ha >= 0) { hunks.push({ a0: p + ha, a1: p + i, b0: p + hb, b1: p + j }); ha = -1; } };
    while (i < A.length && j < B.length) {
      if (A[i] === B[j]) { close(); i++; j++; }
      else if (L[i + 1][j] >= L[i][j + 1]) { open(); i++; }
      else { open(); j++; }
    }
    if (i < A.length || j < B.length) { open(); i = A.length; j = B.length; }
    close();
    return hunks;
  }

  /** The hunks of `diffLines(a, b)` as CodeMirror changes over the text `a.join("\n")`. */
  export function changesOf(a, b) {
    const off = [0];
    for (const l of a) off.push(off[off.length - 1] + l.length + 1);
    const end = Math.max(0, off[a.length] - 1);
    return diffLines(a, b).map(({ a0, a1, b0, b1 }) => {
      const lines = b.slice(b0, b1);
      if (a1 < a.length) return { from: off[a0], to: off[a1], insert: lines.length ? lines.join("\n") + "\n" : "" };
      const from = a0 > 0 ? off[a0] - 1 : 0;
      return { from, to: end, insert: (a0 > 0 && lines.length ? "\n" : "") + lines.join("\n") };
    });
  }

  /** `base` with `theirs`' and `ours`' line changes both applied; where a hunk of each covers the same
   *  base lines, ours alone. Answers the merged text and how many of theirs it dropped. */
  export function merge3(base, theirs, ours) {
    const B = base.split("\n");
    const ht = diffLines(B, theirs.split("\n")), ho = diffLines(B, ours.split("\n"));
    const overlaps = (t, o) => !(t.a1 <= o.a0 || o.a1 <= t.a0);
    const kept = ht.filter((t) => !ho.some((o) => overlaps(t, o)));
    const T = theirs.split("\n"), O = ours.split("\n");
    const all = [...kept.map((h) => ({ ...h, from: T, side: 0 })), ...ho.map((h) => ({ ...h, from: O, side: 1 }))].sort((x, y) => x.a0 - y.a0 || x.side - y.side);
    const out = [];
    let pos = 0;
    for (const h of all) {
      out.push(...B.slice(pos, h.a0), ...h.from.slice(h.b0, h.b1));
      pos = h.a1;
    }
    out.push(...B.slice(pos));
    return { text: out.join("\n"), dropped: ht.length - kept.length };
  }

  /** Where in a block's markdown `src` the caret goes for a click after the drawn text `seen`: the
   *  drawn characters matched in order against the source, past its tags and its marks. */
  export function sourceOffset(src, seen) {
    const want = seen.replace(/\s+/g, "");
    let i = 0;
    for (const ch of want) {
      for (;;) {
        if (i >= src.length) return src.length;
        if (src[i] === "<") {
          const tag = /^<\/?[a-zA-Z][^>\n]*>/.exec(src.slice(i));
          if (tag) { i += tag[0].length; continue; }
        }
        if (src[i] === ch) { i++; break; }
        i++;
      }
    }
    return i;
  }

  /** A drawn file's own controls — a player, a viewer, a download, a card's source — used where they are:
   *  the caret stays out and the browser keeps the click (EDITOR-10, EDITOR-28). */
  const FILE_OWN = "[data-media-live] :is(video, audio, iframe, a[download]), [data-media-live] a.mx-src, [data-tar]";
  /** What takes the focus itself when pressed (a press on anything else in a drawn block leaves the focus be). */
  const TAKES_FOCUS = "a[href], button, input, select, textarea, summary, label, iframe, video, audio, object, embed, [tabindex], [contenteditable=true], [contenteditable=''], [contenteditable=plaintext-only]";

  // EDITOR-26: undo and redo, whatever has focus. Every editor on the page registers here (a sheet may hold
  // more than one); each binds the keys with `only`, so one press runs one of these functions, which picks:
  // the editor whose text has the caret; else, with the focus in another field of the page (a title, an
  // input, a textarea, a select), that field's own undo — the engine took the press, so it is asked of the
  // browser (`execCommand`); else the editor last focused or written, without taking the focus.
  const editors = [];
  let lastEditor = null;
  /** The editable field the focus is in, outside any editor's text, or none. */
  function fieldOf(el) {
    while (el?.shadowRoot?.activeElement) el = el.shadowRoot.activeElement;
    if (!el || el === document.body || el === document.documentElement) return null;
    if (el.tagName === "IFRAME") return el; // a framed page hears its own keys; nothing of the body's
    return el.matches?.("input, textarea, select") || el.isContentEditable ? el : null;
  }
  export function undoKey(redo) {
    const mine = editors.find((e) => e.view()?.hasFocus);
    if (mine) return void mine.step(redo);
    const field = fieldOf(document.activeElement);
    if (field) { if (field.tagName !== "IFRAME") document.execCommand(redo ? "redo" : "undo"); return; }
    const canvas = document.activeElement?.closest("[data-drawing-canvas]");
    if (canvas) { canvas.querySelector('[data-draw-history="' + (redo ? "redo" : "undo") + '"]')?.click(); return; }
    const e = lastEditor && editors.includes(lastEditor) ? lastEditor : editors[editors.length - 1];
    e?.step(redo);
  }
  export function editorHere(e) {
    editors.push(e);
    return {
      used() { lastEditor = e; },
      gone() { const i = editors.indexOf(e); if (i >= 0) editors.splice(i, 1); if (lastEditor === e) lastEditor = null; },
    };
  }
</script>

<script>
  import SearchSelect from "./search-select.svelte";
  import { editorPlace } from "./editor-place.svelte";
  import NoteFoldMenu, { SUMMARY, REORGANIZE } from "./note-fold-menu.svelte";
  import { claimRightClick } from "./ticket-menu.svelte";
  import { getAllContexts, mount, setContext, tick, unmount, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";
  import TicketView, { blocks, pageTag, pieceClass, refDefs } from "./ticket-view.svelte";
  import Margin, { markPreview, threadMarks, noteMarks, setNoteMarks, marksIn, drawMarks, stateLine, followMark, placedCard, markPressed } from "./note-margin.svelte";
  import PillTable, { providePills } from "./ticket-pills.svelte";
  import { ingest } from "./media-ingest.svelte";
  import { drawAll } from "./media-draw.svelte";
  import { zoomable } from "./image-zoom.svelte";
  import { Annotation, EditorSelection, EditorState, StateEffect, StateField, Transaction } from "@codemirror/state";
  import { Decoration, EditorView, WidgetType, keymap, placeholder } from "@codemirror/view";
  import { defaultKeymap, history, historyKeymap, indentWithTab, undo as cmUndo, redo as cmRedo } from "@codemirror/commands";
  import { markdown as markdownSupport, markdownKeymap, markdownLanguage } from "@codemirror/lang-markdown";
  import { syntaxTree } from "@codemirror/language";
  import * as Y from "yjs";
  import { yCollab, ySyncAnnotation, yUndoManagerKeymap } from "y-codemirror.next";
  import { Awareness, applyAwarenessUpdate, encodeAwarenessUpdate, removeAwarenessStates } from "y-protocols/awareness";
  import { langOf } from "./code-card.svelte";
  import { authorChanged } from "./tag-components.svelte";
  import { tagSpans, wroteOwn, isOwn } from "./tag-source.svelte";

  let { id, sheet = null, kind = "ticket", head = true, given = null } = $props();
  // The owner, 2026-12-09 (thread bdk5yypv: the shared page "should be EXACTLY the same" as the notes page): `given`
  // is a shared note as a visitor reads it, JSON text `{ title, body, files }` from its public address (shared-thing,
  // through editor-screen). Then this is the same surface read-only: the note's CRDT made here from the body and
  // never sent, CodeMirror not editable, every block drawn; nothing asked or written (no `live`, no call, no keys,
  // no margin, no line of state, no right-click actions), a file of the body read from what `files` lists.
  // Whether it is given is fixed at mount; its words follow the mark's attribute.
  const visiting = untrack(() => given != null);
  const seen = $derived(visiting && given ? JSON.parse(given) : null);
  /** A visitor's files: `media.info` of what the shared note lists, nothing else (as shared-thing answers its slot). */
  const visitorFiles = { call: async (method, p) => ({ events: method === "media.info" && seen?.files?.[p?.hash] ? [seen.files[p.hash]] : [] }) };
  // EDITOR-24: on a page whose head has the title (page-ticket), the body alone.
  const bare = $derived(head === false || head === "false");
  // The document this instance edits: fixed at mount (editor-screen keys the editor by it), so a
  // write still in hand when the screen moves to another document lands on its own ticket.
  const doc_id = untrack(() => id);
  // V2-29: the adapter — a ticket (`tickets.*`, a whole body after a pause) or a note (`notes.*`, a
  // Yjs CRDT, live). Fixed at mount, as the document is.
  const isNote = untrack(() => kind === "note");
  const b = bus();
  // COMPS-2: the blocks it mounts draw their pages through the bus (page-frame), so they get its context.
  // EDITOR-20: every block drawn here gives its ticket ids as pills (ticket-pills), the blocks it mounts too.
  if (!visiting) providePills();
  // COMPS-16: the drawn blocks' tags are told what they sit in — this ticket or note, in the editor (a
  // tweet-writer here is drawn only: the caret's block is its source, and this editor saves the body).
  setContext("menger:body-of", () => ({ kind: isNote ? "note" : "ticket", id: doc_id, editor: true }));
  const contexts = getAllContexts();
  const PAUSE = 600;

  const ticket = live({ snapshot: "tickets.get", params: () => ({ id: doc_id }), changes: "tickets.watch", key: "id", when: () => !isNote && !visiting,
                        on: { amended: "upsert:ticket", status_changed: "upsert:ticket", kind_changed: "upsert:ticket", updated: "upsert:ticket",
                              labels_changed: "upsert:ticket", severity_changed: "upsert:ticket", frozen_changed: "upsert:ticket", hidden_changed: "upsert:ticket",
                              blockers_changed: "upsert:ticket", unlocks_changed: "upsert:ticket", unlocks_removed: "upsert:ticket", parent_changed: "upsert:ticket",
                              commits_linked: "upsert:ticket", commits_unlinked: "upsert:ticket", revision_restored: "upsert:ticket", deleted: "upsert:." } });
  // ticket-head's spec word for word: the page holds one `get` and one `watch` of the ticket, shared.
  const tk = $derived(ticket.rows.find((r) => r.title != null && !ticket.rows.some((x) => Array.isArray(x.tombstones))));

  // ── V2-29: a note — its title and who wrote it (`notes.get`, renames and the delete on its watch),
  // its CRDT's sync (`notes.state`, then each other hand's update), and who is here ──────────────
  const SESSION = "s-" + Math.random().toString(36).slice(2, 10);
  const meta = live({ snapshot: "notes.get", params: () => ({ id: doc_id }), changes: "notes.watch", changes_params: () => ({ id: doc_id }), key: "id", when: () => isNote && !visiting,
                      on: { renamed: "upsert:note", deleted: "upsert:." } });
  const sync = live({ snapshot: "notes.state", params: () => ({ id: doc_id }), changes: "notes.watch", changes_params: () => ({ id: doc_id, session: SESSION }), key: "id", when: () => isNote && !visiting,
                      on: { updated: "upsert:.", squashed: "upsert:." } });
  const here = live({ snapshot: "notes.present", params: () => ({ id: doc_id }), changes: "notes.watch", changes_params: () => ({ id: doc_id }), key: "session", when: () => isNote && !visiting,
                      on: { present: "upsert:present", left: "remove:session" } });
  const dk = $derived(meta.rows.find((r) => r.id === doc_id && r.title != null));
  // The document as the surface reads it, whichever store: its title, status and body (a note's body is its CRDT's).
  const t = $derived(visiting ? (seen ? { id: doc_id, title: seen.title, status: null, body: null, kind: "note", by: "" } : undefined) : isNote ? (dk ? { id: dk.id, title: dk.title, status: null, body: null, kind: "note", by: dk.by } : undefined) : tk);
  const present = $derived(isNote ? here.rows.filter((p) => p.session && p.name) : []);

  // The CRDT, the awareness of carets on it, and what this page has sent and heard.
  const ydoc = isNote ? new Y.Doc() : null;
  const ytext = ydoc?.getText("body") ?? null;
  const aware = ydoc && !visiting ? new Awareness(ydoc) : null;
  const REMOTE = "remote";
  let synced = $state(visiting);
  // A visitor's copy: the body as the address answered it, each new answer laid over it as a remote change (never sent).
  $effect(() => {
    const body = visiting && ytext ? (seen?.body ?? "") : null;
    if (body == null) return;
    untrack(() => {
      const now = ytext.toString();
      if (now === body) return;
      let a = 0, z = 0;
      while (a < now.length && a < body.length && now[a] === body[a]) a++;
      while (z < now.length - a && z < body.length - a && now[now.length - 1 - z] === body[body.length - 1 - z]) z++;
      ydoc.transact(() => { ytext.delete(a, now.length - a - z); ytext.insert(a, body.slice(a, body.length - z)); }, REMOTE);
    });
  });
  // UI-20: past its skeleton (drawn, not found, or refused), it says `editor.drawn { id }` once —
  // sticky (FRAME-53), for the notes page's loading tile (editor-screen hears it).
  const skeleton = $derived(sheet === "loading" || (!t && (isNote ? meta.status === "pending" : ticket.status === "pending")) || (isNote && t && !synced));
  let drawnSaid = false;
  $effect(() => { if (!skeleton && !drawnSaid) { drawnSaid = true; untrack(() => b.emit("editor.drawn", { id: doc_id }, { sticky: true })); } });
  let known = new Set(); // the seqs this copy holds: answered to its own updates, or heard
  let outbox = [], sendTimer = null, sending = null;
  function took(r) {
    if (!ydoc || r?.update == null) return;
    if (r.vector != null) {
      // A state: what this copy lacked; then what the service lacks of this copy, sent back.
      if (r.update) Y.applyUpdate(ydoc, fromB64(r.update), REMOTE);
      for (let n = 1; n <= (r.revision ?? 0); n++) known.add(n);
      const theirs = Y.encodeStateAsUpdate(ydoc, fromB64(r.vector));
      if (synced && theirs.length > 2) { outbox.push(theirs); sendSoon(); }
      synced = true;
      return;
    }
    if (r.update) Y.applyUpdate(ydoc, fromB64(r.update), REMOTE);
    if (r.seq != null) {
      // A seq this copy never held before this one: something went by unheard — ask for what is missing.
      if (r.seq > 1 && !known.has(r.seq - 1)) resync();
      known.add(r.seq);
    }
  }
  async function resync() {
    const r = await b.call("notes.state", { id: doc_id, vector: toB64(Y.encodeStateVector(ydoc)) });
    const st = r.events?.find((e) => e.type === "state");
    if (st) took(st);
  }
  function sendSoon() { if (!sendTimer) sendTimer = setTimeout(send, 50); }
  async function send() {
    if (sendTimer) clearTimeout(sendTimer);
    sendTimer = null;
    if (sending || !outbox.length) return;
    const update = outbox.length === 1 ? outbox[0] : Y.mergeUpdates(outbox);
    outbox = [];
    state = { kind: "saving", text: "saving…" };
    sending = b.call("notes.update", { id: doc_id, update: toB64(update), session: SESSION });
    const r = await sending;
    sending = null;
    const ok = r.events?.find((e) => e.type === "applied");
    if (r.ok && ok) { known.add(ok.revision); state = { kind: "saved", text: `saved ${hhmm()}` }; docSaved(); }
    else { outbox.unshift(update); state = { kind: "refused", text: said(r.ok ? { message: r.events?.[0]?.message ?? r.events?.[0]?.type } : r) }; }
    if (outbox.length) sendSoon();
  }
  // COMPS-4: a note's save is continuous, so its definitions are authored at a pause after it (PAUSE),
  // each against the text last authored (the doc as it was first synced).
  let docAuthored = null, docTimer = null;
  function docSaved() {
    if (docTimer) clearTimeout(docTimer);
    docTimer = setTimeout(() => {
      docTimer = null;
      const now = ytext?.toString() ?? "";
      if (docAuthored !== null && now !== docAuthored) authorChanged(b, docAuthored, now);
      docAuthored = now;
    }, PAUSE);
  }
  $effect(() => { if (synced && docAuthored === null) untrack(() => { docAuthored = ytext?.toString() ?? ""; }); });
  if (ydoc) ydoc.on("update", (u, origin) => { if (origin !== REMOTE && synced) { outbox.push(u); sendSoon(); } });
  // Carets: this page's awareness said by `notes.here`; everyone else's applied from their presence.
  let hereTimer = null;
  const sayHere = () => { hereTimer = null; if (aware) b.call("notes.here", { id: doc_id, session: SESSION, client: ydoc.clientID, awareness: toB64(encodeAwarenessUpdate(aware, [ydoc.clientID])) }); };
  if (aware) aware.on("update", (_c, origin) => { if (origin !== REMOTE && !hereTimer) hereTimer = setTimeout(sayHere, 100); });
  let clients = new Map(); // session → its Yjs client id, to take its caret off when it leaves
  $effect(() => {
    const rows = present;
    untrack(() => {
      if (!aware) return;
      const now = new Map();
      for (const p of rows) {
        if (p.session === SESSION) { if (!aware.getLocalState()?.user) aware.setLocalStateField("user", { name: p.name, color: p.colour, colorLight: p.colour + "33" }); continue; }
        if (p.client != null) now.set(p.session, p.client);
        if (p.awareness) try { applyAwarenessUpdate(aware, fromB64(p.awareness), REMOTE); } catch { /* an old caret */ }
      }
      for (const [session, client] of clients) if (!now.has(session)) removeAwarenessStates(aware, [client], REMOTE);
      clients = now;
    });
  });
  $effect(() => {
    if (!isNote) return;
    const r = sync.rows.find((x) => x.id === doc_id);
    if (r) untrack(() => took(r));
  });

  // The scrubber: the note as it stood at any change kept.
  let replaying = $state(null); // { seqs, at, doc, said } while open
  async function openHistory() {
    if (replaying) { replaying = null; return; }
    const r = await b.call("notes.history", { id: doc_id, limit: 1000 });
    const seqs = (r.events ?? []).filter((e) => e.type === "change" && e.change.kind !== "delete").map((e) => e.change).reverse();
    replaying = { seqs, at: seqs.length - 1, doc: null, said: "" };
    await scrub(seqs.length - 1);
  }
  async function scrub(i) {
    if (!replaying) return;
    const c = replaying.seqs[i];
    replaying.at = i;
    if (!c) return;
    const r = await b.call("notes.replay", { id: doc_id, seq: c.seq });
    const d = r.events?.find((e) => e.type === "note")?.note;
    if (replaying && replaying.at === i) { replaying.doc = d ?? null; replaying.said = d ? "" : said(r); }
  }

  // The line under the canvas: what the last write did, and whose the last outside one was.
  let state = $state({ kind: "idle", text: "" });
  // The live Y.Array belongs to this mounted editor and its note's sync connection.
  if (isNote) setContext("menger:note-canvas", {
    get drawing() { return synced ? ydoc.getArray("drawing") : null; },
    get saveState() { return state; },
  });
  let titleDraft = "";
  let titleDirty = false;
  let titleTimer = null;
  let titleEl = null;
  let host = null;
  let wrap = $state(null);
  let view = null;
  let place = null;
  // The write model, outside Svelte's reactivity: the body the service holds as far as we know
  // (`acked`), the one in flight (`sent`), whether the document differs from `acked` (`dirty`),
  // an outside body waiting for the pause (`pending`), and the pause's timer.
  let acked = null, sent = null, dirty = false, pending = null, timer = null;
  const Outside = Annotation.define();
  const hhmm = () => { const d = new Date(); return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`; };
  const doc = () => view.state.doc.toString();
  const said = (r) => String(r.message ?? "refused").replace(/^Invalid params: /, "");

  // ── the write model ──────────────────────────────────────────────────────
  function edited() {
    view.dispatch({ effects: media.fade() }); // a refused upload goes with the next key
    if (isNote) return; // a note's changes go as the CRDT makes them
    dirty = doc() !== acked;
    if (timer) clearTimeout(timer);
    if (dirty || pending !== null) timer = setTimeout(flush, PAUSE);
  }

  /** Whose hand the newest revision was: its name, else its actor, else nobody known. */
  async function whose() {
    const r = await b.call("tickets.revisions.list", { id: doc_id, limit: 1 });
    // Each item is its own `revision { revision }` event (a `rows { items }` page is read the same way).
    const row = (r.events ?? []).flatMap((e) => (e.type === "rows" ? e.items ?? [] : [e])).map((e) => e.revision ?? e).find((e) => e.rev != null) ?? null;
    return row ? row.name || row.actor || "someone" : "someone";
  }

  /** `inputs ask` writes the body too: a change that only appends a question is nobody's hand on the text. */
  const onlyAsks = (was, now) => now.startsWith(was.trimEnd()) && /^\s*<m-input id="ask-\d+" kind="text">[\s\S]*<\/m-input>\s*$/.test(now.slice(was.trimEnd().length));

  /** The line says whose an outside change was; with a request open, its lines carry the hand. */
  async function heardHand(before, after, text) {
    const who = await whose();
    state = { kind: text ? "merged" : "outside", text: text ? text.replace("@who", who) : `${who} changed the body`, who };
    const open = requests.filter((r) => r.state === "asked" || r.state === "answered");
    if (!open.length || !view) return;
    const lines = diffLines(before.split("\n"), after.split("\n")).flatMap((h) => Array.from({ length: h.b1 - h.b0 }, (_, i) => h.b0 + i + 1));
    const max = view.state.doc.lines;
    view.dispatch({ effects: handAdd.of({ who, at: lines.filter((n) => n <= max).map((n) => view.state.doc.line(n).from) }) });
    for (const r of open) r.state = "answered";
    hand = who;
  }

  /** A body from the service, through `get` or the watch. */
  function incoming(body) {
    if (!view || body === acked) return;
    if (sent !== null && body === sent) { acked = body; sent = null; return; }
    const now = doc();
    if (body === now) { acked = body; dirty = false; return; }
    if (dirty) { pending = body; if (!timer) timer = setTimeout(flush, PAUSE); return; }
    view.dispatch({ changes: changesOf(now.split("\n"), body.split("\n")), annotations: Outside.of(true), scrollIntoView: false });
    acked = body;
    if (!onlyAsks(now, body)) heardHand(now, body, null);
  }

  /** The pause: a waiting outside body merged with ours, then ours sent whole. */
  async function flush() {
    if (timer) { clearTimeout(timer); timer = null; }
    if (!view) return;
    let text = doc();
    let merged = null;
    if (pending !== null) {
      const theirs = pending;
      pending = null;
      const m = merge3(acked ?? "", theirs, text);
      if (m.text !== text) view.dispatch({ changes: changesOf(text.split("\n"), m.text.split("\n")), annotations: Outside.of(true), scrollIntoView: false });
      merged = { ...m, before: text, only: onlyAsks(acked ?? "", theirs) };
      text = m.text;
      acked = theirs;
    }
    if (text === acked) { dirty = false; if (merged) state = { kind: "saved", text: `saved ${hhmm()}` }; return; }
    sent = text;
    state = { kind: "saving", text: "saving…" };
    const before = acked ?? "";
    const r = await b.call("tickets.amend", { id: doc_id, body: text });
    if (r.ok) {
      // COMPS-4: the ticket's save is its definitions' — each ```component fence it changed, ui.authored.
      authorChanged(b, before, text);
      acked = text;
      if (sent === text) sent = null;
      dirty = view ? doc() !== acked : false;
      if (merged && !merged.only) await heardHand(merged.before, text, `merged @who's change${merged.dropped ? `, yours kept where they met (${merged.dropped} of theirs in the revision)` : ""} · saved ${hhmm()}`);
      else state = { kind: "saved", text: `saved ${hhmm()}` };
    } else {
      sent = null;
      state = { kind: "refused", text: said(r) };
    }
  }

  // ── the title, ticket-view's heading made editable ───────────────────────
  function titleEdited() {
    titleDraft = (titleEl?.textContent ?? "").replace(/\s+/g, " ");
    titleDirty = titleDraft !== (t?.title ?? "");
    if (titleTimer) clearTimeout(titleTimer);
    if (titleDirty) titleTimer = setTimeout(flushTitle, PAUSE);
  }
  async function flushTitle() {
    if (titleTimer) { clearTimeout(titleTimer); titleTimer = null; }
    if (!titleDirty) return;
    const title = titleDraft.trim();
    if (!title) return;
    const r = isNote ? await b.call("notes.rename", { id: doc_id, title }) : await b.call("tickets.amend", { id: doc_id, title });
    if (r.ok) { titleDirty = false; state = { kind: "saved", text: `saved ${hhmm()}` }; }
    else state = { kind: "refused", text: said(r) };
  }
  function titleMount(node) {
    titleEl = node;
    try { node.contentEditable = "plaintext-only"; } catch { node.contentEditable = "true"; }
    if (node.contentEditable !== "plaintext-only") node.contentEditable = "true";
    node.spellcheck = false;
    node.setAttribute("role", "textbox");
    node.setAttribute("aria-label", "the title");
    node.textContent = t?.title ?? "";
    const keys = (ev) => { if (ev.key === "Enter") { ev.preventDefault(); flushTitle(); view?.focus(); } };
    const pasted = (ev) => { ev.preventDefault(); document.execCommand("insertText", false, (ev.clipboardData?.getData("text/plain") ?? "").replace(/\s+/g, " ")); };
    node.addEventListener("input", titleEdited);
    node.addEventListener("blur", flushTitle);
    node.addEventListener("keydown", keys);
    node.addEventListener("paste", pasted);
    return { destroy() { titleEl = null; } };
  }

  // ── the surface: drawn blocks, the caret's block as markdown ─────────────
  const focusFx = StateEffect.define();
  const focused = StateField.define({ create: () => false, update(v, tr) { for (const e of tr.effects) if (e.is(focusFx)) v = e.value; return v; } });

  /** A block away from the caret: ticket-view's drawing of it. A click enters it at the clicked place. */
  class Drawn extends WidgetType {
    constructor(piece, defs, hand, marks = [], n = 0) { super(); this.piece = piece; this.text = piece.text; this.defs = defs; this.hand = hand; this.marks = marks; this.n = n; this.marked = marks.length ? JSON.stringify([n, marks.map((m) => [m.mark, m.link, m.label, m.by, m.a, m.z, m.preview])]) : ""; }
    eq(o) { return o.text === this.text && o.defs === this.defs && o.hand === this.hand && o.marked === this.marked && pieceClass(o.piece) === pieceClass(this.piece) && o.piece.wrap?.open === this.piece.wrap?.open && o.piece.wrap?.close === this.piece.wrap?.close && o.piece.src?.n === this.piece.src?.n; }
    toDOM(v) {
      const d = document.createElement("div");
      d.widget = this; // the widget this element draws now (updateDOM moves it)
      d.className = pieceClass(this.piece);
      d.setAttribute("data-block", "");
      if (this.piece.wrap) d.setAttribute("data-tag", this.piece.wrap.tag);
      if (this.hand) { d.classList.add("eb-hand"); d.setAttribute("data-hand", this.hand); }
      // ticket-view itself, drawing this piece alone: the drawing #/ticket/:id makes of it.
      // EDITOR-24: the props are kept (`shown`), so a framed piece is handed its new text where it is (updateDOM).
      let shown = $state.raw({ body: this.text, piece: this.piece, defs: this.defs });
      d.redraw = (w) => { shown = { body: w.text, piece: w.piece, defs: w.defs }; };
      d.view = mount(TicketView, { target: d, props: { get body() { return shown.body; }, get piece() { return shown.piece; }, get defs() { return shown.defs; }, block: true }, context: contexts });
      // EDITOR-10: a lone file or URL drawn as its kind — a player, a viewer, a card.
      drawAll(d, visiting ? visitorFiles : b);
      // NOTES-11: a note's picture alone on its line, the line's words under it.
      if (isNote) picturesFirst(d);
      // NOTES-5: the marks it holds, underlined in the drawing (again once its pills and cards are drawn).
      if (this.marks.length) {
        const mark = () => { if (d.widget === this) drawMarks(d, this.text, this.marks, this.n, (link) => followMark(b, link)); };
        mark();
        requestAnimationFrame(mark);
      }
      d.addEventListener("mousedown", (ev) => {
        if (ev.button !== 0) return;
        if (ev.target?.closest?.("[data-mark-link]")) return; // NOTES-5: a linked mark is followed (its own click), the caret stays out
        // A player, a viewer, a card's download: used where it is, the caret stays out.
        if (ev.target?.closest?.(FILE_OWN)) return;
        if (ev.target?.closest?.(".nm-tag-zoom") || zoomable(ev.target)) return; // EDITOR-31: an image opens large (image-zoom hears the click), the caret stays out
        if (ev.target?.closest?.("button, input, select, textarea, summary")) return; // a control drawn in the block is its own (a code card's copy)
        const a = ev.target?.closest?.("a[href]");
        if (a && (ev.metaKey || ev.ctrlKey)) { ev.preventDefault(); window.open(a.href, "_blank", "noopener"); return; }
        if (a?.classList.contains("tpill")) return; // EDITOR-23: a ticket pill is followed (the click below), the caret stays out
        if (visiting) return; // a visitor reads: a press enters no block
        if (d.widget.hand) { accept(); }
        ev.preventDefault();
        enter(v, d, d.widget.text, ev);
      });
      // A link in a block is not followed (the click enters the block) — but a ticket pill, plainly clicked, is (EDITOR-23),
      // and a file's own link is the browser's: its download downloads, a card's source opens (EDITOR-28).
      d.addEventListener("click", (ev) => { if (ev.target?.closest?.(".nm-tag-zoom") || ev.target?.closest?.(FILE_OWN)) return; const a = ev.target?.closest?.("a[href]"); if (a && !(a.classList.contains("tpill") && !ev.metaKey && !ev.ctrlKey)) ev.preventDefault(); });
      return d;
    }
    /** EDITOR-24: a tag's own save (`body.tag`) wrote this text — what is drawn made it, and stays as it
     *  is, the focus and the caret in it too (COMPS-23's rule, here). Anything else is drawn again. */
    updateDOM(dom) {
      const was = dom.widget;
      // A frame (a mockup, a live page, a body framed whole) whose text changed from outside keeps its
      // component, which loads the new page behind the one on screen, as the read page does: never no frame.
      if (was && dom.redraw && this.piece.page && was.piece.page && pageTag(this.piece) === pageTag(was.piece) && this.hand === was.hand && pieceClass(this.piece) === pieceClass(was.piece)) {
        dom.widget = this;
        dom.redraw(this);
        return true;
      }
      if (!was || !this.piece.src || !isOwn(this.text) || this.hand !== was.hand || this.marked !== was.marked || this.defs !== was.defs || pieceClass(this.piece) !== pieceClass(was.piece) || this.piece.src.n !== was.piece.src?.n) return false;
      dom.widget = this;
      return true;
    }
    destroy(dom) { if (dom.view) { unmount(dom.view); dom.view = null; } }
    ignoreEvent() { return true; }
    /** A guess at the drawn height before it is measured (a wrapped line of about 90 characters is 22 px),
     *  so blocks CodeMirror has not drawn yet sit close to where they will. */
    get estimatedHeight() { return this.piece.page ? 420 : this.piece.det ? 32 : 10 + 22 * Math.max(1, Math.ceil(this.text.length / 90)); } // EDITOR-14: a page is a frame, not its source's length; EDITOR-22: a fold its line
  }

  // ── EDITOR-9: the page stays put ─────────────────────────────────────────
  // Revealing a block (or hiding one) changes heights; a pin holds one position of the document at
  // the place on screen it had before the change: the clicked character for a click, else the edge
  // of the unit the caret lands in (its top moving down, its bottom moving up). The transaction is
  // sent without CodeMirror's own scroll into view; once the new layout is measured, the scroller is
  // moved by the difference, then just enough to keep the caret in sight.
  const Pin = Annotation.define();
  /** The element that scrolls the editor: the nearest ancestor that scrolls, else the page. */
  function scrollerOf(el) {
    for (let e = el?.parentElement; e; e = e.parentElement) {
      const o = getComputedStyle(e).overflowY;
      if ((o === "auto" || o === "scroll") && e.scrollHeight > e.clientHeight) return e;
    }
    return document.scrollingElement || document.documentElement;
  }
  /** The text of `dom` before the point (`node`, `offset`), what a reader sees: a diagram's labels aside. */
  function seenBefore(dom, node, offset) {
    const walk = document.createTreeWalker(dom, NodeFilter.SHOW_TEXT, {
      acceptNode: (n) => (n.parentElement?.closest?.(".diagram, [hidden]") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT),
    });
    let out = "";
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      if (n === node) return out + n.data.slice(0, offset);
      if (node.nodeType !== 3 && node.contains?.(n) && node.childNodes[offset] && (node.childNodes[offset] === n || node.childNodes[offset].contains(n))) return out;
      out += n.data;
    }
    return out;
  }
  // A marker stroke holds a Yjs relative position, just like a margin mark.
  // Drawn markdown is a replacement widget: CodeMirror knows its document
  // range, while the DOM knows where its individual characters wrapped.
  function glyphs(block, visit) {
    const walker=document.createTreeWalker(block,NodeFilter.SHOW_TEXT);
    const base=view.posAtDOM(block), source=block.widget?.text;
    const range=document.createRange();
    let offset=0;
    for(let node=walker.nextNode();node;node=walker.nextNode()) {
      if (node.parentElement.closest("[hidden],button,.nm-states,.diagram")) continue;
      for(let i=0;i<node.length;i++) {
        if (source!=null) {
          const found=source.indexOf(node.data[i],offset);
          if(found<0) continue;
          offset=found+1;
        }
        const index=source==null ? view.posAtDOM(node,i) : base+offset-1;
        range.setStart(node,i); range.setEnd(node,i+1);
        if (visit(index,range)) return;
      }
    }
  }
  function nearestGlyph(x,y) {
    const blocks=[...view.contentDOM.querySelectorAll("[data-block],.cm-line")];
    let best=Infinity, hit=null;
    for (const block of blocks) {
      const bounds=block.getBoundingClientRect();
      if (Math.max(bounds.top-y,y-bounds.bottom,0)**2>best) continue;
      glyphs(block,(index,range)=>{
        const r=range.getBoundingClientRect();
        if (!r.width || !r.height) return;
        const dx=r.left+r.width/2-x, dy=r.top+r.height/2-y, d=dx*dx+dy*dy;
        if (d<best) { best=d; hit={index,x:r.left,y:r.top}; }
      });
    }
    if (!hit) return null;
    const relative=Y.createRelativePositionFromTypeIndex(ytext,hit.index);
    return {...hit,key:toB64(Y.encodeRelativePosition(relative))};
  }
  function glyphAt(key) {
    let index;
    try { index=Y.createAbsolutePositionFromRelativePosition(Y.decodeRelativePosition(fromB64(key)),ydoc)?.index; } catch { return null; }
    if (index==null || !view) return null;
    const onPage=pageNow(view.state); // NOTES-28: a stroke on another page is not drawn on this one
    if (onPage && (index<onPage.from || index>onPage.to)) return null;
    const block=view.domAtPos(index).node;
    let el=(block.nodeType===1 ? block : block.parentElement)?.closest("[data-block],.cm-line");
    // domAtPos at a replacement boundary can name the content DOM itself.
    if (!el?.widget) el=[...view.contentDOM.querySelectorAll("[data-block]")].find(e=>{
      const start=view.posAtDOM(e);
      return index>=start && index<start+e.widget.text.length;
    }) ?? el;
    let rect;
    if (el) glyphs(el,(i,r)=>{ if (i===index) { rect=r.getBoundingClientRect(); return true; } });
    rect=rect?.height ? rect : view.coordsAtPos(index);
    return rect ? {x:rect.left,y:rect.top} : null;
  }
  /** The caret into the block drawn as `dom`, at the clicked character, that character held under the pointer. */
  function enter(v, dom, text, ev) {
    let base;
    try { base = v.posAtDOM(dom); } catch { return; }
    let off = 0, y = ev.clientY, onLine = false;
    const pt = document.caretPositionFromPoint ? document.caretPositionFromPoint(ev.clientX, ev.clientY)
      : document.caretRangeFromPoint ? ((r) => r && { offsetNode: r.startContainer, offset: r.startOffset })(document.caretRangeFromPoint(ev.clientX, ev.clientY)) : null;
    if (pt && dom.contains(pt.offsetNode) && !pt.offsetNode.parentElement?.closest?.(".diagram")) {
      off = sourceOffset(text, seenBefore(dom, pt.offsetNode, pt.offset));
      try {
        const r = document.createRange();
        r.setStart(pt.offsetNode, pt.offset);
        r.collapse(true);
        const box = r.getClientRects()[0] ?? r.getBoundingClientRect();
        if (box && box.height) {
          y = box.top;
          onLine = ev.clientY >= box.top && ev.clientY <= box.bottom;
        }
      } catch { /* the pointer's own height */ }
    }
    const pos = Math.min(base + off, v.state.doc.length);
    // The margin between note blocks has no printed character to hold under the pointer.
    const scroll = isNote && !onLine ? scrollerOf(v.dom) : null;
    const pin = scroll ? { scroll, top: scroll.scrollTop } : { pos, side: 1, edge: "top", y };
    v.focus();
    v.dispatch({ selection: { anchor: pos }, effects: focusFx.of(true), scrollIntoView: false, annotations: Pin.of(pin) });
  }
  /** What is shown as markdown in `state`: the units the caret is in (a key, to tell a change). */
  const shownKey = (state) => {
    if (!state.field(focused)) return "";
    const all = blocksOf(state.doc);
    const ranges = state.selection.ranges;
    return all.map((b, k) => { const end = k + 1 < all.length ? all[k + 1].from - 1 : state.doc.length; return ranges.some((r) => r.from <= end && r.to >= b.from) ? b.from : -1; }).filter((x) => x >= 0).join(",");
  };
  /** The unit holding `pos` in `state`: its `[from, to]`. */
  function unitAt(state, pos) {
    const all = blocksOf(state.doc);
    for (let k = 0; k < all.length; k++) {
      const end = k + 1 < all.length ? all[k + 1].from - 1 : state.doc.length;
      if (pos >= all[k].from && pos <= end) return [all[k].from, Math.max(all[k].from, all[k].to)];
    }
    return [pos, pos];
  }
  /** A pin for a move of the caret from `was` to `now` (no text changed): the edge of the unit it lands in. */
  function autoPin(v, state, was, now) {
    const [a, z] = unitAt(state, now);
    const down = now >= was;
    const top = v.documentTop;
    try {
      const block = v.lineBlockAt(down ? a : z);
      return down ? { pos: a, side: 1, edge: "top", y: top + block.top } : { pos: z, side: -1, edge: "bottom", y: top + block.bottom };
    } catch { return null; }
  }
  /** After the update: the pinned position back where it was, then the caret in sight. */
  function hold(v, pin) {
    if (pin.scroll) {
      v.requestMeasure({ key: "editor-pin", read: () => pin.top, write: (top) => { pin.scroll.scrollTop = top; } });
      return;
    }
    v.requestMeasure({
      key: "editor-pin",
      read: (view) => {
        const c = view.coordsAtPos(pin.pos, pin.side);
        const caret = view.coordsAtPos(view.state.selection.main.head, 1);
        return { at: c ? (pin.edge === "bottom" ? c.bottom : c.top) : null, caret };
      },
      write: ({ at, caret }, view) => {
        const sc = scrollerOf(view.dom);
        const page = sc === document.scrollingElement || sc === document.documentElement;
        const by = (dy) => { if (Math.abs(dy) < 0.5) return; if (page) window.scrollBy(0, dy); else sc.scrollTop += dy; };
        if (at != null) by(at - pin.y);
        if (!caret) return;
        const shift = at != null ? at - pin.y : 0;
        const box = page ? { top: 0, bottom: window.innerHeight } : sc.getBoundingClientRect();
        const ct = caret.top - shift, cb = caret.bottom - shift;
        if (ct < box.top + 4) by(ct - box.top - 24);
        else if (cb > box.bottom - 4) by(cb - box.bottom + 24);
      },
    });
  }
  /** Every transaction: when it changes what is shown as markdown, sent pinned and without scrolling. */
  function dispatched(trs, v) {
    const last = trs[trs.length - 1];
    // NOTES-28: another page drawn — CodeMirror's own scroll to its caret, no pin to hold.
    if (trs.some((tr) => tr.effects.some((e) => e.is(choosePage)))) { v.update(trs); return; }
    let pin = trs.map((t) => t.annotation(Pin)).find(Boolean) ?? null;
    if (!pin && !trs.some((t) => t.docChanged) && shownKey(v.state) !== shownKey(last.state)) {
      const was = v.state.selection.main.head, now = last.state.selection.main.head;
      if (isNote && !last.state.field(focused)) {
        // Blurring an off-screen caret to use an inline control keeps the reader at that control.
        const scroll = scrollerOf(v.dom);
        pin = { scroll, top: scroll.scrollTop };
      } else pin = autoPin(v, last.state, was, last.state.field(focused) ? now : was);
    }
    if (pin && trs.some((t) => t.scrollIntoView) && !trs.some((t) => t.docChanged)) {
      // The same move, without CodeMirror's scroll into view: the pin decides where the page goes.
      const t = v.state.update({ selection: last.selection ?? v.state.selection, effects: trs.flatMap((x) => x.effects), annotations: [Pin.of(pin), ...(last.annotation(Transaction.userEvent) ? [Transaction.userEvent.of(last.annotation(Transaction.userEvent))] : [])], scrollIntoView: false });
      v.update([t]);
    } else v.update(trs);
    if (pin) hold(v, pin);
  }
  /** ↑ / ↓ across units: CodeMirror's vertical motion jumps a drawn block whole (to the next text it
   *  finds, the document's end when every block below is drawn), so a move that would leave the caret's
   *  unit goes into the adjacent one — its start going down, its last line going up. Inside a unit, and
   *  with shift held, CodeMirror's own. */
  function vertical(v, down) {
    const sel = v.state.selection.main;
    const [a, z] = unitAt(v.state, sel.head);
    const all = blocksOf(v.state.doc);
    const end = (() => { const k = all.findIndex((b) => b.from === a); return k >= 0 && k + 1 < all.length ? all[k + 1].from - 1 : v.state.doc.length; })();
    const moved = v.moveVertically(sel, down);
    if (moved.head >= a && moved.head <= end && moved.head !== sel.head) return false;
    const next = down ? all.find((b) => b.from > end) : [...all].reverse().find((b) => b.to < a);
    if (!next) return false;
    const to = down ? next.from : v.state.doc.lineAt(next.to).from;
    v.dispatch({ selection: { anchor: to }, scrollIntoView: true, userEvent: "select" });
    return true;
  }
  // ── NOTES-28: the page drawn ─────────────────────────────────────────────
  // One page of a note is drawn: the rest is hidden by block decorations (`surface`); a local change reaching out
  // of the page is refused and the selection is held inside it (`withinPage`) — select-all is the page's, a
  // backspace at its top removes nothing. Another hand's change and an undo (`ySyncAnnotation`) land wherever they
  // fall. A selection set by no key and no pointer onto another page (a thread's passage, a search hit, a place put
  // back after a push) chooses that page first.
  const PAGES = new WeakMap();
  /** `pagesIn` of a document, kept per document (a document is immutable). */
  function pagesOf(doc) {
    let p = PAGES.get(doc);
    if (!p) { p = pagesIn(doc.toString()); PAGES.set(doc, p); }
    return p;
  }
  /** The page `id` of `doc`; gone (the first page named, a page removed by another hand), the page holding `near`. */
  function pageOf(doc, id, near = 0) {
    const pages = pagesOf(doc);
    return pages.find((p) => p.id === id) ?? pages.find((p) => near >= p.from && near <= p.to) ?? pages[0] ?? null;
  }
  const choosePage = StateEffect.define();
  const PageEdit = Annotation.define(); // a page added, named, removed or moved: the row's own write, let through
  const pageId = StateField.define({
    create: () => "first",
    update: (id, tr) => tr.effects.find((e) => e.is(choosePage))?.value ?? id,
  });
  /** The page drawn in `state`, or null (a note with no break; a ticket). */
  const pageNow = (state) => (isNote ? pageOf(state.doc, state.field(pageId), state.selection.main.head) : null);
  const withinPage = EditorState.transactionFilter.of((tr) => {
    const choice = tr.effects.find((e) => e.is(choosePage));
    const id = choice?.value ?? tr.startState.field(pageId);
    const page = pageOf(tr.startState.doc, id, tr.startState.selection.main.head);
    if (!page) return tr;
    if (tr.docChanged && !choice && tr.annotation(ySyncAnnotation) == null && !tr.annotation(PageEdit)) {
      let out = false;
      tr.changes.iterChangedRanges((a, b) => { if (a < page.from || b > page.to) out = true; });
      if (out) return [];
    }
    const next = pageOf(tr.newDoc, id, tr.newSelection.main.head);
    const sel = tr.newSelection;
    if (!next || !sel.ranges.some((r) => r.from < next.from || r.to > next.to)) return tr;
    // A jump: a selection alone, set by no key and no pointer, wholly on another page — that page is chosen.
    if (tr.selection && !tr.docChanged && !choice && !tr.annotation(Transaction.userEvent)) {
      const there = pagesOf(tr.newDoc).find((p) => sel.main.from >= p.from && sel.main.to <= p.to);
      if (there && there.id !== next.id) return [tr, { effects: choosePage.of(there.id), sequential: true }];
    }
    const cap = (n) => Math.max(next.from, Math.min(next.to, n));
    const ranges = sel.ranges.map((r) => EditorSelection.range(cap(r.anchor), cap(r.head)));
    return [tr, { selection: EditorSelection.create(ranges, sel.mainIndex), sequential: true }];
  });
  // The row of pages: what it draws, and the form open on it ("" | "Add page" | "Rename page" | "Remove page").
  let pageList = $state.raw([]);
  let selectedId = $state("first");
  let pageSpan = $state.raw(null); // the page drawn, `{ from, to, title }`, for the margin
  let pageForm = $state("");
  let pageDraft = $state("");
  let pageBox = $state(null);
  // A viewer and a visitor move between pages and change none: the row's controls are an editor's (`notes.may`).
  let mayWrite = $state(false);
  $effect(() => {
    if (!isNote || visiting) return;
    untrack(() => b.call("notes.may", { id: doc_id, role: "editor" }).then((r) => { mayWrite = !!r.events?.find((e) => e.type === "may")?.held; }));
  });
  function pagesSaid(state) {
    pageList = pagesOf(state.doc);
    const p = pageNow(state);
    selectedId = p?.id ?? "first";
    if (pageSpan?.from !== p?.from || pageSpan?.to !== p?.to || pageSpan?.title !== p?.title) pageSpan = p ? { from: p.from, to: p.to, title: p.title } : null;
  }
  // The page drawn kept in sight in the row: the row alone scrolls sideways, never the page. The owner,
  // 2026-12-10 ("make sure the pages buttons don't move so I can easily click between pages"; "the navigator is
  // so terrible. please refine it"): a tab in sight with a neighbour either side is left where it is; else the
  // row moves the least that shows the page and the one before and after it, so the next click is in reach.
  // Previous and next stand before the tabs and never move at all.
  let pagesEl = $state(null);
  let pagesRowEl = $state(null);
  let moreLeft = $state(false), moreRight = $state(false);
  function pagesEdges() {
    const nav = pagesEl;
    if (!nav) return;
    moreLeft = nav.scrollLeft > 1;
    moreRight = nav.scrollLeft + nav.clientWidth < nav.scrollWidth - 1;
  }
  $effect(() => {
    void selectedId; void pageList;
    const nav = pagesEl;
    if (!nav) return;
    tick().then(() => {
      const el = nav.querySelector("[aria-current=page]");
      if (!el) { pagesEdges(); return; }
      const before = el.previousElementSibling ?? el, after = el.nextElementSibling ?? el;
      let lo = before.offsetLeft, hi = after.offsetLeft + after.offsetWidth;
      if (hi - lo > nav.clientWidth) { lo = el.offsetLeft; hi = lo + el.offsetWidth; } // no room for three: the page alone
      // Past either end of what must show, room for the edge's fade (28px), so it never lies over the page drawn.
      const fade = hi - lo + 56 <= nav.clientWidth ? 28 : 0;
      let left = nav.scrollLeft;
      if (lo - fade < left) left = lo - fade;
      else if (hi + fade > left + nav.clientWidth) left = hi + fade - nav.clientWidth;
      left = Math.max(0, Math.min(nav.scrollWidth - nav.clientWidth, left));
      if (Math.abs(left - nav.scrollLeft) > 1) nav.scrollTo({ left, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
      pagesEdges();
    });
  });
  $effect(() => {
    const nav = pagesEl;
    if (!nav) return;
    const ro = new ResizeObserver(pagesEdges);
    ro.observe(nav);
    return () => ro.disconnect();
  });
  /** The page before (`-1`) or after (`1`) the one drawn. */
  function stepPage(by) {
    const p = pageList[pageIndex + by];
    if (p) selectPage(p.id);
  }
  // The row stays at the top of the note's column while its text scrolls under it: a place scrolled to (a page
  // chosen, a thread's passage, a search hit) stops below the row, not behind it.
  const underPages = EditorView.scrollMargins.of(() => (pagesRowEl ? { top: pagesRowEl.offsetHeight + 8 } : null));
  const selectedPage = $derived(pageList.find((p) => p.id === selectedId) ?? null);
  const pageIndex = $derived(pageList.findIndex((p) => p.id === selectedId));
  /** The page `id` drawn, the caret at its start (or at `from..to` on it), scrolled to. */
  function selectPage(id, from = null, to = from) {
    if (!view) return;
    const page = pageOf(view.state.doc, id);
    if (!page) return;
    const cap = (n) => Math.max(page.from, Math.min(page.to, n));
    view.dispatch({ effects: choosePage.of(page.id), selection: from == null ? { anchor: page.from } : { anchor: cap(from), head: cap(to) }, scrollIntoView: true });
    pageForm = "";
  }
  /** NOTES-28: a place in the text, from outside the keyboard and the pointer — its page chosen first, then scrolled to. */
  function goTo(from, to = from) {
    if (!view) return;
    const len = view.state.doc.length, a = Math.max(0, Math.min(len, from)), z = Math.max(a, Math.min(len, to));
    const there = isNote ? pagesOf(view.state.doc).find((p) => a >= p.from && z <= p.to) : null;
    if (there) selectPage(there.id, a, z);
    else view.dispatch({ selection: { anchor: a, head: z }, scrollIntoView: true });
  }
  /** One write of the pages — one undo step — the page `id` drawn after it. */
  function pageWrite(changes, id, anchor) {
    if (!view) return;
    undoHere.used(); // EDITOR-26: an undo off the text takes it back
    yUndoMgr?.stopCapturing();
    view.dispatch({ changes, effects: choosePage.of(id), selection: { anchor }, annotations: PageEdit.of(true), scrollIntoView: true });
    yUndoMgr?.stopCapturing();
    pageForm = "";
    pageDraft = "";
  }
  // The menu of what changes the pages: closed by a choice, a press outside it, or Escape.
  let pageMenu = $state(false);
  let pageMenuEl = $state(null);
  $effect(() => {
    if (!pageMenu) return;
    const out = (ev) => { if (!pageMenuEl?.contains(ev.target)) pageMenu = false; };
    const esc = (ev) => { if (ev.key === "Escape") { pageMenu = false; pageMenuEl?.querySelector("[data-action=page-menu]")?.focus(); } };
    document.addEventListener("pointerdown", out, true);
    document.addEventListener("keydown", esc, true);
    return () => { document.removeEventListener("pointerdown", out, true); document.removeEventListener("keydown", esc, true); };
  });
  function openPageForm(kind) {
    pageMenu = false;
    pageForm = kind;
    pageDraft = kind === "Rename page" ? (selectedPage?.title ?? "Page 1") : "";
    tick().then(() => { pageBox?.focus(); pageBox?.select?.(); });
  }
  function closePageForm() { pageForm = ""; pageDraft = ""; }
  $effect(() => {
    if (!pageForm) return;
    return b.keys({ escape: { to: closePageForm, label: "close the page's form", in_inputs: true, only: true } });
  });
  function savePageForm() {
    if (!view || !mayWrite) return;
    if (pageForm === "Remove page") return removePage();
    const title = pageName(pageDraft);
    if (!title) return;
    const doc = view.state.doc, current = pageOf(doc, selectedId);
    if (pageForm === "Rename page" && current) {
      if (current.marker != null) {
        const line = pageLine(current.id, title);
        return pageWrite({ from: current.marker, to: current.markerEnd, insert: line }, current.id, current.from + line.length - (current.markerEnd - current.marker));
      }
      // The first page named: a break at the top of the text.
      const id = crypto.randomUUID(), line = pageLine(id, title);
      return pageWrite({ from: 0, insert: line + "\n" }, id, line.length + 1);
    }
    // A page added at the end; the first page is there even when the note starts empty.
    const id = crypto.randomUUID(), insert = "\n" + pageLine(id, title) + "\n";
    pageWrite({ from: doc.length, insert }, id, doc.length + insert.length);
  }
  /** The page drawn taken away: its break goes, its words join the page before it after a blank line. */
  function removePage() {
    const pages = pagesOf(view.state.doc);
    const k = pages.findIndex((p) => p.id === selectedId);
    if (k < 1) return;
    const page = pages[k];
    pageWrite({ from: page.marker, to: page.markerEnd }, pages[k - 1].id, page.marker);
  }
  // NOTES-28: a link to a passage — `?find=<words>` (a search hit) — opens its page and scrolls to it.
  function findFromAddress() {
    if (!view || !isNote) return;
    const q = new URLSearchParams(location.hash.split("?")[1] ?? "").get("find")?.trim();
    if (!q) return;
    const text = view.state.doc.toString().toLowerCase();
    let at = text.indexOf(q.toLowerCase()), len = q.length;
    if (at < 0) for (const w of q.toLowerCase().split(/\s+/)) { at = text.indexOf(w); len = w.length; if (at >= 0) break; }
    // Never inside a break: its words are no passage.
    if (at >= 0 && !pagesOf(view.state.doc).some((p) => p.marker != null && at >= p.marker && at < p.markerEnd)) goTo(at, at + len);
  }
  $effect(() => {
    if (!isNote) return;
    const heard = () => findFromAddress();
    addEventListener("hashchange", heard);
    return () => removeEventListener("hashchange", heard);
  });

  const BLOCKS = new WeakMap();
  /** `blocks()` of a document, kept per document (a document is immutable); a note with pages, page by page —
   *  a block never runs across a break, and a break is no block. */
  function blocksOf(doc) {
    if (BLOCKS.has(doc)) return BLOCKS.get(doc);
    const pages = isNote ? pagesOf(doc) : [];
    const parsed = pages.length ? pages.flatMap((p) => blocks(doc.sliceString(p.from, p.to)).map((b) => ({ ...b, from: b.from + p.from, to: b.to + p.from }))) : blocks(doc.toString());
    if (pages.length && parsed.some((b) => b.src)) {
      // A tag's `n` counts the tags of the whole body (EDITOR-24's `body.tag`), not of its page.
      const spans = new Map(tagSpans(doc.toString()).map((s) => [s.from, s]));
      for (const b of parsed) if (b.src && spans.has(b.from)) b.src.n = spans.get(b.from).n;
    }
    BLOCKS.set(doc, parsed);
    return parsed;
  }

  /** NOTES-5: under the block that holds a mark's range, the component it places — its card moved, never made
   *  again (note-margin's `placedCard`), so the component is mounted once whichever way the block is drawn;
   *  new props are written on its bound mark in place. Its events are its own: the caret stays out. */
  /** A block that is a list's item: its first line begins with a marker (ticket-view's `LIST`). */
  const ITEM = /^ {0,3}(?:[-*+]|\d{1,9}[.)])(?:\s|$)/;
  // Each mounted editor owns the cards that move between its redrawn blocks.
  const placedCards = new Map();
  class Placed extends WidgetType {
    constructor(m, item = false) { super(); this.m = m; this.item = item; this.key = JSON.stringify([m.mark, m.component, m.version, m.props, m.by, item]); }
    eq(o) { return o.key === this.key; }
    // NOTES-15: under a list's item the card starts where the item's words do (`item`), not at the column's edge.
    toDOM() {
      const d = document.createElement("div");
      d.className = this.item ? "nm-under item" : "nm-under";
      // A press on the card's margin focuses it locally instead of the editor's old caret.
      d.tabIndex = -1;
      d.append(placedCard(placedCards, this.m, doc_id, b));
      return d;
    }
    updateDOM(dom) { if (dom.firstChild?.dataset?.placed !== this.m.mark) return false; dom.className = this.item ? "nm-under item" : "nm-under"; placedCard(placedCards, this.m, doc_id, b); return true; }
    ignoreEvent() { return true; }
    get estimatedHeight() { return 160; }
  }

  /** NOTES-16 (the owner: "When clicking under any component I want the cursor to start under it"): the placed
   *  component (its `.nm-under`) a mousedown at `ev` is under — below its card, and above the first line of
   *  text that follows it (the next block's words, a line of the caret's block) or the editor's end — else null.
   *  On the card itself the click is the component's; between two cards of one passage it is no one's. */
  function underPlaced(v, ev) {
    if (!isNote || ev.button !== 0 || ev.shiftKey || ev.altKey || ev.metaKey || ev.ctrlKey) return null;
    const t = ev.target;
    if (!(t instanceof Element) || !v.contentDOM.contains(t) || t.closest(".nm-placed")) return null;
    const y = ev.clientY;
    let u = null; // the editor's element the click is level with: the last whose top is above it
    for (const c of v.contentDOM.children) { if (c.getBoundingClientRect().top > y) break; u = c; }
    let next = u?.nextElementSibling ?? null;
    if (u && !u.classList.contains("nm-under")) { next = u; u = u.previousElementSibling; }
    if (!u?.classList.contains("nm-under") || next?.classList.contains("nm-under")) return null;
    const card = u.querySelector(":scope > .nm-placed");
    if (!card || y < card.getBoundingClientRect().bottom) return null;
    if (next) {
      const words = document.createTreeWalker(next, NodeFilter.SHOW_TEXT, { acceptNode: (n) => (n.data.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP) }).nextNode();
      let top = next.getBoundingClientRect().top;
      if (words) { const r = document.createRange(); r.selectNodeContents(words); top = r.getClientRects()[0]?.top ?? top; }
      if (y >= top) return null;
    }
    return u;
  }
  /** NOTES-16: the caret on an empty line under the component `u` — in the text, two lines under the last line of
   *  the block it is under (a blank line, then the caret's), so what is typed there is a paragraph of its own:
   *  not the item or paragraph above (a list item's lazy line), and kept from the next block by a blank line.
   *  Newlines are added in the gap only as many as that wants (one edit, one undo); a gap that has them is not
   *  written. The component stays where it was on screen. */
  function lineUnder(v, u) {
    let pos;
    try { pos = v.posAtDOM(u); } catch { return; }
    const doc = v.state.doc, all = blocksOf(doc);
    let k = -1;
    for (let j = 0; j < all.length && all[j].from <= pos; j++) k = j;
    if (k < 0) return;
    const T = all[k].to, next = k + 1 < all.length ? all[k + 1].from : doc.length;
    const n = (doc.sliceString(T, next).match(/\n/g) ?? []).length;
    const add = Math.max(0, (k + 1 < all.length ? 4 : 2) - n);
    const changes = add ? { from: T + (n ? 1 : 0), insert: "\n".repeat(add) } : [];
    const caret = v.state.changes(changes).apply(doc).line(doc.lineAt(T).number + 2).from;
    // Keep the clicked gap visible while the caret enters the blank line.
    const scroll = scrollerOf(v.dom), top = scroll.scrollTop;
    v.focus();
    yUndoMgr?.stopCapturing();
    v.dispatch({ changes, selection: { anchor: caret }, effects: focusFx.of(true), scrollIntoView: false, annotations: Pin.of({ scroll, top }) });
    yUndoMgr?.stopCapturing(); // what is typed next is its own step
  }

  /** NOTES-5: under the caret's block, the lines of state of the marks it holds. NOTES-11: under the line each
   *  mark's range ends on (one of these per such line), so a line typed after it is drawn below them all. */
  class MarkStates extends WidgetType {
    constructor(marks, n) { super(); this.marks = marks.filter((m) => m.label); this.n = n; this.key = JSON.stringify([n, this.marks.map((m) => [m.mark, m.by, m.label])]); }
    eq(o) { return o.key === this.key; }
    toDOM() { const d = document.createElement("div"); d.className = "nm-states"; for (const m of this.marks) d.append(stateLine(m, this.n)); return d; }
    ignoreEvent() { return true; }
  }

  /** NOTES-11: where a note's picture is drawn from — `media:<hash>` the shell's `/media/<hash>`, an http(s) address itself. */
  const pictureSrc = (url) => {
    const m = /^\s*media:([0-9a-fA-F]{64})\s*$/.exec(url ?? "");
    if (m) return `${location.origin}/media/${m[1].toLowerCase()}`;
    return /^https?:\/\//i.test((url ?? "").trim()) ? url.trim() : null;
  };
  /** NOTES-11 (the owner: "I would also like to see the image as I talk"): the pictures written on a line of the
   *  caret's block, drawn above that line, so the line's words are under them. A click opens one large
   *  (image-zoom hears it: the widget is `data-zoomable`); the caret stays where it was. */
  class Pictures extends WidgetType {
    constructor(pics) { super(); this.pics = pics; this.key = JSON.stringify(pics); }
    eq(o) { return o.key === this.key; }
    toDOM(v) {
      const d = document.createElement("div");
      d.className = "eb-pics";
      d.dataset.field = "pictures";
      d.setAttribute("data-zoomable", "");
      for (const p of this.pics) {
        const img = document.createElement("img");
        img.className = "eb-pic";
        img.alt = p.alt;
        img.src = p.src;
        img.addEventListener("load", () => v.requestMeasure());
        d.append(img);
      }
      d.addEventListener("mousedown", (ev) => { if (ev.button === 0) ev.preventDefault(); });
      return d;
    }
    ignoreEvent() { return true; }
    get estimatedHeight() { return 160; }
  }
  /** NOTES-11: in a drawn paragraph of a note, a picture written after words on its line is moved (in the drawing,
   *  never the text) to that line's start: its line's words are all drawn under it. */
  function picturesFirst(el) {
    for (const img of el.querySelectorAll(".blk-in :is(p, li) > img")) {
      let before = null, words = false;
      for (let at = img.previousSibling; at; at = at.previousSibling) {
        if (at.nodeType === 3) {
          const nl = at.data.lastIndexOf("\n");
          if (nl >= 0) { if (at.data.slice(nl + 1).trim()) { words = true; before = at.splitText(nl + 1); } break; }
          if (at.data.trim()) words = true;
        } else if (at.nodeName === "BR" || at.nodeName === "IMG") break;
        else if (at.textContent.trim()) words = true;
        before = at;
      }
      if (words && before) img.parentNode.insertBefore(img, before);
    }
  }

  class Bullet extends WidgetType {
    toDOM() { const s = document.createElement("span"); s.className = "eb-bullet"; s.textContent = "•"; return s; }
    eq() { return true; }
    ignoreEvent() { return false; }
  }

  /** The decorations of `state`: each block the caret is not in drawn; in the caret's, the markdown formed. */
  function surface(state) {
    const all = blocksOf(state.doc);
    const defs = refDefs(state.doc.toString());
    const focus = state.field(focused);
    const ranges = state.selection.ranges;
    const hands = state.field(handed);
    const out = [];
    const shown = [];
    // NOTES-28: everything but the page drawn is hidden, its breaks with it.
    const page = pageNow(state);
    if (page?.from > 0) out.push(Decoration.replace({ block: true, inclusive: false }).range(0, page.from));
    if (page && page.to < state.doc.length) out.push(Decoration.replace({ block: true, inclusive: false }).range(page.to, state.doc.length));
    for (let k = 0; k < all.length; k++) {
      const blk = all[k];
      if (page && (blk.from < page.from || blk.from > page.to)) continue;
      const end = Math.min(page ? page.to : state.doc.length, k + 1 < all.length ? all[k + 1].from - 1 : state.doc.length);
      // NOTES-5: the marks the block holds — drawn in its drawing, or (the caret's) its dot and lines of state.
      const marks = isNote ? marksIn(state, blk.from, end) : [];
      const here = focus && ranges.some((r) => r.from <= end && r.to >= blk.from);
      // NOTES-5: a component a mark places, under the block its range ends in — never in the text. NOTES-16: in the
      // caret's block, right under its last line of text (`blk.to`), so the blank lines after it — the line a click
      // under the component starts (`lineUnder`) — are drawn below the component, not above it.
      for (const m of marks) if (m.component && m.version && m.ends) out.push(Decoration.widget({ widget: new Placed(m, ITEM.test(blk.text)), block: true, side: 2 }).range(here ? blk.to : end));
      if (here) {
        shown.push([blk.from, end]);
        if (marks.length) {
          out.push(Decoration.line({ class: "nm-dot" }).range(state.doc.lineAt(blk.from).from));
          // NOTES-11: each mark's line of state under the line its range ends on; one that ends past the block, in the block it ends in.
          const byLine = new Map();
          for (const m of marks) if (m.label && m.ends) { const at = state.doc.lineAt(blk.from + Math.max(m.a, m.z - 1)).to; byLine.set(at, [...(byLine.get(at) ?? []), m]); }
          for (const [at, ms] of byLine) out.push(Decoration.widget({ widget: new MarkStates(ms, k + 1), block: true, side: 1 }).range(at));
        }
        continue;
      }
      let hand = null;
      hands.between(blk.from, end, (_f, _t, d) => { hand = d.spec.attributes?.["data-hand"] ?? hand; });
      out.push(Decoration.replace({ widget: new Drawn(blk, defs, hand, marks, k + 1), block: true }).range(blk.from, end));
    }
    if (shown.length) out.push(...formed(state, shown));
    return Decoration.set(out, true);
  }

  /** The markdown of the shown blocks formed in place: a class per formed thing, marks hidden off the caret's line. */
  function formed(state, shown) {
    const out = [];
    const sel = state.selection.main;
    const caretLine = state.doc.lineAt(sel.head).number;
    const inShown = (pos) => shown.some(([a, z]) => pos >= a && pos <= z);
    const touches = (from, to) => sel.from <= to && sel.to >= from;
    const lineOf = (pos) => state.doc.lineAt(pos);
    const hide = (from, to) => { if (to > from) out.push(Decoration.replace({}).range(from, to)); };
    const mark = (from, to, cls, attrs) => { if (to > from) out.push(Decoration.mark({ class: cls, ...(attrs ? { attributes: attrs } : {}) }).range(from, to)); };
    const pics = new Map(); // NOTES-11: a line's start → the pictures written on it
    const lines = (from, to, cls) => { for (let l = lineOf(from); ; l = lineOf(l.to + 1)) { out.push(Decoration.line({ class: cls }).range(l.from)); if (l.to >= to || l.to + 1 > state.doc.length) break; } };
    for (const [a, z] of shown) syntaxTree(state).iterate({
      from: a, to: z,
      enter(ref) {
        if (!inShown(ref.from)) return;
        const name = ref.name;
        const h = /^(ATX|Setext)Heading([1-6])$/.exec(name);
        if (h) {
          const l = lineOf(ref.from);
          out.push(Decoration.line({ class: `eb-h eb-h${h[2]}` }).range(l.from));
          if (l.number !== caretLine) for (const m of ref.node.getChildren("HeaderMark")) hide(m.from, Math.min(ref.to, m.to + (state.doc.sliceString(m.to, m.to + 1) === " " ? 1 : 0)));
          return;
        }
        switch (name) {
          case "Emphasis": case "StrongEmphasis": case "Strikethrough": case "InlineCode": {
            const ms = ref.node.getChildren(name === "Strikethrough" ? "StrikethroughMark" : name === "InlineCode" ? "CodeMark" : "EmphasisMark");
            const cls = name === "Emphasis" ? "eb-em" : name === "StrongEmphasis" ? "eb-strong" : name === "Strikethrough" ? "eb-strike" : "eb-code";
            if (ms.length >= 2) mark(ms[0].to, ms[ms.length - 1].from, cls); else mark(ref.from, ref.to, cls);
            if (!touches(ref.from, ref.to)) for (const m of ms) hide(m.from, m.to);
            return;
          }
          case "Link": case "Image": {
            const node = ref.node;
            const url = node.getChild("URL");
            const href = url ? state.doc.sliceString(url.from, url.to) : "";
            const marks = node.getChildren("LinkMark");
            const text = marks.length >= 2 ? [marks[0].to, marks[1].from] : null;
            // NOTES-11: a note's picture drawn above its line while the caret is in the block; its source hidden
            // until the caret touches it, so the line's words stand alone under it.
            const pic = name === "Image" && isNote ? pictureSrc(href) : null;
            if (pic) {
              const at = lineOf(ref.from).from;
              pics.set(at, [...(pics.get(at) ?? []), { src: pic, alt: text ? state.doc.sliceString(text[0], text[1]) : "" }]);
              if (!touches(ref.from, ref.to)) { hide(ref.from, ref.to); return false; }
            }
            if (text) mark(text[0], text[1], name === "Link" ? "eb-link" : "eb-alt", href ? { title: href } : null);
            if (!touches(ref.from, ref.to)) {
              for (const m of marks) hide(m.from, m.to);
              if (url) hide(url.from, url.to);
              for (const m of node.getChildren("LinkTitle")) hide(m.from, m.to);
            }
            return false;
          }
          case "ListMark": {
            const l = lineOf(ref.from);
            if (l.number !== caretLine && /^[-*+]$/.test(state.doc.sliceString(ref.from, ref.to))) out.push(Decoration.replace({ widget: new Bullet() }).range(ref.from, ref.to));
            else mark(ref.from, ref.to, "eb-mk");
            return;
          }
          case "ListItem": lines(ref.from, ref.to, "eb-li"); return;
          case "Blockquote": {
            lines(ref.from, ref.to, "eb-quote");
            for (const m of ref.node.getChildren("QuoteMark")) mark(m.from, m.to, "eb-mk");
            return;
          }
          case "FencedCode": {
            const first = lineOf(ref.from), last = lineOf(ref.to);
            // EDITOR-12: each line's leading whitespace, the hanging indent its wrapped rows keep on a phone.
            for (let l = first; ; l = lineOf(l.to + 1)) {
              let ind = 0;
              for (const ch of l.text) { if (ch === " ") ind++; else if (ch === "\t") ind += 4; else break; }
              out.push(Decoration.line({ class: "eb-fence", attributes: { style: `--ind: ${Math.min(ind, 8)}` } }).range(l.from));
              if (l.number >= last.number || l.to + 1 > state.doc.length) break;
            }
            out.push(Decoration.line({ class: "eb-fence-first" }).range(first.from));
            out.push(Decoration.line({ class: "eb-fence-last" }).range(last.from));
            for (const m of ref.node.getChildren("CodeMark")) mark(m.from, m.to, "eb-mk");
            for (const m of ref.node.getChildren("CodeInfo")) mark(m.from, m.to, "eb-info");
            const info = ref.node.getChild("CodeInfo"), body = ref.node.getChild("CodeText");
            if (info && body) for (const r of paintOf(state.doc.sliceString(info.from, info.to), state.doc.sliceString(body.from, body.to))) mark(body.from + r.from, body.from + r.to, r.cls);
            return false;
          }
          case "HorizontalRule": mark(ref.from, ref.to, "eb-mk"); return;
          case "HTMLBlock": lines(ref.from, ref.to, "eb-html"); return false;
          case "HTMLTag": mark(ref.from, ref.to, "eb-tag"); return;
          case "Table": lines(ref.from, ref.to, "eb-table"); return false;
          case "Escape": mark(ref.from, ref.from + 1, "eb-mk"); return;
          default: return;
        }
      },
    });
    for (const [at, list] of pics) out.push(Decoration.widget({ widget: new Pictures(list), block: true, side: -1 }).range(at));
    return out;
  }

  const drawn = StateField.define({
    create: surface,
    update(deco, tr) { return tr.docChanged || tr.selection || tr.effects.some((e) => e.is(focusFx) || e.is(handAdd) || e.is(handClear) || e.is(repaint) || e.is(choosePage) || e.is(setNoteMarks)) ? surface(tr.state) : deco; },
    provide: (f) => EditorView.decorations.from(f),
  });
  const look = EditorView.theme({
    "&": { backgroundColor: "transparent", color: "var(--ink)" },
    ".cm-content": { padding: "0 0 24px", caretColor: "var(--ink)", fontFamily: "var(--sans)", fontSize: "14px", lineHeight: "1.55", whiteSpace: "pre-wrap" },
    ".cm-line": { padding: "0" },
    "&.cm-focused": { outline: "none" },
    ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--ink)" },
    ".cm-scroller": { fontFamily: "inherit", overflow: "visible", lineHeight: "inherit" },
    ".cm-placeholder": { color: "var(--muted)" },
  });

  // ── keys: bold, italic, a link ───────────────────────────────────────────
  /** Wrap the selection in `mk` (or take it off when it is already wrapped). */
  const wrapWith = (mk) => (v) => {
    v.dispatch(v.state.changeByRange((r) => {
      const n = mk.length;
      const before = v.state.sliceDoc(r.from - n, r.from), after = v.state.sliceDoc(r.to, r.to + n);
      if (before === mk && after === mk) return { changes: [{ from: r.from - n, to: r.from }, { from: r.to, to: r.to + n }], range: EditorSelection.range(r.from - n, r.to - n) };
      return { changes: [{ from: r.from, insert: mk }, { from: r.to, insert: mk }], range: EditorSelection.range(r.from + n, r.to + n) };
    }));
    return true;
  };
  function linkKey(v) {
    const r = v.state.selection.main;
    const label = v.state.sliceDoc(r.from, r.to) || "link";
    const url = "https://";
    v.dispatch({ changes: { from: r.from, to: r.to, insert: `[${label}](${url})` }, selection: { anchor: r.from + label.length + 3, head: r.from + label.length + 3 + url.length } });
    return true;
  }

  // EDITOR-13: the editor's commands are declared to the engine (FRAME-36's bus.keys), which takes
  // the press at the window before anything else — CodeMirror, the page, the browser — hears it, in
  // every focus; from there each is dispatched into CodeMirror when the caret is in it. So ctrl+s
  // saves whatever has focus (the browser's save dialog never opens), ctrl+b / ctrl+i / ctrl+k are
  // never the browser's bookmarks or address bar, and ctrl+k off the text is the palette's jump.
  // `meta+` twins are CodeMirror's `Mod-` on macOS. Plain keys (the arrows, escape, typing) stay
  // CodeMirror's own keymap.
  const inText = () => (view?.hasFocus ? view : null);
  const save = () => { flush(); flushTitle(); };
  const inEditor = (run) => () => { const v = inText(); if (v) run(v); };
  const link = () => { const v = inText(); if (v) linkKey(v); else b.emit("palette.open", {}); };
  const commands = {};
  for (const mod of ["ctrl", "meta"]) {
    commands[`${mod}+s`] = { to: save, label: "save now", only: true };
    commands[`${mod}+b`] = { to: inEditor(wrapWith("**")), label: "bold" };
    commands[`${mod}+i`] = { to: inEditor(wrapWith("*")), label: "italic" };
    commands[`${mod}+k`] = { to: link, label: "a link (in the text; elsewhere, jump to a ticket)", only: true };
    commands[`${mod}+enter`] = { to: inEditor(() => openAsk()), label: "ask an agent about the selection" };
    // EDITOR-26: undo and redo in every focus (`undoKey`, above): in the text, after Escape, on a button.
    // The engine takes the press before CodeMirror, so its own Mod-z never runs too: one press, one step.
    commands[`${mod}+z`] = { to: () => undoKey(false), label: "undo", only: true };
    commands[`${mod}+shift+z`] = { to: () => undoKey(true), label: "redo", only: true };
  }
  commands["ctrl+y"] = { to: () => undoKey(true), label: "redo", only: true };
  if (!visiting) b.keys(commands);
  // A note's undo is its CRDT's (Yjs's UndoManager, y-codemirror.next's commands); a ticket's CodeMirror's history.
  const yUndo = yUndoManagerKeymap.find((k) => k.key === "Mod-z").run, yRedo = yUndoManagerKeymap.find((k) => k.key === "Mod-Shift-z").run;
  const undoHere = editorHere({ view: () => view, step: (redo) => { if (view) (isNote ? (redo ? yRedo : yUndo) : (redo ? cmRedo : cmUndo))(view); } });
  $effect(() => () => undoHere.gone());

  // ── EDITOR-5, EDITOR-10: anything from outside ───────────────────────────
  // A file of any kind and size, a URL alone, pasted HTML, an image from another tab: media-ingest's,
  // kept for the doc (V2-29) or the ticket this surface writes.
  const media = ingest({ bus: b, owner: isNote ? { note: doc_id } : { ticket: doc_id } });

  // ── EDITOR-6: write in at the owner's request ────────────────────────────
  // A selection and one line become a question on the ticket, queued now. An outside amend while a
  // request is open marks the lines it changed (a drawn block holding one, the block) with whose hand
  // it was, until a click accepts them (which closes the requests) or an edit takes the mark off.
  let requests = $state([]);
  let hand = $state(null);
  let hasSelection = $state(false);
  let asking = $state(null); // { a, b, text, top } while the line is open
  let askTo = $state(""); // V2-30: a note's question to anyone (""), or to an agent ("agent")
  let marginTick = $state(0); // V2-30: bumped when the text or its layout moved, for the margin
  let marginFrame = null;
  const moved = () => { if (!marginFrame) marginFrame = requestAnimationFrame(() => { marginFrame = null; marginTick++; b.emit("note.text.layout",{note:doc_id}); }); };
  let instruction = $state("");
  let askRefused = $state("");
  let askBox = $state(null);
  const handAdd = StateEffect.define({ map: (v, m) => ({ ...v, at: v.at.map((p) => m.mapPos(p)) }) });
  const handClear = StateEffect.define();
  const handed = StateField.define({
    create: () => Decoration.none,
    update(deco, tr) {
      deco = deco.map(tr.changes);
      if (tr.docChanged && !tr.annotation(Outside)) tr.changes.iterChangedRanges((_a, _b, from, to) => {
        const a = tr.state.doc.lineAt(from).from, z = tr.state.doc.lineAt(to).from;
        deco = deco.update({ filter: (f) => f < a || f > z });
      });
      for (const e of tr.effects) {
        if (e.is(handClear)) deco = Decoration.none;
        else if (e.is(handAdd)) deco = deco.update({ add: e.value.at.map((p) => Decoration.line({ class: "eb-hand", attributes: { "data-hand": e.value.who } }).range(p)), sort: true });
      }
      return deco;
    },
    provide: (f) => EditorView.decorations.from(f),
  });
  function openAsk() {
    if (!view || !wrap) return false;
    const sel = view.state.selection.main;
    if (sel.empty) return false;
    const d = view.state.doc;
    const coords = view.coordsAtPos(sel.to);
    const box = wrap.getBoundingClientRect();
    asking = { a: d.lineAt(sel.from).number, b: d.lineAt(sel.to).number, from: sel.from, to: sel.to, text: view.state.sliceDoc(sel.from, sel.to), top: (coords?.bottom ?? box.top) - box.top + 4 };
    instruction = "";
    askRefused = "";
    tick().then(() => askBox?.focus());
    return true;
  }
  async function sendAsk() {
    const what = instruction.trim();
    if (!asking || !what) return;
    askRefused = await askSelection(asking, what, askTo);
    if (!askRefused) { asking = null; if (isNote) view?.focus(); }
  }
  async function askSelection(range, what, recipient, exact = false) {
    if (isNote) {
      const chars = pos => [...view.state.sliceDoc(0, pos)].length;
      const r = await b.call("notes.ask", { id: doc_id, from: chars(range.from), to: chars(range.to), text: what, to_whom: recipient || undefined });
      return r.ok && r.events?.some(e => e.type === "asked") ? "" : said(r.ok ? { message: r.events?.[0]?.message ?? r.events?.[0]?.type } : r);
    }
    const where = range.a === range.b ? `line ${range.a}` : `lines ${range.a}–${range.b}`;
    const quoted = range.text.replace(/\s+/g, " ").trim();
    // Ticket inputs cap their question at 4 KiB. The offsets identify the entire passage, including repeated text.
    const offsets = exact ? ` (UTF-16 offsets ${range.from}..${range.to})` : "";
    const question = `${what} — ${where}${offsets}: «${quoted.length > 200 ? quoted.slice(0, 200) + "…" : quoted}»`;
    if (dirty) await flush();
    if (dirty || !view) return "Save the ticket before asking about this passage.";
    if (exact && view.state.sliceDoc(range.from, range.to) !== range.text) return "The selection has changed. Select the passage again.";
    const asked = await b.call("tickets.inputs.ask", { ticket: doc_id, question });
    const input = asked.events?.find(e => e.type === "input_changed")?.input?.id;
    if (!asked.ok || !input) return said(asked);
    const queued = await b.call("tickets.queue", { id: doc_id, urgency: "now", reason: "an agent is asked to write in", input: [input] });
    requests.push({ input, where, state: queued.ok ? "asked" : "refused", said: queued.ok ? "" : String(queued.message ?? "refused") });
    return "";
  }
  async function accept() {
    view?.dispatch({ effects: handClear.of(null) });
    hand = null;
    for (const r of requests.filter((x) => x.state === "answered" || x.state === "asked")) {
      const c = await b.call("tickets.inputs.close", { ticket: doc_id, input: r.input });
      r.state = c.ok ? "accepted" : "refused";
      r.said = c.ok ? "" : String(c.message ?? "refused");
    }
  }
  $effect(() => {
    if (!asking) return;
    return b.keys({
      escape: { to: () => { asking = null; view?.focus(); }, label: "close the request", in_inputs: true, only: true },
      "ctrl+enter": { to: sendAsk, label: "ask an agent", in_inputs: true, only: true },
    });
  });

  let picker = $state(null);
  function picked(ev) {
    if (view && ev.currentTarget.files?.length) {
      view.focus();
      for (const f of ev.currentTarget.files) media.upload(view, f, view.state.selection.main.head, true);
    }
    ev.currentTarget.value = "";
  }

  // NOTES-21: a file kept already, from menger's picker.
  let picking = null;
  function openPicker() {
    picking = `editor-${doc_id}-${Date.now()}`;
    b.emit("media.pick", { token: picking, owner: isNote ? { note: doc_id } : { ticket: doc_id } });
  }
  b.on("media.picked", (d) => {
    if (!picking || d?.token !== picking) return;
    picking = null;
    if (d.file && view) { media.insert(view, d.file, view.state.selection.main.head); view.focus(); }
  });

  // ── EDITOR-24: a tag's own state, saved through this editor ──────────────
  b.on("body.tag", async (d) => {
    if (!d || d.kind !== (isNote ? "note" : "ticket") || String(d.id) !== String(doc_id) || !view) return;
    const done = (ok, message = "") => b.emit("body.tag.done", { token: d.token, ok, message });
    const s = tagSpans(doc()).filter((x) => x.name === d.name)[Number(d.n)];
    if (!s) return done(false, `the body no longer holds this <${d.name}>: nothing saved`);
    if (s.text !== d.was) return done(false, "this was changed since it was drawn (someone else's edit): nothing saved");
    wroteOwn(d.next);
    undoHere.used(); // EDITOR-26: an undo off the text takes this save back
    view.dispatch({ changes: { from: s.from, to: s.to, insert: d.next }, scrollIntoView: false });
    if (isNote) return done(true); // the CRDT has it
    await flush();
    if (state.kind === "refused") done(false, state.text); else done(true);
  });

  /** EDITOR-24 (the owner, 2026-11-11: "pin the flag at run time and a test"): the editor draws the whole
   *  document, as the read page does — find-in-page reaches every block and a frame scrolled away keeps its
   *  state. CodeMirror draws its window and 1,000 px around it and has no setting for more; what it does
   *  have is `viewState.printing`, its own switch for "no viewport limiting" while the browser prints, which
   *  it sets and clears itself. Held true here. The field is CodeMirror's own, not its interface: when an
   *  upgrade moves it, nothing is pinned, the surface says `data-draws="window"` and
   *  tests/pages/editor.mjs's the_editor_draws_the_whole_document goes red. */
  function drawWhole(v) {
    const vs = v.viewState;
    if (!vs || typeof vs.printing !== "boolean") { host.dataset.draws = "window"; console.error("editor-body: CodeMirror's viewState.printing is gone — the editor draws its window only (EDITOR-24)"); return; }
    Object.defineProperty(vs, "printing", { get: () => true, set() {}, configurable: true });
    host.dataset.draws = "whole";
    v.requestMeasure();
  }

  let yUndoMgr = null; // a note's CRDT undo (NOTES-16: a click's line is a step of its own)
  let foldMenu;
  // The application has one right-click handler and one menu (ticket-menu's; owner, 2026-12-06: "merge the
  // two right click menus into one"). A passage's actions are not a menu of their own: the claim answers
  // them as a group, drawn first in that menu; one that needs typing (a summary, a comment) then opens its
  // field alone, where the right click was (note-fold-menu).
  $effect(() => { if (!visiting) return claimRightClick(foldSelection,"note editor"); });
  function componentPlacement(node) {
    function offer(event) {
      if (!isNote || !view || !synced || replaying) return;
      const editor = view;
      const pos = editor.posAtCoords({x:event.detail.clientX,y:event.detail.clientY}) ?? editor.state.selection.main.head;
      const selection = editor.state.selection.main;
      const range = !selection.empty && selection.from <= pos && pos <= selection.to ? selection : editor.state.doc.lineAt(pos);
      const start = Y.createRelativePositionFromTypeIndex(ytext,range.from,0);
      const end = Y.createRelativePositionFromTypeIndex(ytext,range.to,-1);
      event.detail.place = async ({name,version}) => {
        if (!/^[a-z][a-z0-9-]{0,95}$/.test(name) || !/^[0-9a-f]{64}$/.test(version)) throw new Error("Invalid component version.");
        if (sending) await sending;
        if (outbox.length) await send();
        if (!node.isConnected || view !== editor) throw new Error("This note has closed.");
        if (outbox.length || sending) throw new Error("The note is still saving. Try again.");
        const a = Y.createAbsolutePositionFromRelativePosition(start,ydoc)?.index;
        const z = Y.createAbsolutePositionFromRelativePosition(end,ydoc)?.index;
        if (a == null || z == null) throw new Error("The passage has changed. Choose a new position.");
        if (range.from === range.to) {
          // A blank line has no characters for notes.mark to anchor to. Pin the same version in the body.
          editor.dispatch({changes:{from:a,insert:'\n\n<canvas-content data-placed="'+name+'" data-pin="'+version+'"></canvas-content>\n\n'}});
          return;
        }
        if (a >= z) throw new Error("The passage has been removed.");
        const chars = offset => [...editor.state.sliceDoc(0,offset)].length;
        const result = await b.call("notes.mark",{id:doc_id,from:chars(a),to:chars(z),component:name,version});
        if (!result.ok || !result.events?.some(e => e.type === "marked"))
          throw new Error(result.message || result.events?.[0]?.message || "Could not place this component.");
      };
    }
    node.addEventListener("menger:place-component",offer);
    return {destroy(){node.removeEventListener("menger:place-component",offer);}};
  }
  function foldSelection(ev) {
    if (!view || ev.altKey || (ev.shiftKey && ev.button === 2) || !view.contentDOM.contains(ev.target)) return;
    const selected = view.state.selection.main;
    const keyboard = ev.clientX === 0 && ev.clientY === 0;
    const hit = keyboard ? selected.head : view.posAtCoords({ x: ev.clientX, y: ev.clientY });
    if (hit == null) return;
    const onSelection = !selected.empty && hit >= selected.from && hit <= selected.to && !!view.state.sliceDoc(selected.from, selected.to).trim();
    let { from, to } = selected;
    if (!onSelection) {
      if (!isNote || ev.target.closest?.("a, button, input, textarea, select, [role=button]")) return;
      const block = ev.target.closest?.("[data-block]");
      if (block?.widget instanceof Drawn) {
        from = view.posAtDOM(block);
        to = Math.min(view.state.doc.length, from + block.widget.text.length);
      } else {
        ({ from, to } = view.state.doc.lineAt(hit));
      }
    }
    const text = view.state.sliceDoc(from, to);
    const box = view.coordsAtPos(from);
    // Relative positions keep the selected characters anchored while the summary is being named.
    const start = isNote ? Y.createRelativePositionFromTypeIndex(ytext, from, 0) : null;
    const end = from === to ? start : isNote ? Y.createRelativePositionFromTypeIndex(ytext, to, -1) : null;
    const original = view.state.sliceDoc(from, to);
    function selection() {
      if (!view) return null;
      const a = start ? Y.createAbsolutePositionFromRelativePosition(start, ydoc)?.index : from;
      const z = end ? Y.createAbsolutePositionFromRelativePosition(end, ydoc)?.index : to;
      if (a == null || z == null || (from === to ? a > z : a >= z) || z > view.state.doc.length) return null;
      const content = view.state.sliceDoc(a, z);
      if (!isNote && content !== original) return null;
      return { from: a, to: z, text: content, a: view.state.doc.lineAt(a).number, b: view.state.doc.lineAt(z).number };
    }
    async function request(prompt, recipient) {
      // An anchor on the server can only address a local edit after its CRDT update arrives.
      if (isNote) {
        if (sending) await sending;
        if (outbox.length) await send();
        if (outbox.length || sending) return "The note is still saving. Try again when it is saved.";
      }
      const range = selection();
      return range ? askSelection(range, prompt, recipient, true) : "The selection has changed. Select the passage again.";
    }
    function collapse(summary) {
      const range = selection();
      if (!range) return false;
      const { from: a, to: z } = range;
      const escape = (value) => value.replaceAll("&", "&amp;").replaceAll('"', "&quot;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
      const before = view.state.sliceDoc(Math.max(0, a - 2), a);
      const after = view.state.sliceDoc(z, Math.min(z + 2, view.state.doc.length));
      const lead = !before || before.endsWith("\n\n") ? "" : before.endsWith("\n") ? "\n" : "\n\n";
      const tail = !after || after.startsWith("\n\n") ? "" : after.startsWith("\n") ? "\n" : "\n\n";
      const opening = lead + '<m-details summary="' + escape(summary) + '">\n\n';
      const closing = "\n\n</m-details>" + tail;
      // Closing the popover restores the editor's focus. Leave edit mode to show the disclosure.
      view.contentDOM.blur();
      yUndoMgr?.stopCapturing();
      view.dispatch({ changes: [{ from: a, insert: opening }, { from: z, insert: closing }],
        selection: { anchor: a }, effects: focusFx.of(false), userEvent: "input.fold" });
      yUndoMgr?.stopCapturing();
      requestAnimationFrame(() => {
        if (!view || view.hasFocus) return;
        for (const block of view.dom.querySelectorAll(".blk.det")) {
          if (view.posAtDOM(block) === a + lead.length) {
            block.querySelector(".det-mark")?.focus({ preventScroll: true });
            break;
          }
        }
      });
      return true;
    }
    const x = keyboard ? box?.left ?? 0 : ev.clientX, y = keyboard ? box?.bottom ?? 0 : ev.clientY;
    const acts = {
      owner: isNote ? {note:doc_id} : {ticket:doc_id},
      collapse: onSelection && isNote ? collapse : null,
      request: onSelection ? prompt => request(prompt, "agent") : null,
      comment: isNote ? body => request(body, "") : null,
    };
    const items = [];
    if (acts.collapse) items.push({ id: "collapse", label: "Collapse selection…", run: () => foldMenu.open(text, x, y, acts, "collapse") });
    if (acts.comment) items.push({ id: "comment", label: "Add comment…", run: () => foldMenu.open(text, x, y, acts, "comment") });
    if (acts.request) {
      items.push({ id: "ai-summary", label: "AI summary", run: () => foldMenu.open(text, x, y, acts, "send", SUMMARY) });
      items.push({ id: "reorganize", label: "Reorganize selection", run: () => foldMenu.open(text, x, y, acts, "send", REORGANIZE) });
    }
    if (foldMenu.hasCanvas()) items.push({ id: "open-canvas", label: "Open canvas", run: () => foldMenu.openCanvas() });
    return items.length ? { label: onSelection ? "the selection" : "the line", items } : false;
  }
  function init(tk) {
    acked = isNote ? null : tk.body;
    view = new EditorView({
      parent: host,
      dispatchTransactions: dispatched,
      state: EditorState.create({
        doc: isNote ? ytext.toString() : tk.body,
        // NOTES-28: a note with pages opens on its first, the caret at its words.
        selection: isNote ? { anchor: pagesIn(ytext.toString())[0]?.from ?? 0 } : undefined,
        extensions: [
          isNote ? yCollab(ytext, aware, { undoManager: (yUndoMgr = new Y.UndoManager(ytext)) }) : history(),
          isNote ? keymap.of(yUndoManagerKeymap) : [],
          isNote ? [pageId, withinPage, underPages, threadMarks] : [],
          isNote ? noteMarks : [],
          keymap.of([
            // EDITOR-13: no modified key here — save, bold, italic, a link and ask are the engine's (`commands`).
            { key: "ArrowDown", run: (v) => vertical(v, true) },
            { key: "ArrowUp", run: (v) => vertical(v, false) },
            { key: "Escape", run: (v) => { v.contentDOM.blur(); return true; } },
            ...markdownKeymap, indentWithTab, ...defaultKeymap, ...(isNote ? [] : historyKeymap),
          ]),
          markdownSupport({ base: markdownLanguage }),
          EditorView.lineWrapping,
          focused,
          handed,
          drawn,
          visiting ? [EditorView.editable.of(false), EditorState.readOnly.of(true)] : media.extension,
          look,
          placeholder("Write here — # a heading, - a list, **bold**; it saves as you type"),
          EditorView.updateListener.of((u) => {
            if (isNote && (u.docChanged || u.selectionSet || u.transactions.some((tr) => tr.effects.some((e) => e.is(choosePage))))) pagesSaid(u.state);
            if (u.selectionSet || u.focusChanged || u.geometryChanged || u.docChanged) place?.changed();
            if (u.selectionSet) hasSelection = !u.state.selection.main.empty;
            if (u.focusChanged && u.view.hasFocus !== u.state.field(focused)) queueMicrotask(() => view?.dispatch({ effects: focusFx.of(view.hasFocus) }));
            if (u.focusChanged && u.view.hasFocus) undoHere.used(); // EDITOR-26: the editor an undo off the text is for
            if (u.docChanged && !u.transactions.some((tr) => tr.annotation(Outside))) edited();
            if (isNote && (u.docChanged || u.geometryChanged || u.viewportChanged)) moved();
          }),
          EditorView.domEventHandlers({
            blur: () => {
              // Removing the focused editor during a swap also blurs it. Its teardown
              // flushes outstanding text; a normal blur flushes after the DOM update.
              if (dirty || pending !== null) queueMicrotask(() => { if (view && (dirty || pending !== null)) flush(); });
              return false;
            },
            click: (ev) => { if (ev.target?.closest?.(".eb-hand")) accept(); return false; },
          }),
          EditorView.contentAttributes.of({ "data-field": "body-source", "aria-label": "the body" }),
        ],
      }),
    });
    if (isNote) host.inkText = { nearest:nearestGlyph, at:glyphAt };
    host.editorView = view; // the page tests read the document and the caret through it
    // NOTES-16: a click under a placed component, heard before CodeMirror (which a click on the component's
    // block never reaches, and a click in the editor's end would put at the passage's last line).
    const v = view;
    v.dom.addEventListener("mousedown", (ev) => { const u = underPlaced(v, ev); if (!u) return; ev.preventDefault(); ev.stopPropagation(); lineUnder(v, u); }, true);
    // The owner: "fix the issue when clicking an interactive element on a note before any text that scrolls me to the
    // top of the note". A press on a drawn thing that is used where it is (an image that zooms, a card, a placed
    // component's surface) and takes no focus of its own would put the browser's focus in the editor, whose caret,
    // never placed, is the note's start: that unit was shown as its source and scrolled into sight (`hold`), at once
    // or when the zoom closed and gave the focus back. Unless a block's own press entered it (`enter`, which
    // prevents the default), the focus stays where it was; a control that takes the focus still does.
    v.contentDOM.addEventListener("mousedown", (ev) => {
      if (ev.button !== 0 || ev.defaultPrevented || v.hasFocus) return;
      const t = ev.target, w = t instanceof Element ? t.closest("[contenteditable=false]") : null;
      if (!w || !v.contentDOM.contains(w) || w.contains(t.closest(TAKES_FOCUS))) return;
      ev.preventDefault();
    });
    drawWhole(view);
    place = editorPlace(v, isNote ? "note" : "ticket", doc_id, scrollerOf, (ranges, main) => {
      const selection = EditorSelection.create(ranges.map(([anchor, head]) => EditorSelection.range(anchor, head)), main);
      v.dispatch({ selection, scrollIntoView: false });
    });
    if (isNote) {
      pagesSaid(v.state);
      findFromAddress();
      moved();
    }
  }
  /** Whether the surface can be drawn: the document read — and, for a note, its CRDT synced. */
  const ready = () => t && (!isNote || synced);
  // EDITOR-9: a fence's source painted as its drawn card paints it: the language's module (code-paint)
  // keeps its painting on globalThis.mengerCodeLanguages; when one arrives, the surface is drawn again.
  const repaint = StateEffect.define();
  const painted = new Map(); // `${lang}\n${text}` → ranges, the last few
  function paintOf(info, text) {
    const lang = langOf(info);
    const kept = lang && globalThis.mengerCodeLanguages?.get(lang);
    if (!kept || text.length > 20000) return [];
    const key = `${lang}\n${text}`;
    let r = painted.get(key);
    if (!r) { try { r = kept.paint(text); } catch { r = []; } painted.set(key, r); if (painted.size > 64) painted.delete(painted.keys().next().value); }
    return r;
  }
  $effect(() => {
    const arrived = () => view?.dispatch({ effects: repaint.of(null) });
    addEventListener("menger:code-language", arrived);
    return () => removeEventListener("menger:code-language", arrived);
  });

  function bodyMount(node) {
    host = node;
    if (ready() && !view) init(t);
    return { destroy() { host = null; } };
  }

  $effect(() => {
    if (!t || (isNote && !synced) || view || !host) return;
    untrack(() => init(t));
  });
  $effect(() => {
    const body = t?.body;
    if (body == null) return;
    untrack(() => incoming(body));
  });
  $effect(() => {
    const title = t?.title;
    if (title == null) return;
    untrack(() => { if (!titleDirty && titleEl && document.activeElement !== titleEl) titleEl.textContent = title; });
  });
  $effect(() => () => {
    if (timer) clearTimeout(timer);
    if (titleTimer) { clearTimeout(titleTimer); if (titleDirty && titleDraft.trim()) { if (isNote) b.call("notes.rename", { id: doc_id, title: titleDraft.trim() }); else b.call("tickets.amend", { id: doc_id, title: titleDraft.trim() }); } }
    if (isNote) {
      // What this page typed and has not sent goes now, to its own note; its caret goes with it.
      if (sendTimer) clearTimeout(sendTimer);
      if (outbox.length) b.call("notes.update", { id: doc_id, update: toB64(Y.mergeUpdates(outbox)), session: SESSION });
      if (hereTimer) clearTimeout(hereTimer);
      aware?.destroy();
      if (marginFrame) cancelAnimationFrame(marginFrame);
    }
    place?.destroy();
    if (view) { if (!isNote && dirty && pending === null) { const text = doc(); if (text !== acked) b.call("tickets.amend", { id: doc_id, body: text }); } view.destroy(); view = null; }
    ydoc?.destroy();
  });
</script>

{#if !visiting}<PillTable/>{/if}<section class="editor-body" data-surface="editor-body" data-ticket={doc_id} data-kind={isNote ? "note" : "ticket"} bind:this={wrap} use:componentPlacement use:markPreview={isNote ? { cards:placedCards, bus:b } : null} onmousedowncapture={isNote ? (ev) => markPressed(b, doc_id, ev) : undefined}>
  {#if !visiting}<NoteFoldMenu bind:this={foldMenu}/>{/if}
  {#if isNote && present.length}
    <p class="here" data-field="present" aria-label="who is here">
      {#each present as p (p.session)}<span class="who" data-present={p.session} data-me={p.session === SESSION ? "" : undefined} data-agent={p.agent ? "" : undefined}><i class="dot" style={`background-color: ${p.colour}`} aria-hidden="true"></i>{p.name}{p.session === SESSION ? " (you)" : ""}</span>{/each}
    </p>
  {/if}
  {#if replaying}
    <div class="replay" data-field="replay">
      <input class="scrub" type="range" min="0" max={Math.max(0, replaying.seqs.length - 1)} value={replaying.at} aria-label="the note's changes" data-field="scrubber" oninput={(ev) => scrub(Number(ev.currentTarget.value))}/>
      <span class="when" data-field="replay-at">{#if replaying.seqs[replaying.at]}change {replaying.seqs[replaying.at].seq} of {replaying.seqs[replaying.seqs.length - 1].seq} · {replaying.seqs[replaying.at].kind} · {replaying.seqs[replaying.at].by} · {new Date(replaying.seqs[replaying.at].at).toLocaleString()}{/if}</span>
      <button type="button" class="pick" data-action="live" onclick={() => (replaying = null)}>back to live</button>
      {#if replaying.said}<span class="no" data-refused>{replaying.said}</span>{/if}
      {#if replaying.doc}<div class="then" data-field="replayed"><TicketView body={replaying.doc.body} title={replaying.doc.title}/></div>{/if}
    </div>
  {/if}
  {#if skeleton}
    <div class="skel" data-loading aria-busy="true"><i class="bone title"></i><i class="bone"></i><i class="bone half"></i></div>
  {:else if !t}
    <p class="empty" data-empty data-not-found>No {isNote ? "note" : "ticket"} {doc_id} here{(isNote ? meta.message : ticket.message) ? ` — ${isNote ? meta.message : ticket.message}` : ""}.</p>
  {:else}
    {#if isNote && synced && pageList.length}
      <!-- NOTES-28: the pages' names, the one drawn current; an editor's controls for it after them. One row,
           scrolled sideways when it is wider than the column, never wrapped. -->
      <div class="pages-row" data-field="pages" bind:this={pagesRowEl}>
        {#if pageList.length > 1}
          <span class="page-step">
            <button type="button" class="step" data-action="page-prev" aria-label="Previous page" title="Previous page" disabled={pageIndex < 1} onclick={() => stepPage(-1)}>‹</button>
            <span class="page-count" data-field="page-count" aria-label={`Page ${pageIndex + 1} of ${pageList.length}`}>{pageIndex + 1}<span class="of">/</span>{pageList.length}</span>
            <button type="button" class="step" data-action="page-next" aria-label="Next page" title="Next page" disabled={pageIndex < 0 || pageIndex >= pageList.length - 1} onclick={() => stepPage(1)}>›</button>
          </span>
        {/if}
        <nav class="pages" aria-label="Note pages" bind:this={pagesEl} onscroll={pagesEdges} data-more-left={moreLeft ? "" : undefined} data-more-right={moreRight ? "" : undefined}>
          {#each pageList as p (p.id)}<button type="button" class="page-tab" data-page={p.id} aria-current={p.id === selectedId ? "page" : undefined} title={p.title} onclick={() => selectPage(p.id)}>{p.title}</button>{/each}
        </nav>
        {#if mayWrite && !visiting}
          <!-- The owner, 2026-12-10 ("the main problem is that the arrows move. and remove shows up out of nowhere
               which has no clear purpose"): the row's arrows are previous and next and nothing else. What changes
               the pages themselves — add, rename, remove — is one button's menu, each line saying what it does,
               the same lines on every page. Nothing here reorders pages ("the left right buttons should move me
               to the next page … if we want to reorder then we will ask for a new ui"). -->
          <span class="page-acts" bind:this={pageMenuEl}>
            <button type="button" class="pick" data-action="page-menu" aria-label="Edit pages" title="Add, rename or remove a page" aria-expanded={pageMenu} onclick={() => (pageMenu = !pageMenu)}><span class="wide">Edit pages</span><span class="narrow" aria-hidden="true">⋯</span></button>
            {#if pageMenu}
              <div class="page-menu" role="group" aria-label="Edit pages" data-menu="page">
                <button type="button" data-action="page-add" onclick={() => openPageForm("Add page")}>Add page</button>
                <button type="button" data-action="page-rename" onclick={() => openPageForm("Rename page")}>Rename page</button>
                <button type="button" data-action="page-remove" disabled={pageIndex < 1} title={pageIndex < 1 ? "The first page stays: remove the pages after it" : undefined} onclick={() => openPageForm("Remove page")}>Remove page</button>
              </div>
            {/if}
          </span>
        {/if}
      </div>
    {/if}
    {#if isNote && synced && pageForm && mayWrite && !visiting}
      <form class="page-form" data-form="page" onsubmit={(ev) => { ev.preventDefault(); savePageForm(); }}>
        {#if pageForm === "Remove page"}
          <span class="page-say">Remove “{selectedPage?.title}”? Its words join “{pageList[pageIndex - 1]?.title}”.</span>
          <button class="pick" bind:this={pageBox}>Remove page</button>
        {:else}
          <label>Page name <input class="page-name" required maxlength="100" autocomplete="off" bind:this={pageBox} bind:value={pageDraft}/></label>
          <button class="pick" disabled={!pageName(pageDraft)}>{pageForm}</button>
        {/if}
        <button type="button" class="pick" onclick={closePageForm}>Cancel</button>
      </form>
    {/if}
    {#if bare}<TicketView edit={bodyMount}/>{:else if visiting}<TicketView title={t.title} edit={bodyMount}/>{:else}<TicketView status={t.status} edit={bodyMount} titleEdit={titleMount}/>{/if}
  {/if}
  {#if isNote && t && synced && !visiting}<Margin id={doc_id} {ydoc} view={() => view} tick={marginTick} page={pageSpan} pages={pageList} go={goTo}/>{/if}
  {#if asking}
    <form class="ask" data-ask data-state="open" style={`top: ${asking.top}px`} onsubmit={(ev) => { ev.preventDefault(); sendAsk(); }}>
      <span class="where">{asking.a === asking.b ? `line ${asking.a}` : `lines ${asking.a}–${asking.b}`}</span>
      <input class="say" data-field="instruction" aria-label={isNote ? "your question" : "what an agent should do"} placeholder={isNote ? "ask a question about it…" : "what should an agent do with it?"} autocomplete="off" bind:this={askBox} bind:value={instruction}/>
      {#if isNote}<SearchSelect label="asked of" field="to-whom" options={[{ value: "", label: "anyone" }, { value: "agent", label: "an agent" }]} bind:value={askTo}/>{/if}
      <button class="pick" data-action="ask" disabled={!instruction.trim()}>{isNote ? "ask" : "ask an agent"}</button>
      {#if askRefused}<span class="no" data-refused>{askRefused}</span>{/if}
    </form>
  {/if}
  {#each requests as r (r.input)}
    <p class="asked" data-ask={r.input} data-state={r.state}>
      {#if r.state === "asked"}asked <b>{r.input}</b> · queued <b>now</b> · waiting for an agent
      {:else if r.state === "answered"}<b>{hand ?? "an agent"}</b> wrote in · <button class="link" data-action="accept" onclick={accept}>accept</button> or click the marked text
      {:else if r.state === "accepted"}accepted · <b>{r.input}</b> closed
      {:else}<span class="no" data-refused>{r.said}</span>{/if}
    </p>
  {/each}
  {#if t && !visiting}
    <p class="state" data-field="write-state" data-state={state.kind} data-refused={state.kind === "refused" ? "" : undefined} data-hand={state.who ?? undefined}>
      {#if state.kind === "idle"}<span class="muted">saves as you type</span>{:else}{state.text}{/if}
      <button type="button" class="pick" data-action="ask-open" disabled={!hasSelection} onmousedown={(ev) => ev.preventDefault()} onclick={openAsk}>{isNote ? "ask" : "ask an agent"} <kbd>ctrl</kbd><kbd>enter</kbd></button>
      <button type="button" class="pick image" data-action="image" onmousedown={(ev) => ev.preventDefault()} onclick={() => picker?.click()}>add file</button>
      <button type="button" class="pick" data-action="media" onmousedown={(ev) => ev.preventDefault()} onclick={openPicker}>media</button>
      <input class="file" type="file" multiple aria-label="a file" bind:this={picker} onchange={picked}/>
      {#if isNote && mayWrite && synced && !pageList.length}<button type="button" class="pick" data-action="page-add" aria-label="Add page" aria-expanded={pageForm === "Add page"} onclick={() => openPageForm("Add page")}>add page</button>{/if}
      {#if isNote}<button type="button" class="pick" data-action="history" aria-pressed={!!replaying} onmousedown={(ev) => ev.preventDefault()} onclick={openHistory}>history</button>
      {:else}<a class="revs" href={ticketHref({ id: doc_id })} data-action="revisions">revisions</a>{/if}
    </p>
  {/if}
</section>

<style>
  .editor-body :global(.blk-in img:not(a img, button img, label img, [role=radio] img, [data-no-zoom] img)) { cursor: zoom-in; } /* EDITOR-31 */
  .editor-body { position: relative; display: block; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .state { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin: 14px 0 0; padding-top: 8px; font-size: 13px; color: var(--muted); border-top: var(--border) solid var(--line); }
  .state[data-state=saved]::before { content: "\2713"; color: var(--live); }
  .state[data-state=saving]::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--muted); animation: breathe var(--motion-pulse) var(--ease) infinite alternate; }
  .state[data-state=refused] { color: var(--warn); }
  .state[data-state=refused]::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--warn); }
  .state[data-state=merged], .state[data-state=outside] { color: var(--ink); }
  .state[data-state=merged]::before, .state[data-state=outside]::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--accent); }
  /* NOTES-28: the row of pages — one line, scrolled sideways past the column's width, never wrapped. */
  .pages-row { position: sticky; top: 0; z-index: 3; display: flex; flex-wrap: nowrap; align-items: center; gap: 8px; margin: 0 0 12px; padding-top: 4px; background: var(--bg); border-bottom: var(--border) solid var(--line); font-size: 13px; }
  /* Previous and next, and where you are: always the same place and the same width, whatever page is drawn. */
  .page-step { display: flex; flex-wrap: nowrap; align-items: center; flex: none; gap: 2px; padding-bottom: 2px; }
  .step { width: 28px; height: 28px; padding: 0 0 2px; font: inherit; font-size: 18px; line-height: 1; color: var(--ink); background: none; border: 0; border-radius: var(--radius); cursor: pointer; }
  .step:hover:not(:disabled), .step:global([data-sheet~=hover]) { background: var(--hover); }
  .step:focus-visible, .step:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .step:disabled { color: var(--muted); opacity: 0.45; cursor: default; }
  .page-count { min-width: 5ch; text-align: center; color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .page-count .of { margin: 0 3px; opacity: 0.6; }
  /* The tabs: no scrollbar of their own; an edge fades where more of them lie past it. */
  .pages { position: relative; display: flex; flex-wrap: nowrap; gap: 2px; flex: 1 1 auto; min-width: 0; overflow-x: auto; overscroll-behavior-x: contain; scrollbar-width: none; --fade-left: 0px; --fade-right: 0px;
           mask-image: linear-gradient(to right, transparent 0, var(--ink) var(--fade-left), var(--ink) calc(100% - var(--fade-right)), transparent 100%); }
  .pages::-webkit-scrollbar { display: none; }
  .pages[data-more-left] { --fade-left: 28px; }
  .pages[data-more-right] { --fade-right: 28px; }
  .narrow { display: none; }
  .page-tab { flex: none; max-width: min(24ch, 100%); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding: 6px 10px 5px; font: inherit; color: var(--muted); background: none; border: 0; border-bottom: 2px solid transparent; cursor: pointer; }
  .page-tab:hover, .page-tab:global([data-sheet~=hover]) { color: var(--ink); background: var(--hover); }
  .page-tab:focus-visible, .page-tab:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .page-tab[aria-current="page"] { color: var(--ink); border-bottom-color: var(--accent); } /* never a heavier word: that is a wider tab, and every tab after it moves */
  .page-acts { position: relative; display: flex; flex-wrap: nowrap; gap: 4px; flex: none; margin-left: auto; padding-bottom: 2px; }
  .page-acts .pick { white-space: nowrap; min-width: 26px; }
  .page-menu { position: absolute; top: 100%; right: 0; z-index: 4; display: flex; flex-direction: column; min-width: 190px; margin-top: 4px; padding: 4px; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-lg); }
  .page-menu button { padding: 6px 10px; font: inherit; text-align: left; white-space: nowrap; color: var(--ink); background: none; border: 0; border-radius: var(--radius); cursor: pointer; }
  .page-menu button:hover:not(:disabled), .page-menu button:global([data-sheet~=hover]) { background: var(--hover); }
  .page-menu button:focus-visible, .page-menu button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .page-menu button:disabled { color: var(--muted); cursor: default; }
  .page-form { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin: -4px 0 12px; font-size: 13px; color: var(--muted); }
  .page-form label { display: inline-flex; align-items: center; gap: 6px; }
  .page-name { width: 22ch; max-width: 100%; padding: 2px 6px; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .page-name:focus-visible, .page-name:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .page-say { color: var(--ink); overflow-wrap: anywhere; }
  .revs { color: var(--accent); text-decoration: none; }
  .revs:hover, .revs:global([data-sheet~=hover]) { text-decoration: underline; }
  .revs:focus-visible, .revs:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; border-radius: var(--radius-sm); }
  .pick[data-action=ask-open] { margin-left: auto; }
  .editor-body :global(.dm-range) { background: var(--hover); text-decoration: underline dotted var(--accent); text-underline-offset: 3px; }
  .here { display: flex; flex-wrap: wrap; gap: 10px; margin: 0 0 10px; font-size: 13px; color: var(--muted); }
  .who { display: inline-flex; gap: 5px; align-items: center; }
  .who .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--muted); }
  .who[data-agent] .dot { border-radius: var(--radius-xs); }
  .replay { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin: 0 0 12px; padding: 8px 10px; font-size: 13px; color: var(--muted); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); }
  .scrub { flex: 1 1 200px; min-width: 0; accent-color: var(--accent); }
  .when { flex-basis: 100%; order: 3; }
  .then { flex-basis: 100%; order: 4; padding-top: 8px; border-top: var(--border) solid var(--line); }
  .pick { padding: 0 8px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .pick:hover, .pick:global([data-sheet~=hover]) { background: var(--hover); }
  .pick:focus-visible, .pick:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .pick:disabled, .pick:global([data-sheet~=disabled]) { color: var(--disabled); cursor: not-allowed; }
  kbd { display: inline-block; min-width: 14px; padding: 0 3px; font-family: var(--font-text); font-size: 13px; line-height: 14px; text-align: center; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .ask { position: absolute; left: 0; right: 0; z-index: 3; display: flex; flex-wrap: wrap; gap: 6px; align-items: center; padding: 6px 8px; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-lg); box-shadow: 0 6px 18px var(--shadow); }
  .where { font-size: 13px; color: var(--muted); }
  .say { flex: 1; min-width: 150px; padding: 2px 6px; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .say:focus-visible, .say:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .no { color: var(--warn); }
  .asked { margin: 6px 0 0; font-size: 13px; color: var(--muted); }
  .asked b { font-weight: var(--weight-medium); color: var(--accent); }
  .link { padding: 0; font: inherit; color: var(--accent); background: none; border: 0; cursor: pointer; text-decoration: underline; }
  .link:hover, .link:global([data-sheet~=hover]) { color: var(--ink); }
  .link:focus-visible, .link:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .file { display: none; }
  .muted { color: var(--muted); }
  .empty { margin: 0; padding: 8px 0; color: var(--muted); }
  .skel .bone { display: block; width: 100%; height: 10px; margin: 8px 0; background: var(--skeleton); border-radius: var(--radius-sm); animation: breathe var(--motion-pulse) var(--ease) infinite alternate; }
  .skel .bone.title { width: 55%; height: 22px; }
  .skel .bone.half { width: 50%; }
  @keyframes breathe { from { opacity: 1; } to { opacity: .5; } }
  /* The surface: a drawn block is ticket-view's (its rules reach in); the caret's block is the
     markdown, formed on the same sizes. */
  .editor-body :global(.cm-editor) { font: inherit; max-width: 100%; overflow-anchor: none; }
  .editor-body :global(.cm-scroller) { min-width: 0; }
  .editor-body :global(.cm-content) { flex: 1 1 0; min-width: 0; max-width: 100%; }
  .editor-body :global(.blk) { min-width: 0; max-width: 100%; }
  .editor-body :global(.cm-content ::selection) { background: var(--row-sel); }
  .editor-body :global(.blk) { cursor: text; }
  /* EDITOR-9: the caret's line shows its markdown and nothing more: no frame, tint or highlight. */
  .editor-body :global(.eb-h) { font-family: var(--font-display); font-weight: var(--weight-strong); line-height: 1.3; }
  .editor-body :global(.ticket-view > .head .title), .editor-body :global(.ticket-view .blk-in h1) { font-size: clamp(32px, 3.4vw, 52px); line-height: 1.04; font-family: var(--font-display); font-stretch: var(--title-stretch); font-weight: var(--title-weight); letter-spacing: var(--title-track); margin: 0 0 18px; }
  .editor-body[data-surface] :global(.ticket-view:has(.blk-in h1) > .head .title) { display: none; }
  .editor-body :global(.eb-h1) { font-size: clamp(34px, 4vw, 60px); line-height: 1.02; letter-spacing: -.045em; font-weight: 640; }
  .editor-body :global(.eb-h2) { font-size: 16px; }
  .editor-body :global(.eb-em) { font-style: italic; }
  .editor-body :global(.eb-strong) { font-weight: var(--weight-strong); }
  .editor-body :global(.eb-strike) { text-decoration: line-through; color: var(--muted); }
  .editor-body :global(.eb-code) { padding: 0 3px; font-family: var(--font-text); font-size: 13px; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .editor-body :global(.eb-link) { color: var(--accent); text-decoration: underline; }
  .editor-body :global(.eb-alt) { color: var(--muted); font-size: 13px; }
  .editor-body :global(.eb-mk), .editor-body :global(.eb-info) { color: var(--muted); font-family: var(--font-text); font-size: 13px; }
  .editor-body :global(.eb-bullet) { display: inline-block; width: 1em; color: var(--muted); }
  .editor-body :global(.eb-li) { padding-left: 4px; }
  .editor-body :global(.eb-quote) { padding-left: 14px; color: var(--muted); border-left: 2px solid var(--line); }
  /* EDITOR-25 (the owner: "long text in code blocks can overflow"): the caret's fence wraps at every width,
     its rows hung past each line's own indent (EDITOR-12's phone rule, code-card's): the surface's scroller is
     `overflow: visible`, so a line kept whole would run out of the body's column and widen the page. */
  .editor-body :global(.eb-fence) { padding: 0 12px; padding-left: calc(12px + (var(--ind, 0) + 2) * 1ch); text-indent: calc((var(--ind, 0) + 2) * -1ch); font-family: var(--mono); font-size: 12.5px; white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 4; background: var(--panel); }
  .editor-body :global(.eb-fence .tok-keyword), .editor-body :global(.eb-fence .tok-atom), .editor-body :global(.eb-fence .tok-bool) { color: var(--code-keyword); }
  .editor-body :global(.eb-fence .tok-string), .editor-body :global(.eb-fence .tok-string2), .editor-body :global(.eb-fence .tok-literal) { color: var(--code-string); }
  .editor-body :global(.eb-fence .tok-number) { color: var(--code-number); }
  .editor-body :global(.eb-fence .tok-comment) { color: var(--code-comment); font-style: italic; }
  .editor-body :global(.eb-fence .tok-typeName), .editor-body :global(.eb-fence .tok-className), .editor-body :global(.eb-fence .tok-namespace) { color: var(--code-type); }
  .editor-body :global(.eb-fence .tok-definition) { color: var(--code-def); }
  .editor-body :global(.eb-fence .tok-propertyName) { color: var(--code-property); }
  .editor-body :global(.eb-fence .tok-meta), .editor-body :global(.eb-fence .tok-macroName) { color: var(--code-meta); }
  .editor-body :global(.eb-fence .tok-operator), .editor-body :global(.eb-fence .tok-punctuation) { color: var(--muted); }
  .editor-body :global(.eb-fence-first) { padding-top: 10px; border-radius: var(--radius) var(--radius) 0 0; }
  .editor-body :global(.eb-fence-last) { padding-bottom: 10px; border-radius: 0 0 var(--radius) var(--radius); }
  .editor-body :global(.eb-html), .editor-body :global(.eb-table), .editor-body :global(.eb-tag) { font-family: var(--font-text); font-size: 13px; color: var(--muted); }
  .editor-body :global(.eb-upload) { display: block; margin: 4px 0; padding: 6px 10px; font-family: var(--font-text); font-size: 13px; color: var(--muted); background: var(--card); border: var(--border) dashed var(--line); border-radius: var(--radius-lg); }
  .editor-body :global(.eb-upload[data-state=refused]) { color: var(--warn); border-color: var(--warn); }
  /* NOTES-5: an agent's mark on the surface (note-margin's `noteMarks`, `drawMarks`) — its underline 1.5 px in the ink,
     in the accent when linked; its block's dot in the margin; its line of state in the mono face under the block. */
  .editor-body :global(.nm-u) { text-decoration: underline; text-decoration-color: var(--ink); text-decoration-thickness: 1.5px; text-underline-offset: 4px; }
  .editor-body :global(.nm-u.nm-linked) { color: var(--accent); text-decoration-color: var(--accent); cursor: pointer; }
  .editor-body :global(.nm-u[data-preview-mark]:focus-visible) { outline: 2px solid var(--focus); outline-offset: 2px; }
  .editor-body :global(.nm-placed[data-mark-preview]:popover-open) {
    --preview-left: auto; --preview-top: auto; --preview-height: none;
    position: fixed; inset: auto; left: var(--preview-left); top: var(--preview-top);
    margin: 0; width: min(28rem, calc(100vw - 16px)); max-height: var(--preview-height);
    overflow: auto; overscroll-behavior: contain; box-sizing: border-box; padding: 0;
    color: var(--ink); background: var(--panel); border: var(--border) solid var(--line);
    border-radius: var(--radius); box-shadow: 0 8px 24px var(--shadow);
  }
  .editor-body :global(.nm-u.nm-linked:focus-visible) { outline: 2px solid var(--focus); outline-offset: 2px; border-radius: var(--radius-sm); }
  .editor-body :global([data-marked]), .editor-body :global(.cm-line.nm-dot) { position: relative; }
  .editor-body :global([data-marked] > .nm-mdot), .editor-body :global(.cm-line.nm-dot::before) { content: ""; position: absolute; left: -16px; top: .8em; width: 8px; height: 8px; background: var(--ink); border-radius: 50%; transform: translateY(-50%); }
  /* NOTES-11: a note's picture — bordered, no taller than a third of the note's column (editor-screen's size
     container `note-col`), alone on its line; drawn (ticket-view's) or above the caret's line (`.eb-pic`). */
  .editor-body[data-kind=note] :global(.blk-in :is(p, li) > img), .editor-body :global(.eb-pic) { display: block; box-sizing: border-box; max-width: 100%; max-height: calc(100cqh / 3); width: auto; height: auto; margin: 6px 0; object-fit: contain; border: var(--border) solid var(--line); border-radius: var(--radius); cursor: zoom-in; }
  .editor-body :global(.eb-pics) { padding: 2px 0; }
  .editor-body :global(.nm-states) { display: flow-root; }
  .editor-body :global(.nm-state) { margin: 2px 0 10px; font-family: var(--mono); font-size: 11.5px; line-height: 1.5; color: var(--muted); overflow-wrap: anywhere; }
  /* (NOTES-15: `white-space` — the editor's `pre-wrap` stops at the card: a line break in a component's own markup is not a line.) */
  .editor-body :global(.nm-placed) { margin: 4px 0 10px; overflow: hidden; white-space: normal; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .editor-body :global(.nm-cap) { display: flex; flex-wrap: wrap; gap: 2px 8px; padding: 5px 10px; font-family: var(--mono); font-size: 11.5px; color: var(--muted); border-bottom: var(--border) solid var(--line); }
  .editor-body :global(.nm-cap b) { font-weight: var(--weight-strong); color: var(--ink); }
  /* NOTES-15: the block the editor makes for a placed card keeps the card's margins inside itself — the editor
     counts a block's box, and a margin that fell out of it put every line below 14 px lower than it believed. */
  .editor-body :global(.nm-under) { display: flow-root; }
  .editor-body :global(.nm-under.item) { padding-left: 20px; }
  .editor-body :global(.nm-fill) { min-height: 24px; }
  /* NOTES-14: a placed component whose root says `data-placement="bare"` is drawn without the card — no box,
     its head out of sight and kept for a reader that does not see. The component says so; the page draws it. */
  .editor-body :global(.nm-placed:not([data-mark-preview]):has(> .nm-zoom > .nm-fill > [data-placement="bare"], > .nm-zoom > .nm-fill > * > [data-placement="bare"])) { overflow: visible; background: none; border: 0; border-radius: 0; }
  .editor-body :global(.nm-placed:has(> .nm-zoom > .nm-fill > [data-placement="bare"], > .nm-zoom > .nm-fill > * > [data-placement="bare"]) > .nm-cap) { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; white-space: nowrap; clip-path: inset(50%); border: 0; }
  @media (max-width: 640px) {
    .editor-body :global([data-marked] > .nm-mdot), .editor-body :global(.cm-line.nm-dot::before) { left: -10px; width: 6px; height: 6px; }
  }
  .editor-body :global(.eb-hand) { cursor: pointer; background: var(--sel); box-shadow: inset 2px 0 0 var(--accent); }
  .editor-body :global(.eb-hand::after) { content: attr(data-hand); float: right; padding-left: 8px; font-family: var(--font-text); font-size: 13px; color: var(--muted); }
  /* EDITOR-12: on a phone (under 641 px) the surface never scrolls sideways: every line breaks a long word (the
     caret's fence wraps at every width, EDITOR-25); who is here wraps. */
  @media (max-width: 640px) {
    .editor-body :global(.cm-content) { overflow-wrap: anywhere; word-break: normal; }
    .who, .when, .asked, .state { overflow-wrap: anywhere; min-width: 0; }
    .say { min-width: 0; flex-basis: 100%; }
    .pick[data-action=ask-open] { margin-left: 0; }
    .page-form label { flex: 1 1 100%; }
    .page-name { flex: 1; width: auto; min-width: 0; font-size: 16px; }
    .page-tab, .page-acts .pick { min-height: 36px; }
    .page-acts { gap: 2px; }
    .page-acts .wide { display: none; }
    .page-acts .narrow { display: inline; }
  }
  @media (prefers-reduced-motion: reduce) {
    .state[data-state=saving]::before, .skel .bone { animation: none; }
  }
  .editor-body :global(.nm-placed), .editor-body :global(.nm-tag-zoom) { position:relative; }
  .editor-body :global(.nm-tag-zoom > .nm-zoom:not(:modal)) { padding-inline-end:32px; }
  .editor-body :global(.nm-cap) { padding-inline-end:34px; }
  .editor-body :global(.nm-expand) { position:absolute; z-index:1; inset-block-start:2px; inset-inline-end:3px; width:27px; height:24px; padding:0; border:0; border-radius:var(--radius-sm); color:var(--muted); background:transparent; font:17px/1 var(--font-text); cursor:zoom-in; }
  .editor-body :global(.nm-expand) { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .editor-body :global(.nm-expand:hover), .editor-body :global(.nm-expand:focus-visible) { color:var(--ink); background:var(--hover); }
  .editor-body :global(.nm-expand:focus-visible), .editor-body :global(.nm-zoom-bar button:focus-visible) { outline:2px solid var(--focus); outline-offset:-2px; }
  .editor-body :global(.nm-placed:has(> .nm-zoom > .nm-fill > * > [data-placement=bare]) > .nm-zoom:not(:modal)) { padding-inline-end:32px; }
  .editor-body :global(.nm-zoom) { position:static; box-sizing:border-box; width:100%; max-width:none; max-height:none; min-height:0; margin:0; padding:0; border:0; color:inherit; background:transparent; overflow:visible; white-space:normal; text-align:start; font:inherit; }
  .editor-body :global(.nm-zoom-bar) { display:none; }
  .editor-body :global(.nm-zoom:modal) { position:fixed; inset:0; display:flex; flex-direction:column; width:calc(100vw - 32px); height:calc(100dvh - 32px); margin:auto; overflow:hidden; border:var(--border) solid var(--line); border-radius:var(--radius); box-shadow:0 8px 32px var(--shadow); background:var(--bg); color:var(--ink); }
  .editor-body :global(.nm-zoom:modal)::backdrop { background:var(--bg); opacity:.88; }
  .editor-body :global(.nm-zoom:modal > .nm-zoom-bar) { display:flex; justify-content:space-between; align-items:center; gap:12px; padding:8px 14px; border-bottom:var(--border) solid var(--line); color:var(--muted); font:12px var(--font-text); }
  .editor-body :global(.nm-zoom-bar button) { padding:5px 12px; border:var(--border) solid var(--line); border-radius:var(--radius); color:var(--ink); background:var(--panel); font:inherit; cursor:pointer; }
  .editor-body :global(.nm-zoom:modal > .nm-fill) { flex:1; min-height:0; position:relative; overflow:auto; overscroll-behavior:contain; padding:12px; }
</style>

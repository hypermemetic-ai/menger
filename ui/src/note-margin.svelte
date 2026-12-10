<!-- V2-30: the margin of a note on the writing surface (svelte/1, a sibling
     editor-body imports for a note alone). Each question asked on a range of
     the note (`notes.ask`) is a card beside its text, at the height the range
     stands, the range underlined faintly in the text (`threadMarks`, a
     CodeMirror field editor-body adds); its answers below it, a box to
     answer (`notes.reply`: words, links, an image pasted goes through
     `media.put { note }`), and resolve (`notes.resolve`), which folds it — the
     margin then counts the resolved, a click shows them. The ranges are the
     note's CRDT's own: each thread's anchor is two Yjs relative positions,
     resolved here in the page's copy (`Y.createAbsolutePositionFromRelativePosition`),
     so the cards and the underlines follow the text through every hand's
     edit as it happens. A thread whose text was deleted whole is detached
     and listed at the end. Live by `notes.threads` and `notes.watch` (`asked`,
     `replied`, `resolved`). Under 1400 px the margin is a list under the
     text. NOTES-4: in a note's column beside its slot (narrower than 1100
     px, the container `note-col`) the margin is a list under the text at
     every width, each card quoting the words it is about, in the text's
     order; flat there, as the page is.
     NOTES-5: and the marks an agent leaves on the note (`notes.mark`): each
     range underlined where it stands (in `--accent` when it carries a link,
     which a click opens), its line of state in the mono face under the block
     that holds it with who left it, and a dot in that block's margin. The
     ranges are anchored as a question's are, resolved here the same way and
     set whole on the surface (`noteMarks`, a field editor-body adds beside
     `threadMarks`): in the caret's block the field's own decorations
     underline them; a drawn block is handed the marks it holds and draws
     them in its drawing (`drawMarks`). A mark whose words were deleted is
     detached and drawn nowhere. Live by `notes.marks` and `notes.watch`
     (`mark_changed`, `mark_removed`).
     NOTES-11: a mark's line of state is drawn under the line its range ends
     on (the owner: "when i start typing it move up to the top"), so a line
     typed after a marked paragraph is below them all and stays where it was
     when its first letter is typed; and a click on an underline says
     `note.mark.clicked { note, mark }` on the bus (`markPressed`), for a
     component in the note's slot that listens, the caret placed as before. -->
<script module>
  import {placementHref} from "./component-inventory.svelte";
  import { StateEffect, StateField } from "@codemirror/state";
  import { Decoration, EditorView } from "@codemirror/view";
  import { expandableCard } from "./editor-place.svelte";
  import { ticketHref } from "./ticket-links.svelte";

  export const uses = ["notes.threads", "notes.watch", "notes.reply", "notes.resolve", "media.put", "notes.marks"];

  /** NOTES-5: the agents' marks on the surface — an underline each (`spec.m`: { mark, link, label, by }),
   *  set whole by the margin, mapped through every change between. */
  export const setNoteMarks = StateEffect.define();
  export const noteMarks = StateField.define({
    create: () => Decoration.none,
    update(deco, tr) {
      deco = deco.map(tr.changes);
      for (const e of tr.effects) if (e.is(setNoteMarks)) deco = e.value;
      return deco;
    },
    provide: (f) => EditorView.decorations.from(f),
  });
  /** The marks of `state` touching `from..to`, each `{ mark, link, label, by, a, z }` (`a`, `z` from `from`). */
  export function marksIn(state, from, to) {
    const set = state.field(noteMarks, false);
    const out = [];
    set?.between(from, to, (f, t, d) => { if (t > from && f < to) out.push({ ...d.spec.m, a: Math.max(f, from) - from, z: Math.min(t, to) - from, ends: t <= to }); });
    return out;
  }
  /** Where a mark's link goes: a ticket's page, an address of the app, or an https address (`external`). */
  export function markHref(link) {
    if (/^https:\/\//i.test(link)) return { href: link, external: true };
    if (link.startsWith("#/")) return { href: link, external: false };
    return { href: ticketHref({ id: link.replace(/^[^:]*:/, "") }), external: false };
  }
  /** Follows a mark's link: the app's own in place, an https address in a new tab. */
  export function followMark(b, link) {
    const to = markHref(link);
    if (to.external) window.open(to.href, "_blank", "noopener");
    else b.navigate(to.href);
  }
  /** Markdown as a reader sees it, near enough to find a range's words in a drawing: links and images by their
   *  words, emphasis and code marks gone, a heading's, a list's and a quote's marks gone, white space one space. */
  const seen = (md) => md.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[*_~`]+/g, "").replace(/^\s{0,3}#{1,6}\s+/gm, "").replace(/^\s*(?:[-*+]|\d+[.)])\s+/gm, "").replace(/^\s*>\s?/gm, "").replace(/\s+/g, " ");
  /** The text nodes of `el` a reader sees, as one string with white space runs one space, and where each of its characters is. */
  function readOf(el) {
    const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, { acceptNode: (n) => (n.parentElement?.closest?.("[data-mark-state], .diagram, [hidden], style, script") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT) });
    let text = "";
    const at = [];
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      for (let i = 0; i < n.data.length; i++) {
        const space = /\s/.test(n.data[i]);
        if (space && text.endsWith(" ")) continue;
        text += space ? " " : n.data[i];
        at.push([n, i]);
      }
    }
    return { text, at };
  }
  /** Each piece of `s..e` of a reading, wrapped in a span `make` makes, text node by text node. */
  function wrap(read, s, e, make) {
    const runs = [];
    for (let k = s; k < e; k++) {
      const [n, i] = read.at[k];
      const last = runs[runs.length - 1];
      if (last && last.n === n) last.j = i + 1; else runs.push({ n, i, j: i + 1 });
    }
    const out = [];
    for (const r of runs.reverse()) {
      const range = document.createRange();
      range.setStart(r.n, r.i);
      range.setEnd(r.n, r.j);
      const span = make();
      range.surroundContents(span);
      out.push(span);
    }
    return out;
  }
  /** NOTES-5: the marks a drawn block holds (`marks`: `marksIn` of it), drawn in its drawing `el` of `text`
   *  (the block's markdown): each range's words underlined — found as a reader sees them, at the same
   *  occurrence the markdown holds them — linked ones in the accent and opened by `follow(link)` on a
   *  click or enter; the block's dot; each mark's line of state, `¶n` its place among the blocks, under
   *  the line of the markdown its range ends on (NOTES-11: under the block when that is its last line or
   *  the place is not found; a mark that ends past the block has it in the block it ends in).
   *  Drawn again whole on every call. */
  export function drawMarks(el, text, marks, n, follow) {
    for (const old of el.querySelectorAll(".nm-mid, [data-mark-state], :scope > .nm-mdot")) old.remove();
    for (const u of el.querySelectorAll(".nm-u[data-mark]")) u.replaceWith(...u.childNodes);
    el.normalize();
    if (!marks.length) { el.removeAttribute("data-marked"); return; }
    el.setAttribute("data-marked", "");
    const ended = new Map(); // a mark → where its words end in the reading
    for (const m of marks) {
      const words = seen(text.slice(m.a, m.z)).trim();
      if (!words) continue;
      const read = readOf(el);
      const before = seen(text.slice(0, m.a));
      let nth = 0;
      for (let k = before.indexOf(words); k >= 0; k = before.indexOf(words, k + words.length)) nth++;
      let at = -1;
      for (let k = 0; k <= nth; k++) { at = read.text.indexOf(words, at + 1); if (at < 0) break; }
      if (at < 0) at = read.text.indexOf(words);
      if (at < 0) continue;
      ended.set(m, at + words.length);
      wrap(read, at, at + words.length, () => {
        const u = document.createElement("span");
        u.className = m.link ? "nm-u nm-linked" : "nm-u";
        u.dataset.mark = m.mark;
        if (m.preview) {
          u.dataset.previewMark = m.preview;
          u.tabIndex = 0;
          u.setAttribute("aria-haspopup", "dialog");
          if (!m.link) u.setAttribute("role", "button");
        }
        if (m.link) {
          u.dataset.markLink = m.link;
          u.setAttribute("role", "link");
          u.tabIndex = 0;
          u.title = m.link;
          u.addEventListener("click", (ev) => { ev.preventDefault(); ev.stopPropagation(); follow(m.link); });
          u.addEventListener("keydown", (ev) => { if (ev.key === "Enter") { ev.preventDefault(); ev.stopPropagation(); follow(m.link); } });
        }
        return u;
      });
    }
    // NOTES-11: the lines of state, grouped by the place in the reading where their line of the markdown ends.
    const read = readOf(el);
    const last = read.text.trimEnd().length;
    const places = new Map();
    for (const m of marks.filter((x) => x.label && x.ends !== false)) {
      let point = last;
      const end = ended.get(m);
      const eol = text.indexOf("\n", Math.max(m.a, m.z - 1));
      if (end != null && eol >= 0) {
        const rest = seen(text.slice(m.z, eol)).trimEnd();
        if (read.text.startsWith(rest, end) && end + rest.length < last) point = end + rest.length;
      }
      places.set(point, [...(places.get(point) ?? []), m]);
    }
    for (const [point, ms] of [...places].sort((x, y) => y[0] - x[0])) {
      const [node, i] = read.at[point] ?? [];
      if (point < last && node && /^(P|LI|DIV|BLOCKQUOTE|H[1-6]|TD|TH)$/.test(node.parentElement?.nodeName ?? "")) {
        const box = document.createElement("div");
        box.className = "nm-mid";
        for (const m of ms) box.append(stateLine(m, n));
        node.parentNode.insertBefore(box, node.splitText(i));
      } else for (const m of ms) el.append(stateLine(m, n));
    }
    // The dot in the margin, level with the block's first line of text wherever its drawing puts it (a paragraph's margin).
    const dot = document.createElement("i");
    dot.className = "nm-mdot";
    dot.setAttribute("aria-hidden", "true");
    el.append(dot);
    const first = readOf(el).at[0];
    if (first && el.isConnected) {
      const r = document.createRange();
      r.setStart(first[0], first[1]);
      r.setEnd(first[0], Math.min(first[1] + 1, first[0].data.length));
      const line = r.getClientRects()[0], box = el.getBoundingClientRect();
      if (line) dot.style.top = `${line.top - box.top + line.height / 2}px`;
    }
  }
  const setIf = (el, name, value) => { if (value == null) { if (el.hasAttribute(name)) el.removeAttribute(name); } else if (el.getAttribute(name) !== value) el.setAttribute(name, value); };
  /** The card of the component the mark `m` places on the note `note`: its head (the component's name, its
   *  version, who placed it) and a bound mark pinned to the version (`data-component`, `data-version`), handed
   *  the note (`data-note`), the mark (`data-mark`, so a component that keeps state patches its own props by
   *  `notes.mark_props`) and its props as JSON text (`data-props`) — new props reach the mounted component
   *  in place (`update(props)`), as the slot's do. */
  export function placedCard(cards, m, note, bus) {
    let card = cards.get(m.mark);
    if (!card) {
      card = document.createElement("div");
      card.className = "nm-placed";
      card.dataset.placed = m.mark;
      const cap = document.createElement("div");
      cap.className = "nm-cap";
      const name = document.createElement("b");
      name.dataset.field = "component";
      const meta = document.createElement("span");
      meta.dataset.field = "placed-by";
      const source = document.createElement("a");
      source.textContent = "Component sources";
      source.dataset.field = "component-sources";
      cap.append(name, meta, source);
      const fill = document.createElement("div");
      fill.className = "nm-fill";
      fill.dataset.slot = `mark-${m.mark}`;
      card.labelComponent = expandableCard(card, cap, fill, bus);
      cards.set(m.mark, card);
    }
    const [name, meta, source] = card.firstChild.children, fill = card.lastElementChild.lastElementChild;
    if (name.textContent !== m.component) { name.textContent = m.component; card.labelComponent(m.component); }
    setIf(source, "href", placementHref(m.component, m.version));
    const said = `${String(m.version).slice(0, 7)} · placed under this passage by ${m.by}`;
    if (meta.textContent !== said) meta.textContent = said;
    setIf(fill, "data-component", m.component);
    setIf(fill, "data-version", m.version);
    setIf(fill, "data-note", note);
    setIf(fill, "data-mark", m.mark);
    setIf(fill, "data-props", JSON.stringify(m.props ?? {}));
    return card;
  }
  // The mounted card takes the top layer, keeping its controls and component state.
  const triggerSelector = ".nm-u[data-preview-mark]";
  const controls = 'button:not(:disabled), a[href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), summary, [tabindex="0"]';

  // Interpolate between the pointer's departure point and the entire near edge
  // of the preview. A diagonal crossing can pass over another underline.
  function crossing(x, y, origin, box, below) {
    const edge = below ? box.top : box.bottom;
    const progress = (y - origin.y) / (edge - origin.y || 1);
    if (progress < 0 || progress > 1) return false;
    const left = origin.x + (box.left - origin.x) * progress;
    const right = origin.x + (box.right - origin.x) * progress;
    return x >= left - 8 && x <= right + 8;
  }

  export function markPreview(root, options) {
    if (!options || !HTMLElement.prototype.showPopover) return;
    const { cards, bus } = options;
    let open = null, leaveTimer, touch, tapped, restoring = false;
    const lifetime = new AbortController();
    const ownTrigger = target => {
      const el = target?.closest?.(triggerSelector);
      return el?.closest('[data-surface="editor-body"]') === root ? el : null;
    };
    const listen = (target, type, fn, signal, capture = false) => target.addEventListener(type, fn, { signal, capture });
    function close(restore = false) {
      if (!open) return;
      const { trigger, card, row, height, events } = open;
      open = null;
      clearTimeout(leaveTimer); leaveTimer = null;
      events.abort();
      if (card.matches(":popover-open")) card.hidePopover();
      card.removeAttribute("popover");
      card.removeAttribute("data-mark-preview");
      card.removeAttribute("role");
      card.removeAttribute("aria-label");
      for (const property of ["--preview-left", "--preview-top", "--preview-height"]) card.style.removeProperty(property);
      row.style.height = height;
      trigger.removeAttribute("aria-expanded");
      if (restore && trigger.isConnected) {
        restoring = true;
        trigger.focus({ preventScroll:true });
        restoring = false;
      }
    }
    function position() {
      if (!open) return;
      const { trigger, card, line } = open;
      if (card.querySelector(":modal")) return;
      const rects = trigger.getClientRects();
      const anchor = rects[Math.min(line, rects.length - 1)];
      if (!trigger.isConnected || !card.isConnected || !anchor || anchor.bottom < 0 || anchor.top > innerHeight) { close(); return; }
      const above = anchor.top - 20, below = innerHeight - anchor.bottom - 20;
      open.below = below >= Math.min(300, card.scrollHeight) || below >= above;
      card.style.setProperty("--preview-height", Math.max(48, open.below ? below : above) + "px");
      const box = card.getBoundingClientRect();
      const left = Math.max(8, Math.min(anchor.left, innerWidth - box.width - 8));
      const top = open.below ? anchor.bottom + 12 : anchor.top - box.height - 12;
      card.style.setProperty("--preview-left", left + "px");
      card.style.setProperty("--preview-top", Math.max(8, top) + "px");
    }
    function show(trigger, ev) {
      const card = cards.get(trigger.dataset.previewMark);
      if (!card?.isConnected || card.querySelector(":modal")) return;
      if (open?.trigger === trigger) { clearTimeout(leaveTimer); leaveTimer = null; return; }
      close();
      const row = card.parentElement, height = row.style.height;
      const line = Math.max(0, [...trigger.getClientRects()].findIndex(r => ev?.clientY >= r.top && ev?.clientY <= r.bottom));
      const events = new AbortController();
      open = { trigger, card, row, height, line, events, origin: null, below:true };
      row.style.height = row.getBoundingClientRect().height + "px";
      card.dataset.markPreview = "";
      card.setAttribute("role", "dialog");
      card.setAttribute("aria-label", "Passage updates");
      card.popover = "manual";
      card.showPopover();
      trigger.setAttribute("aria-expanded", "true");
      position();
      const signal = events.signal;
      const offEscape = bus.keys({ escape: { to: () => {
        if (!card.querySelector(":modal")) close(card.contains(document.activeElement));
      }, label: "close passage updates", in_inputs: true, only: true } });
      signal.addEventListener("abort", offEscape, { once:true });
      listen(document, "pointermove", move, signal, true);
      listen(document, "pointerdown", outside, signal, true);
      listen(document, "focusin", focused, signal, true);
      listen(document, "keydown", key, signal, true);
      listen(document, "scroll", e => { if (!card.contains(e.target)) position(); }, signal, true);
      listen(window, "resize", position, signal);
      // A growing live component can change the better side of its anchor.
      const observer = new ResizeObserver(position);
      observer.observe(card);
      signal.addEventListener("abort", () => observer.disconnect(), { once:true });
    }
    function move(ev) {
      if (!open || ev.pointerType === "touch" || open.card.querySelector(":modal")) return;
      const { card, trigger, origin, below } = open;
      if (trigger.contains(ev.target)) open.origin = { x:ev.clientX, y:ev.clientY };
      const inside = card.contains(ev.target) || trigger.contains(ev.target);
      if (inside || (origin && crossing(ev.clientX, ev.clientY, origin, card.getBoundingClientRect(), below))) {
        clearTimeout(leaveTimer); leaveTimer = null;
        return;
      }
      if (card.contains(document.activeElement) || trigger === document.activeElement) return;
      if (!leaveTimer) leaveTimer = setTimeout(() => close(), 160);
    }
    function outside(ev) {
      if (!open.card.querySelector(":modal") && !open.card.contains(ev.target) && !open.trigger.contains(ev.target)) close();
    }
    function focused(ev) {
      if (!open || open.card.querySelector(":modal") || open.card.contains(ev.target) || open.trigger.contains(ev.target)) return;
      close();
    }
    function key(ev) {
      if (!open || open.card.querySelector(":modal")) return;
      const { card, trigger } = open;
      if (ev.key === "Escape") {
        ev.preventDefault(); ev.stopImmediatePropagation();
        close(card.contains(document.activeElement));
      } else if (ev.target === trigger && ((ev.key === "Tab" && !ev.shiftKey) || ev.key === "ArrowDown" || (ev.key === "Enter" && !trigger.dataset.markLink))) {
        const first = [...card.querySelectorAll(controls)].find(el => el.getClientRects().length);
        if (first) { ev.preventDefault(); ev.stopImmediatePropagation(); first.focus({ preventScroll:true }); }
      }
    }
    function hover(ev) {
      if (ev.pointerType === "touch" || ev.buttons || open?.card.querySelector(":modal")) return;
      const el = ownTrigger(ev.target);
      if (!el) return;
      if (open && open.trigger !== el && open.origin && crossing(ev.clientX, ev.clientY, open.origin, open.card.getBoundingClientRect(), open.below)) return;
      show(el, ev);
    }
    listen(root, "pointerover", hover, lifetime.signal);
    listen(root, "focusin", ev => { const el = ownTrigger(ev.target); if (el && !restoring) show(el); }, lifetime.signal);
    listen(root, "pointerdown", ev => {
      touch = ev.pointerType === "touch" && ownTrigger(ev.target) ? { el:ownTrigger(ev.target), x:ev.clientX, y:ev.clientY } : null;
    }, lifetime.signal, true);
    listen(root, "pointerup", ev => {
      const start = touch; touch = null;
      if (!start || !start.el.contains(ev.target) || Math.hypot(ev.clientX - start.x, ev.clientY - start.y) > 8) return;
      if (open?.trigger === start.el) return;
      show(start.el, ev);
      if (open) tapped = { el:start.el, until:performance.now() + 500 };
    }, lifetime.signal, true);
    // Suppress only this tap's synthesized mouse events. A second tap can enter the text or follow the link.
    for (const type of ["mousedown", "click"]) listen(root, type, ev => {
      if (tapped && performance.now() <= tapped.until && tapped.el.contains(ev.target)) {
        ev.preventDefault(); ev.stopImmediatePropagation(); if (type === "click") tapped = null;
      }
    }, lifetime.signal, true);
    return { destroy() { lifetime.abort(); close(); } };
  }

  /** NOTES-11: a press on an underline let go where it began (a click, not a drag) says `note.mark.clicked
   *  { note, mark }` on the bus — the innermost mark under the pointer. The press is not taken: the caret goes
   *  where a click puts it, and a linked mark's own click still follows its link. */
  export function markPressed(b, note, ev) {
    if (ev.button !== 0) return;
    const u = ev.target?.closest?.(".nm-u[data-mark]");
    if (!u) return;
    const mark = u.dataset.mark, x = ev.clientX, y = ev.clientY;
    addEventListener("mouseup", (up) => { if (Math.abs(up.clientX - x) < 6 && Math.abs(up.clientY - y) < 6) b.emit("note.mark.clicked", { note, mark }); }, { once: true, capture: true });
  }
  /** A mark's line of state, `¶n · who · label`. */
  export function stateLine(m, n) {
    const p = document.createElement("div");
    p.className = "nm-state";
    p.dataset.markState = m.mark;
    p.textContent = `¶${n} · ${m.by} · ${m.label}`;
    return p;
  }

  /** The underlines of the open threads' ranges: set whole by the margin, mapped through every change between. */
  export const setThreadMarks = StateEffect.define();
  export const threadMarks = StateField.define({
    create: () => Decoration.none,
    update(deco, tr) {
      deco = deco.map(tr.changes);
      for (const e of tr.effects) if (e.is(setThreadMarks)) deco = e.value;
      return deco;
    },
    provide: (f) => EditorView.decorations.from(f),
  });
</script>

<script>
  import {threadPage,passageKey} from "./comment-pin.svelte";
  import {watchMarkPreference} from "./page-comment-marks.svelte";
  let commentMarks=$state(true);
  $effect(()=>watchMarkPreference(value=>commentMarks=value));
  import { tick as settled, untrack } from "svelte";
  import { bus, live, markdown } from "plexus-ui/host";
  import * as Y from "yjs";
  import { mediaLinks } from "./ticket-view.svelte";
  // EDITOR-20: a ticket id in a question or an answer is the same pill a body draws (ticket-pills).
  import PillTable, { drawPills } from "./ticket-pills.svelte";
  import Composer from "./comment-composer.svelte";
  import { commentUploads, appendFile } from "./comment-files.svelte";

  // NOTES-28: `page` the page of the note drawn (`{ from, to }`, none when it has no pages), `pages` every page
  // (`{ id, title, from, to }`), `go(from, to)` the editor's way to a passage: its page chosen, then scrolled to.
  let { id, ydoc = null, view = () => null, tick = 0, page = null, pages = [], go = null } = $props();
  // Beside a surface (editor-body hands its view and the note's CRDT) the cards stand at their ranges;
  // alone (the sheet) they are a list, each range as the service resolved it.
  const placedBeside = untrack(() => ydoc != null);
  const b = bus();
  const doc_id = untrack(() => id);
  const threads = live({ snapshot: "notes.threads", params: () => ({ id: doc_id }), changes: "notes.watch", changes_params: () => ({ id: doc_id }), key: "thread",
                         on: { asked: "upsert:thread", replied: "upsert:thread", resolved: "upsert:thread" } });
  const fromB64 = (t) => Uint8Array.from(atob(t), (c) => c.charCodeAt(0));
  /** Where a relative position stands in the page's copy now (a UTF-16 index), or null. */
  function at(rel) {
    if (!ydoc) return null;
    try { return Y.createAbsolutePositionFromRelativePosition(Y.decodeRelativePosition(fromB64(rel)), ydoc)?.index ?? null; } catch { return null; }
  }
  let showResolved = $state(false);
  let wrap = $state(null);
  /** Every thread with its range in this copy — re-read on every change of the text (`tick`). */
  const placed = $derived.by(() => {
    void tick;
    return threads.rows.filter((t) => t.thread && t.anchor).map((t) => {
      const from = ydoc ? at(t.anchor.from) : t.from ?? null, to = ydoc ? at(t.anchor.to) : t.to ?? null;
      const detached = from == null || to == null || (to <= from && t.quote !== "");
      return { ...t, a: detached ? null : from, z: detached ? null : to, gone: detached };
    }).sort((x, y) => (x.gone - y.gone) || ((x.a ?? 0) - (y.a ?? 0)) || (x.at - y.at));
  });
  // NOTES-5: the marks, each where its anchor stands in this copy now; a detached one is drawn nowhere.
  const marks = live({ snapshot: "notes.marks", params: () => ({ id: doc_id }), changes: "notes.watch", changes_params: () => ({ id: doc_id }), key: "mark",
                       on: { mark_changed: "upsert:mark", mark_removed: "remove:mark" } });
  const marked = $derived.by(() => {
    void tick;
    return marks.rows.filter((m) => m.mark && m.anchor).map((m) => {
      const a = ydoc ? at(m.anchor.from) : m.from ?? null, z = ydoc ? at(m.anchor.to) : m.to ?? null;
      return { mark: m.mark, link: m.link ?? null, label: m.label ?? null, by: m.by, a, z,
               component: m.component ?? null, version: m.version ?? null, props: m.props ?? null };
    }).filter((m) => m.a != null && m.z != null && m.z > m.a);
  });
  $effect(() => {
    const ranges = marked.slice().sort((x, y) => (x.a - y.a) || (x.z - y.z));
    untrack(() => {
      const v = view();
      if (!v) return;
      const len = v.state.doc.length;
      // A paragraph may have several exact-request underlines and one shared update card.
      const breaks = v.state.doc.toString().matchAll(/\n[ \t]*\n/g);
      let next = breaks.next(), paragraph = [];
      const assign = () => {
        const owners = paragraph.filter(m => m.component && m.version);
        for (const m of paragraph) {
          const owner = m.component ? m : owners.findLast(other => other.a <= m.a) ?? owners[0];
          m.preview = owner?.mark;
        }
        paragraph = [];
      };
      for (const m of ranges) {
        if (!next.done && next.value.index < m.a) {
          assign();
          while (!next.done && next.value.index < m.a) next = breaks.next();
        }
        paragraph.push(m);
      }
      assign();
      const keyOf = (xs) => JSON.stringify(xs.map((m) => [m.a, m.z, m.mark, m.link, m.label, m.by, m.component, m.version, m.props, m.preview]));
      const held = [];
      v.state.field(noteMarks, false)?.between(0, len, (a, z, d) => { held.push({ a, z, ...d.spec.m }); });
      if (keyOf(held) === keyOf(ranges.filter((m) => m.z <= len))) return; // the surface holds them already
      const deco = ranges.filter((m) => m.z <= len).map((m) => Decoration.mark({ class: m.link ? "nm-u nm-linked" : "nm-u", attributes: { "data-mark": m.mark, ...(m.preview ? { "data-preview-mark": m.preview, tabindex: "0", "aria-haspopup": "dialog", role: m.link ? "link" : "button" } : {}), ...(m.link ? { "data-mark-link": m.link, title: m.link } : {}) },
                                                                      m: { mark: m.mark, link: m.link, label: m.label, by: m.by, component: m.component, version: m.version, props: m.props, preview: m.preview } }).range(m.a, m.z));
      v.dispatch({ effects: setNoteMarks.of(Decoration.set(deco, true)) });
    });
  });
  // NOTES-28: beside the text, the threads of the page drawn; those of another page are named under them, each a
  // way to its passage (a detached one, on no page, is listed as before).
  const onPage = (t) => !page || t.gone || (t.a >= page.from && t.a <= page.to);
  const open = $derived(placed.filter((t) => !t.resolved));
  const resolved = $derived(placed.filter((t) => t.resolved && onPage(t)));
  const shown = $derived((showResolved ? placed : open).filter(onPage));
  const elsewhere = $derived(page ? open.filter((t) => !onPage(t)).map((t) => ({ ...t, on: pages.find((p) => t.a >= p.from && t.a <= p.to)?.title ?? "" })) : []);
  // A link to a thread (`#/note/<id>?thread=<thread>`: the discussion index, Threads, a mark's link) whose passage
  // is on another page opens that page; its card, drawn there, takes the focus (`reveal`).
  let asked = $state(new URLSearchParams(location.hash.split("?")[1] ?? "").get("thread"));
  $effect(() => {
    const heard = () => { asked = new URLSearchParams(location.hash.split("?")[1] ?? "").get("thread"); went = null; };
    addEventListener("hashchange", heard);
    return () => removeEventListener("hashchange", heard);
  });
  let went = null;
  $effect(() => {
    const want = asked, t = want ? placed.find((x) => x.thread === want) : null;
    if (!t || t.gone || want === went || !view()) return;
    untrack(() => {
      went = want;
      if (!onPage(t)) go?.(t.a, t.z);
      else settled().then(() => wrap?.querySelector(`[data-thread="${CSS.escape(want)}"]`)?.focus());
    });
  });

  // The underlines, set whole whenever the threads or the text move.
  $effect(() => {
    const ranges = commentMarks ? open.filter((t) => !t.gone && t.z > t.a) : [];
    untrack(() => {
      const v = view();
      if (!v) return;
      const len = v.state.doc.length;
      const marks = ranges.filter((t) => t.z <= len).map((t) => Decoration.mark({ class: "dm-range", attributes: { "data-thread": t.thread } }).range(t.a, t.z));
      v.dispatch({ effects: setThreadMarks.of(Decoration.set(marks, true)) });
    });
  });

  // Each card at the height of its range, pushed down past the one above it.
  $effect(() => {
    void shown; void tick; void elsewhere;
    untrack(() => settled().then(() => {
      const v = view();
      if (!wrap || !v) return;
      const wide = getComputedStyle(wrap).position === "absolute";
      const base = wrap.getBoundingClientRect().top;
      let floor = 0;
      for (const card of wrap.querySelectorAll("[data-thread]")) {
        const t = shown.find((x) => x.thread === card.dataset.thread);
        if (!wide || !t) { card.style.top = ""; continue; }
        const c = t.gone ? null : v.coordsAtPos(Math.min(t.a, v.state.doc.length));
        const want = c ? c.top - base : floor;
        const top = Math.max(want, floor);
        card.style.top = `${top}px`;
        floor = top + card.offsetHeight + 8;
      }
      const rest = wrap.querySelector("[data-field=elsewhere]");
      if (rest) { rest.style.top = wide ? `${floor}px` : ""; if (wide) floor = floor + rest.offsetHeight + 8; }
      wrap.style.minHeight = wide ? `${floor}px` : "";
    }));
  });

  let drafts = $state({});
  let refused = $state({});
  let replying = $state({});
  async function reply(t) {
    const body = (drafts[t.thread] ?? "").trim();
    if (!body || replying[t.thread]) return;
    replying[t.thread] = true;
    try {
      const r = await b.call("notes.reply", { id: doc_id, thread: t.thread, body });
      if (r.ok && r.events?.some((e) => e.type === "replied")) { drafts[t.thread] = ""; refused[t.thread] = ""; }
      else refused[t.thread] = String(r.message ?? r.events?.[0]?.message ?? r.events?.[0]?.type ?? "refused");
    } finally { replying[t.thread] = false; }
  }
  async function resolve(t, again) {
    const r = await b.call("notes.resolve", { id: doc_id, thread: t.thread, open: again || undefined });
    if (!r.ok) refused[t.thread] = String(r.message ?? "refused");
  }
  // The owner, 2026-12-08 (canvas chat ff5b9bdb on note 540tjd3a): every comment field is the shared pill,
  // comment-composer. A picture or file pasted, dropped or picked into an answer goes to the note's media and its
  // link into the answer, shown as a preview above the field. Enter posts (EDITOR-13's ctrl/⌘+enter chord went:
  // in the pill a modifier with Enter is a new line, as in every other comment field).
  const uploads = commentUploads((params) => b.call("media.put", params));
  function attach(t, files) {
    uploads.add(t.thread, files, { note: doc_id }, (link) => { drafts[t.thread] = appendFile(drafts[t.thread], link); });
  }
  const when = (ms) => new Date(ms).toLocaleString([], { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
  function reveal(node, id) {
    const requested = new URLSearchParams(location.hash.split("?")[1]).get("thread");
    if (requested === id) requestAnimationFrame(() => { if (node.isConnected) node.focus(); });
  }
</script>

<PillTable/><aside class="note-margin" data-field="margin" data-beside={placedBeside ? "" : undefined} aria-label="Comments on the note" bind:this={wrap}>
  {#each shown as t (t.thread)}
    <article class="card" data-thread={t.thread} tabindex="-1" use:reveal={t.thread} data-state={t.resolved ? "resolved" : t.gone ? "detached" : "open"}>
      <p class="quote" title={t.quote}>{#if t.gone}<span class="tag" data-detached>detached</span>{/if}«{t.quote.length > 80 ? t.quote.slice(0, 80) + "…" : t.quote}»</p>
      <div class="q"><b>{t.by}</b>{#if t.to_whom} → <b data-field="to-whom">{t.to_whom}</b>{/if} <span class="muted">{when(t.at)}</span><div class="md" use:drawPills={t.question}>{@html markdown(mediaLinks(t.question))}</div></div>
      <a class="link" href={threadPage(passageKey(doc_id,t.thread))}>Open in Threads</a>
      {#each t.replies ?? [] as r (r.n)}
        <div class="r" data-reply={r.n}><b>{r.by}</b> <span class="muted">{when(r.at)}</span><div class="md" use:drawPills={r.body}>{@html markdown(mediaLinks(r.body))}</div></div>
      {/each}
      {#if t.resolved}
        <p class="muted done">resolved by {t.resolved.by} · <button type="button" class="link" data-action="reopen" onclick={() => resolve(t, true)}>open again</button></p>
      {:else}
        <div class="say" data-field="reply" data-reply-to={t.thread}>
          <Composer autofocus={false} fieldLabel="Reply to thread" submitLabel="Post reply" placeholder="Write a comment…"
            value={drafts[t.thread] ?? ""} edit={(text) => (drafts[t.thread] = text)} choose={(files) => attach(t, files)}
            send={() => reply(t)} disabled={!!replying[t.thread]}
            sending={uploads.sending.get(t.thread) ?? ""} issue={uploads.errors.get(t.thread) ?? ""}/>
        </div>
        <p class="acts">
          <button type="button" class="pick" data-action="resolve" onclick={() => resolve(t, false)}>resolve</button>
        </p>
      {/if}
      {#if refused[t.thread]}<p class="no" data-refused>{refused[t.thread]}</p>{/if}
    </article>
  {/each}
  {#if elsewhere.length}
    <section class="elsewhere" data-field="elsewhere" aria-label="Comments on other pages">
      <p class="muted head">on other pages</p>
      {#each elsewhere as t (t.thread)}
        <button type="button" class="away" data-thread-away={t.thread} onclick={() => go?.(t.a, t.z)}><span class="quote">«{t.quote.length > 60 ? t.quote.slice(0, 60) + "…" : t.quote}»</span> <span class="muted">{t.on}</span></button>
      {/each}
    </section>
  {/if}
  {#if resolved.length}
    <button type="button" class="count" data-field="resolved-count" aria-pressed={showResolved} onclick={() => (showResolved = !showResolved)}>{showResolved ? "hide" : "show"} {resolved.length} resolved</button>
  {/if}
</aside>

<style>
  .note-margin { font-size: 13px; color: var(--ink); }
  .note-margin[data-beside] { position: absolute; top: 0; left: calc(100% + 16px); width: 220px; }
  .note-margin[data-beside] .card { position: absolute; margin: 0; left: 0; right: 0; }
  .card { margin-bottom: 8px; padding: 8px 10px; background: var(--card); border: var(--border) solid var(--line); border-left: 3px solid var(--accent); border-radius: var(--radius); box-shadow: 0 2px 8px var(--shadow); }
  .card[data-state=resolved] { border-left-color: var(--line); opacity: .75; }
  .card[data-state=detached] { border-left-color: var(--warn); }
  .quote { margin: 0 0 4px; overflow: hidden; color: var(--muted); font-style: italic; white-space: nowrap; text-overflow: ellipsis; }
  .tag { margin-right: 4px; padding: 0 4px; font-style: normal; color: var(--warn); border: var(--border) solid var(--warn); border-radius: var(--radius-sm); }
  .q, .r { margin: 4px 0; }
  .r { padding-left: 8px; border-left: 2px solid var(--line); }
  .md :global(p) { margin: 2px 0; }
  .md :global(img) { max-width: 100%; border-radius: var(--radius-sm); }
  .md :global(a:not(.tpill)) { color: var(--accent); }
  /* EDITOR-20: a ticket id as a pill (ticket-pills): the chip's shape, its stage's colour (`data-stage`, the
     status tokens). */
  .md :global(a.tpill[data-pill]) { display: inline-flex; align-items: baseline; gap: 4px; max-width: 100%; padding: 0 7px; font-family: var(--font-text); font-size: 13px; line-height: 18px; white-space: nowrap; color: var(--chip-fg); text-decoration: none; background: var(--chip-bg); border: var(--border) solid var(--chip-line); border-radius: var(--radius-pill); }
  .md :global(a.tpill[data-pill]:hover), .md :global(a.tpill[data-pill][data-sheet~=hover]) { border-color: var(--line); }
  .md :global(a.tpill[data-pill]:focus-visible) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .md :global(a.tpill[data-pill] .tpill-title) { max-width: 36ch; overflow: hidden; text-overflow: ellipsis; font-family: var(--sans); }
  .md :global(a.tpill[data-stage=draft]) { color: var(--st-draft-fg); background: var(--st-draft-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=pending]) { color: var(--st-pending-fg); background: var(--st-pending-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=ready]) { color: var(--st-ready-fg); background: var(--st-ready-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=coding]) { color: var(--st-coding-fg); background: var(--st-coding-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=in-review]) { color: var(--st-in-review-fg); background: var(--st-in-review-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=complete]) { color: var(--st-complete-fg); background: var(--st-complete-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=blocked]) { color: var(--st-blocked-fg); background: var(--st-blocked-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=superseded]) { color: var(--st-superseded-fg); background: var(--st-superseded-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=canceled]) { color: var(--st-canceled-fg); background: var(--st-canceled-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=epic]) { color: var(--st-epic-fg); background: var(--st-epic-bg); border-color: transparent; }
  .md :global(a.tpill[data-stage=doc]) { color: var(--st-doc-fg); background: var(--st-doc-bg); border-color: transparent; }
  .muted { color: var(--muted); font-size: 13px; }
  .done { margin: 6px 0 0; }
  .say { margin-top: 6px; min-width: 0; }
  .acts { display: flex; gap: 6px; margin: 4px 0 0; }
  .pick { padding: 0 8px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .pick:hover, .pick:global([data-sheet~=hover]) { background: var(--hover); }
  .pick:focus-visible, .pick:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .pick:disabled, .pick:global([data-sheet~=disabled]) { color: var(--disabled); cursor: not-allowed; }
  .link { padding: 0; font: inherit; color: var(--accent); background: none; border: 0; cursor: pointer; text-decoration: underline; }
  .link:focus-visible, .link:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .count { position: static; left: 0; padding: 2px 8px; font: inherit; font-size: 13px; color: var(--muted); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .count:focus-visible, .count:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .no { margin: 4px 0 0; color: var(--warn); }
  .note-margin[data-beside] .count { position: absolute; bottom: -28px; }
  /* NOTES-28: the threads of other pages, under the page's own. */
  .note-margin[data-beside] .elsewhere { position: absolute; left: 0; right: 0; }
  .elsewhere { margin: 0 0 8px; }
  .elsewhere .head { margin: 0 0 4px; }
  .away { display: block; box-sizing: border-box; width: 100%; margin: 0 0 4px; padding: 4px 8px; overflow: hidden; font: inherit; text-align: start; text-overflow: ellipsis; white-space: nowrap; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-left: 3px solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .away .quote { display: inline; margin: 0; }
  .away:hover, .away:global([data-sheet~=hover]) { background: var(--hover); }
  .away:focus-visible, .away:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  @media (max-width: 1399px) {
    .note-margin[data-beside] { position: static; width: auto; margin-top: 16px; }
    .note-margin[data-beside] .card { position: static; margin-bottom: 8px; }
    .note-margin[data-beside] .count { position: static; }
    .note-margin[data-beside] .elsewhere { position: static; }
  }
  /* NOTES-4: in a note's column beside its slot, a list under the text, flat. */
  @container note-col (max-width: 1099px) {
    .note-margin[data-beside] { position: static; width: auto; margin-top: 16px; }
    .note-margin[data-beside] .card { position: static; margin-bottom: 8px; box-shadow: none; }
    .note-margin[data-beside] .count { position: static; }
    .note-margin[data-beside] .elsewhere { position: static; }
  }
  /* EDITOR-12: on a phone a card is the column's width and its words break: the quote wraps to two lines. */
  @media (max-width: 640px) {
    .card { overflow-wrap: anywhere; min-width: 0; }
    .quote { display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; white-space: normal; }
    .acts { flex-wrap: wrap; }
  }
</style>

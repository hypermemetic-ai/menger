<!-- SHELL.176-8 (owner, 2026-11-17: "we need a right click menu that isn't the componet replacement
     menu … we need the same kind of thing as menger-v1"): menger's own right-click menu, v1's
     (frontend/src/menu, AGS-16, AGS-20, ACT-4) in behaviour, as one component placed once by app-top's
     bound mark, so every page with the top bar has it.

     The application's one right-click handler (owner, 2026-12-06: "a single right click handler across
     the entire application. everywhere. including inside any canvas"): one listener, on the window in
     the capture phase, for the top page and every same-origin frame in it at any depth — live-canvas's
     pages are the app itself, framed, and their right clicks open this menu once, over the whole page,
     at the pointer; "Open" opens in the frame it came from. A right click on a canvas page's cover is
     on the page beneath it. Several mounted at once (a section filled by app-top draws a second top,
     a framed page its own) listen once — the topmost window holds it, its first menu hears it, the next
     takes it when it goes. Anything else that wants a right click (editor-body's fold) claims it with
     `claimRightClick` and is asked first; nothing else in menger listens for `contextmenu`. It stops every right click before the engine's listener on the document
     hears it, so a plain right click never opens the engine's section menu; with Alt held it touches
     nothing and the engine's menu opens as before. It leaves the browser its own menu — the event
     stopped, never prevented — in a text field, a contenteditable or the editor (`.cm-editor`), on a
     selection inside what was clicked, with Shift held, and where it has nothing to offer.

     What it offers, in order:
     - on a ticket — the nearest element carrying `data-menu-ticket` (the nav's rows, the board's, the
       ticket page's head, the search page's and the queue's rows, a ticket's relations and chips), else
       the nearest link to a ticket (ticket-links' shapes, read by `named`): Open, Open in new tab,
       Copy id, Copy link; then the writes this person holds on that ticket — Status (the current one
       marked), Kind (the current one marked), Labels (each one taken off, one added by typing),
       Archive (what it takes said first, then confirmed) or Restore on an archived ticket. Who holds
       a write: the roles `auth.requires` names for its method, asked of the ticket with
       `tickets.may` (the service decides, as the write itself would). A write's answer closes the
       menu; its refusal is said in the menu (`[data-refused]`), in the service's words.
     - on a section, for a person who holds `ui.slots.set` (its roles, held on `*` in
       `auth.whoami`'s memberships): the section's name (layout · slot), the component filling it
       and its default — `ui.slots.list`'s assignment and the default it overrides, else the live
       manifest's `slots[layout][slot]` — and "back to default" (`ui.slots.clear`) when they differ.
       The other components a section may take are not offered (SHELL.176-1: nothing says which a
       section can draw; offering all of them is how the nav broke on 2026-11-13). Alt + right
       click is the engine's menu, which still swaps one.

     The keyboard: the menu key or Shift+F10 (the browser's own context-menu keys, which reach the page
     as a `contextmenu` event on the focused element) open it at that element; focus goes to its
     first item, ↑ ↓ move (Home, End), → opens a group and ← closes it, Enter chooses, Escape closes
     it and focus goes back where it was. Escape, a press outside, the person's own scroll (a wheel or a touch's move
     outside the menu; the page scrolling by itself is not theirs), a route change, the
     window losing focus or a choice close it. The menu is drawn on the top layer (a manual popover),
     placed at the pointer and moved left and up as needed to stay inside the window.

     Marks: `[data-ticket-menu]` (`data-for` the ticket's id, `data-keyboard`), each item
     `[data-menu-item=open|open-tab|copy-id|copy-link|status|kind|labels|archive|archive-confirm|restore|section-default]`,
     `[data-status-to=S]` / `[data-kind-to=K]` (`aria-checked` on the current), `[data-label-off=L]`,
     `input[data-label-add]`, `[data-menu-section]` with `[data-section-name]`,
     `[data-section-component]`, `[data-section-default]`; `[data-refused]`, `[data-menu-said]`.
     `sheet` draws it open with a sample ticket, as the sheet shows it, and listens to nothing.

     Not here (SHELL.176-1): Parent and the actions' undo; a ticket drawn in an opaque frame (m-mockup's
     sandbox, m-live's other origin: no page script reaches into it). -->
<script module>
  export const uses = ["tickets.get", "tickets.may", "auth.requires", "auth.whoami",
    "tickets.set_status", "tickets.set_kind", "tickets.label", "tickets.archive", "tickets.restore",
    "ui.slots.list", "ui.slots.clear", "ui.history"];

  /** The statuses a ticket is set to (set_status's values; a doc's `Doc` is never set). No shared list
   *  is exported in ui/src: ticket-actions, ticket-head and bulk-bar keep their own. */
  export const STATUSES = ["Draft", "Pending", "Ready", "Coding", "In Review", "Blocked", "Complete", "Epic", "Superseded", "Canceled"];
  /** The kinds (set_kind's values: the owner's five and doc). */
  export const KINDS = ["scope", "execution", "build", "gap", "spike", "doc"];
  /** The writes, each offered to whoever holds it on the ticket. */
  const WRITES = ["tickets.set_status", "tickets.set_kind", "tickets.label", "tickets.archive", "tickets.restore"];
  const ROLE_ORDER = ["viewer", "editor", "admin"];

  /** Where the browser keeps its own menu: a field, a contenteditable, the editor. */
  const EDITABLE = "input, textarea, select, [contenteditable]:not([contenteditable=false]), .cm-editor";

  /** Whether the right click on `el` is the browser's: in something editable, or on a selection inside it. */
  export function browsers(el) {
    if (!el?.closest) return false;
    if (el.closest(EDITABLE) || el.isContentEditable) return true;
    const win = el.ownerDocument?.defaultView; // the frame's own, when the click is in one
    const sel = typeof win?.getSelection === "function" ? win.getSelection() : null;
    return !!sel && !sel.isCollapsed && sel.toString().trim() !== "" && sel.containsNode(el, true);
  }

  /** The ticket `el` stands for: `{ ref, el }` — the nearest `[data-menu-ticket]`, else the nearest link
   *  to a ticket (`ref` its uid or its name, as the route spells it; `named` is the link helper's). */
  export function ticketOf(el, named) {
    const host = el?.closest?.("[data-menu-ticket]");
    if (host) return { ref: host.getAttribute("data-menu-ticket"), el: host };
    const a = el?.closest?.("a[href]");
    if (!a) return null;
    let hash = "";
    try { hash = new URL(a.getAttribute("href"), a.baseURI ?? location.href).hash; } catch { return null; }
    const n = named(hash);
    return n ? { ref: n.uid ?? n.name, el: a } : null;
  }

  /** The section `el` is drawn in: the nearest `[data-slot]` that is no bound mark, with its layout. */
  export function sectionOf(el) {
    const s = el?.closest?.("[data-slot]:not([data-component])");
    const layout = s?.getAttribute("data-layout");
    return s && layout ? { layout, slot: s.getAttribute("data-slot"), el: s } : null;
  }

  /** `{ x, y }` moved so a box `w` × `h` stays inside a window `W` × `H`, `pad` from its edges. */
  export function clamp(x, y, w, h, W, H, pad = 4) {
    return { x: Math.max(pad, Math.min(x, W - w - pad)), y: Math.max(pad, Math.min(y, H - h - pad)) };
  }

  // ── The application's one right-click handler ──────────────────────────────────────────────
  // (owner, 2026-12-06: "a single right click handler across the entire application. everywhere.
  // including inside any canvas".) Every right click in the app — the top page and every same-origin
  // frame in it, at any depth (live-canvas's pages, which are the app itself) — reaches one listener:
  // the topmost window whose menu is mounted holds it and listens, in the capture phase, on its own
  // window and on each frame's window (adopted as it loads). A frame's own menu does not listen. What
  // else wants a right click does not add a listener: it claims through `claimRightClick`, and is asked
  // first; returning true takes the click (it prevents the browser's menu itself). An opaque frame
  // (m-mockup's sandbox, m-live's other origin) is out of any page script's reach: its right click
  // stays its own.
  // The state is kept on each window (`Symbol.for` is the same in every realm), so several bundles of
  // this module, and the app in a frame, find each other.
  const KEY = Symbol.for("menger.right-click");
  /** A window's share: its claimants, its mounted menus' openers (the first is the one heard), the
   *  listener it runs when it holds (`off`), the window that adopted it (`root`), the frames it adopted. */
  function shareOf(w) {
    try { return w ? (w[KEY] ??= { claimants: [], heard: [], off: null, root: null, frames: new Map(), adopt: null, reclaim: null }) : null; }
    catch { return null; } // another origin
  }
  const isEl = (x) => x?.nodeType === 1;

  /** Something other than the menu that wants a right click in this window (the editor's fold, …):
   *  `fn(event)` is asked before the menu, in the order claimed; true takes the click. Returns the off. */
  export function claimRightClick(fn) {
    const h = shareOf(window);
    h.claimants.push(fn);
    join(h);
    return () => { const i = h.claimants.indexOf(fn); if (i >= 0) h.claimants.splice(i, 1); leave(h); };
  }

  /** Whether a claimant in the window the right click came from took it. */
  function claimed(e) {
    const el = e.composedPath?.()[0] ?? e.target;
    if (e.altKey || (e.shiftKey && e.button === 2)) return false;
    const share = shareOf(el?.ownerDocument?.defaultView ?? window);
    for (const claim of [...(share?.claimants ?? [])]) if (claim(e) === true) return true;
    return false;
  }

  /** The window that holds the right click above `w`: the nearest same-origin ancestor that holds it, or
   *  that one's own holder. Null when none does. */
  function holderAbove(w) {
    for (let p = w; ;) {
      let up;
      try { up = p.parent; } catch { return null; }
      if (!up || up === p) return null;
      const h = shareOf(up);
      if (!h) return null;
      if (h.root) return h.root;
      if (h.off) return up;
      p = up;
    }
  }

  /** Listen on `w` for this window (the holder): its right clicks, and its frames as they load. */
  function watch(w) {
    // This window's menu hears it; with none mounted here, the menu of the window it came from, else
    // only the claimants.
    const fire = (e) => {
      const from = (e.composedPath?.()[0] ?? e.target)?.ownerDocument?.defaultView;
      const menu = shareOf(window).heard[0] ?? (from && from !== window ? shareOf(from)?.heard[0] : null);
      if (menu) menu(e);
      else if (!e.altKey && claimed(e)) e.stopPropagation();
    };
    const loaded = (e) => { if (e.target?.localName === "iframe") adoptFrame(e.target); };
    const gone = () => { shareOf(window).frames.get(w)?.(); shareOf(window).frames.delete(w); };
    w.addEventListener("contextmenu", fire, true);
    w.document.addEventListener("load", loaded, true);
    if (w !== window) w.addEventListener("pagehide", gone);
    for (const f of w.document.querySelectorAll("iframe")) adoptFrame(f);
    return () => {
      w.removeEventListener("contextmenu", fire, true);
      w.document.removeEventListener("load", loaded, true);
      if (w !== window) w.removeEventListener("pagehide", gone);
    };
  }
  function adoptFrame(f) {
    let w = null;
    try { w = f.contentDocument ? f.contentWindow : null; } catch { w = null; }
    if (w) adopt(w);
  }
  /** Take `w`'s right clicks into this window's handler: it stops listening for itself, as do its frames. */
  function adopt(w) {
    const mine = shareOf(window), h = shareOf(w);
    if (!h || w === window) return;
    if (mine.frames.has(w) && h.root === window) return;
    mine.frames.get(w)?.();
    h.off?.();
    h.off = null;
    for (const off of h.frames.values()) off();
    h.frames.clear();
    h.adopt = null;
    h.root = window;
    mine.frames.set(w, watch(w));
  }
  /** This window holds the right click itself. */
  function take(h) {
    h.root = null;
    h.adopt = adopt;
    h.off = watch(window);
  }

  /** This window takes part: it listens, or the window above that listens takes it in. */
  function join(h) {
    h.reclaim = () => { if ((h.heard.length || h.claimants.length) && !h.off && !h.root) take(h); };
    if (h.off || h.root) return;
    const above = holderAbove(window);
    if (above) shareOf(above).adopt?.(window);
    else take(h);
  }
  /** Nothing here wants a right click any more: the windows it held go back to their own. */
  function leave(h) {
    if (h.heard.length || h.claimants.length || !h.off) return;
    h.off();
    h.off = null;
    h.adopt = null;
    const frames = [...h.frames];
    h.frames.clear();
    for (const [w, off] of frames) { off(); const c = shareOf(w); if (c) { c.root = null; c.reclaim?.(); } }
  }

  // The mounted menus' openers, in the order they came; the first is heard.
  function hold(heard) {
    const h = shareOf(window);
    h.heard.push(heard);
    join(h);
    return () => { h.heard.splice(h.heard.indexOf(heard), 1); leave(h); };
  }

  /** A point in `win`'s viewport, in this window's: through each frame between, its place and its scale
   *  (live-canvas draws its pages scaled). */
  function inTop(win, x, y) {
    for (let w = win; w && w !== window; ) {
      const f = w.frameElement;
      if (!f) break;
      const r = f.getBoundingClientRect();
      const s = f.offsetWidth ? r.width / f.offsetWidth : 1;
      x = r.left + (f.clientLeft + x) * s;
      y = r.top + (f.clientTop + y) * s;
      w = f.ownerDocument.defaultView;
    }
    return { x, y };
  }

  /** A right click on a canvas page's cover (live-canvas's "click to use") is on the page beneath it:
   *  the element there, in the frame's own document, with its window. */
  function through(el, x, y) {
    const f = el?.closest?.("[data-frame-cover]")?.parentElement?.querySelector(":scope > iframe");
    if (!f) return null;
    let doc = null;
    try { doc = f.contentDocument; } catch { doc = null; }
    if (!doc) return null;
    const r = f.getBoundingClientRect();
    const s = f.offsetWidth ? r.width / f.offsetWidth : 1;
    const hit = doc.elementFromPoint((x - r.left) / s - f.clientLeft, (y - r.top) / s - f.clientTop);
    return hit ? { el: hit, win: doc.defaultView } : null;
  }

  // What each write needs, asked once a page.
  const NEEDS = new Map();
</script>

<script>
  import { appControls } from "./app-frame.svelte";
  import { tick } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref, permalink, copyText, named } from "./ticket-links.svelte";

  let { sheet = null } = $props();
  const b = bus();
  const onApp = appControls();

  // Who may put a section back: ui.slots.set's roles, held on `*` — known before a right click, so a
  // right click with nothing else to offer is the browser's at once.
  const slotNeeds = live({ snapshot: "auth.requires", params: { method: "ui.slots.set" }, key: "method", on: {} });
  const door = live({ snapshot: "auth.whoami", params: {}, key: "principal", on: {} });
  const maySections = $derived.by(() => {
    const roles = slotNeeds.rows.find((r) => r.method === "ui.slots.set")?.roles ?? [];
    return roles.length > 0 && (door.rows[0]?.memberships ?? []).some((m) => m.scope === "*" && (roles.includes(m.role) || m.role === "admin"));
  });

  const SAMPLE = { id: "SHEET-7", uid: null, title: "the kiln's second firing", status: "Coding", kind: "build", labels: ["needs-you"], archived: null };
  // The open menu: where, on what, how it was opened; null when closed.
  let at = $state(sheet != null ? { x: 0, y: 0, keyboard: false, ref: SAMPLE.id, section: { layout: "page-ticket", slot: "nav" } } : null);
  let t = $state(sheet != null ? SAMPLE : null); // the ticket, once got
  let missing = $state(false); // the ticket is none, or out of reach
  let may = $state(sheet != null ? Object.fromEntries(WRITES.map((m) => [m, true])) : {});
  let sec = $state(sheet != null ? { component: "app-top", default: "nav-tree-sv" } : null);
  let group = $state(sheet != null ? "status" : ""); // the group open: status | kind | labels
  let said = $state(null); // { asking } | { refused } | { said }
  let confirming = $state(null); // the archive's dry run: { text }
  let label = $state("");
  let box = $state(null);
  let opener = null; // where focus was, to go back to
  let seq = 0; // the open's number: an answer to an older one is dropped

  function asked(method) {
    if (!NEEDS.has(method)) NEEDS.set(method, b.call("auth.requires", { method }).then((r) => (r?.events ?? []).find((e) => Array.isArray(e?.roles))?.roles ?? [], () => []));
    return NEEDS.get(method);
  }
  const first = (r, type) => (r?.events ?? []).find((e) => e?.type === type);

  /** Open on a ticket (`ref`) and/or a section, at a point. */
  async function show(spot) {
    const n = ++seq;
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    at = spot;
    t = null;
    missing = false;
    may = {};
    sec = null;
    group = "";
    said = null;
    confirming = null;
    label = "";
    await tick();
    if (box && !box.matches?.(":popover-open")) box.showPopover?.();
    place();
    box?.querySelector("[role^=menuitem]")?.focus({ preventScroll: true });
    if (spot.ref) loadTicket(n, spot.ref);
    if (spot.section) loadSection(n, spot.section);
  }

  async function loadTicket(n, ref) {
    const r = await b.call("tickets.get", { id: ref });
    if (n !== seq) return;
    const got = first(r, "ticket")?.ticket ?? null;
    if (!got) { missing = true; return; }
    t = got;
    // Who may: each write's roles, asked of the ticket — the lowest role first, one `may` per role.
    const answers = new Map();
    const holds = (role) => {
      if (!answers.has(role)) answers.set(role, b.call("tickets.may", { id: got.id, role }).then((x) => first(x, "may")?.held === true, () => false));
      return answers.get(role);
    };
    const pairs = await Promise.all(WRITES.map(async (m) => {
      const roles = (await asked(m)).filter((x) => ROLE_ORDER.includes(x)).sort((a, c) => ROLE_ORDER.indexOf(a) - ROLE_ORDER.indexOf(c));
      for (const role of roles) if (await holds(role)) return [m, true];
      return [m, false];
    }));
    if (n !== seq) return;
    may = Object.fromEntries(pairs);
    await tick();
    place();
  }

  async function loadSection(n, s) {
    const r = await b.call("ui.slots.list", { layout: s.layout });
    if (n !== seq) return;
    const a = (r?.events ?? []).find((e) => e?.type === "assignment" && e.layout === s.layout && e.slot === s.slot);
    if (a) {
      sec = { component: a.component, default: a.default ?? null };
    } else {
      // No assignment: the default fills it — the live manifest's (the newest move of ui.history; the
      // page's own version before any), else what is drawn there.
      const drawn = [...(s.el?.children ?? [])].find((c) => c.localName.includes("-"))?.localName ?? null;
      let dflt = null;
      const h = await b.call("ui.history", { limit: 1 });
      const v = (h?.events ?? []).find((e) => e?.version)?.version ?? document.querySelector('meta[name="menger-ui-version"]')?.content;
      if (v && /^[0-9a-f]{64}$/.test(v)) {
        const m = await fetch(`/app/${v}/manifest.json`).then((x) => (x.ok ? x.json() : null), () => null);
        dflt = m?.slots?.[s.layout]?.[s.slot] ?? null;
      }
      if (n !== seq) return;
      sec = { component: dflt ?? drawn, default: dflt ?? drawn };
    }
    await tick();
    place();
  }

  /** Inside the window: at the point, moved left and up as needed; scrolled within when taller. */
  function place() {
    if (!box || !at || sheet != null) return;
    box.style.left = at.x + "px";
    box.style.top = at.y + "px";
    const r = box.getBoundingClientRect();
    const p = clamp(at.x, at.y, r.width, r.height, innerWidth, innerHeight);
    // The top layer places it against the window; were it ever not, the offset seen is taken back.
    box.style.left = p.x + (at.x - r.left) + "px";
    box.style.top = p.y + (at.y - r.top) + "px";
  }

  function close(refocus) {
    if (!at) return;
    seq++;
    at = null;
    t = null;
    sec = null;
    if (refocus && opener?.isConnected) opener.focus({ preventScroll: true });
    opener = null;
  }

  // The right click — the application's one handler: this window's, and every same-origin frame's in
  // it, through `watch`. A target in a frame is in another realm: it is told by `nodeType`, never by
  // `instanceof`.
  function heard(e) {
    if (e.altKey) return; // the engine's menu
    e.stopPropagation(); // never the engine's on a plain right click
    let el = e.composedPath?.()[0] ?? e.target;
    if (box && el?.nodeType && box.contains(el)) { e.preventDefault(); return; }
    if (e.shiftKey && e.button === 2) return; // the browser's, asked for
    let win = el?.ownerDocument?.defaultView ?? window;
    // Asked first: what claimed the right click in the window it came from (the editor's fold, …).
    if (claimed(e)) return;
    let from = isEl(el) ? el : el?.parentElement;
    if (browsers(from)) return;
    // On a canvas page's cover: what lies beneath it, in the page.
    const keyboard = e.button !== 2; // the menu key and Shift+F10 come as a right click on the focused element, its button not 2
    const under = keyboard ? null : through(from, e.clientX, e.clientY);
    let cx = e.clientX, cy = e.clientY;
    if (under) {
      const f = under.win.frameElement, r = f.getBoundingClientRect(), s = f.offsetWidth ? r.width / f.offsetWidth : 1;
      cx = (cx - r.left) / s - f.clientLeft;
      cy = (cy - r.top) / s - f.clientTop;
      from = under.el;
      win = under.win;
      if (browsers(from)) return;
    }
    const tk = ticketOf(from, named);
    const section = maySections ? sectionOf(from) : null;
    if (!tk && !section) return; // nothing to offer: the browser's
    e.preventDefault();
    if (keyboard) {
      const r = (tk?.el ?? from).getBoundingClientRect();
      cx = r.left + 8;
      cy = r.bottom;
    }
    const { x, y } = inTop(win, cx, cy);
    show({ x, y, keyboard, win: win === window ? null : win, ref: tk?.ref ?? null, section: section ? { layout: section.layout, slot: section.slot, el: section.el } : null });
  }

  /** Open, in the window the right click came from: a canvas page opens it in itself, not over the canvas. */
  function openIn(e) {
    const w = at?.win, h = href;
    close(false);
    if (!w || !h || e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    try { w.location.href = new URL(h, w.location.href).href; } catch { location.href = h; }
  }

  $effect(() => {
    if (sheet != null || !onApp) return;
    return hold(heard);
  });

  // Closing: a press outside, the person's own scroll (a wheel or a touch's move outside the menu: the page
  // scrolling by itself, focus brought into view or the nav moving to the open ticket, is not theirs and is
  // told from theirs by its event, never by a clock), a route change, the window losing focus.
  $effect(() => {
    if (!at || sheet != null) return;
    const away = (e) => { if (!e.composedPath().includes(box)) close(false); };
    const scrolled = (e) => { if (!(e.target instanceof Node && box?.contains(e.target))) close(false); };
    const moved = () => close(false);
    addEventListener("pointerdown", away, true);
    addEventListener("wheel", scrolled, { capture: true, passive: true });
    addEventListener("touchmove", scrolled, { capture: true, passive: true });
    // A press, a wheel or a route change in a frame this window holds closes it too.
    const frames = [...(shareOf(window)?.frames.keys() ?? [])];
    for (const w of frames) {
      try {
        w.addEventListener("pointerdown", moved, true);
        w.addEventListener("wheel", moved, { capture: true, passive: true });
        w.addEventListener("hashchange", moved);
      } catch {}
    }
    addEventListener("hashchange", moved);
    addEventListener("blur", moved);
    addEventListener("resize", moved);
    return () => {
      removeEventListener("pointerdown", away, true);
      removeEventListener("wheel", scrolled, { capture: true });
      removeEventListener("touchmove", scrolled, { capture: true });
      removeEventListener("hashchange", moved);
      removeEventListener("blur", moved);
      removeEventListener("resize", moved);
      for (const w of frames) {
        try {
          w.removeEventListener("pointerdown", moved, true);
          w.removeEventListener("wheel", moved, { capture: true });
          w.removeEventListener("hashchange", moved);
        } catch {}
      }
    };
  });

  // The keys, the menu's alone while it is open.
  const items = () => [...(box?.querySelectorAll("[role^=menuitem]:not([disabled]), input[data-label-add]") ?? [])];
  function step(d) {
    const all = items();
    if (!all.length) return;
    const i = all.indexOf(document.activeElement);
    all[i < 0 ? (d > 0 ? 0 : all.length - 1) : (i + d + all.length) % all.length].focus();
  }
  const edge = (end) => { const all = items(); (end ? all.at(-1) : all[0])?.focus(); };
  function opening(on) {
    const g = document.activeElement?.closest?.("[data-group-of]")?.getAttribute("data-group-of") ?? document.activeElement?.getAttribute?.("data-group");
    if (!g) return;
    if (on) toggle(g, true);
    else if (group === g) { group = ""; tick().then(() => box?.querySelector(`[data-group="${g}"]`)?.focus()); }
  }
  $effect(() => {
    if (!at || sheet != null) return;
    return b.keys({
      "escape": { to: () => close(true), in_inputs: true, only: true, label: "close the menu" },
      "arrowdown": { to: () => step(1), in_inputs: true, only: true, label: "the next item" },
      "arrowup": { to: () => step(-1), in_inputs: true, only: true, label: "the item before" },
      "home": { to: () => edge(false), only: true, label: "the first item" },
      "end": { to: () => edge(true), only: true, label: "the last item" },
      "arrowright": { to: () => opening(true), only: true, label: "open the group" },
      "arrowleft": { to: () => opening(false), only: true, label: "close the group" },
    });
  });

  async function toggle(g, focusIn = false) {
    group = group === g && !focusIn ? "" : g;
    await tick();
    place();
    if (focusIn && group === g) box?.querySelector(`[data-group-of="${g}"] [role^=menuitem], [data-group-of="${g}"] input`)?.focus();
  }

  // The reads.
  async function copy(text, what) {
    if (await copyText(text)) close(true);
    else said = { refused: `The clipboard is not available — the ${what}: ${text}` };
  }

  // The writes: an answer closes the menu, a refusal is said in it.
  async function write(call) {
    said = { asking: true };
    const n = seq;
    const r = await call;
    if (n !== seq) return null;
    const bad = (r?.events ?? []).find((e) => e?.type === "error" || e?.type === "not_found" || e?.type === "refused" || e?.type === "forbidden");
    if (!r?.ok || bad) {
      said = { refused: r?.message ?? bad?.message ?? (bad ? `${bad.type}${bad.id ? ` ${bad.id}` : ""}` : "refused") };
      await tick();
      place();
      return null;
    }
    said = null;
    // The write's ticket, told on the bus: a view that watches nothing (the nav's nodes) draws it.
    const changedTicket = (r.events ?? []).find((e) => e?.ticket?.id)?.ticket;
    if (changedTicket) b.emit("ticket.changed", { ticket: changedTicket });
    return r;
  }
  async function setStatus(s) {
    if (!t || said?.asking) return;
    if (s === t.status) return close(true);
    if (await write(b.call("tickets.set_status", { id: t.id, status: s, source: "app" }))) close(true);
  }
  async function setKind(k) {
    if (!t || said?.asking) return;
    if (k === t.kind) return close(true);
    if (await write(b.call("tickets.set_kind", { id: t.id, kind: k, source: "app" }))) close(true);
  }
  async function unlabel(l) {
    if (!t || said?.asking) return;
    if (await write(b.call("tickets.label", { id: t.id, remove: [l] }))) close(true);
  }
  async function labelKeyed(ev) {
    if (ev.key !== "Enter") return;
    ev.preventDefault();
    const l = label.trim();
    if (!l || !t || said?.asking) return;
    if (await write(b.call("tickets.label", { id: t.id, add: [l] }))) close(true);
  }
  async function dryArchive() {
    if (!t || said?.asking) return;
    const r = await write(b.call("tickets.archive", { ids: [t.id], dry_run: true }));
    if (!r) return;
    const ids = (r.events?.[0]?.ids ?? [t.id]);
    confirming = { text: ids.length > 1 ? `Archive ${ids.length} tickets (${t.id} and its subtree)` : `Archive ${t.id}` };
    await tick();
    place();
    box?.querySelector("[data-menu-item=archive-confirm]")?.focus();
  }
  async function archive() {
    if (!t || said?.asking) return;
    if (await write(b.call("tickets.archive", { ids: [t.id] }))) close(true);
  }
  async function restore() {
    if (!t || said?.asking) return;
    if (await write(b.call("tickets.restore", { ids: [t.id], with_children: true }))) close(true);
  }
  async function backToDefault() {
    if (!at?.section || said?.asking) return;
    const { layout, slot } = at.section;
    const r = await write(b.call("ui.slots.clear", { layout, slot }));
    if (r && !(r.events ?? []).some((e) => e?.type === "cleared")) {
      said = { refused: (r.events ?? []).map((e) => e?.message ?? e?.type).filter(Boolean).join(" · ") || "refused" };
      return;
    }
    if (r) close(true);
  }

  const id = $derived(t?.id ?? (at?.ref && !/^[0-9a-hjkmnp-tv-z]{8}$/.test(at.ref) ? at.ref : null));
  const href = $derived(t ? ticketHref(t) : id ? ticketHref({ id }) : null);
  const link = $derived(t ? permalink(t) : null);
  const writes = $derived(!!t && WRITES.some((m) => may[m]));
  const archived = $derived(t?.archived != null);
  const differs = $derived(!!sec && !!sec.default && sec.component !== sec.default);
  const hasTicket = $derived(!!at?.ref && !missing);
</script>

{#snippet check(on)}<span class="tm-mark" aria-hidden="true">{on ? "✓" : ""}</span>{/snippet}

{#if at}
  <div class="ticket-menu" data-surface="ticket-menu" data-ticket-menu data-for={id ?? undefined} data-keyboard={at.keyboard ? "" : undefined}
       data-sheet-open={sheet != null ? "" : undefined} role="menu" aria-label={id ? `${id}'s menu` : "the section's menu"}
       popover={sheet == null ? "manual" : undefined} bind:this={box}>
    {#if hasTicket}
      <div class="tm-head" data-menu-head>
        <b class="tm-id">{id ?? "…"}</b>{#if t?.title}<span class="tm-title">{t.title}</span>{/if}
      </div>
      <a class="tm-item" role="menuitem" data-menu-item="open" href={href ?? undefined} aria-disabled={href ? undefined : "true"} onclick={openIn}>Open</a>
      <a class="tm-item" role="menuitem" data-menu-item="open-tab" href={href ?? undefined} target="_blank" rel="noopener" aria-disabled={href ? undefined : "true"} onclick={() => close(true)}>Open in new tab</a>
      <button type="button" class="tm-item" role="menuitem" data-menu-item="copy-id" disabled={!id} onclick={() => copy(id, "id")}>Copy id</button>
      <button type="button" class="tm-item" role="menuitem" data-menu-item="copy-link" disabled={!link} onclick={() => copy(link, "link")}>Copy link</button>
      {#if writes}
        <div class="tm-rule" role="separator"></div>
        {#if may["tickets.set_status"] && t.kind !== "doc"}
          <button type="button" class="tm-item tm-group" role="menuitem" data-menu-item="status" data-group="status" aria-haspopup="true" aria-expanded={group === "status" ? "true" : "false"}
                  onclick={() => toggle("status")}>Status <span class="tm-now">{t.status}</span><span class="tm-caret" aria-hidden="true">{group === "status" ? "▾" : "▸"}</span></button>
          {#if group === "status"}
            <div class="tm-sub" role="group" data-group-of="status" aria-label="status">
              {#each STATUSES as s (s)}
                <button type="button" class="tm-item tm-opt" role="menuitemradio" data-status-to={s} aria-checked={t.status === s ? "true" : "false"} disabled={!!said?.asking} onclick={() => setStatus(s)}>{@render check(t.status === s)}{s}</button>
              {/each}
            </div>
          {/if}
        {/if}
        {#if may["tickets.set_kind"]}
          <button type="button" class="tm-item tm-group" role="menuitem" data-menu-item="kind" data-group="kind" aria-haspopup="true" aria-expanded={group === "kind" ? "true" : "false"}
                  onclick={() => toggle("kind")}>Kind <span class="tm-now">{t.kind}</span><span class="tm-caret" aria-hidden="true">{group === "kind" ? "▾" : "▸"}</span></button>
          {#if group === "kind"}
            <div class="tm-sub" role="group" data-group-of="kind" aria-label="kind">
              {#each KINDS as k (k)}
                <button type="button" class="tm-item tm-opt" role="menuitemradio" data-kind-to={k} aria-checked={t.kind === k ? "true" : "false"} disabled={!!said?.asking} onclick={() => setKind(k)}>{@render check(t.kind === k)}{k}</button>
              {/each}
            </div>
          {/if}
        {/if}
        {#if may["tickets.label"]}
          <button type="button" class="tm-item tm-group" role="menuitem" data-menu-item="labels" data-group="labels" aria-haspopup="true" aria-expanded={group === "labels" ? "true" : "false"}
                  onclick={() => toggle("labels")}>Labels <span class="tm-now">{(t.labels ?? []).length || ""}</span><span class="tm-caret" aria-hidden="true">{group === "labels" ? "▾" : "▸"}</span></button>
          {#if group === "labels"}
            <div class="tm-sub" role="group" data-group-of="labels" aria-label="labels">
              {#each t.labels ?? [] as l (l)}
                <button type="button" class="tm-item tm-opt" role="menuitem" data-label-off={l} title={`take ${l} off`} disabled={!!said?.asking} onclick={() => unlabel(l)}><span class="tm-mark" aria-hidden="true">×</span>{l}</button>
              {/each}
              <input class="tm-in" data-label-add placeholder="add a label, Enter" aria-label="add a label" autocomplete="off" spellcheck="false" bind:value={label} onkeydown={labelKeyed}/>
            </div>
          {/if}
        {/if}
        {#if archived}
          {#if may["tickets.restore"]}
            <button type="button" class="tm-item" role="menuitem" data-menu-item="restore" disabled={!!said?.asking} onclick={restore}>Restore</button>
          {/if}
        {:else if may["tickets.archive"]}
          {#if confirming}
            <button type="button" class="tm-item tm-confirm" role="menuitem" data-menu-item="archive-confirm" disabled={!!said?.asking} onclick={archive}>{confirming.text}</button>
          {:else}
            <button type="button" class="tm-item" role="menuitem" data-menu-item="archive" disabled={!!said?.asking} onclick={dryArchive}>Archive…</button>
          {/if}
        {/if}
      {/if}
    {:else if missing}
      <p class="tm-said" data-menu-said>no such ticket, or not yours to see</p>
    {/if}
    {#if at.section && sec}
      {#if hasTicket}<div class="tm-rule" role="separator"></div>{/if}
      <div class="tm-section" data-menu-section>
        <div class="tm-head"><span class="tm-k">section</span><b data-section-name>{at.section.layout} · {at.section.slot}</b></div>
        <div class="tm-line"><span class="tm-k">drawn</span><code data-section-component>{sec.component ?? "nothing"}</code></div>
        <div class="tm-line"><span class="tm-k">default</span><code data-section-default>{sec.default ?? "none"}</code></div>
      </div>
      {#if differs}
        <button type="button" class="tm-item" role="menuitem" data-menu-item="section-default" disabled={!!said?.asking} onclick={backToDefault}>Back to default <code>{sec.default}</code></button>
      {/if}
    {/if}
    {#if said?.refused}<p class="tm-refused" role="alert" data-refused>{said.refused}</p>{/if}
    {#if said?.asking}<p class="tm-said" data-loading>…</p>{/if}
  </div>
{/if}

<style>
  .ticket-menu { position: fixed; inset: auto; margin: 0; z-index: 60; box-sizing: border-box; display: flex; flex-direction: column; min-width: 220px; max-width: min(340px, calc(100vw - 8px)); max-height: calc(100vh - 8px); overflow-y: auto; padding: 4px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); box-shadow: 0 6px 18px var(--shadow); font-size: 13px; }
  .ticket-menu[data-sheet-open] { position: relative; }
  .tm-head { display: flex; gap: 8px; align-items: baseline; min-width: 0; padding: 4px 8px 6px; font-size: 13px; color: var(--muted); }
  .tm-id { color: var(--accent); font-weight: var(--weight-bold); white-space: nowrap; }
  .tm-title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tm-item { display: flex; gap: 8px; align-items: center; width: 100%; padding: 4px 8px; font: inherit; color: var(--ink); text-align: left; text-decoration: none; background: none; border: 0; border-radius: var(--radius-sm); cursor: pointer; }
  .tm-item:hover, .tm-item:global([data-sheet~=hover]) { background: var(--hover); }
  .tm-item:focus-visible, .tm-item:global([data-sheet~=focus]) { outline: none; background: var(--sel); box-shadow: inset 0 0 0 1px var(--focus); }
  .tm-item:focus { outline: none; background: var(--sel); }
  .tm-item:disabled, .tm-item[aria-disabled=true], .tm-item:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; background: none; }
  .tm-now { margin-left: auto; font-size: 13px; color: var(--muted); }
  .tm-caret { width: 10px; font-size: 13px; color: var(--muted); }
  .tm-group[aria-expanded=true] { font-weight: var(--weight-bold); }
  .tm-sub { display: flex; flex-direction: column; margin: 0 0 2px 10px; padding-left: 4px; border-left: var(--border) solid var(--line); }
  .tm-mark { display: inline-block; width: 12px; color: var(--accent); }
  .tm-opt[aria-checked=true], .tm-opt:global([data-sheet~=checked]) { font-weight: var(--weight-bold); }
  .tm-confirm { color: var(--warn); }
  .tm-in { margin: 3px 0 3px 8px; padding: 3px 6px; font: inherit; font-size: 13px; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .tm-in:focus-visible, .tm-in:global([data-sheet~=focus]) { outline: none; border-color: var(--focus); box-shadow: 0 0 0 2px var(--sel); }
  .tm-rule { height: 0; margin: 4px 2px; border-top: var(--border) solid var(--line); }
  .tm-section { display: flex; flex-direction: column; padding-bottom: 2px; }
  .tm-line { display: flex; gap: 8px; align-items: baseline; padding: 1px 8px; font-size: 13px; }
  .tm-k { min-width: 48px; font-size: 13px; color: var(--muted); }
  .tm-section code, .tm-item code { font-size: 13px; color: var(--accent); }
  .tm-refused { margin: 4px 8px 2px; font-size: 13px; line-height: 1.4; color: var(--warn); white-space: normal; }
  .tm-said { margin: 4px 8px 2px; font-size: 13px; color: var(--muted); }
</style>

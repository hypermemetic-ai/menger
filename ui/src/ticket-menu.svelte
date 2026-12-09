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
     nothing and the engine's menu opens as before. The browser's own menu never opens but with Shift
     held (owner, 2026-12-06: "I click all over and still get the native right click"): everywhere
     else, this menu, in a field and on a selection too.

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
     - then, wherever it is: in a field (an input, a textarea, a contenteditable, the editor) Cut, Copy,
       Paste, Select all, done in that field with its selection put back; else on a selection, Copy; on a
       link that is no ticket's, Open link, Open link in new tab, Copy link address; on an image, Open
       image in new tab, Copy image address; and the page's own — Back, Forward, Reload, Copy page link —
       in the window it came from. Marks: `[data-menu-part=field|selection|link|image|page]`, items
       `cut|copy|paste|select-all|open-link|open-link-tab|copy-link-address|open-image-tab|
       copy-image-address|back|forward|reload|copy-page-link`.

     The keyboard: the menu key or Shift+F10 (the browser's own context-menu keys, which reach the page
     as a `contextmenu` event on the focused element) open it at that element; focus goes to its
     first item, ↑ ↓ move (Home, End), → opens a group and ← closes it, Enter chooses, Escape closes
     it and focus goes back where it was. An outside click, Escape, a route change or a choice closes it. Wheel and touch scrolling leave it open. The menu is drawn on the top layer (a manual popover),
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
    "ui.components", "ui.versions", "ui.slots.list", "ui.slots.clear", "ui.history", "threads.create", "media.put", "media.attach"];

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
  // first; its actions join the same menu. A participating opaque frame
  // forwards its gesture through the checked message bridge.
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
  export function claimRightClick(fn, name=fn.name || "component") {
    const h = shareOf(window);
    (h.claimNames ??= new WeakMap()).set(fn,name);
    h.claimants.push(fn);
    join(h);
    return () => { const i = h.claimants.indexOf(fn); if (i >= 0) h.claimants.splice(i, 1); leave(h); };
  }

  /** What the claimants in the window the right click came from answered: true when one took it; else the
   *  groups they offer for the one menu (`{ label, items: [{ id, label, run }] }`), drawn first in it. */
  function claimed(e) {
    const el = e.composedPath?.()[0] ?? e.target;
    if (e.altKey || (e.shiftKey && e.button === 2)) return [];
    const share = shareOf(el?.ownerDocument?.defaultView ?? window);
    const groups = [];
    for (const claim of [...(share?.claimants ?? [])]) {
      const r = claim(e);
      if (r) e.mengerClaim = share.claimNames?.get(claim) || claim.name || "component";
      if (r === true) return true;
      if (r && Array.isArray(r.items) && r.items.length) groups.push({ label: String(r.label ?? ""), items: [...r.items] });
    }
    return groups;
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

  // An opaque child can request a menu at its own coordinates. The host
  // chooses the anchor and every action from the embedding DOM.
  function bridgeable(f, origin) {
    if (f.contentDocument) return false;
    const src = new URL(f.src || "about:blank", f.ownerDocument.baseURI);
    if (f.dataset.channel && src.origin === f.ownerDocument.location.origin && src.pathname === "/frame")
      return origin === "null";
    return f.hasAttribute("data-menger-live") && origin === src.origin;
  }
  function frameMessage(w, event) {
    const msg=event.data;
    if (!msg || (msg.type!=="menger:menu-ready" && msg.type!=="menger:menu-open" && msg.type!=="menger:menu-press")) return;
    const f=Array.from(w.document.querySelectorAll("iframe")).find(i=>i.contentWindow===event.source);
    if (!f || !bridgeable(f,event.origin)) return;
    if (msg.type==="menger:menu-ready") {
      f.dataset.menuBridge="connected";
      event.source.postMessage({type:"menger:menu-enable"},event.origin==="null" ? "*" : event.origin);
      return;
    }
    if (f.dataset.menuBridge!=="connected" || !f.offsetWidth || !f.offsetHeight) return;
    if (msg.type==="menger:menu-press") {
      document.documentElement.dataset.menuHandler="right press seen; menu event not observed";
      return;
    }
    if (!Number.isFinite(msg.x) || !Number.isFinite(msg.y) || msg.x<0 || msg.y<0 || msg.x>f.clientWidth || msg.y>f.clientHeight) return;
    const r=f.getBoundingClientRect(), x=r.left+(f.clientLeft+msg.x)*r.width/f.offsetWidth, y=r.top+(f.clientTop+msg.y)*r.height/f.offsetHeight;
    if (w.document.elementFromPoint(x,y)!==f) return;
    shareOf(window).heard[0]?.({target:f,clientX:x,clientY:y,button:2,frameKeyboard:msg.keyboard===true,
      framePin:typeof msg.pin==="string" && /^[a-zA-Z0-9_-]{1,128}$/.test(msg.pin) ? msg.pin : null,
      frameName:f.title || "Frame",defaultPrevented:msg.overridden===true,preventDefault(){},stopPropagation(){}});
  }

  /** Listen on `w` for this window (the holder): its right clicks, and its frames as they load. */
  function watch(w) {
    // This window's menu hears it; with none mounted here, the menu of the window it came from, else
    // only the claimants.
    const fire = (e) => {
      const from = (e.composedPath?.()[0] ?? e.target)?.ownerDocument?.defaultView;
      const menu = shareOf(window).heard[0] ?? (from && from !== window ? shareOf(from)?.heard[0] : null);
      if (menu) menu(e);
      else if (!e.altKey && claimed(e) === true) e.stopPropagation();
    };
    const loaded = (e) => { if (e.target?.localName === "iframe") adoptFrame(e.target); };
    const gone = () => { shareOf(window).frames.get(w)?.(); shareOf(window).frames.delete(w); };
    const press=e=>{if (e.button===2 && !e.altKey && !e.shiftKey) document.documentElement.dataset.menuHandler="right press seen; menu event not observed";};
    w.addEventListener("pointerdown",press,true);
    const message=e=>frameMessage(w,e);
    w.addEventListener("message",message);
    w.addEventListener("contextmenu", fire, true);
    w.document.addEventListener("load", loaded, true);
    if (w !== window) w.addEventListener("pagehide", gone);
    for (const f of w.document.querySelectorAll("iframe")) adoptFrame(f);
    return () => {
      w.removeEventListener("pointerdown",press,true);
      w.removeEventListener("message",message);
      w.removeEventListener("contextmenu", fire, true);
      w.document.removeEventListener("load", loaded, true);
      if (w !== window) w.removeEventListener("pagehide", gone);
    };
  }
  function adoptFrame(f) {
    let w = null;
    try { w = f.contentDocument ? f.contentWindow : null; } catch { w = null; }
    if (w) { f.dataset.menuBridge="direct"; adopt(w); }
    else if (!f.dataset.menuBridge) f.dataset.menuBridge="unconfirmed";
    if (!w && (f.dataset.channel || f.hasAttribute("data-menger-live"))) f.contentWindow?.postMessage({type:"menger:menu-probe"},"*");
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
    window.dispatchEvent(new Event("menger:menu-host"));
    return () => { h.heard.splice(h.heard.indexOf(heard),1); leave(h); window.dispatchEvent(new Event("menger:menu-host")); };
  }

  /** A point in `win`'s viewport, in this window's: through each frame between, its place and its scale
   *  (live-canvas draws its pages scaled). */
  function inTop(win, x, y, top = window) {
    for (let w = win; w && w !== top; ) {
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

  /** Resolve the point while the menu opens, before the canvas or a framed page can scroll. */
  function canvasComment(el, win, x, y) {
    let frame = null;
    for (let target = el; target; ) {
      const canvas = target.closest("[data-canvas-view]");
      if (canvas) {
        const owner = canvas.ownerDocument.defaultView;
        const point = inTop(win, x, y, owner);
        const detail = { clientX: point.x, clientY: point.y, frame };
        canvas.dispatchEvent(new owner.CustomEvent("menger:comment-at", { detail, cancelable: true }));
        return detail.open;
      }
      const owner = target.ownerDocument.defaultView;
      if (owner === window) break;
      frame = owner.frameElement;
      target = frame;
    }
  }

  function placementAt(el, win, x, y) {
    for (let target = el; target; ) {
      const surface = target.closest('[data-canvas-view], [data-surface="editor-body"][data-kind="note"]');
      const owner = target.ownerDocument.defaultView;
      if (surface) {
        const point = inTop(win, x, y, owner);
        const detail = { clientX: point.x, clientY: point.y };
        surface.dispatchEvent(new owner.CustomEvent("menger:place-component", { detail }));
        if (detail.place) return detail.place;
      }
      if (owner === window) break;
      target = owner.frameElement;
    }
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
  import {componentCatalogue} from "./page-components.svelte";
  import {threadPage,canvasKey} from "./comment-pin.svelte";
  import PageMarks,{pageAnchor,watchMarkPreference,setMarkPreference,PHONE} from "./page-comment-marks.svelte";
  import {commentUploads, appendFile} from "./comment-files.svelte";
  import CommentComposer from "./comment-composer.svelte";
  import { appControls, onFrameFocus } from "./app-frame.svelte";
  import { tick } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref, permalink, copyText, named, activeOrg } from "./ticket-links.svelte";

  let { sheet = null } = $props();
  const b = bus();
  const organization = activeOrg(b);
  let draft = $state("");
  let commentPosting = $state(null);
  const uploads=commentUploads(params=>b.call("media.put",params));
  function addFiles(files) {
    const entry=at?.page?.comment;
    if (!entry || commentPosting === entry) return;
    const owner=at.ref ? {ticket:at.ref} : entry.noteId ? {note:entry.noteId} : {};
    uploads.add(entry,files,owner,(link,hash)=>{
      if (at?.page?.comment===entry) {draft=appendFile(draft,link); entry.files.push(hash);}
    });
  }
  const onApp = appControls();
  let marksVisible=$state(true);
  $effect(()=>watchMarkPreference(value=>marksVisible=value));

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
  let at = $state(sheet != null ? { x: 0, y: 0, keyboard: false, ref: SAMPLE.id, section: { layout: "page-ticket", slot: "nav" }, page: { field: false, text: false, link: null, image: null } } : null);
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
    draft = "";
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

  let componentQuery = $state("");
  let choices = $state.raw([]);
  let choiceMessage = $state("");
  let placing = $state(false);
  let searchBox;
  const matches = $derived(choices.filter(r => (r.name+" "+r.origin).toLowerCase().includes(componentQuery.trim().toLowerCase())));
  async function chooseComponent() {
    const current = seq;
    group = "components";
    componentQuery = "";
    choices = [];
    placing = false;
    choiceMessage = "Loading components…";
    await tick();
    place();
    searchBox?.focus();
    try {
      const catalogue = await componentCatalogue(b);
      if (current !== seq) return;
      const byVersion = new Map();
      for (const row of catalogue) {
        const key = row.name + "@" + row.version;
        if (!byVersion.has(key)) byVersion.set(key, row);
      }
      choices = [...byVersion.values()].sort((a,b) => a.name.localeCompare(b.name));
      choiceMessage = "";
    } catch (e) {
      if (current === seq) choiceMessage = e.message || "Could not load components.";
    }
    await tick();
    place();
  }
  async function insertChoice(row) {
    if (!row || placing) return;
    const current = seq;
    placing = true;
    try {
      await at.placeComponent(row);
      if (seq === current) close(false);
    } catch (e) {
      if (seq === current) choiceMessage = e.message || "Could not place this component.";
    } finally {
      if (seq === current) placing = false;
    }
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
    const record=owner=>{document.documentElement.dataset.menuHandler=owner;};
    if (e.altKey) {record("engine");return;}
    e.stopPropagation(); // never the engine's on a plain right click
    let el = e.composedPath?.()[0] ?? e.target;
    if (box && el?.nodeType && box.contains(el)) { e.preventDefault(); return; }
    if (e.shiftKey && e.button === 2) {record("browser");return;}
    let win = el?.ownerDocument?.defaultView ?? window;
    // Asked first: what claimed the right click in the window it came from (the editor's fold, …).
    const alreadyHandled=e.defaultPrevented;
    const claim = e.picked ? [] : claimed(e);
    const offered = Array.isArray(claim) ? claim : [];
    let from = isEl(el) ? el : el?.parentElement;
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
    }
    const tk = ticketOf(from, named);
    const section = maySections ? sectionOf(from) : null;
    // Everywhere menger's own menu (owner, 2026-12-06, of the browser's still opening: "I click all over and
    // still get the native right click"): what the spot offers — a field, a selection, a link, an image — and
    // the page's own, always. Shift + right click alone is the browser's.
    e.preventDefault();
    spot = spotOf(from, win);
    spot.element=from;
    if (keyboard) {
      const r = (tk?.el ?? from).getBoundingClientRect();
      cx = r.left + 8;
      cy = r.bottom;
    }
    const { x, y } = inTop(win, cx, cy);
    const frameName=e.frameName || (win!==window ? win.frameElement?.title || "Frame" : "");
    const handler=e.mengerClaim || (alreadyHandled ? "previous handler" : "Menger");
    record(handler);
    const sourceNote=e.framePin && from.closest('[data-fill-component="live-canvas"]')?.closest("[data-note]")?.dataset.note;
    // A thread says its own link (`data-menu-thread`: a row of Threads, an open conversation, a comment's window).
    const threadHref=sourceNote ? threadPage(canvasKey(sourceNote,e.framePin)) : from.closest?.("[data-menu-thread]")?.getAttribute("data-menu-thread") || null;
    let hasPassage=false;
    for(const group of offered) group.items=group.items.filter(it=>{
      if(it.id!=="comment" && !/^(add |leave )?comment(?:…|\.\.\.)?$/i.test(it.label)) return true;
      if(hasPassage) return false;
      hasPassage=true;
      return true;
    });
    const canvas = hasPassage ? null : canvasComment(from, win, cx, cy);
    const noteId = win.location.hash.match(/^#\/note\/([a-z0-9]{8})(?:[/?]|$)/)?.[1];
    const comment = { canvas, hasPassage, noteId, hash: win.location.hash || "#/", files:[],
      anchor: pageAnchor(from,win,cx,cy), saved:null };
    show({ x, y, keyboard:keyboard || !!e.frameKeyboard, handler, frameName, threadHref, win: win === window ? null : win, ref: tk?.ref ?? null, section: section ? { layout: section.layout, slot: section.slot, el: section.el } : null,
           placeComponent: placementAt(from, win, cx, cy), page: { field: !!spot.field, text: !!spot.text, link: tk ? null : spot.link, image: spot.image, extra: offered, comment } });
  }

  // ── What any spot offers ────────────────────────────────────────────────────────────────────
  // The spot right-clicked, kept out of `$state` (elements, a range): the field and its selection to put
  // back before a cut or a paste, the selected text, the link and the image under it, its window.
  let spot = null;
  function spotOf(el, win) {
    let field = el?.closest?.(EDITABLE) ?? (el?.isContentEditable ? el : null);
    if (field?.localName === "select") field = null;
    if (field?.localName === "input" && field.selectionStart == null) field = null; // a box, a button: no text
    if (field?.closest?.(".cm-editor")) field = field.closest(".cm-content") ?? field;
    const plain = field && field.selectionStart != null;
    const start = plain ? field.selectionStart : null, end = plain ? field.selectionEnd : null;
    let text = "", range = null;
    const sel = win?.getSelection?.();
    if (plain) text = field.value.slice(start, end);
    else if (sel && !sel.isCollapsed && sel.rangeCount) { text = sel.toString(); range = sel.getRangeAt(0).cloneRange(); }
    if (!text.trim()) text = "";
    const a = el?.closest?.("a[href]"), img = el?.closest?.("img[src]");
    return { win, field, start, end, text, range,
      link: a?.href && !/^javascript:/i.test(a.href) ? a.href : null, image: img ? (img.currentSrc || img.src) : null };
  }
  /** The field back in focus with the selection it had, in its own window. */
  function refield(s) {
    const f = s?.field;
    if (!f?.isConnected) return false;
    f.focus({ preventScroll: true });
    if (s.start != null) f.setSelectionRange(s.start, s.end);
    else if (s.range) { const sel = s.win.getSelection(); sel.removeAllRanges(); sel.addRange(s.range); }
    return true;
  }
  async function cut() {
    const s = spot;
    if (!s?.text) return;
    if (!(await copyText(s.text))) { said = { refused: "The clipboard is not available — cut with Ctrl+X" }; return; }
    close(false);
    if (refield(s)) s.field.ownerDocument.execCommand("delete");
  }
  async function paste() {
    const s = spot;
    let text = null;
    try { text = await navigator.clipboard.readText(); } catch { text = null; }
    if (text == null) { said = { refused: "The clipboard is not readable here — paste with Ctrl+V" }; await tick(); place(); return; }
    close(false);
    if (refield(s)) s.field.ownerDocument.execCommand("insertText", false, text);
  }
  function selectAll() {
    const s = spot;
    close(false);
    if (!refield(s)) return;
    if (s.start != null) s.field.select();
    else s.field.ownerDocument.execCommand("selectAll");
  }
  /** The page's own, in the window the right click came from (a canvas page's, not the note's). */
  function pageDo(what) {
    const w = spot?.win ?? window;
    close(false);
    if (what === "back") w.history.back();
    else if (what === "forward") w.history.forward();
    else if (what === "reload") w.location.reload();
  }
  function goTo(url, tab) {
    const w = spot?.win ?? window;
    close(!tab);
    if (tab) window.open(url, "_blank", "noopener");
    else w.location.href = url;
  }

  /** Open, in the window the right click came from: a canvas page opens it in itself, not over the canvas. */
  function openIn(e) {
    const w = at?.win, h = href;
    close(false);
    if (!w || !h || e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    try { w.location.href = new URL(h, w.location.href).href; } catch { location.href = h; }
  }

  let primary=$state(false);
  $effect(() => {
    if (sheet != null || !onApp) return;
    const sync=()=>primary=shareOf(window).heard[0]===heard;
    window.addEventListener("menger:menu-host",sync);
    const off=hold(heard);
    return ()=>{window.removeEventListener("menger:menu-host",sync);off();};
  });

  // A completed click dismisses the menu. Touch scrolling can start with a pointerdown.
  $effect(() => {
    if (!at || sheet != null) return;
    const away = (e) => { if (!e.composedPath().includes(box)) close(false); };
    const moved = () => close(false);
    const stopFrameFocus = onFrameFocus(moved);
    // The editor replaces a rendered block on mouse-down to place the caret.
    // Its original click target can disappear before a click is dispatched.
    const editNote = e => {
      if (e.button === 0 && e.pointerType === "mouse" && e.target?.closest?.("[data-surface=editor-body]") && !e.composedPath().includes(box)) moved();
    };
    const frames = [...(shareOf(window)?.frames.keys() ?? [])];
    addEventListener("click", away, true);
    addEventListener("pointerdown", editNote, true);
    addEventListener("hashchange", moved);
    addEventListener("resize", place);
    for (const w of frames) {
      try {
        w.addEventListener("click", away, true);
        w.addEventListener("hashchange", moved);
      } catch {}
    }
    return () => {
      stopFrameFocus();
      removeEventListener("pointerdown", editNote, true);
      removeEventListener("click", away, true);
      removeEventListener("hashchange", moved);
      removeEventListener("resize", place);
      for (const w of frames) {
        try {
          w.removeEventListener("click", away, true);
          w.removeEventListener("hashchange", moved);
        } catch {}
      }
    };
  });

  let picking=$state(false), pickBox=$state(null), chosen, pickLayer;
  function highlight(el) {
    if(!el)return;
    chosen=el;
    const r=el.getBoundingClientRect(), w=el.ownerDocument.defaultView;
    const p=inTop(w,r.left,r.top), end=inTop(w,r.right,r.bottom);
    pickBox={x:p.x,y:p.y,w:end.x-p.x,h:end.y-p.y,name:el.getAttribute("aria-label") || el.localName};
  }
  async function beginPick(){
    const el=spot?.element;
    close(false);picking=true;
    await tick();pickLayer?.focus({preventScroll:true});highlight(el);
  }
  function hit(x,y){
    let doc=document, point={x,y}, el;
    for(let depth=0;depth<12;depth++){
      el=doc.elementsFromPoint(point.x,point.y).find(n=>!n.closest("[data-element-picker]"));
      if(!el)break;
      const frame=el.localName==="iframe" ? el : el.closest("[data-frame-cover]")?.parentElement?.querySelector("iframe");
      if(!frame?.contentDocument?.body)break;
      const r=frame.getBoundingClientRect();
      point={x:(point.x-r.left)*frame.offsetWidth/r.width-frame.clientLeft,y:(point.y-r.top)*frame.offsetHeight/r.height-frame.clientTop};
      doc=frame.contentDocument;
    }
    return el;
  }
  async function selectElement(el){
    picking=false;chosen=null;pickBox=null;
    if(!el?.isConnected)return;
    const r=el.getBoundingClientRect();
    heard({target:el,clientX:r.left+r.width/2,clientY:r.top+r.height/2,button:2,picked:true,preventDefault(){},stopPropagation(){}});
    await tick();
    if(at)await startComment();
  }
  function pickKey(e){
    if(!["Escape","Enter","ArrowUp","ArrowDown"].includes(e.key))return;
    e.preventDefault();e.stopPropagation();
    if(e.key==="Escape")selectElement(null);
    if(e.key==="Enter")selectElement(chosen);
    if(e.key==="ArrowUp")highlight(chosen?.parentElement);
    if(e.key==="ArrowDown")highlight(chosen?.firstElementChild);
  }
  // A comment begun on a phone: the whole window, as the canvas's chat is (owner, 2026-12-09, of the Studio's:
  // "even that one should be the actual mobile thread ui too"), drawn by page-comment-marks with comment-thread.
  let composing = $state.raw(null);
  async function startComment() {
    const canvas = at.page.comment?.canvas;
    if (canvas) { close(false); canvas(); return; }
    if (matchMedia(PHONE).matches && primary) {
      const entry = at.page.comment, ticket = at.ref ? (t?.id || at.ref) : null;
      composing = { anchor: entry.anchor, ticket, note: ticket ? null : entry.noteId ?? null, org: () => organization.name,
        about: ticket ? "on " + ticket : entry.noteId ? "on this note" : "on this page" };
      close(false);
      return;
    }
    group = "comment";
    await tick();
    place();
    box?.querySelector("[data-comment-composer] textarea")?.focus({ preventScroll: true });
  }

  async function postComment() {
    const text = draft.trim(), entry=at?.page?.comment;
    if (!entry || !text || said?.asking || commentPosting === entry || uploads.sending.has(entry) ||
        ((at.ref || !entry.noteId) && organization.name === undefined)) return;
    commentPosting = entry;
    try {
      if(!entry.saved){
        const args={anchor:entry.anchor,text,org:organization.name || null};
        if(at.ref) args.ticket=t?.id || at.ref;
        else if(entry.noteId) args.note=entry.noteId;
        const result=await write(b.call("threads.create",args));
        if(!result)return;
        entry.saved=first(result,"thread")?.thread;
        if(!entry.saved){said={refused:"The service did not return the new thread."};return;}
      }
      for(const hash of entry.files) if(!await write(b.call("media.attach",{thread:entry.saved.id,hash})))return;
      if(at?.page?.comment !== entry)return;
      window.dispatchEvent(new CustomEvent("menger:page-comment",{detail:entry.saved}));
      close(true);
    } catch(e) {
      if(at?.page?.comment === entry)said={refused:e.message || "Could not post this comment."};
    } finally { if(commentPosting === entry)commentPosting=null; }
  }

  // The keys, the menu's alone while it is open.
  const items = () => [...(box?.querySelectorAll("[role^=menuitem]:not([disabled]), input[data-label-add], input[type=search]") ?? [])];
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
    if (group === "comment") return b.keys({ "escape": { to: () => close(true), in_inputs: true, only: true, label: "close the comment" } });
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

{#if picking}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div data-element-picker class="picker" role="dialog" aria-label="Pick an element to comment on" tabindex="-1" bind:this={pickLayer}
    onpointermove={e=>highlight(hit(e.clientX,e.clientY))} onkeydown={pickKey}
    onclick={e=>{e.stopPropagation();selectElement(hit(e.clientX,e.clientY));}}>
    {#if pickBox}<i style:left={pickBox.x+"px"} style:top={pickBox.y+"px"} style:width={pickBox.w+"px"} style:height={pickBox.h+"px"}></i>{/if}
    <span>Pick an element{pickBox ? " · "+pickBox.name : ""} <button type="button" onclick={e=>{e.stopPropagation();selectElement(null);}}>Cancel</button></span>
  </div>
{/if}
{#if primary}<PageMarks enabled={marksVisible} compose={composing} composed={() => (composing = null)}/>{/if}
{#if at}
  <div class="ticket-menu" data-surface="ticket-menu" data-ticket-menu data-menu-handler={at.handler} data-menu-frame={at.frameName || undefined} data-for={id ?? undefined} data-keyboard={at.keyboard ? "" : undefined}
       data-sheet-open={sheet != null ? "" : undefined} role="menu" aria-label={id ? `${id}'s menu` : at.section ? "the section's menu" : "the page's menu"}
       popover={sheet == null ? "manual" : undefined} bind:this={box}>
    {#if at.placeComponent}
      <button type="button" role="menuitem" class="tm-item" data-menu-item="add-component" aria-expanded={group === "components"} onclick={chooseComponent}>Add component…</button>
      {#if group === "components"}
        <div class="tm-components">
          <input type="search" bind:this={searchBox} bind:value={componentQuery} aria-label="Search components" placeholder="Search components" onkeydown={e => { if(e.key === "Enter"){e.preventDefault();insertChoice(matches[0]);} }}/>
          {#if choiceMessage}<p role="status">{choiceMessage}</p>{:else if !matches.length}<p role="status">No matching components</p>{/if}
          <div class="tm-results">
            {#each matches as row (row.name + "@" + row.version)}
              <button class="tm-item" role="menuitem" type="button" disabled={placing} onclick={() => insertChoice(row)}>{row.name}<small>{row.origin}</small></button>
            {/each}
          </div>
        </div>
      {/if}
    {/if}
    {#if at.threadHref}<a class="tm-item" role="menuitem" href={at.threadHref} onclick={()=>close(false)}>Open in Threads</a>
      <button type="button" class="tm-item" role="menuitem" data-menu-item="copy-thread-link" onclick={() => copy(new URL(at.threadHref, (spot?.win ?? window).location.href).href, "thread's link")}>Copy thread link</button>{/if}
    {#if at.handler && at.handler!=="Menger"}<small class="tm-origin">Handled by {at.handler}</small>{/if}
    {#each at.page?.extra ?? [] as g, gi (gi)}
      <div class="tm-grp" role="group" aria-label={g.label} data-menu-part="passage">
        {#each g.items as it (it.id)}
          <button type="button" class="tm-item" role="menuitem" data-menu-item={it.id} onclick={() => { const run = it.run; close(false); run(); }}>{it.label}</button>
        {/each}
      </div>
    {/each}
    {#if at.page?.extra?.length && (hasTicket || missing || (at.section && sec))}<div class="tm-rule" role="separator"></div>{/if}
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
    {#if at.page}<button type="button" role="menuitem" class="tm-item" data-menu-item="pick-element" onclick={beginPick}>Pick an element to comment on…</button>{/if}
    {#if at.page && !at.page.comment?.hasPassage}
      <div class="tm-grp" role="group" aria-label="Comments" data-menu-part="comments">
        <button type="button" class="tm-item" role="menuitem" data-menu-item="comment" onclick={startComment}>Add comment…</button>
        {#if group === "comment"}
          <div class="tm-comment">
            <CommentComposer value={draft} edit={value=>draft=value} send={postComment} choose={addFiles}
              label={at.page.comment?.noteId && !at.ref ? "Comment on this note" : "Comment on this page"}
              sending={uploads.sending.get(at.page.comment)} issue={uploads.errors.get(at.page.comment)}
              disabled={!!said?.asking || commentPosting === at.page.comment || ((at.ref || !at.page.comment?.noteId) && organization.name === undefined)}/>
          </div>
        {/if}
      </div>
    {/if}
    {#if at.page?.field}
      <div class="tm-grp" role="group" aria-label="the field" data-menu-part="field">
        <button type="button" class="tm-item" role="menuitem" data-menu-item="cut" disabled={!at.page.text} onclick={cut}>Cut</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="copy" disabled={!at.page.text} onclick={() => copy(spot?.text, "selection")}>Copy</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="paste" onclick={paste}>Paste</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="select-all" onclick={selectAll}>Select all</button>
      </div>
    {:else if at.page?.text}
      <div class="tm-grp" role="group" aria-label="the selection" data-menu-part="selection">
        <button type="button" class="tm-item" role="menuitem" data-menu-item="copy" onclick={() => copy(spot?.text, "selection")}>Copy</button>
      </div>
    {/if}
    {#if at.page?.link}
      <div class="tm-grp" role="group" aria-label="the link" data-menu-part="link">
        <button type="button" class="tm-item" role="menuitem" data-menu-item="open-link" onclick={() => goTo(at.page.link, false)}>Open link</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="open-link-tab" onclick={() => goTo(at.page.link, true)}>Open link in new tab</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="copy-link-address" onclick={() => copy(at.page.link, "link")}>Copy link address</button>
      </div>
    {/if}
    {#if at.page?.image}
      <div class="tm-grp" role="group" aria-label="the image" data-menu-part="image">
        <button type="button" class="tm-item" role="menuitem" data-menu-item="open-image-tab" onclick={() => goTo(at.page.image, true)}>Open image in new tab</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="copy-image-address" onclick={() => copy(at.page.image, "image's address")}>Copy image address</button>
      </div>
    {/if}
    {#if at.page}
      <div class="tm-grp" role="group" aria-label="the page" data-menu-part="page">
        <button type="button" class="tm-item" role="menuitemcheckbox" aria-checked={marksVisible} data-menu-item="show-comment-marks" onclick={()=>setMarkPreference(!marksVisible)}>{@render check(marksVisible)}Show comment marks</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="back" onclick={() => pageDo("back")}>Back</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="forward" onclick={() => pageDo("forward")}>Forward</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="reload" onclick={() => pageDo("reload")}>Reload</button>
        <button type="button" class="tm-item" role="menuitem" data-menu-item="copy-page-link" onclick={() => copy((spot?.win ?? window).location.href, "page's link")}>Copy page link</button>
      </div>
    {/if}
    {#if said?.refused}<p class="tm-refused" role="alert" data-refused>{said.refused}</p>{/if}
    {#if said?.asking}<p class="tm-said" data-loading>…</p>{/if}
  </div>
{/if}

<style>
  .tm-components { padding:.25rem .4rem; }
  .tm-components input { width:100%; box-sizing:border-box; padding:.4rem; color:var(--ink); background:var(--bg); border:1px solid var(--line); }
  .tm-components p,.tm-results small { color:var(--muted); }
  .tm-results { max-height:min(14rem,35dvh); overflow:auto; }
  .tm-results button { display:flex; flex-direction:column; align-items:start; overflow-wrap:anywhere; }

  .ticket-menu { position: fixed; inset: auto; margin: 0; z-index: 60; box-sizing: border-box; display: flex; flex-direction: column; min-width: min(220px, calc(100vw - 8px)); max-width: min(340px, calc(100vw - 8px)); max-height: calc(100vh - 8px); overflow-y: auto; padding: 4px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); box-shadow: 0 6px 18px var(--shadow); font-size: 13px; }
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
  .tm-comment { box-sizing:border-box; display:grid; gap:4px; min-width:0; max-width:100%; padding:4px; overflow-wrap:anywhere; }
  .tm-grp { display: flex; flex-direction: column; }
  .tm-grp:not(:first-child) { margin-top: 4px; padding-top: 4px; border-top: var(--border) solid var(--line); }
  .tm-rule { height: 0; margin: 4px 2px; border-top: var(--border) solid var(--line); }
  .tm-section { display: flex; flex-direction: column; padding-bottom: 2px; }
  .tm-line { display: flex; gap: 8px; align-items: baseline; padding: 1px 8px; font-size: 13px; }
  .tm-k { min-width: 48px; font-size: 13px; color: var(--muted); }
  .tm-section code, .tm-item code { font-size: 13px; color: var(--accent); }
  .tm-refused { margin: 4px 8px 2px; font-size: 13px; line-height: 1.4; color: var(--warn); white-space: normal; }
  .tm-said { margin: 4px 8px 2px; font-size: 13px; color: var(--muted); }
  .picker { position:fixed; inset:0; z-index:2147483646; cursor:crosshair; outline:none; touch-action:manipulation; }
  .picker i { position:fixed; pointer-events:none; outline:2px solid var(--accent); background:transparent; }
  .picker span { position:fixed; top:max(8px,env(safe-area-inset-top)); left:50%; transform:translateX(-50%); border-radius:var(--radius); background:var(--card); color:var(--ink); padding:6px 12px; box-shadow:0 2px 8px var(--shadow); }
</style>

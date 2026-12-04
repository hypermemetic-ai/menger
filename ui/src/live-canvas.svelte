<!-- APP-122: a design canvas in the note's own page. Each visible frame loads the
     signed-in app at its native viewport size. Only its position on the desk is scaled.
     A page takes no input until it is clicked (owner, 2026-12-03: "the canvas should require a
     click to interact with the pages", "so moving around the canvas isn't captured"): a cover lies
     over each loaded page, so the wheel and a drag over it move the desk; a click on it makes that
     page the one in use (no cover, the focus inside it), and a press anywhere outside it
     releases it.
     Comments (owner, the same day: "need the ability to add comments"): with Comment on, a click on
     a page or on the desk opens a field there; enter keeps it as `menger.comment.<id>` in the note's
     props. A comment on a page is kept in that page's own pixels and moves with it.
     Layers (owner, 2026-12-04: "we should be building layers. if a commend comes after a mark it
     should be on top"): the desk's ink is drawn here, in the desk's own stack, not over the whole
     page. Marks and comments lie in the order they were made, the newest on top. note-marker still
     takes the pointer, writes each stroke and draws the part of it over the note's text.
     A comment is tied to the interface (owner, the same day: "attach comments to the ui; I circle
     an element then put a comment on it; it should select the biggest element that spans the
     marking I made"): a comment on a page is kept with the element it is on. Placed on a marking,
     that is the biggest element the marking's box holds; else the element under the press. The
     record names it (`el`: its tag, words, the components it is in, a path that finds it again, the
     page's route then), so a reader of the props knows what was meant without seeing the page; the
     pin and an outline follow the element as the page scrolls.
     Resolved (owner, 2026-12-04: "make it so comments and marks can be \"resolved\""): `menger.resolved.<id>`
     in the note's props names a comment or a mark by its id (`{at}`; a writer may add `by` and `say`).
     A resolved one is kept and not drawn; the bar counts them, and a press on the count shows them,
     faint, each with *open again*. A pin has the tick; a mark is resolved with the marker's Resolve
     (note-marker). Resolving a comment resolves the marking it was put on, unless another open
     comment is on it.
     Responses (APP-127; owner, 2026-12-04: "need responses on comments"): a pin shows the responses
     to its comment under its words, oldest first, and a field that adds one. Each is a prop of its
     own, `menger.reply.<comment id>.<id>` = `{text, at, by?}`, so two made at once are both kept and
     an agent responds with one `notes.props` write, naming itself in `by`. The page's own carry no
     name: this component may not ask who the reader is. A pin shows the newest three and a count
     that opens the rest. A comment that goes takes its responses with it.
     Undo and redo (APP-124; owner, 2026-12-04: "give me ctrl z to undo comment and marks. also ctrl
     shift z to redo."): what this reader did on the canvas in this page is one history, kept here: a
     mark drawn or erased and a mark resolved or opened (note-marker says each, `canvas.act`), a
     comment kept or deleted, resolved or opened. Each is the patch that takes it back and the patch
     that puts it back, the same ids. Ctrl+Z (Cmd+Z) takes back the newest, Ctrl+Shift+Z (Ctrl+Y)
     puts it back; a new act empties what could be redone. The keys are bound here only while there
     is something of the reader's to take back or put back and the caret is in no field: in the
     note's text and in a field they stay the editor's (EDITOR-26), as they do for a reader who has
     done nothing on the canvas.
     A pin is one size, and opens into a chat (APP-129; owner, 2026-12-04: "comments should not grow;
     then should be a certain size only", "comments should be able to render any element. You know
     what. no side panel. it should just expand into a mobile sized chat. if this canvas is being
     viewed inside a mobile device it expands into the full window. always pay attention to the ux
     there"): a closed pin is 176 by 28 px on the screen at every zoom: its number, its words on one
     line, a count of its responses. A press opens it where it is into a chat 390 px wide and up to
     640 tall, kept inside the canvas, above everything on it: the comment, every response in order,
     the newest in view, the field at the foot, and the tick, open again and delete in its head. In a
     phone's window (760 px wide or less, or 520 tall or less) the chat is the whole window, sized to
     what the keyboard leaves. Words are drawn as a body's are, through the host's sanitized
     `markdown()`; the closed pin shows them plain. Escape closes the chat before anything else.
     Comment has a key (APP-128; owner: "comment needs a hotkey"): C, said in the button.
     Escape leaves Comment (owner: "esc should exit an open tool"), and one tool is open at a time:
     turning the marker on turns Comment off, and the other way round.
     Written through `ui.author`: the styles stand before the markup so that a save in the middle
     of writing does not compile and nothing half-written is drawn. -->
<script module>
  export const uses = ["notes.props", "notes.slot", "notes.watch", "media.put"];
  const sizes = [[390,844], [768,1024], [1280,800]];
  const validRoute = route => typeof route === "string" && /^#\/[^\s#]*$/.test(route);
  const clamp = z => Math.min(4, Math.max(.125, z));
  const framePrefix = "menger.canvas.frame.";
  const commentPrefix = "menger.comment.";
  const inkPrefix = "menger.ink.";
  const resolvedPrefix = "menger.resolved.";
  const replyPrefix = "menger.reply.";
  // A file kept by the media service, as a body names it: `](media:<64 hex>)` is its address on this origin.
  const MEDIA = /\]\(\s*media:([0-9a-fA-F]{64})\s*\)/g;
  const body = text => markdown(String(text ?? "").replace(MEDIA,(_,hash)=>"]("+location.origin+"/media/"+hash.toLowerCase()+")"));
  const PIN_W = 176, CHAT_W = 390, CHAT_H = 640;
  const UNIT = 256; // note-marker's: a stroke's points are desk pixels times this
  const pens = ["accent","warn","live"];
  function read(config) {
    const props = JSON.parse(config);
    const seed = props["menger.canvas"]?.frames;
    const frames = new Map();
    function take(f) {
      if (!f || typeof f.id !== "string" || !f.id.length || !validRoute(f.route) ||
          ![f.x,f.y,f.w,f.h].every(Number.isFinite)) return;
      const size = value => Math.max(240,Math.min(2560,Math.round(value)));
      frames.set(f.id,{id:f.id,route:f.route,x:f.x,y:f.y,w:size(f.w),h:size(f.h)});
    }
    for (const f of Array.isArray(seed) ? seed : []) if (!frames.has(f?.id)) take(f);
    for (const [key,f] of Object.entries(props)) {
      if (!key.startsWith(framePrefix)) continue;
      const id = key.slice(framePrefix.length);
      if (f === false) frames.delete(id);
      else if (f?.id === id) take(f);
    }
    return [...frames.values()].slice(0,24);
  }
  // The element a comment is on, as it was written: bounded, and nothing of it is run. `path` is
  // only ever handed to querySelector.
  function readElement(el) {
    if (!el || typeof el.tag !== "string" || typeof el.path !== "string" || !el.path || el.path.length > 600) return null;
    return {tag:el.tag.slice(0,40), text:typeof el.text === "string" ? el.text.slice(0,80) : "",
      in:Array.isArray(el.in) ? el.in.filter(s=>typeof s === "string").slice(0,4).map(s=>s.slice(0,60)) : [],
      path:el.path, route:typeof el.route === "string" ? el.route.slice(0,200) : null};
  }
  // A comment is words pinned to a place: on a page (`frame` its id, x and y in the page's own
  // pixels) or on the desk (x and y in the desk's). Oldest first; the number shown is its place.
  // On a page it may name its element (`el`) and where that was then (`box`, the page's pixels).
  function readComments(props) {
    const out = [];
    for (const [key,c] of Object.entries(props ?? {})) {
      if (!key.startsWith(commentPrefix) || !c || typeof c.text !== "string" || !c.text.trim() ||
          ![c.x,c.y].every(Number.isFinite)) continue;
      const box = Array.isArray(c.box) && c.box.length === 4 && c.box.every(Number.isFinite) ? c.box : null;
      const el = box && typeof c.frame === "string" ? readElement(c.el) : null;
      out.push({id:key.slice(commentPrefix.length),x:c.x,y:c.y,frame:typeof c.frame === "string" ? c.frame : null,
        text:c.text.slice(0,1000),at:Number.isFinite(c.at) ? c.at : 0,el,box:el ? box : null,
        mark:typeof c.mark === "string" ? c.mark : null, by:typeof c.by === "string" ? c.by.slice(0,60) : ""});
    }
    return out.sort((a,b)=>a.at-b.at || a.id.localeCompare(b.id)).slice(0,200);
  }
  // The responses to each comment, oldest first: `menger.reply.<comment id>.<id>`.
  function readReplies(props) {
    const out = new Map();
    for (const [key,v] of Object.entries(props ?? {})) {
      if (!key.startsWith(replyPrefix) || !v || typeof v.text !== "string" || !v.text.trim()) continue;
      const rest = key.slice(replyPrefix.length), dot = rest.indexOf(".");
      if (dot < 1 || dot === rest.length-1) continue;
      const to = rest.slice(0,dot);
      if (!out.has(to)) out.set(to,[]);
      out.get(to).push({key, id:rest.slice(dot+1), text:v.text.slice(0,1000), at:Number.isFinite(v.at) ? v.at : 0,
        by:typeof v.by === "string" ? v.by.slice(0,60) : ""});
    }
    for (const list of out.values()) { list.sort((a,b)=>a.at-b.at || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0)); list.splice(0,Math.max(0,list.length-200)); }
    return out;
  }
  // How long ago, in a few letters.
  function ago(at, now) {
    const s = Math.max(0,(now-at)/1000);
    return !at ? "" : s < 60 ? "now" : s < 3600 ? Math.floor(s/60)+"m" : s < 86400 ? Math.floor(s/3600)+"h" : Math.floor(s/86400)+"d";
  }
  // What is resolved, by the id of the comment or the mark: when, and by whom and with what words
  // where the writer said. A key set to null or false is open again.
  function readResolved(props) {
    const out = new Map();
    for (const [key,v] of Object.entries(props ?? {})) {
      if (!key.startsWith(resolvedPrefix) || v == null || v === false) continue;
      const at = typeof v === "number" ? v : v.at;
      out.set(key.slice(resolvedPrefix.length), {at:Number.isFinite(at) ? at : 0,
        by:typeof v.by === "string" ? v.by.slice(0,60) : "", say:typeof v.say === "string" ? v.say.slice(0,200) : ""});
    }
    return out;
  }
  // Ink, as note-marker writes it. Only the part on the desk is read here.
  function unpack(data) {
    const out = [];
    let n = 0, mul = 1;
    for (const ch of atob(data)) {
      const b = ch.charCodeAt(0);
      n += (b%128)*mul;
      if (!Number.isSafeInteger(n) || mul > 2**49) throw Error();
      if (b < 128) { out.push(n%2 ? -(n+1)/2 : n/2); n = 0; mul = 1; }
      else mul *= 128;
    }
    if (mul !== 1) throw Error();
    return out;
  }
  const validPart = part => part && Array.isArray(part.p) && part.p.length > 0 &&
    part.p.every(p=>Array.isArray(p) && p.length === 2 && p.every(Number.isSafeInteger)) &&
    Array.isArray(part.clip) && part.clip.length === 4 && part.clip.every(Number.isSafeInteger) && Number.isSafeInteger(part.w);
  // When a stroke was made: note-marker begins its id with `t` and the time. One with no time is
  // from before layers and lies under everything.
  const inkTime = id => /^t[0-9a-z]{9}/.test(id) ? parseInt(id.slice(1,10),36) : 0;
  function deskStroke(key, v) {
    let color, parts = [];
    try {
      if (Array.isArray(v)) {
        const [pen,,,c,z=1] = v;
        if (!Number.isInteger(pen) || pen < 0 || pen >= 6 || typeof c !== "string" || !Number.isFinite(z) || z < .125 || z > 4) return null;
        const numbers = unpack(c), scale = UNIT/z, clip = numbers.slice(0,4).map(n=>n*scale/64), w = (pen >= 3 ? 7 : 3)*scale;
        color = pens[pen%3];
        let i = 4;
        while (i < numbers.length) {
          const count = numbers[i++];
          if (count < 2 || count > (numbers.length-i)/2) return null;
          let x = numbers[i++]/64, y = numbers[i++]/64;
          const p = [[x*scale,y*scale]];
          for (let j = 1; j < count; j++) { x += numbers[i++]; y += numbers[i++]; p.push([x*scale,y*scale]); }
          parts.push({p,clip,w});
        }
      } else {
        if (!v || !pens.includes(v.color) || !validPart(v.canvas)) return null;
        color = v.color; parts = [v.canvas];
      }
    } catch { return null; }
    if (!parts.length) return null;
    // Its box on the desk, in the desk's pixels: what of it the clip kept.
    const [cx,cy,cw,ch] = parts[0].clip;
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    for (const part of parts) for (const [x,y] of part.p) {
      const a = Math.min(cx+cw,Math.max(cx,x)), b = Math.min(cy+ch,Math.max(cy,y));
      x0 = Math.min(x0,a); y0 = Math.min(y0,b); x1 = Math.max(x1,a); y1 = Math.max(y1,b);
    }
    const id = key.slice(inkPrefix.length);
    return {key, id, at:inkTime(id), color, clip:parts[0].clip, box:{x0:x0/UNIT,y0:y0/UNIT,x1:x1/UNIT,y1:y1/UNIT},
      parts:parts.map(part=>({points:part.p.map(p=>p.join(",")).join(" "),w:part.w}))};
  }
  const later = (a,b) => a.at-b.at || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
  // The biggest element of a page a marking's box holds (nine tenths of it, the box given a little
  // room: a loop drawn by hand cuts close); where it holds none, or there is no marking, the
  // element under the point.
  function pick(doc, region, point) {
    if (region) {
      const x0 = region.x0-6, y0 = region.y0-6, x1 = region.x1+6, y1 = region.y1+6;
      const all = doc.body.getElementsByTagName("*");
      let best = null, most = 0;
      for (let i = 0; i < all.length && i < 20000; i++) {
        const r = all[i].getBoundingClientRect(), area = r.width*r.height;
        if (area < 16 || area <= most) continue;
        const w = Math.min(r.right,x1)-Math.max(r.left,x0), h = Math.min(r.bottom,y1)-Math.max(r.top,y0);
        if (w <= 0 || h <= 0 || w*h < area*.9) continue;
        if (all[i].checkVisibility && !all[i].checkVisibility({visibilityProperty:true})) continue;
        best = all[i]; most = area;
      }
      if (best) return best;
      point = {x:(region.x0+region.x1)/2, y:(region.y0+region.y1)/2};
    }
    return doc.elementFromPoint(point.x,point.y);
  }
  // A path that finds the element again: from the nearest component that is alone on its page,
  // else from the body, by tag and place among its kind. No class is in it: a class comes and goes.
  function pathOf(el, doc) {
    const steps = [];
    let n = el;
    for (; n && n.nodeType === 1 && n !== doc.body && n !== doc.documentElement; n = n.parentElement) {
      const tag = n.localName;
      if (tag.includes("-") && doc.getElementsByTagName(tag).length === 1) { steps.unshift(tag); break; }
      let i = 1, twins = false;
      for (let s = n.previousElementSibling; s; s = s.previousElementSibling) if (s.localName === tag) { i++; twins = true; }
      for (let s = n.nextElementSibling; s && !twins; s = s.nextElementSibling) if (s.localName === tag) twins = true;
      steps.unshift(tag+(twins ? ":nth-of-type("+i+")" : ""));
    }
    if (n === doc.body) steps.unshift("body");
    while (steps.length > 1 && steps.join(" > ").length > 600) steps.shift();
    return steps.join(" > ");
  }
  const named = /^(id|role|href|type|name|class|data-(action|field|id|tab|col|slot|surface|kind|state))$/;
  function describe(el, doc) {
    const within = [];
    for (let n = el; n && n.nodeType === 1; n = n.parentElement) {
      const name = n.localName.includes("-") ? n.localName : n.dataset?.surface;
      if (name && within.at(-1) !== name) within.push(name);
    }
    const words = (el.getAttribute("aria-label") || el.getAttribute("title") || el.innerText || el.getAttribute("alt") ||
      el.getAttribute("placeholder") || "").replace(/\s+/g," ").trim().slice(0,80);
    const attrs = {};
    for (const a of el.attributes) {
      const value = a.name === "class" ? a.value.split(/\s+/).filter(c=>c && !/^(svelte-|s-)/.test(c)).slice(0,4).join(" ") : a.value;
      if (named.test(a.name) && value) attrs[a.name] = value.slice(0,80);
    }
    return {tag:el.localName, text:words, in:within.slice(0,4), ...(Object.keys(attrs).length ? {attrs} : {}),
      path:pathOf(el,doc), route:doc.location.hash || "#/"};
  }
  function readerView(note) {
    try {
      const v = JSON.parse(localStorage.getItem("menger.livePages.view."+note));
      if (v && [v.x,v.y,v.zoom].every(Number.isFinite)) return {...v,zoom:clamp(v.zoom)};
    } catch { /* storage unavailable */ }
    return {x:0,y:0,zoom:1};
  }
</script>
<script>
  import { tick, untrack } from "svelte";
  import { bus, live, markdown } from "plexus-ui/host";
  // `seats`: how many pages this reader may have loaded at once. The note's page says it (it reads
  // members.mine; this component calls only what an editor holds on `*`, so it can be authored).
  // `reader` (APP-131; owner, 2026-12-04: "my name should be a commenter"): the reader's name as members.mine
  // says it, handed down by the note's page as `seats` is. A comment, a response and a resolving made
  // here carry it as `by`. It is the page's word, not the server's: the record is still a prop anyone
  // who may write the note may write.
  let { note, config, seats = "3", reader = "" } = $props();
  const signed = $derived(typeof reader === "string" && reader.trim() ? {by:reader.trim().slice(0,60)} : {});
  const b = bus();
  const capacity = $derived(Math.min(24, Math.max(1, Math.round(Number(seats)) || 3)));
  const saved = $derived(read(config));
  let view = $state(untrack(()=>readerView(note)));
  let error = $state(""), route = $state(""), moving = $state(null);
  const frames = $derived(saved.map(f=>moving?.id===f.id ? {...f,...moving} : f));
  let viewport = $state(null), bounds = $state(null), reloads = $state(new Map());
  let gesture = $state(null);
  let active = $state(null);
  // The note's whole props, read here: the page hands this component the frames' keys alone.
  const slot = live({ snapshot: "notes.slot", params: () => ({ id: note }), changes: "notes.watch",
    changes_params: () => ({ id: note }), key: "id", on: { slot_changed: "upsert:slot", props_changed: "upsert:slot" } });
  const kept = $derived(slot.rows.find(r => r.id === note)?.props);
  const comments = $derived(readComments(kept));
  // Resolved comments and marks are kept and not drawn, until the bar's count is pressed. The count
  // is of those still in the note: a mark over the note's text is counted too.
  const resolved = $derived(readResolved(kept));
  const resolvedCount = $derived([...resolved.keys()].filter(id => kept?.[commentPrefix+id] != null || kept?.[inkPrefix+id] != null).length);
  let showResolved = $state(false);
  $effect(() => { if (!resolvedCount && showResolved) showResolved = false; });
  // note-marker draws the marks over the note's text, and hides and shows its resolved with these.
  $effect(() => { b.emit("canvas.resolved",{note,show:showResolved}); });
  b.on("canvas.resolved.ask", e => { if (e.note === note) b.emit("canvas.resolved",{note,show:showResolved}); });
  // Responses: what each pin shows, the words being typed under each, and which pins show them all.
  const replies = $derived(readReplies(kept));
  const repliesOf = id => replies.get(id) ?? [];
  let answers = $state({}), clock = $state(Date.now());
  // The open chat: which comment's, where it is drawn on the desk, and whether the window is a phone's.
  let chat = $state(null), chatAt = $state.raw(null), talk = $state(null), tall = $state.raw(null);
  // Where the reader dragged the open chat to, in the canvas's own pixels. Theirs, for as long as it is open; never written.
  let chatMoved = $state.raw(null), chatDrag = null;
  const phoneQuery = typeof matchMedia === "function" ? matchMedia("(max-width: 760px), (max-height: 520px)") : null;
  let phone = $state(phoneQuery?.matches ?? false);
  $effect(() => {
    if (!phoneQuery) return;
    const on = e => { phone = e.matches; };
    phoneQuery.addEventListener("change", on);
    return () => phoneQuery.removeEventListener("change", on);
  });
  $effect(() => { const timer = setInterval(() => { clock = Date.now(); },30000); return () => clearInterval(timer); });
  const seenComments = $derived(showResolved ? comments : comments.filter(c => !resolved.has(c.id)));
  // Ink: what the note holds, and what note-marker has drawn and is still sending (it says each
  // stroke as the pen lifts, so the stroke is on the desk before the write is back).
  let sendingInk = $state.raw({});
  b.on("canvas.ink", e => {
    if (e.note !== note || typeof e.key !== "string") return;
    const next = {...sendingInk};
    if (e.value) next[e.key] = e.value; else delete next[e.key];
    sendingInk = next;
  });
  $effect(() => {
    const left = Object.keys(sendingInk).filter(key => !(kept && Object.hasOwn(kept,key)));
    if (left.length !== Object.keys(sendingInk).length) sendingInk = Object.fromEntries(left.map(key=>[key,sendingInk[key]]));
  });
  const strokes = $derived.by(() => {
    const out = [];
    for (const [key,v] of Object.entries({...sendingInk,...(kept ?? {})})) {
      if (!key.startsWith(inkPrefix) || v == null) continue;
      const s = deskStroke(key,v);
      if (s) out.push(s);
    }
    return out.sort(later);
  });
  const seenStrokes = $derived(showResolved ? strokes : strokes.filter(s => !resolved.has(s.id)));
  // The desk's stack: marks and comments in the order they were made. Marks with no comment
  // between them share one drawing; each comment is a step of its own above what came before it.
  const layers = $derived.by(() => {
    const items = [...seenStrokes.map(s=>({at:s.at,id:s.id,s})), ...seenComments.map(c=>({at:c.at,id:c.id,c}))].sort(later);
    const bands = [], z = new Map();
    let n = 0, band = null;
    for (const item of items) {
      if (item.s) { if (!band) bands.push(band = {z:++n,strokes:[]}); band.strokes.push(item.s); }
      else { z.set(item.id,++n); band = null; }
    }
    return {bands, z, top:n+1};
  });
  let commenting = $state(false), draft = $state(null);
  const articleOf = id => [...(viewport?.querySelectorAll("article") ?? [])].find(a => a.dataset.frameId === id);
  const pageOf = id => { try { return articleOf(id)?.querySelector("iframe")?.contentDocument ?? null; } catch { return null; } };
  function use(id) {
    if (active === id) return;
    active = id;
    if (id == null) { if (viewport?.contains(document.activeElement)) viewport.focus({preventScroll:true}); }
    else tick().then(() => articleOf(id)?.querySelector("iframe")?.focus({preventScroll:true}));
  }
  $effect(() => { if (active != null && !loaded.includes(active)) active = null; });
  $effect(() => {
    // A press anywhere outside the page in use releases it: the desk, the note, another page.
    const down = e => { if (active != null && e.target.closest?.("article")?.dataset.frameId !== active) use(null); };
    document.addEventListener("pointerdown", down, true);
    return () => document.removeEventListener("pointerdown", down, true);
  });
  let loaded = $state.raw([]), paused = $state.raw(new Set()), dirty = new Set();
  const lastSeen = new Map();
  function changeView(v) {
    view = v;
    try { localStorage.setItem("menger.livePages.view."+note, JSON.stringify(v)); } catch {}
  }
  const refusal = r => r.events.find(e=>e.type==="error" || e.type==="refused")?.message || (!r.ok && r.message) || "";
  // APP-124: this reader's own acts on the canvas, in this page. `undo` and `redo` are patches of
  // the note's props. Nobody else's act is ever in here, so none is taken back.
  let undos = $state.raw([]), redos = $state.raw([]);
  const plain = v => JSON.parse(JSON.stringify(v));
  // What a patch would overwrite, read before it is written: the patch that takes it back.
  const before = patch => Object.fromEntries(Object.keys(patch).map(key => [key, kept?.[key] == null ? null : plain(kept[key])]));
  function act(undo, redo) { undos = [...undos.slice(-199), {undo:plain(undo),redo:plain(redo)}]; redos = []; }
  b.on("canvas.act", e => { if (e.note === note && e.undo && e.redo) act(e.undo,e.redo); });
  $effect(() => { void note; undos = []; redos = []; });
  $effect(() => { b.emit("canvas.history",{note,undo:undos.length,redo:redos.length}); });
  b.on("canvas.history.ask", e => { if (e.note === note) b.emit("canvas.history",{note,undo:undos.length,redo:redos.length}); });
  // One step at a time, in the order the keys were pressed. A step the note refuses stays where it was.
  let steps = Promise.resolve();
  const step = redo => (steps = steps.then(async () => {
    const entry = (redo ? redos : undos).at(-1);
    if (!entry) return;
    const patch = {...(redo ? entry.redo : entry.undo)};
    // A comment or a mark that goes takes what said it was resolved, and a comment its responses,
    // whoever made them. The step the other way puts them back with it.
    const more = {};
    for (const [key,v] of Object.entries(patch)) {
      const comment = v == null && key.startsWith(commentPrefix) ? key.slice(commentPrefix.length) : null;
      const id = comment ?? (v == null && key.startsWith(inkPrefix) ? key.slice(inkPrefix.length) : null);
      if (id && kept?.[resolvedPrefix+id] != null && !Object.hasOwn(patch,resolvedPrefix+id)) more[resolvedPrefix+id] = null;
      if (comment) for (const r of repliesOf(comment)) if (!Object.hasOwn(patch,r.key)) more[r.key] = null;
    }
    const back = before(more);
    try { error = refusal(await b.call("notes.props",{id:note,patch:{...patch,...more}})); }
    catch (e) { error = e.message || "Could not save."; }
    if (error) return;
    if (redo) entry.undo = {...entry.undo,...back}; else entry.redo = {...entry.redo,...back};
    if (redo) { redos = redos.slice(0,-1); undos = [...undos,entry]; }
    else { undos = undos.slice(0,-1); redos = [...redos,entry]; }
  }));
  b.on("canvas.undo", e => { if (e.note === note) step(false); });
  b.on("canvas.redo", e => { if (e.note === note) step(true); });
  // The keys. In a field or in the note's text they are the text's own: they are not bound here
  // while the focus is in one, so the editor's binding hears them. Bound again after each act and
  // each press on the desk, so this binding is the newest and is the one that runs.
  const inField = () => {
    let el = document.activeElement;
    while (el?.shadowRoot?.activeElement) el = el.shadowRoot.activeElement;
    // The drawing canvas a note opens keeps a history of its own, and the editor's binding presses its buttons.
    return !!el && (el.isContentEditable || !!el.matches?.("input, textarea, select, iframe") || !!el.closest?.("[data-drawing-canvas]"));
  };
  // Where the focus is, looked at when it moves, at each press, and after each act and each change of
  // the comment's field (a field that is taken off the page says nothing as it goes).
  let typing = $state(false), claimed = $state(0);
  const see = () => { typing = inField(); };
  $effect(() => {
    const claim = e => { if (viewport?.contains(e.target)) claimed++; setTimeout(see); };
    see();
    document.addEventListener("focusin", see, true); document.addEventListener("focusout", see, true);
    document.addEventListener("pointerdown", claim, true);
    return () => { document.removeEventListener("focusin", see, true); document.removeEventListener("focusout", see, true); document.removeEventListener("pointerdown", claim, true); };
  });
  $effect(() => { void draft; void undos; void redos; tick().then(see); });
  $effect(() => {
    void claimed;
    if (typing || !(undos.length || redos.length)) return;
    const undo = { to: () => { if (!inField()) step(false); }, only: true, label: "Take back the last mark or comment" };
    const redo = { to: () => { if (!inField()) step(true); }, only: true, label: "Put back what was taken back" };
    return b.keys({ "ctrl+z": undo, "meta+z": undo, "ctrl+shift+z": redo, "meta+shift+z": redo, "ctrl+y": redo });
  });
  async function write(id,frame) {
    const r = await b.call("notes.props",{id:note,patch:{[framePrefix+id]:frame}});
    error = refusal(r);
    if (error || (moving?.id===id && saved.some(f=>f.id===id && f.x===moving.x && f.y===moving.y))) moving=null;
  }
  $effect(()=>{
    if (!gesture && moving && saved.some(f=>f.id===moving.id && f.x===moving.x && f.y===moving.y)) moving=null;
  });
  $effect(() => {
    void view; void bounds;
    tick().then(() => b.emit("canvas.view", { note }));
  });
  function add(e) {
    e.preventDefault();
    const raw = route.trim(), hash = raw.startsWith("#") ? raw : "#" + (raw.startsWith("/") ? raw : "/" + raw);
    if (!raw || !validRoute(hash)) { error = "Enter an app route, such as #/queue."; return; }
    if (frames.length>=24) { error="Live pages hold up to 24 frames."; return; }
    const offset = 24 + frames.length % 5 * 24, id=crypto.randomUUID();
    write(id,{id, route:hash,x:(offset-view.x)/view.zoom,y:(58+offset-view.y)/view.zoom,w:390,h:844});
    route = "";
  }
  function preset(f, value) {
    const [w,h] = sizes[Number(value)];
    write(f.id,{...f,w,h});
  }
  function zoomAt(v, from, to, factor) {
    const zoom = clamp(v.zoom * factor), k = zoom/v.zoom;
    return {x:to.x-(from.x-v.x)*k, y:to.y-(from.y-v.y)*k, zoom};
  }
  function local(e) {
    const r = viewport.getBoundingClientRect();
    return {x:e.clientX-r.left, y:e.clientY-r.top};
  }
  function wheel(e, p = local(e)) {
    if (e.target?.closest?.("[data-comment-chat]")) return; // the chat scrolls its own list
    e.preventDefault();
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? bounds.height : 1;
    changeView(e.ctrlKey || e.metaKey ? zoomAt(view,p,p,2**(-e.deltaY*unit/240)) :
      {...view,x:view.x-e.deltaX*unit,y:view.y-e.deltaY*unit});
  }
  // Comments. One tool is open at a time, and Escape leaves it: first the field, if words are in
  // it, then Comment.
  function setCommenting(on) {
    if (commenting === on) return;
    commenting = on; draft = null;
    if (on) { use(null); b.emit("canvas.tool",{note,tool:"comment"}); }
  }
  b.on("canvas.tool", e => { if (e.note === note && e.tool !== "comment") setCommenting(false); });
  // APP-128 (owner, 2026-12-04: "comment needs a hotkey"): C turns Comment on and off, as M does the
  // marker. A plain key: the host does not hear it in the note's text or a field, where it is a letter.
  b.keys({ c: { to: () => setCommenting(!commenting), label: "Toggle Comment" } });
  function leave() {
    if (chat != null) { chat = null; return; }
    const words = !!draft?.text.trim();
    draft = null;
    if (!words) setCommenting(false);
  }
  $effect(() => { if (commenting) return b.keys({ escape: { to: leave, in_inputs: true, only: true, label: "Leave Comment" } }); });
  // What a press on a page is on: the newest marking whose box holds the press picks the biggest
  // element inside it; with no marking there, the element under the press.
  function target(frame, x, y) {
    const f = frames.find(f=>f.id===frame), glass = articleOf(frame)?.querySelector(".glass"), doc = pageOf(frame);
    if (!f || !glass || !doc?.body) return {};
    const ox = f.x, oy = f.y+glass.offsetTop;
    const mark = seenStrokes.filter(s=>x >= s.box.x0-ox-12 && x <= s.box.x1-ox+12 && y >= s.box.y0-oy-12 && y <= s.box.y1-oy+12).at(-1);
    const region = mark ? {x0:mark.box.x0-ox,y0:mark.box.y0-oy,x1:mark.box.x1-ox,y1:mark.box.y1-oy} : null;
    const said = mark ? {mark:mark.id} : {};
    let el = null;
    try { el = pick(doc, region && (region.x1-region.x0)*(region.y1-region.y0) >= 64 ? region : null, {x,y}); } catch { /* a page mid-load */ }
    if (!el || el === doc.body || el === doc.documentElement) return said;
    const r = el.getBoundingClientRect();
    return {...said, el:describe(el,doc), box:[r.x,r.y,r.width,r.height].map(Math.round)};
  }
  function spot(e, frame) {
    const glass = frame ? articleOf(frame)?.querySelector(".glass")?.getBoundingClientRect() : null;
    if (glass) {
      const x = Math.round((e.clientX-glass.left)/view.zoom), y = Math.round((e.clientY-glass.top)/view.zoom);
      return {frame, x, y, ...target(frame,x,y)};
    }
    const p = local(e);
    return {frame:null, x:Math.round((p.x-view.x)/view.zoom), y:Math.round((p.y-view.y)/view.zoom)};
  }
  async function saveComment() {
    const held = draft, text = held?.text.trim();
    draft = null;
    if (!text) return;
    const id = crypto.randomUUID().slice(0,13);
    const patch = {[commentPrefix+id]:{text:text.slice(0,1000),x:held.x,y:held.y,frame:held.frame,at:Date.now(),...signed,
      ...(held.el ? {el:held.el,box:held.box} : {}), ...(held.mark ? {mark:held.mark} : {})}};
    const r = await b.call("notes.props",{id:note,patch});
    error = refusal(r);
    if (error) { if (!draft) draft = held; }
    else act({[commentPrefix+id]:null},patch);
  }
  // A write of the reader's own that can be taken back: what it overwrites is read first.
  async function undoable(patch) {
    const undo = before(patch);
    error = refusal(await b.call("notes.props",{id:note,patch}));
    if (!error) act(undo,patch);
  }
  async function removeComment(id) {
    await undoable({[commentPrefix+id]:null, ...(resolved.has(id) ? {[resolvedPrefix+id]:null} : {}),
      ...Object.fromEntries(repliesOf(id).map(r=>[r.key,null]))});
  }
  // Resolve a comment, or open it again. The marking it was put on goes with it, unless another
  // comment that is still open is on that marking.
  async function setResolved(c, on) {
    const value = on ? {at:Date.now(),...signed} : null, patch = {[resolvedPrefix+c.id]:value};
    if (c.mark && kept?.[inkPrefix+c.mark] != null &&
        !(on && comments.some(o => o.id !== c.id && o.mark === c.mark && !resolved.has(o.id)))) patch[resolvedPrefix+c.mark] = value;
    await undoable(patch);
  }
  // A response: enter keeps it, shift+enter is a new line. Its id begins with the time, so the keys sort as they were made.
  async function saveReply(c) {
    const text = (answers[c.id] ?? "").trim();
    if (!text || sending[c.id]) return;
    answers[c.id] = ""; unsent[c.id] = "";
    const at = Date.now(), id = at.toString(36).padStart(9,"0")+crypto.randomUUID().slice(0,6);
    await undoable({[replyPrefix+c.id+"."+id]:{text:text.slice(0,1000),at,...signed}});
    if (error && !answers[c.id]) answers[c.id] = text;
  }
  function replyKey(e, c) {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); saveReply(c); }
  }
  // APP-131 (owner, 2026-12-04: "make sure this chat can accept media"): a picture or file pasted, dropped or
  // picked into the chat's field is kept by the media service for this note (`media.put { note }`, as the note's
  // margin does) and its link is put into the words being written: `![name](media:<hash>)` for an image,
  // `[name](media:<hash>)` for anything else. While it is sent the foot says so; one that is refused says why
  // and the words written so far stay. One message carries a file whole, so 7 MiB at most.
  const MEDIA_MAX = 7*1024*1024;
  let sending = $state({}), unsent = $state({});
  async function attach(c, files) {
    for (const file of [...(files ?? [])]) {
      const name = (file.name || "file").slice(0,120);
      unsent[c.id] = "";
      if (file.size > MEDIA_MAX) { unsent[c.id] = name+" is larger than 7 MiB and was not sent."; continue; }
      sending[c.id] = name;
      let stored = null, why = "";
      try {
        const data = await new Promise((done,fail) => { const r = new FileReader(); r.onload = () => done(String(r.result).replace(/^data:[^,]*,/,"")); r.onerror = () => fail(r.error ?? Error("could not be read")); r.readAsDataURL(file); });
        const r = await b.call("media.put",{note,data,name,mime:file.type || undefined});
        stored = r.events?.find(e => e.type === "stored") ?? null;
        if (!stored) why = String(r.events?.find(e => e.message)?.message ?? r.message ?? r.events?.[0]?.reason ?? r.events?.[0]?.type ?? "refused");
      } catch (e) { why = String(e?.message ?? e); }
      sending[c.id] = "";
      if (!stored) { unsent[c.id] = name+" was not sent: "+why; continue; }
      const label = name.replace(/\.[a-z0-9]+$/i,"").replace(/[[\]\n]/g," ");
      const was = (answers[c.id] ?? "").replace(/\s+$/,"");
      answers[c.id] = (was ? was+"\n\n" : "")+(stored.kind === "image" || file.type.startsWith("image/") ? "!" : "")+"["+label+"](media:"+stored.hash+")\n";
    }
  }
  function pastedInto(e, c) {
    const files = [...(e.clipboardData?.files ?? [])];
    if (!files.length) return;
    e.preventDefault(); attach(c,files);
  }
  function droppedOn(e, c) {
    const files = [...(e.dataTransfer?.files ?? [])];
    if (!files.length) return;
    e.preventDefault(); e.stopPropagation(); attach(c,files);
  }
  // The chat. A press on a pin opens it, on the same pin closes it, on another shows that one.
  // In a phone's window the chat is the window's, not the canvas's: it is drawn in the page's body, so nothing
  // the canvas sits in can clip it, hide it or offset it.
  function windowed(node, on) {
    if (on) document.body.appendChild(node);
    return { destroy() { node.remove(); } };
  }
  const openChat = id => { chat = chat === id ? null : id; chatMoved = null; };
  $effect(() => { if (chat == null) chatMoved = null; });
  // Dragged by its head, anywhere inside the canvas. The press is the head's alone: the desk does not pan,
  // no stroke or comment starts, and no text is selected.
  function chatGrab(e) {
    if (phone || e.button !== 0 || !chatAt || e.target.closest("button")) return;
    e.preventDefault(); e.stopPropagation();
    e.currentTarget.setPointerCapture(e.pointerId);
    chatDrag = {id:e.pointerId, x:e.clientX-chatAt.x, y:e.clientY-chatAt.y};
  }
  function chatDragged(e) {
    if (!chatDrag || chatDrag.id !== e.pointerId) return;
    e.stopPropagation();
    chatMoved = {x:e.clientX-chatDrag.x, y:e.clientY-chatDrag.y};
  }
  function chatDropped(e) { if (chatDrag?.id === e.pointerId) { e.stopPropagation(); chatDrag = null; } }
  const chatOf = $derived(chat == null ? null : seenComments.find(c => c.id === chat) ?? null);
  $effect(() => { if (chat != null && !chatOf) chat = null; });
  // Escape closes the chat first, whatever else is open, and nothing else hears it.
  $effect(() => { if (chat != null) return b.keys({ escape: { to: () => { chat = null; }, in_inputs: true, only: true, label: "Close the comment" } }); });
  // On the desk it opens at its pin and is moved in where it would cross the canvas's edge.
  $effect(() => {
    const moved = chatMoved;
    if (chat == null || phone || !bounds) { chatAt = null; return; }
    const id = chat, w = Math.min(CHAT_W,bounds.width-16), h = Math.min(CHAT_H,bounds.height-16);
    const inside = (x,y) => ({x:Math.round(Math.max(8,Math.min(bounds.width-w-8,x))), y:Math.round(Math.max(8,Math.min(bounds.height-h-8,y))), w, h});
    // Put somewhere by the reader, it stays there while the canvas pans and zooms under it.
    if (moved) { chatAt = inside(moved.x,moved.y); return; }
    void view; void boxes; void frames; void seenComments;
    tick().then(() => {
      if (chat !== id || chatMoved || !viewport) return;
      const pin = [...viewport.querySelectorAll("[data-comment]")].find(el => el.dataset.comment === id);
      const r = pin?.getBoundingClientRect(), o = viewport.getBoundingClientRect();
      const x = r ? r.left-o.left : (bounds.width-w)/2, y = r ? r.top-o.top : (bounds.height-h)/2;
      chatAt = inside(x,y);
    });
  });
  // In a phone's window it is the window, as much of it as the keyboard leaves.
  $effect(() => {
    if (chat == null || !phone) { tall = null; return; }
    const vv = window.visualViewport;
    const fit = () => { tall = vv ? {top:Math.round(vv.offsetTop),h:Math.round(vv.height)} : {top:0,h:window.innerHeight}; talk?.scrollTo(0,talk.scrollHeight); };
    fit();
    vv?.addEventListener("resize", fit); vv?.addEventListener("scroll", fit); window.addEventListener("resize", fit);
    return () => { vv?.removeEventListener("resize", fit); vv?.removeEventListener("scroll", fit); window.removeEventListener("resize", fit); };
  });
  // The newest response is in view when the chat opens and when one is added.
  $effect(() => { void chat; void repliesOf(chat ?? "").length; void chatAt; if (talk) tick().then(() => talk?.scrollTo(0,talk.scrollHeight)); });
  function draftKey(e) {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); saveComment(); }
  }
  const focusNow = node => { node.focus({preventScroll:true}); };
  // Where each comment's element is now, in its page's pixels: found again by its path while the
  // page is on the route it was on. `null`: not on the page now. Not in the map: its page is not loaded.
  let boxes = $state.raw(new Map()), found = "";
  function locate() {
    const next = new Map();
    for (const c of seenComments) {
      if (!c.el) continue;
      const doc = pageOf(c.frame);
      if (!doc?.body) continue;
      let el = null;
      try { if ((doc.location.hash || "#/") === c.el.route) el = doc.querySelector(c.el.path); } catch { /* a path that is no selector */ }
      const r = el?.localName === c.el.tag ? el.getBoundingClientRect() : null;
      next.set(c.id, r && (r.width || r.height) ? [r.x,r.y,r.width,r.height].map(Math.round) : null);
    }
    const now = JSON.stringify([...next]);
    if (now !== found) { found = now; boxes = next; }
  }
  let looking = 0;
  const locateSoon = () => { looking ||= requestAnimationFrame(() => { looking = 0; locate(); }); };
  $effect(() => {
    void loaded;
    if (!seenComments.some(c=>c.el)) return;
    locate();
    const timer = setInterval(locate,400);
    return () => clearInterval(timer);
  });
  // Where a comment is drawn: with its element, as far from the element's corner as it was put;
  // inside its page. Its outline is what of the element the page shows; an element that is most
  // of its page has none (an outline round the whole page says nothing).
  // A pin is at most 240 px wide on the screen at any zoom. One that would run off the desk's right
  // edge is drawn to the left of its place, so its words and its button stay on the desk. `x`: the desk's.
  const flipped = (x, w = 244) => { const at = view.x+x*view.zoom; return !!bounds && at+w > bounds.width && at-w >= 0; };
  const outlined = (f, x0, y0, x1, y1) => x1 > x0 && y1 > y0 && (x1-x0)*(y1-y0) < .7*f.w*f.h ? [x0,y0,x1-x0,y1-y0] : null;
  function place(c, lost) {
    const f = lost ? null : frames.find(f=>f.id===c.frame);
    if (!f || !c.el) return {x:c.x,y:c.y,box:null,gone:false,flip:flipped((f?.x ?? 0)+c.x)};
    const now = boxes.get(c.id);
    if (now === null) return {x:c.x,y:c.y,box:null,gone:true,flip:flipped(f.x+c.x)};
    const box = now ?? c.box;
    const x0 = Math.max(0,box[0]), y0 = Math.max(0,box[1]), x1 = Math.min(f.w,box[0]+box[2]), y1 = Math.min(f.h,box[1]+box[3]);
    const x = Math.min(f.w-12,Math.max(0,box[0]+c.x-c.box[0])), y = Math.min(f.h-12,Math.max(0,box[1]+c.y-c.box[1]));
    return {x, y, box:outlined(f,x0,y0,x1,y1), gone:false, flip:flipped(f.x+x)};
  }
  const on = el => el.tag+(el.text ? " “"+el.text.slice(0,40)+(el.text.length > 40 ? "…" : "")+"”" : "")+(el.in[0] ? " in "+el.in[0] : "");
  const touches = new Map();
  const center = ([a,b]) => ({x:(a.x+b.x)/2,y:(a.y+b.y)/2});
  const span = ([a,b]) => Math.hypot(a.x-b.x,a.y-b.y);
  function start(e, f) {
    if (e.button !== 0 || e.target.closest("button, a, select, input, textarea, form, [data-comment], [data-comment-draft], [data-comment-chat]")) return;
    const cover = f ? null : e.target.closest("[data-frame-cover]")?.closest("article")?.dataset.frameId ?? null;
    if (!f && !cover && e.target.closest("article")) return;
    e.preventDefault(); e.stopPropagation();
    // The press is kept from the page, so the caret would stay where it was: a press on the desk takes
    // the focus, as a press on any other part of the page does, and the keys after it are the desk's.
    if (inField()) viewport.focus({preventScroll:true});
    viewport.setPointerCapture(e.pointerId);
    touches.set(e.pointerId, local(e));
    if (touches.size === 2) gesture = {pair:[...touches.values()],view:{...view}};
    else gesture = {p:local(e), view:{...view}, f, cover, still:true};
  }
  function move(e) {
    if (!gesture || !touches.has(e.pointerId)) return;
    const p = local(e);
    touches.set(e.pointerId,p);
    if (gesture.pair) {
      const pair = [...touches.values()];
      if (pair.length === 2) changeView(zoomAt(gesture.view,center(gesture.pair),center(pair),span(pair)/Math.max(1,span(gesture.pair))));
    } else {
      const dx = p.x-gesture.p.x, dy = p.y-gesture.p.y, v = gesture.view, f = gesture.f;
      if (Math.hypot(dx,dy) > 4) gesture.still = false;
      if (f) moving={id:f.id,x:f.x+dx/v.zoom,y:f.y+dy/v.zoom};
      else changeView({...v,x:v.x+dx,y:v.y+dy});
    }
  }
  function end(e) {
    if (!touches.delete(e.pointerId)) return;
    if (touches.size) gesture = {p:[...touches.values()][0],view:{...view}};
    else {
      const g = gesture, click = !!g?.still && e.type === "pointerup";
      if (g?.f && moving) write(moving.id,{...saved.find(f=>f.id===moving.id),...moving});
      else if (click && chat != null && !g.f && !g.cover) chat = null;
      else if (click && commenting && !g.f) { if (draft?.text.trim()) saveComment(); draft = {...spot(e,g.cover),text:""}; }
      else if (click && g.cover) use(g.cover);
      gesture = null;
    }
  }
  const visible = f => bounds && view.x+f.x*view.zoom < bounds.width && view.y+f.y*view.zoom < bounds.height &&
    view.x+(f.x+f.w)*view.zoom > 0 && view.y+(f.y+f.h+44)*view.zoom > 0;
  $effect(()=>{
    const seen = frames.filter(visible).map(f=>f.id), existing = new Set(frames.map(f=>f.id));
    const next = loaded.filter(id=>existing.has(id) && !paused.has(id));
    for (const id of seen) lastSeen.set(id,performance.now());
    for (const id of seen) {
      if (next.includes(id) || paused.has(id)) continue;
      if (next.length>=capacity) {
        const candidates=next.filter(key=>!seen.includes(key) && !dirty.has(key));
        if (!candidates.length) continue;
        candidates.sort((a,b)=>lastSeen.get(a)-lastSeen.get(b));
        next.splice(next.indexOf(candidates[0]),1);
      }
      next.push(id);
    }
    if (next.length!==loaded.length || next.some((id,i)=>id!==loaded[i])) loaded=next;
  });
  function allowDiscard(id) {
    if (dirty.has(id) && !confirm("You typed in this page. Discard its local edits?")) return false;
    dirty.delete(id); return true;
  }
  function removeFrame(id) {
    const seed=JSON.parse(config)["menger.canvas"]?.frames;
    if (allowDiscard(id)) write(id,Array.isArray(seed) && seed.some(f=>f?.id===id) ? false : null);
  }
  function pause(id) {
    if (allowDiscard(id)) paused=new Set([...paused,id]);
  }
  // Marker gestures reach the same wheel and pinch transforms as the desk.
  function markerWheel(e) { wheel(e.detail); }
  function markerPinch(e) {
    const {from,to,factor}=e.detail, r=viewport.getBoundingClientRect();
    changeView(zoomAt(view,{x:from.x-r.x,y:from.y-r.y},{x:to.x-r.x,y:to.y-r.y},factor));
  }
  // The embedded page owns ordinary scrolling. A modified wheel is a canvas
  // zoom even when the pointer is over that page; translate its viewport point.
  // A scroll in it moves what its comments are on, so they are found again.
  function frameWheel(node) {
    let doc;
    const id=node.closest("article").dataset.frameId;
    const edited=()=>dirty.add(id);
    function detach() {
      doc?.removeEventListener("wheel",zoomFrame,true); doc?.removeEventListener("input",edited,true);
      doc?.removeEventListener("scroll",locateSoon,true);
    }
    function zoomFrame(e) {
      if (!e.ctrlKey && !e.metaKey) return;
      const frame = node.getBoundingClientRect(), canvas = viewport.getBoundingClientRect();
      wheel(e, { x: frame.left - canvas.left + e.clientX * view.zoom,
        y: frame.top - canvas.top + e.clientY * view.zoom });
    }
    function listen() {
      detach();
      doc = node.contentDocument;
      doc?.addEventListener("input",edited,true);
      doc?.addEventListener("wheel", zoomFrame, { passive: false, capture: true });
      doc?.addEventListener("scroll", locateSoon, { passive: true, capture: true });
      locateSoon();
    }
    node.addEventListener("load", listen);
    return { destroy() { node.removeEventListener("load", listen); detach(); } };
  }
  function wheels(node) {
    node.addEventListener("wheel",wheel,{passive:false});
    node.addEventListener("markerwheel",markerWheel);
    node.addEventListener("markerpinch",markerPinch);
    return {destroy() { node.removeEventListener("wheel",wheel); node.removeEventListener("markerwheel",markerWheel); node.removeEventListener("markerpinch",markerPinch); }};
  }
</script>
<style>
  /* Clipped, and never scrolled: a field that takes typing near the desk's edge would otherwise scroll the desk
     inside its own box (Firefox does), and every place on it would be off from the pointer by that much. */
  .canvas { position: relative; height: 100%; overflow: hidden; overflow: clip; touch-action: none; background: var(--hover); background-image: radial-gradient(var(--line) 1px, transparent 1px); background-size: 16px 16px; color:var(--ink); }
  .world { position:absolute; inset:0 auto auto 0; width:1px; height:1px; transform-origin:0 0; }
  article { position:absolute; background:var(--bg); outline:1px solid var(--line); }
  header, form, label { display:flex; align-items:center; gap:6px; }
  header { padding:5px 8px; background:var(--card); cursor:grab; user-select:none; touch-action:none; font:13px var(--mono); }
  strong { margin-right:auto; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  iframe { display:block; width:100%; height:100%; border:0; }
  .canvas:focus { outline:none; }
  .glass { position:relative; }
  article[data-active] { outline:2px solid var(--focus); }
  .cover { position:absolute; inset:0; cursor:pointer; touch-action:none; }
  .cover span { display:none; position:absolute; top:8px; right:8px; padding:3px 7px; font:13px var(--mono); color:var(--ink); background:var(--card); border:1px solid var(--line); border-radius:var(--radius-sm); }
  .cover:hover span { display:block; }
  .canvas[data-commenting], .canvas[data-commenting] .cover { cursor:crosshair; }
  .canvas[data-commenting] .cover:hover span { display:none; }
  /* The bar stands above the marker's layer (2 in the note's page), so Comment is pressed with the marker on. */
  form { position:absolute; z-index:3; top:10px; left:10px; max-width:calc(100% - 20px); padding:6px 9px; border:1px solid var(--line); border-radius:var(--radius); background:var(--card); }
  form span { font-weight:var(--weight-strong); white-space:nowrap; } label { min-width:0; }
  input { width:10em; min-width:0; }
  button, a, select, input { color:var(--ink); font:inherit; background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); padding:3px 6px; }
  button, a, select { cursor:pointer; text-decoration:none; white-space:nowrap; }
  button[aria-pressed=true] { border-color:var(--ink); }
  output { color:var(--muted); font:12px var(--mono); }
  p { position:absolute; top:48px; left:10px; background:var(--card); color:var(--warn); }
  /* The desk's ink. Its drawings and the pins are children of the desk's one stack, each at its step. */
  .inks { display:contents; }
  .ink { position:absolute; left:0; top:0; width:1px; height:1px; overflow:visible; pointer-events:none; }
  polyline { fill:none; stroke-linecap:round; stroke-linejoin:round; }
  .pin { position:absolute; display:flex; align-items:flex-start; gap:6px; width:max-content; max-width:240px; padding:5px 7px; transform-origin:0 0; font:13px/1.35 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--ink); border-radius:var(--radius-sm); cursor:default; }
  .pin b { flex:none; min-width:1.5em; padding:0 3px; text-align:center; font:12px/1.5 var(--mono); color:var(--bg); background:var(--ink); border-radius:var(--radius-sm); }
  .pin .words { overflow-wrap:anywhere; }
  .pin .said { white-space:pre-wrap; }
  /* A closed pin: one size, whatever it holds. */
  .pin.closed { box-sizing:border-box; align-items:center; width:176px; max-width:none; height:28px; padding:0 6px; overflow:hidden; cursor:pointer; user-select:none; }
  .pin.closed .said { flex:1; min-width:0; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .pin.closed .count { flex:none; min-width:1.4em; padding:0 4px; text-align:center; font:11px/1.6 var(--mono); color:var(--muted); border:1px solid var(--line); border-radius:999px; }
  .pin.closed[data-open] { outline:2px solid var(--accent); outline-offset:1px; }
  .pin.closed:focus-visible { outline:2px solid var(--accent); outline-offset:1px; }
  /* The open chat: a phone's screen on the desk, the window on a phone. */
  .chat { position:absolute; z-index:6; box-sizing:border-box; display:flex; flex-direction:column; max-width:calc(100% - 16px); max-height:calc(100% - 16px); font:14px/1.45 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--ink); border-radius:var(--radius); box-shadow:0 6px 18px var(--shadow); cursor:default; touch-action:auto; }
  .chat[data-phone] { position:fixed; z-index:1000; left:0; right:0; top:0; width:auto; height:100dvh; max-width:none; max-height:none; border:0; border-radius:0; box-shadow:none; font-size:16px; }
  .chat header { flex:none; gap:6px; padding:8px 10px; border-bottom:1px solid var(--line); cursor:grab; background:none; font:inherit; user-select:none; touch-action:none; }
  .chat[data-phone] header { cursor:default; touch-action:auto; }
  .chat header b { flex:none; min-width:1.5em; padding:0 3px; text-align:center; font:12px/1.5 var(--mono); color:var(--bg); background:var(--ink); border-radius:var(--radius-sm); }
  .chat .about { flex:1; min-width:0; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; font:11px/1.4 var(--mono); color:var(--muted); }
  .chat header button { flex:none; min-width:28px; height:28px; padding:0 6px; font:15px/1 var(--font-text); color:var(--muted); background:none; border:1px solid transparent; border-radius:var(--radius-sm); cursor:pointer; }
  .chat header button.word, .chat[data-phone] header button.word { font:12px/1 var(--font-text); margin-right:6px; }
  .chat header button:hover { border-color:var(--line); color:var(--ink); }
  .chat[data-phone] header { padding:6px 6px 6px 12px; padding-top:max(6px, env(safe-area-inset-top)); }
  .chat[data-phone] header button { min-width:44px; height:44px; font-size:20px; }
  .chat .talk { flex:1; min-height:0; overflow-y:auto; overscroll-behavior:contain; touch-action:pan-y; padding:10px 12px; }
  .chat .turn { padding:8px 0; border-top:1px solid var(--line); }
  .chat .turn.first { padding-top:0; border-top:0; }
  .chat .who { display:flex; align-items:center; gap:6px; min-height:20px; }
  .chat .who i { font:11px/1.4 var(--mono); font-style:normal; color:var(--ink); }
  .chat .who em { font:11px/1.4 var(--mono); font-style:normal; color:var(--muted); }
  .chat small { font:11px/1.4 var(--mono); color:var(--muted); }
  .chat .who button { margin-left:auto; padding:0 6px; font:14px/1.2 var(--font-text); color:var(--muted); background:none; border:0; cursor:pointer; }
  .chat[data-phone] .who button { min-width:44px; min-height:32px; }
  .chat .md { overflow-wrap:anywhere; }
  .chat .md :global(p) { margin:2px 0 6px; }
  .chat .md :global(img) { max-width:100%; height:auto; border-radius:var(--radius-sm); }
  .chat .md :global(a) { color:var(--accent); }
  .chat .md :global(ul), .chat .md :global(ol) { margin:2px 0 6px; padding-left:1.4em; }
  .chat .md :global(pre) { margin:4px 0 6px; padding:6px 8px; overflow-x:auto; font:12px/1.45 var(--mono); background:var(--hover); border-radius:var(--radius-sm); }
  .chat .md :global(code) { font-family:var(--mono); font-size:.92em; }
  .chat .md :global(blockquote) { margin:2px 0 6px; padding-left:8px; border-left:2px solid var(--line); color:var(--muted); }
  .chat .md :global(table) { border-collapse:collapse; display:block; max-width:100%; overflow-x:auto; }
  .chat .md :global(td), .chat .md :global(th) { padding:2px 6px; border:1px solid var(--line); }
  .chat footer { flex:none; display:flex; align-items:flex-end; gap:6px; padding:8px 10px; border-top:1px solid var(--line); }
  .chat[data-phone] footer { padding-bottom:max(8px, env(safe-area-inset-bottom)); }
  .chat footer textarea { flex:1; min-width:0; box-sizing:border-box; max-height:9em; padding:6px 8px; font:inherit; color:var(--ink); background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); resize:none; }
  .chat[data-phone] footer textarea { min-height:44px; padding:10px; }
  .chat footer .send { flex:none; height:32px; padding:0 10px; font:13px var(--font-text); color:var(--bg); background:var(--ink); border:1px solid var(--ink); border-radius:var(--radius-sm); cursor:pointer; }
  .chat footer .send:disabled { opacity:.4; cursor:default; }
  .chat footer .pick { flex:none; position:relative; display:grid; place-items:center; width:32px; height:32px; font:18px/1 var(--font-text); color:var(--ink); border:1px solid var(--line); border-radius:var(--radius-sm); cursor:pointer; overflow:hidden; }
  .chat footer .pick input { position:absolute; inset:0; opacity:0; cursor:pointer; font-size:0; }
  .chat footer .pick:focus-within { box-shadow:0 0 0 2px var(--sel); }
  .chat[data-phone] footer .pick { width:44px; height:44px; }
  .chat .media { flex:none; margin:0; padding:6px 12px; font:12px/1.4 var(--font-text); color:var(--muted); border-top:1px solid var(--line); overflow-wrap:anywhere; }
  .chat .media[data-chat-unsent] { color:var(--ink); }
  .chat .media .bar { display:block; height:2px; margin-top:4px; background:var(--ink); animation:chat-sending 1.1s ease-in-out infinite alternate; transform-origin:left; }
  @keyframes chat-sending { from { transform:scaleX(.08); } to { transform:scaleX(1); } }
  .chat[data-phone] footer .send { height:44px; padding:0 16px; font-size:15px; }
  form kbd { margin-left:3px; font:11px var(--mono); color:var(--muted); }
  .pin[data-resolved] { border-style:dashed; border-color:var(--muted); color:var(--muted); }
  .pin[data-resolved] b { background:var(--muted); }
  .target[data-resolved] { border-color:var(--muted); }
  polyline[data-resolved] { opacity:.3; }
  .target { position:absolute; box-sizing:border-box; pointer-events:none; border:2px dashed var(--ink); border-radius:var(--radius-sm); }
</style>
{#snippet pin(c, lost)}
  {@const at = place(c, lost)}
  {@const r = resolved.get(c.id)}
  {@const said = repliesOf(c.id)}
  {@const flip = flipped((lost || c.frame == null ? 0 : frames.find(f=>f.id===c.frame)?.x ?? 0)+at.x, PIN_W+4)}
  {#if at.box}<div class="target" data-comment-target={c.id} data-resolved={r ? "" : undefined} style:left={at.box[0]+'px'} style:top={at.box[1]+'px'} style:width={at.box[2]+'px'} style:height={at.box[3]+'px'} style:z-index={layers.z.get(c.id)}></div>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="pin closed" role="button" tabindex="0" aria-expanded={chat===c.id} aria-label={"Pinned comment "+(comments.indexOf(c)+1)+": "+c.text.slice(0,80)} title={c.text.slice(0,300)}
    data-comment={c.id} data-open={chat===c.id ? "" : undefined} data-resolved={r ? "" : undefined} data-lost={lost ? "" : undefined} data-gone={at.gone ? "" : undefined} data-flipped={flip ? "" : undefined}
    style:left={at.x+'px'} style:top={at.y+'px'} style:z-index={layers.z.get(c.id)} style:transform={'scale('+1/view.zoom+')'+(flip ? ' translateX(-100%)' : '')}
    onclick={()=>openChat(c.id)} onkeydown={e=>{ if (e.key === "Enter" || e.key === " ") { e.preventDefault(); openChat(c.id); } }}>
    <b>{comments.indexOf(c)+1}</b><span class="said" data-comment-words>{c.text}</span>{#if said.length}<span class="count" data-reply-count title={said.length+(said.length === 1 ? " response" : " responses")}>{said.length}</span>{/if}
  </div>
{/snippet}
{#snippet talking(c)}
  {@const r = resolved.get(c.id)}
  {@const lost = c.frame != null && !frames.some(f=>f.id===c.frame)}
  {@const gone = boxes.get(c.id) === null}
  {@const said = repliesOf(c.id)}
  <section class="chat" use:windowed={phone} role="dialog" aria-label={"Comment "+(comments.indexOf(c)+1)} data-comment-chat={c.id} data-phone={phone ? "" : undefined} data-resolved={r ? "" : undefined} ondragover={e=>{ if ([...(e.dataTransfer?.types ?? [])].includes("Files")) e.preventDefault(); }} ondrop={e=>droppedOn(e,c)}
    style:left={phone ? undefined : (chatAt?.x ?? 8)+'px'} style:top={phone ? (tall?.top ?? 0)+'px' : (chatAt?.y ?? 8)+'px'}
    style:width={phone ? undefined : (chatAt?.w ?? CHAT_W)+'px'} style:height={phone ? (tall ? tall.h+'px' : undefined) : (chatAt?.h ?? CHAT_H)+'px'} style:visibility={phone || chatAt ? undefined : 'hidden'}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header data-chat-head onpointerdown={chatGrab} onpointermove={chatDragged} onpointerup={chatDropped} onpointercancel={chatDropped}>
      <b>{comments.indexOf(c)+1}</b>
      <span class="about">{#if c.el}<span data-comment-on>on {on(c.el)}{gone ? " (not on this page now)" : ""}</span>{:else if c.frame == null}<span>on the desk</span>{/if}{#if lost}<span data-comment-lost> (its page was removed)</span>{/if}{#if r}<span data-comment-resolved>resolved{r.by ? " by "+r.by : ""}{r.say ? ": "+r.say : ""}</span>{/if}</span>
      {#if r}<button type="button" title="Open again" aria-label="Open comment again" onclick={()=>setResolved(c,false)}>↺</button>
      {:else}<button type="button" title="Resolve comment" aria-label="Resolve comment" onclick={()=>setResolved(c,true)}>✓</button>{/if}
      <button type="button" title="Delete comment" class="word" aria-label="Delete comment" onclick={()=>removeComment(c.id)}>Delete</button>
      <button type="button" class="close" title="Close (Escape)" aria-label="Close comment" onclick={()=>chat=null}>×</button>
    </header>
    <div class="talk" data-chat-talk bind:this={talk}>
      <div class="turn first" data-comment-by={c.by || undefined}><div class="who">{#if c.by}<i>{c.by}</i>{:else}<em>no name</em>{/if}<small title={c.at ? new Date(c.at).toLocaleString() : undefined}>{ago(c.at,clock)}</small></div><div class="md" data-chat-words>{@html body(c.text)}</div></div>
      {#each said as a (a.key)}
        <div class="turn" data-reply={a.id} data-reply-by={a.by || undefined}>
          <div class="who">{#if a.by}<i>{a.by}</i>{:else}<em>no name</em>{/if}<small title={a.at ? new Date(a.at).toLocaleString() : undefined}>{ago(a.at,clock)}</small><button type="button" title="Delete response" aria-label="Delete response" onclick={()=>undoable({[a.key]:null})}>×</button></div>
          <div class="md" data-reply-text>{@html body(a.text)}</div>
        </div>
      {/each}
    </div>
    {#if sending[c.id]}<p class="media" data-chat-sending role="status">Sending {sending[c.id]}…<span class="bar"></span></p>{/if}
    {#if unsent[c.id]}<p class="media" data-chat-unsent role="alert">{unsent[c.id]}</p>{/if}
    <footer>
      <label class="pick" title="Add a picture or a file"><input type="file" multiple aria-label="Add a picture or a file" data-chat-file onchange={e=>{ const f=[...e.currentTarget.files]; e.currentTarget.value=""; attach(c,f); }}/><span aria-hidden="true">+</span></label>
      <textarea rows={phone ? 1 : 2} aria-label="Respond" placeholder={phone ? "Respond" : "Respond, then enter"} value={answers[c.id] ?? ""} oninput={e=>answers[c.id]=e.currentTarget.value} onkeydown={e=>replyKey(e,c)} onpaste={e=>pastedInto(e,c)}></textarea>
      <button type="button" class="send" aria-label="Send response" disabled={!(answers[c.id] ?? "").trim() || !!sending[c.id]} onclick={()=>saveReply(c)}>Send</button>
    </footer>
  </section>
{/snippet}
{#snippet composer()}
  {@const f = draft.box ? frames.find(f=>f.id===draft.frame) : null}
  {@const ring = f ? outlined(f,Math.max(0,draft.box[0]),Math.max(0,draft.box[1]),Math.min(f.w,draft.box[0]+draft.box[2]),Math.min(f.h,draft.box[1]+draft.box[3])) : null}
  {#if ring}<div class="target" data-comment-target="draft" style:left={ring[0]+'px'} style:top={ring[1]+'px'} style:width={ring[2]+'px'} style:height={ring[3]+'px'} style:z-index={layers.top}></div>{/if}
  {@const left = flipped((frames.find(f=>f.id===draft.frame)?.x ?? 0)+draft.x)}
  <div class="pin" data-comment-draft data-flipped={left ? "" : undefined} style:left={draft.x+'px'} style:top={draft.y+'px'} style:z-index={layers.top} style:transform={'scale('+1/view.zoom+')'+(left ? ' translateX(-100%)' : '')}>
    <span class="words"><textarea rows="2" aria-label="Comment" placeholder="Comment, then enter" bind:value={draft.text} onkeydown={draftKey} use:focusNow></textarea>{#if draft.el}<small data-comment-on>on {on(draft.el)}</small>{/if}</span>
  </div>
{/snippet}
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="canvas" data-canvas-view data-commenting={commenting ? "" : undefined} tabindex="-1" bind:this={viewport} bind:contentRect={bounds} use:wheels
  onscroll={e=>{ e.currentTarget.scrollLeft = 0; e.currentTarget.scrollTop = 0; }}
  onpointerdown={e=>start(e,null)} onpointermove={move} onpointerup={end} onpointercancel={end} onlostpointercapture={end}>
  <div class="world" data-canvas-world style:transform={'translate('+view.x+'px,'+view.y+'px) scale('+view.zoom+')'}>
    {#each frames as f (f.id)}
      <article data-frame-id={f.id} data-active={active===f.id ? "" : undefined} style:left={f.x+'px'} style:top={f.y+'px'} style:width={f.w+'px'}>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <header onpointerdown={e=>start(e,f)} data-frame-handle>
          <strong>{f.route}</strong>
          <select aria-label="Frame size" value={sizes.findIndex(([w,h])=>w===f.w && h===f.h)} onchange={e=>preset(f,e.currentTarget.value)}>
            {#if !sizes.some(([w,h])=>w===f.w && h===f.h)}<option value="-1">{f.w}×{f.h}</option>{/if}
            {#each sizes as size,i}<option value={i}>{size.join("×")}</option>{/each}
          </select>
          <button title="Reload page" aria-label="Reload page" onclick={()=>{if (allowDiscard(f.id)) reloads=new Map(reloads).set(f.id,(reloads.get(f.id)??0)+1);}}>↻</button>
          {#if loaded.includes(f.id)}<button title="Unload page" aria-label="Unload page" onclick={()=>pause(f.id)}>−</button>{/if}
          <a href={"/app/"+f.route} target="_blank" rel="noopener" aria-label="Open in tab" title="Open in tab">↗</a>
          <button title="Remove frame" aria-label="Remove frame" onclick={()=>removeFrame(f.id)}>×</button>
        </header>
        <div class="glass" style:height={f.h+'px'}>
          {#if loaded.includes(f.id)}{#key reloads.get(f.id) ?? 0}<iframe use:frameWheel title={f.route} src={"/app/"+f.route}></iframe>{/key}
            {#if active!==f.id}<div class="cover" data-frame-cover title={commenting ? "Click to comment here" : "Click to use this page"}><span>Click to use</span></div>{/if}
          {:else if paused.has(f.id)}<button onclick={()=>{const next=new Set(paused);next.delete(f.id);paused=next;}}>Load page</button>
          {:else}<span data-frame-waiting>Waiting to load</span>{/if}
          {#each seenComments.filter(c=>c.frame===f.id) as c (c.id)}{@render pin(c, false)}{/each}
          {#if draft?.frame===f.id}{@render composer()}{/if}
        </div>
      </article>
    {/each}
    <div class="inks" data-ink-surface="canvas">
      {#each layers.bands as band (band.z)}
        <svg class="ink" data-ink-band={band.z} aria-hidden="true" style:z-index={band.z}>
          <g transform={'scale('+1/UNIT+')'}>
            {#each band.strokes as s (s.key)}
              {@const clip='ink-'+note+'-canvas-'+encodeURIComponent(s.key)}
              <defs><clipPath id={clip}><rect x={s.clip[0]} y={s.clip[1]} width={s.clip[2]} height={s.clip[3]}/></clipPath></defs>
              {#each s.parts as part}
                <polyline data-ink={s.key} data-resolved={resolved.has(s.id) ? "" : undefined} points={part.points} clip-path={'url(#'+clip+')'} stroke={'var(--'+s.color+')'} stroke-width={part.w}/>
              {/each}
            {/each}
          </g>
        </svg>
      {/each}
    </div>
    {#each seenComments.filter(c=>!frames.some(f=>f.id===c.frame)) as c (c.id)}{@render pin(c, c.frame!=null)}{/each}
    {#if draft && draft.frame==null}{@render composer()}{/if}
  </div>
  {#if chatOf}{#key phone}{@render talking(chatOf)}{/key}{/if}
  <form onsubmit={add}>
    <label><span>Live pages</span><input aria-label="App route" bind:value={route} placeholder="#/queue" /></label>
    <button type="submit">Add page</button>
    <button type="button" aria-pressed={commenting} title="Comment (C): click a place on a page or on the desk, type, enter. Escape leaves." onclick={()=>setCommenting(!commenting)}>Comment <kbd>C</kbd></button>
    {#if resolvedCount}<button type="button" data-resolved-count aria-pressed={showResolved} title="Show the resolved marks and comments, or hide them" onclick={()=>showResolved=!showResolved}>{resolvedCount} resolved</button>{/if}
    <output>{Math.round(view.zoom*100)}%</output>
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
</div>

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
     Responses (APP-127; owner, 2026-12-04: "need responses on comments"): each is a prop of its own,
     `menger.reply.<comment id>.<id>` = `{text, at, by?}`, so two made at once are both kept. An agent
     responds with one notes.props write. A pin counts its responses, and deleting it takes them too.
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
     line, a count of its responses. The shared comment-thread opens at that pin. The canvas owns
     its records, the relationship to ink and the undo history of the reader's writes.
     Comment has a key (APP-128; owner: "comment needs a hotkey"): C, said in the button.
     Escape leaves Comment (owner: "esc should exit an open tool"), and one tool is open at a time:
     turning the marker on turns Comment off, and the other way round.
     Written through `ui.author`: the styles stand before the markup so that a save in the middle
     of writing does not compile and nothing half-written is drawn. -->
<script module>
  import {contentOf} from "./canvas-content.svelte";
  import {pathOf} from "./comment-pin.svelte";
  export const uses = ["threads.canvas", "notes.props", "notes.slot", "notes.watch", "notes.may", "media.put"];
  const sizes = [[390,844], [768,1024], [1280,800]];
  const validRoute = route => typeof route === "string" && /^#\/[^\s#]*$/.test(route);
  const clamp = (z, floor = .125) => Math.min(4, Math.max(floor, z));
  const framePrefix = "menger.canvas.frame.";
  const commentPrefix = "menger.comment.";
  const inkPrefix = "menger.ink.";
  const resolvedPrefix = "menger.resolved.";
  const answerPrefix = "menger.answer.";
  const replyPrefix = "menger.reply.";
  const UNIT = 256; // note-marker's: a stroke's points are desk pixels times this
  const pens = ["accent","warn","live"];
  function read(config) {
    const props = JSON.parse(config);
    const seed = props["menger.canvas"]?.frames;
    const frames = new Map();
    function take(f) {
      const content=contentOf(f?.content);
      if (!f || typeof f.id !== "string" || !f.id.length || (!content && !validRoute(f.route)) ||
          ![f.x,f.y,f.w,f.h].every(Number.isFinite)) return;
      const size = value => Math.max(240,Math.min(2560,Math.round(value)));
      frames.set(f.id,{id:f.id,...(content ? {content} : {route:f.route}),x:f.x,y:f.y,w:size(f.w),h:size(f.h)});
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
        text:c.text,at:Number.isFinite(c.at) ? c.at : 0,el,box:el ? box : null,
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
      out.get(to).push({key, id:rest.slice(dot+1), text:v.text, at:Number.isFinite(v.at) ? v.at : 0,
        by:typeof v.by === "string" ? v.by.slice(0,60) : ""});
    }
    for (const list of out.values()) list.sort((a,b)=>a.at-b.at || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
    return out;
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
      if (v && [v.x,v.y,v.zoom].every(Number.isFinite)) return v.zoom > 0 ? {...v,zoom:Math.min(4,v.zoom)} : null;
    } catch { /* storage unavailable */ }
    return null;
  }
</script>
<script>
  import CanvasContent from "./canvas-content.svelte";
  import {dragPin,watchMarkPreference} from "./comment-pin.svelte";
  import { onMount, tick, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import ConfirmContent, { positionOf } from "./confirm-content.svelte";
  import { commentUploads, appendFile } from "./comment-files.svelte";
  import CommentComposer from "./comment-composer.svelte";
  import Thread from "plexus-ui:comment-thread";
  // `seats`: how many pages this reader may have loaded at once. The note's page says it (it reads
  // members.mine; this component calls only what an editor holds on `*`, so it can be authored).
  // `reader` (APP-131; owner, 2026-12-04: "my name should be a commenter"): the reader's name as members.mine
  // says it, handed down by the note's page as `seats` is. A comment, a response and a resolving made
  // here carry it as `by`. It is the page's word, not the server's: the record is still a prop anyone
  // who may write the note may write.
  let { note, config, seats = "3", reader = "" } = $props();
  const signed = $derived(typeof reader === "string" && reader.trim() ? {by:reader.trim().slice(0,60)} : {});
  const b = bus();
  const phoneQuery = matchMedia("(max-width: 760px)");
  let phone = $state(phoneQuery.matches);
  $effect(() => {
    const update = e => { phone = e.matches; };
    phoneQuery.addEventListener("change",update);
    return () => phoneQuery.removeEventListener("change",update);
  });
  const capacity = $derived(Math.min(phone ? 3 : 24, Math.max(1, Math.round(Number(seats)) || 3)));
  const saved = $derived(read(config));
  const restored = untrack(()=>readerView(note));
  let view = $state(restored ?? {x:0,y:0,zoom:1});
  let fitPending = $state(!restored), adding = $state(false);
  const overview = $derived.by(() => {
    if (!bounds?.width || !saved.length) return null;
    const left = Math.min(...saved.map(f=>f.x)), right = Math.max(...saved.map(f=>f.x+f.w));
    const zoom = Math.min(1,(bounds.width-24) / Math.max(1,right-left));
    return {zoom,x:(bounds.width-(right-left)*zoom)/2-left*zoom,
      y:74-Math.min(...saved.map(f=>f.y))*zoom};
  });
  $effect(() => {
    if (!fitPending || !bounds?.width || !bounds.height || !saved.length) return;
    if (phone && overview) view = overview;
    fitPending = false;
  });
  let error = $state(""), route = $state(""), moving = $state(null);
  const frames = $derived(saved.map(f=>moving?.id===f.id ? {...f,...moving} : f));
  let viewport = $state(null), bounds = $state(null), reloads = $state(new Map());
  let gesture = $state(null);
  let active = $state(null), pageTools = $state(false), returnView = null;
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
  // The same collection supplies the pin counts and the open thread.
  const replies = $derived(readReplies(kept));
  const repliesOf = id => replies.get(id) ?? [];
  let chat = $state(null), opened = $state(false), area = $state.raw(null);
  // A reader can open a stored pin. Moving it requires the note's editing grant.
  const hasComments=$derived(comments.length>0);
  let access = $state("checking");
  $effect(() => {
    const id = note;
    let current = true;
    access = "checking";
    if(hasComments) b.call("notes.may", {id, role:"editor"}).then(r => {
      if (current) access = r.events?.some(e => e.type === "may" && e.held) ? "write" : "read";
    }).catch(() => { if (current) access = "read"; });
    return () => { current = false; };
  });
  function answerEntries(comment, message) {
    const prefix = answerPrefix+comment+"."+(message === undefined ? "" : message+".");
    // A response id can itself contain dots. Its answers belong to the longest
    // existing response prefix (e.g. "review.2" beside "review").
    return Object.entries(kept ?? {}).filter(([key]) => {
      if (!key.startsWith(prefix)) return false;
      if (message === undefined) return true;
      for (let dot = key.indexOf(".", prefix.length); dot !== -1; dot = key.indexOf(".", dot+1)) {
        if (kept[replyPrefix+key.slice(answerPrefix.length,dot)] != null) return false;
      }
      return true;
    });
  }
  const answersOf = (comment, message) => Object.fromEntries(answerEntries(comment, message)
    .map(([key, record]) => [key.slice((answerPrefix+comment+"."+message+".").length), record]));
  const clearAnswers = comment => Object.fromEntries(answerEntries(comment).map(([key]) => [key, null]));
  const channel = "comment.thread."+crypto.randomUUID();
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
  let marksVisible=$state(true);
  $effect(()=>watchMarkPreference(value=>marksVisible=value));
  let commenting = $state(false), draft = $state(null);
  const articleOf = id => [...(viewport?.querySelectorAll("article") ?? [])].find(a => a.dataset.frameId === id);
  const pageOf = id => { try { return articleOf(id)?.querySelector("iframe")?.contentDocument ?? null; } catch { return null; } };
  function use(id) {
    if (active === id) return;
    pageTools = false;
    active = id;
    if (id == null) { if (viewport?.contains(document.activeElement)) viewport.focus({preventScroll:true}); }
    else tick().then(() => articleOf(id)?.querySelector("iframe")?.focus({preventScroll:true}));
  }
  $effect(() => { if (active != null && !loaded.includes(active)) active = null; });
  $effect(() => {
    // A press anywhere outside the page in use releases it: the desk, the note, another page.
    const down = e => { if (active != null && !e.target.closest?.("[data-page-controls]") && e.target.closest?.("article")?.dataset.frameId !== active) use(null); };
    document.addEventListener("pointerdown", down, true);
    return () => document.removeEventListener("pointerdown", down, true);
  });
  let loaded = $state.raw([]), paused = $state.raw(new Set()), dirty = new Set();
  const lastSeen = new Map();
  function changeView(v) {
    fitPending = false;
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
  let pendingEdits = $state(0);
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
      if (v == null && (comment || key.startsWith(replyPrefix))) {
        const response = key.slice(replyPrefix.length), dot = response.indexOf(".");
        const answers = comment ? answerEntries(comment) : answerEntries(response.slice(0,dot),response.slice(dot+1));
        for (const [k] of answers) if (!Object.hasOwn(patch,k)) more[k] = null;
      }
      if (comment) for (const r of repliesOf(comment)) if (!Object.hasOwn(patch,r.key)) more[r.key] = null;
    }
    const back = before(more);
    try { error = refusal(await writeCanvas({...patch,...more})); }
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
  const see = () => { queueMicrotask(() => { typing = inField(); }); };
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
    if (typing || !(undos.length || redos.length || pendingEdits)) return;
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
  let itemKind=$state("page");
  let browserAvailable = $state(false), embedAvailable = $state(false);
  onMount(() => {
    const controller = new AbortController();
    fetch("/browser/embed/status", {signal: controller.signal, redirect: "error"})
      .then(response => { embedAvailable = response.status === 204; })
      .catch(() => {});
    fetch("/browser/status", {signal: controller.signal, redirect: "error"})
      .then(response => { browserAvailable = response.status === 204; })
      .catch(() => {});
    return () => controller.abort();
  });
  const frameLabel=f=>f.content?.kind==="browser" ? "Wasm browser" : f.content?.kind==="iframe-browser" ? (f.content.src ? new URL(f.content.src).hostname : "Iframe browser") : f.content?.name || (f.content ? "HTML element" : f.route);
  async function add(e) {
    e.preventDefault();
    const raw = route.trim(), hash = raw.startsWith("#") ? raw : "#" + (raw.startsWith("/") ? raw : "/" + raw);
    let content=itemKind==="browser" ? {kind:"browser"} : null;
    if(itemKind==="iframe-browser"){
      content=contentOf({kind:"iframe-browser",src:raw});
      if(!content?.src){error="Enter an HTTPS website address without credentials.";return;}
    }
    if(itemKind==="html")content=contentOf({kind:"html",html:raw});
    if(itemKind==="component"){
      const [name,pinned]=raw.split("@");
      const version=pinned || document.querySelector('meta[name="menger-ui-version"]')?.content;
      content=contentOf({kind:"component",name,version});
    }
    if(itemKind!=="page" && itemKind!=="browser" && (!raw || !content)){error=itemKind==="component" ? "Enter a component name and its bundle version (name@version)." : "Enter HTML up to 48,000 characters.";return;}
    if (itemKind==="page" && (!raw || !validRoute(hash))) { error = "Enter an app route, such as #/queue."; return; }
    if (frames.length>=24) { error="Live pages hold up to 24 frames."; return; }
    const offset = 24 + frames.length % 5 * 24, id=crypto.randomUUID();
    const browserItem = itemKind==="browser" || itemKind==="iframe-browser";
    const width = browserItem && bounds?.width ? Math.max(240,Math.min(900,Math.floor((bounds.width-offset-12)/view.zoom))) : browserItem ? 900 : 390;
    await write(id,{id, ...(content ? {content} : {route:hash}),x:(offset-view.x)/view.zoom,y:(58+offset-view.y)/view.zoom,w:width,h:browserItem?620:844});
    if(!error){route = ""; adding = false;}
  }
  function preset(f, value) {
    const [w,h] = sizes[Number(value)];
    write(f.id,{...f,w,h});
  }
  function zoomAt(v, from, to, factor) {
    const zoom = clamp(v.zoom * factor,phone ? Math.min(.125, overview?.zoom ?? .125, v.zoom) : .125), k = zoom/v.zoom;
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
  $effect(() => { if (commenting || draft) return b.keys({ escape: { to: leave, in_inputs: true, only: true, label: "Leave Comment" } }); });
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
  // The shared menu captures the spot on right click. The page or desk can scroll before Comment is chosen.
  function offerPlacement(event) {
    const point = local(event.detail);
    const right = (bounds.width - 8 - view.x) / view.zoom;
    const bottom = (bounds.height - 8 - view.y) / view.zoom;
    const x = Math.max(-view.x/view.zoom, Math.min((point.x-view.x)/view.zoom, right-240));
    const y = Math.max(-view.y/view.zoom, Math.min((point.y-view.y)/view.zoom, bottom-160));
    const w = Math.min(640, Math.max(240, Math.floor(right-x)));
    const h = Math.min(420, Math.max(160, Math.floor(bottom-y)));
    const canvas = viewport, id = note;
    event.detail.place = async row => {
      if (!canvas.isConnected || note !== id) throw new Error("This canvas has closed.");
      if (frames.length >= 24) throw new Error("Live pages hold up to 24 frames.");
      let content = contentOf({kind:"component",name:row.name,version:row.version});
      if (row.native && row.name === "wasm-browser") content = {kind:"browser"};
      if (row.native && row.name === "iframe-browser") content = {kind:"iframe-browser",src:""};
      if (!content) throw new Error("This component version is unavailable.");
      const frame = crypto.randomUUID();
      await write(frame,{id:frame,content,x,y,w,h});
      if (error) throw new Error(error);
    };
  }
  function offerComment(event) {
    const { frame } = event.detail;
    const frameId = frame?.closest("article[data-frame-id]")?.dataset.frameId;
    const anchor = spot(event.detail, frameId);
    const canvas = viewport, id = note;
    event.detail.open = async () => {
      const allowed = await b.call("notes.may", {id, role:"editor"});
      if (!canvas.isConnected || note !== id) return;
      if (!allowed.events?.some(e => e.type === "may" && e.held)) {
        error = allowed.message || "Editing access is required to add a comment to this canvas.";
        return;
      }
      if (draft?.text.trim() || uploads.sending.has(draft)) {
        error = "Finish the open comment or press Escape to discard it.";
        canvas.querySelector("[data-comment-draft] textarea")?.focus({preventScroll:true});
        return;
      }
      chat = null;
      use(null);
      b.emit("canvas.tool", {note, tool:"comment"});
      error = "";
      draft = {...anchor, text:""};
    };
    event.preventDefault();
  }
  const uploads = commentUploads(params=>b.call("media.put",params));
  function addFiles(files) {
    const target=draft;
    if (target) uploads.add(target,files,{note},link=>{ target.text=appendFile(target.text,link); });
  }
  function editDraft(value) {
    if (draft) draft.text = value;
  }
  async function saveComment() {
    const held = draft, text = held?.text.trim();
    if (!text || uploads.sending.has(held)) return;
    draft = null;
    const id = crypto.randomUUID().slice(0,13);
    const patch = {[commentPrefix+id]:{text,x:held.x,y:held.y,frame:held.frame,at:Date.now(),...signed,
      ...(held.el ? {el:held.el,box:held.box} : {}), ...(held.mark ? {mark:held.mark} : {})}};
    const r = await writeCanvas(patch);
    error = refusal(r);
    if (error) { if (!draft) draft = held; }
    else act({[commentPrefix+id]:null},patch);
  }
  // A write of the reader's own that can be taken back: what it overwrites is read first.
  function writeCanvas(patch) {
    const keys=Object.keys(patch);
    const conversation=keys.some(key=>[commentPrefix,replyPrefix,answerPrefix,resolvedPrefix].some(prefix=>key.startsWith(prefix)));
    return conversation ? b.call("threads.canvas",{id:note,patch}) : b.call("notes.props",{id:note,patch});
  }
  function undoable(patch) {
    const undo = before(patch);
    // A watch can show the deletion before its call returns. Queue an immediate Undo behind it.
    pendingEdits++;
    return steps = steps.then(async () => {
      try {
        const result = await writeCanvas(patch);
        error = refusal(result);
        if (result.events.some(e => e.reason === "forbidden")) access = "read";
        if (!error) act(undo,patch);
      } catch (e) { error = e.message || "Could not save."; }
      finally { pendingEdits--; }
      return error;
    });
  }
  async function removeComment(id) {
    await undoable({[commentPrefix+id]:null, ...(resolved.has(id) ? {[resolvedPrefix+id]:null} : {}),
      ...clearAnswers(id), ...Object.fromEntries(repliesOf(id).map(r=>[r.key,null]))});
  }
  // Resolve a comment, or open it again. The marking it was put on goes with it, unless another
  // comment that is still open is on that marking.
  async function setResolved(c, on) {
    const value = on ? {at:Date.now(),...signed} : null, patch = {[resolvedPrefix+c.id]:value};
    if (c.mark && kept?.[inkPrefix+c.mark] != null &&
        !(on && comments.some(o => o.id !== c.id && o.mark === c.mark && !resolved.has(o.id)))) patch[resolvedPrefix+c.mark] = value;
    await undoable(patch);
  }
  let pinOffset=$state.raw(null);
  function pinOrigin(node){
    const r=node.getBoundingClientRect();
    return {x:node.hasAttribute("data-flipped") ? r.right : r.left,y:r.top};
  }
  function movePin(node,c){
    let from;
    function drop(p){
      const desk=viewport.getBoundingClientRect();
      const clientX=Math.max(desk.left,Math.min(desk.right-1,p.x)), clientY=Math.max(desk.top,Math.min(desk.bottom-1,p.y));
      const glass=document.elementsFromPoint(clientX,clientY).filter(el=>!el.closest("[data-comment]"))
        .map(el=>el.closest(".glass")).find(el=>el?.closest("[data-canvas-view]")===viewport);
      const anchor=spot({clientX,clientY},glass?.closest("article")?.dataset.frameId);
      const key=commentPrefix+c.id, record=kept?.[key];
      if(!record || access!=="write")return;
      const {box,el,mark,...rest}=record;
      undoable({[key]:{...rest,...anchor}});
    }
    const {destroy}=dragPin(node,{origin:()=>access==="write" ? (from=pinOrigin(node)) : null,
      preview:p=>pinOffset=p ? {id:c.id,x:(p.x-from.x)/view.zoom,y:(p.y-from.y)/view.zoom} : null,drop});
    return {destroy};
  }
  function openChat(id) {
    opened = true;
    chat = chat === id ? null : id;
  }
  // A following slot mounts its replacement while the old canvas is still on
  // screen. Carry its selected pin across this author call, including from a
  // canvas that only kept the selection on its DOM. A fresh visit starts closed.
  let linked=$state(""), openedLink="";
  $effect(()=>{
    const route=()=>{linked=new URLSearchParams(location.hash.split("?")[1]).get("comment") || "";openedLink="";};
    route();window.addEventListener("hashchange",route);return ()=>window.removeEventListener("hashchange",route);
  });
  $effect(()=>{
    if(linked && openedLink!==linked && comments.some(c=>c.id===linked)){
      openedLink=linked;opened=true;chat=linked;
    }
  });
  const openPins = new WeakMap();
  let resumed = $state.raw(null);
  for (const pin of document.querySelectorAll('[data-canvas-world] .pin[data-comment][data-open]')) {
    const place = pin.closest('[data-slot="live-canvas"]');
    if (!place) continue;
    const id = pin.dataset.comment;
    const dialog = [...document.querySelectorAll("[data-comment-chat]")].find(el =>
      el.dataset.commentChat === id && (place.contains(el) || el.closest("comment-thread")?.getAttribute("note") === place.dataset.note));
    const field = dialog?.querySelector("footer textarea"), talk = dialog?.querySelector("[data-chat-talk]");
    const position = talk && talk.scrollHeight - talk.clientHeight - talk.scrollTop > 2 ? talk.scrollTop : null;
    openPins.set(place, {note:place.dataset.note, id, draft:field?.value ?? "", focus:!!field && field === document.activeElement, position});
  }
  $effect(() => {
    if (!viewport || !kept) return;
    // The engine mounts into a detached fragment before inserting the view.
    const frame = requestAnimationFrame(() => {
      const place = viewport?.closest('[data-slot="live-canvas"]');
      const prior = openPins.get(place);
      if (!prior || prior.note !== note || opened || !kept?.[commentPrefix+prior.id]) return;
      openPins.delete(place);
      if (resolved.has(prior.id)) showResolved = true;
      resumed = prior;
      openChat(prior.id);
    });
    return () => cancelAnimationFrame(frame);
  });
  const chatOf = $derived(chat == null ? null : seenComments.find(c => c.id === chat) ?? null);
  $effect(() => { if (chat != null && !chatOf) chat = null; });
  const entry = $derived(chatOf && {
    id: chatOf.id, content:frames.find(f=>f.id===chatOf.frame)?.content, el:chatOf.el, replyCount:repliesOf(chatOf.id).length, answers:answersOf(chatOf.id,"open"), text: chatOf.text, by: chatOf.by, at: chatOf.at,
    number: comments.indexOf(chatOf)+1, resolved: resolved.get(chatOf.id),
    about: chatOf.el ? "on "+on(chatOf.el)+(boxes.get(chatOf.id) === null ? " (not on this page now)" : "")
      : chatOf.frame == null ? "on the desk" : "",
    missing: chatOf.frame != null && !frames.some(f => f.id === chatOf.frame) ? "(its page was removed)" : ""
  });
  // The pin's corner in the canvas's coordinates, after layout. Dragging and fitting the
  // dialog are the thread's, so a second placement needs only describe its own rectangle.
  $effect(() => {
    const id = chat, size = bounds, node = viewport;
    if (!id || !size || !node) { area = null; return; }
    void view; void boxes; void frames; void seenComments;
    let current = true;
    tick().then(() => {
      if (!current) return;
      const pin = [...node.querySelectorAll("[data-comment]")].find(el => el.dataset.comment === id);
      if (!pin) return;
      const corner = pin.getBoundingClientRect(), desk = node.getBoundingClientRect();
      area = {id, origin:pinOrigin(pin), x:corner.left-desk.left, y:corner.top-desk.top, width:size.width, height:size.height};
    });
    return () => { current = false; };
  });
  b.on(channel, async e => {
    const c = chatOf;
    if (!c || c.id !== e.id) {
      if (e.action === "reply" || e.action === "answer") b.emit(channel+".saved", {id:e.id, request:e.request, error:"The thread has closed."});
      return;
    }
    switch (e.action) {
      case "close": chat = null; break;
      case "resolve": await setResolved(c, true); break;
      case "reopen": await setResolved(c, false); break;
      case "delete": await removeComment(c.id); break;
      case "answer": {
        let reason = "";
        if (access !== "write") reason = "Editing access is required to answer.";
        else if (e.message !== "open" && !repliesOf(c.id).some(r => r.id === e.message)) reason = "The message was removed.";
        else {
          const key = answerPrefix+c.id+"."+e.message+"."+e.input;
          const record = e.value === null ? null : {value:e.value, at:Date.now(), by:signed.by ?? ""};
          try { reason = await undoable({[key]:record}); }
          catch (err) { reason = String(err?.message ?? err); }
        }
        b.emit(channel+".saved", {id:c.id, request:e.request, error:reason});
        break;
      }
      case "reply": {
        const at = Date.now(), id = at.toString(36).padStart(9,"0")+crypto.randomUUID().slice(0,6);
        const record = {text:e.text, at, ...signed};
        let message;
        try { message = await undoable({[replyPrefix+c.id+"."+id]:record}); }
        catch (err) { message = String(err?.message ?? err); }
        b.emit(channel+".saved", {id:c.id, request:e.request, error:message});
        break;
      }
    }
  });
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
  // Keep the same corner at the press when a draft becomes a pin. Allow for the
  // 240 px composer and its margin. On a narrow desk use the side with more room.
  function flipped(x) {
    if (!bounds) return false;
    const left = view.x + x * view.zoom, right = bounds.width - left;
    return right < 244 && left > right;
  }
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
    if (e.target.closest("[data-comment]") || touches.size >= 2 || e.button !== 0 ||
        e.target.closest("button, a, select, input, textarea, form, [data-comment-draft], [data-comment-chat]")) return;
    const cover = f ? null : e.target.closest("[data-frame-cover]")?.closest("article")?.dataset.frameId ?? null;
    if (!f && !cover && e.target.closest("article") && !phone) return;
    e.preventDefault(); e.stopPropagation();
    // The press is kept from the page, so the caret would stay where it was: a press on the desk takes
    // the focus, as a press on any other part of the page does, and the keys after it are the desk's.
    if (inField()) viewport.focus({preventScroll:true});
    viewport.setPointerCapture(e.pointerId);
    touches.set(e.pointerId, local(e));
    if (touches.size === 2) {
      moving = null;
      gesture = {pair:[...touches.values()],view:{...view}};
    }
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
      if (commenting && !f) return;
      if (gesture.still && e.pointerType === "touch") return;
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
      else if (click && commenting && !g.f && !uploads.sending.has(draft)) { if (draft?.text.trim()) saveComment(); draft = {...spot(e,g.cover),text:""}; }
      else if (click && g.cover) enterPage(g.cover);
      gesture = null;
    }
  }
  function enterPage(id, fromList=false) {
    const f = frames.find(f=>f.id===id);
    if (!f) return;
    if (!loaded.includes(id)) {
      // An explicit choice may replace a clean thumbnail, even if both are visible.
      const next = loaded.filter(key=>key!==id);
      if (next.length >= capacity) {
        const evict = next.findIndex(key=>!dirty.has(key));
        if (evict<0) { error = "Unload a page with edits to make room."; return; }
        next.splice(evict,1);
      }
      paused = new Set([...paused].filter(key=>key!==id));
      loaded = [...next,id];
    }
    if (phone) {
      setCommenting(false);
      b.emit("canvas.tool",{note,tool:"page"});
      returnView = {...view};
      if (view.zoom < 1 || fromList) changeView({zoom:1,x:-f.x,y:60-f.y});
    }
    use(id);
  }
  function backToDesk() {
    use(null);
    if (returnView) changeView(returnView);
    returnView = null;
  }
  const visible = f => !fitPending && bounds?.width > 0 && bounds.height > 0 && view.x+f.x*view.zoom < bounds.width && view.y+f.y*view.zoom < bounds.height &&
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
  let frameChoice = $state.raw(null);
  function frameAction(action, f, node) {
    const finish = () => {
      dirty.delete(f.id);
      if (action === "remove") {
        viewport.focus({preventScroll:true});
        const seed = JSON.parse(config)["menger.canvas"]?.frames;
        undoable({[framePrefix+f.id]:Array.isArray(seed) && seed.some(item=>item?.id===f.id) ? false : null});
      } else if (action === "unload") paused = new Set([...paused,f.id]);
      else reloads = new Map(reloads).set(f.id,(reloads.get(f.id)??0)+1);
    };
    if (action !== "remove" && !dirty.has(f.id)) { finish(); return; }
    const verb = {remove:"Remove", unload:"Unload", reload:"Reload"}[action];
    frameChoice = {at:positionOf(node), id:f.id, finish, words:verb+" the "+frameLabel(f)+" frame"+(dirty.has(f.id)?" and discard the local edits you typed":"")+"?"};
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
    let doc, pinch;
    // The active same-origin page owns taps and one-finger scrolling. A two-finger
    // gesture belongs to the desk even when both contacts start in that document.
    function pair(e) {
      const rect=node.getBoundingClientRect(), r=viewport.getBoundingClientRect();
      return [...e.touches].map(t=>({x:rect.left-r.left+t.clientX*view.zoom,
        y:rect.top-r.top+t.clientY*view.zoom}));
    }
    function frameTouch(e) {
      if (e.touches.length!==2) { pinch=null; return; }
      if (!phone || active!==id) return;
      e.preventDefault();
      const points=pair(e);
      if (!pinch) pinch={points,view:{...view}};
      else changeView(zoomAt(pinch.view,center(pinch.points),center(points),span(points)/Math.max(1,span(pinch.points))));
    }
    const touchTypes=["touchstart","touchmove","touchend","touchcancel"];
    const id=node.closest("article").dataset.frameId;
    const edited=()=>dirty.add(id);
    function detach() {
      pinch=null;
      for (const type of touchTypes) doc?.removeEventListener(type,frameTouch,true);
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
      for (const type of touchTypes) doc?.addEventListener(type,frameTouch,{passive:false,capture:true});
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
    node.addEventListener("menger:place-component", offerPlacement);
    node.addEventListener("menger:comment-at", offerComment);
    return {destroy() { node.removeEventListener("wheel",wheel); node.removeEventListener("markerwheel",markerWheel); node.removeEventListener("markerpinch",markerPinch); node.removeEventListener("menger:place-component",offerPlacement); node.removeEventListener("menger:comment-at",offerComment); }};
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
  .canvas:focus, .canvas:global([data-sheet~=focus]) { outline:none; }
  .glass { position:relative; }
  article[data-active] { outline:2px solid var(--focus); }
  .cover { position:absolute; inset:0; cursor:pointer; touch-action:none; }
  .cover span { display:none; position:absolute; top:8px; right:8px; padding:3px 7px; font:13px var(--mono); color:var(--ink); background:var(--card); border:1px solid var(--line); border-radius:var(--radius-sm); }
  .cover:hover span, .cover:global([data-sheet~=hover]) span { display:block; }
  .canvas[data-commenting], .canvas[data-commenting] .cover { cursor:crosshair; }
  .canvas[data-commenting] .cover:hover span, .canvas[data-commenting] .cover:global([data-sheet~=hover]) span { display:none; }
  /* The bar stands above the marker's layer (2 in the note's page), so Comment is pressed with the marker on. */
  form { position:absolute; z-index:3; top:10px; left:10px; max-width:calc(100% - 20px); padding:6px 9px; border:1px solid var(--line); border-radius:var(--radius); background:var(--card); }
  form span { font-weight:var(--weight-strong); white-space:nowrap; } label { min-width:0; }
  input { width:10em; min-width:0; }
  button, a, select, input { color:var(--ink); font:inherit; background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); padding:3px 6px; }
  button, a, select { cursor:pointer; text-decoration:none; white-space:nowrap; }
  button[aria-pressed=true], button:global([data-sheet~=checked]) { border-color:var(--ink); }
  output { color:var(--muted); font:12px var(--mono); }
  p { position:absolute; top:48px; left:10px; background:var(--card); color:var(--warn); }
  /* The desk's ink. Its drawings and the pins are children of the desk's one stack, each at its step. */
  .inks { display:contents; }
  .ink { position:absolute; left:0; top:0; width:1px; height:1px; overflow:visible; pointer-events:none; }
  polyline { fill:none; stroke-linecap:round; stroke-linejoin:round; }
  .pin { position:absolute; display:flex; align-items:flex-start; gap:6px; width:max-content; max-width:240px; padding:5px 7px; transform-origin:0 0; font:13px/1.35 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--ink); border-radius:var(--radius-sm); cursor:default; }
  .pin b { flex:none; min-width:1.5em; padding:0 3px; text-align:center; font:12px/1.5 var(--mono); color:var(--bg); background:var(--ink); border-radius:var(--radius-sm); }
  .pin .words { min-width:0; overflow-wrap:anywhere; }
  .pin[data-comment-draft] { box-sizing:border-box; width:240px; }
  .pin .said { white-space:pre-wrap; }
  /* A closed pin: one size, whatever it holds. */
  .pin.closed { box-sizing:border-box; align-items:center; width:176px; max-width:none; height:28px; padding:0 6px; overflow:hidden; cursor:pointer; user-select:none; }
  .pin.closed .said { flex:1; min-width:0; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .pin.closed .count { flex:none; min-width:1.4em; padding:0 4px; text-align:center; font:11px/1.6 var(--mono); color:var(--muted); border:1px solid var(--line); border-radius:999px; }
  @media (any-pointer: coarse) {
    .pin.closed { overflow:visible; }
    .pin.closed::after { content:""; position:absolute; inset:-9px 0; }
  }
  .pin.closed {touch-action:none;padding:0;overflow:visible;border:0;background:transparent;}
  .pin.closed .chip {display:flex;align-items:center;gap:6px;width:100%;height:100%;box-sizing:border-box;padding:0 6px;background:var(--card);border:1px solid var(--ink);border-radius:inherit;transform-origin:0 0;transition:transform 140ms ease-out;}
  .pin.closed[data-flipped] .chip {transform-origin:100% 0;}
  .pin.closed[data-resolved] .chip {border-style:dashed;border-color:var(--muted);}
  @media (hover:hover) {.pin.closed:hover .chip {transform:scale(1.04);}}
  @media (prefers-reduced-motion:reduce) {.pin.closed .chip {transition:none;}}
  .pin.closed[data-open] { outline:2px solid var(--accent); outline-offset:1px; }
  .pin.closed:focus-visible, .pin.closed:global([data-sheet~=focus]) { outline:2px solid var(--accent); outline-offset:1px; }
  form kbd { margin-left:3px; font:11px var(--mono); color:var(--muted); }
  .pin[hidden] {display:none;}
  .pin[data-resolved] { border-style:dashed; border-color:var(--muted); color:var(--muted); }
  .pin[data-resolved] b { background:var(--muted); }
  .target[data-resolved] { border-color:var(--muted); }
  polyline[data-resolved] { opacity:.3; }
  .target { position:absolute; box-sizing:border-box; pointer-events:none; border:2px dashed var(--ink); border-radius:var(--radius-sm); }
  @media (max-width:760px) {
    .canvas { user-select:none; -webkit-user-select:none; overscroll-behavior:contain; }
    .canvas :is(input,textarea) { user-select:text; -webkit-user-select:text; font-size:16px; }
    form, .phone-draft { box-sizing:border-box; top:8px; left:8px; max-width:calc(100% - 16px);
      gap:4px; padding:4px; flex-wrap:wrap; }
    form :is(button,select,a,input), .phone-draft :is(button,textarea) { box-sizing:border-box; min-width:44px; min-height:44px; }
    form label span, form kbd, .cover span { display:none; }
    form label input { width:8em; }
    form output { padding:0 6px; }
    .page-controls { flex-basis:100%; display:flex; align-items:center; gap:4px; flex-wrap:wrap; }
    .page-controls a { display:grid; place-items:center; }
    /* The page animates role=button transforms. The pin must counter-scale in
       the same paint as the world, including the first fit and every pinch. */
    .pin.closed { height:44px; transition-property:color,background-color,border-color,box-shadow,opacity; }
    .pin.closed::after { content:none; }
    .phone-draft { position:absolute; z-index:4; right:8px; display:flex; background:var(--card);
      border:1px solid var(--line); border-radius:var(--radius); }
    .waiting { display:grid; place-items:center; color:var(--muted); }
    .waiting small { font:12px var(--mono); white-space:nowrap; }
    .page-list { width:6.3em; }

  }
</style>
{#snippet pin(c, lost)}
  {@const at = place(c, lost)}
  {@const r = resolved.get(c.id)}
  {@const said = repliesOf(c.id)}
  {#if marksVisible && at.box}<div class="target" data-comment-target={c.id} data-resolved={r ? "" : undefined} style:left={at.box[0]+'px'} style:top={at.box[1]+'px'} style:width={at.box[2]+'px'} style:height={at.box[3]+'px'} style:z-index={layers.z.get(c.id)}></div>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="pin closed" role="button" tabindex="0" aria-expanded={chat===c.id} aria-keyshortcuts="Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown" aria-label={"Pinned comment "+(comments.indexOf(c)+1)+": "+c.text.slice(0,80)} title={c.text.slice(0,300)}
    hidden={!marksVisible && chat!==c.id} data-comment={c.id} data-open={chat===c.id ? "" : undefined} data-resolved={r ? "" : undefined} data-lost={lost ? "" : undefined} data-gone={at.gone ? "" : undefined} data-flipped={at.flip ? "" : undefined}
    style:left={at.x+'px'} style:top={at.y+'px'} style:z-index={layers.z.get(c.id)} style:transform={'scale('+1/view.zoom+')'+(at.flip ? ' translateX(-100%)' : '')}
    use:movePin={c} style:translate={pinOffset?.id===c.id ? pinOffset.x+"px "+pinOffset.y+"px" : undefined}
    onclick={()=>openChat(c.id)} onkeydown={e=>{ if (e.key === "Enter" || e.key === " ") { e.preventDefault(); openChat(c.id); } }}>
    <span class="chip"><b>{comments.indexOf(c)+1}</b><span class="said" data-comment-words>{c.text}</span>{#if said.length}<span class="count" data-reply-count title={said.length+(said.length === 1 ? " response" : " responses")}>{said.length}</span>{/if}</span>
  </div>
{/snippet}
{#snippet frameControls(f)}
  <select aria-label="Frame size" value={sizes.findIndex(([w,h])=>w===f.w && h===f.h)} onchange={e=>preset(f,e.currentTarget.value)}>
    {#if !sizes.some(([w,h])=>w===f.w && h===f.h)}<option value="-1">{f.w}×{f.h}</option>{/if}
    {#each sizes as size,i}<option value={i}>{size.join("×")}</option>{/each}
  </select>
  <button title="Reload page" aria-label="Reload page" type="button" onclick={e=>frameAction("reload",f,e.currentTarget)}>↻</button>
  {#if loaded.includes(f.id)}<button title="Unload page" aria-label="Unload page" type="button" onclick={e=>frameAction("unload",f,e.currentTarget)}>−</button>{/if}
  {#if f.route}<a href={"/app/"+f.route} target="_blank" rel="noopener" aria-label="Open in tab" title="Open in tab">↗</a>{/if}
  <button title="Remove frame" aria-label="Remove frame" type="button" onclick={e=>frameAction("remove",f,e.currentTarget)}>×</button>
{/snippet}
{#snippet composer()}
  {@const f = draft.box ? frames.find(f=>f.id===draft.frame) : null}
  {@const ring = f ? outlined(f,Math.max(0,draft.box[0]),Math.max(0,draft.box[1]),Math.min(f.w,draft.box[0]+draft.box[2]),Math.min(f.h,draft.box[1]+draft.box[3])) : null}
  {#if ring}<div class="target" data-comment-target="draft" style:left={ring[0]+'px'} style:top={ring[1]+'px'} style:width={ring[2]+'px'} style:height={ring[3]+'px'} style:z-index={layers.top}></div>{/if}
  {@const left = flipped((frames.find(f=>f.id===draft.frame)?.x ?? 0)+draft.x)}
  <div class="pin" data-comment-draft data-flipped={left ? "" : undefined} style:left={draft.x+'px'} style:top={draft.y+'px'} style:z-index={layers.top} style:transform={'scale('+1/view.zoom+')'+(left ? ' translateX(-100%)' : '')}>
    <CommentComposer value={draft.text} edit={editDraft} send={saveComment} choose={addFiles}
      sending={uploads.sending.get(draft)} issue={uploads.errors.get(draft)} about={draft.el ? on(draft.el) : ""}/>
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
        <header onpointerdown={e=>start(e,phone ? null : f)} data-frame-handle>
          <strong>{frameLabel(f)}</strong>
          {#if !phone}{@render frameControls(f)}{/if}
        </header>
        {#if frameChoice?.id === f.id}
          <ConfirmContent at={frameChoice.at} words={frameChoice.words} cancel={()=>frameChoice=null} accept={()=>{frameChoice.finish(); frameChoice=null;}}/>
        {/if}
        <div class="glass" style:height={f.h+'px'}>
          {#if loaded.includes(f.id)}{#key reloads.get(f.id) ?? 0}{#if f.content}<CanvasContent content={f.content} {note}/>{:else}<iframe use:frameWheel title={f.route} src={"/app/"+f.route}></iframe>{/if}{/key}
            {#if active!==f.id}<div class="cover" data-frame-cover title={commenting ? "Click to comment here" : "Click to use this page"}><span>{phone ? "Tap to use" : "Click to use"}</span></div>{/if}
          {:else if phone}<div class="cover waiting" data-frame-cover data-frame-waiting><small style:transform={'scale('+1/view.zoom+')'}>Tap to load</small></div>
          {:else if paused.has(f.id)}<button onclick={()=>{const next=new Set(paused);next.delete(f.id);paused=next;}}>Load page</button>
          {:else}<span data-frame-waiting>Waiting to load</span>{/if}
          {#each seenComments.filter(c=>c.frame===f.id) as c (c.id)}{@render pin(c, false)}{/each}
          {#if !phone && draft?.frame===f.id}{@render composer()}{/if}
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
    {#if !phone && draft && draft.frame==null}{@render composer()}{/if}
  </div>
  {#if phone && draft}
    <div class="phone-draft" data-comment-draft>
      <CommentComposer value={draft.text} edit={editDraft} send={saveComment} choose={addFiles}
        sending={uploads.sending.get(draft)} issue={uploads.errors.get(draft)} cancel={()=>draft=null}/>
    </div>
  {/if}
  {#if opened}
    <Thread resume={JSON.stringify(resumed)} {channel} {note} {reader} {access} entry={JSON.stringify(entry)} replies={JSON.stringify(repliesOf(chat).slice(-200).map(r => ({...r, answers:answersOf(chat,r.id)})))}
      area={JSON.stringify(area)}/>
  {/if}
  <form onsubmit={add} data-page-controls={active ? "" : undefined}>
    {#if phone && active && frames.some(f=>f.id===active)}
      <button type="button" onclick={backToDesk}>Back to desk</button>
      <button type="button" aria-expanded={pageTools} onclick={()=>pageTools=!pageTools}>Page tools</button>
      {#if pageTools}<div class="page-controls">{@render frameControls(frames.find(f=>f.id===active))}</div>{/if}
    {:else}
    {#if phone && !adding && frames.length}
      <select class="page-list" aria-label="Go to page" onchange={e=>enterPage(e.currentTarget.value,true)}>
        <option value="">Pages ({frames.length})</option>
        {#each frames as f,i}<option value={f.id}>{i+1} · {frameLabel(f)}</option>{/each}
      </select>
    {/if}
    {#if phone}<button type="button" aria-expanded={adding} onclick={()=>adding=!adding}>{adding ? "Cancel" : "Add page"}</button>{/if}
    {#if !phone || adding}<select aria-label="Canvas item type" bind:value={itemKind} onchange={()=>{route="";error="";}}>
      <option value="page">App page</option>{#if embedAvailable}<option value="iframe-browser">Iframe browser</option>{/if}{#if browserAvailable}<option value="browser">Wasm browser</option>{/if}<option value="component">Component</option><option value="html">HTML element</option>
    </select>
    {#if itemKind==="html"}<textarea aria-label="Element HTML" bind:value={route} rows="2"></textarea>
    {:else if itemKind==="iframe-browser"}<label><span>Website</span><input aria-label="Website address" bind:value={route} placeholder="https://example.org" inputmode="url" /></label>
    {:else if itemKind!=="browser"}<label><span>{itemKind==="page" ? "Live pages" : "Component"}</span><input aria-label={itemKind==="page" ? "App route" : "Component name or name@version"} bind:value={route} placeholder={itemKind==="page" ? "#/queue" : "m-details"} /></label>{/if}
    <button type="submit">{phone ? "Add" : itemKind==="page" ? "Add page" : "Add element"}</button>{/if}
    <button type="button" aria-pressed={commenting} title="Comment (C): click a place on a page or on the desk, type, enter. Escape leaves." onclick={()=>setCommenting(!commenting)}>Comment <kbd>C</kbd></button>
    {#if resolvedCount}<button type="button" data-resolved-count aria-pressed={showResolved} title="Show the resolved marks and comments, or hide them" onclick={()=>showResolved=!showResolved}>{resolvedCount} resolved</button>{/if}
    <output>{Math.round(view.zoom*100)}%</output>
    {/if}
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
</div>

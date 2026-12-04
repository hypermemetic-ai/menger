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
     Written through `ui.author`: the styles stand before the markup so that a save in the middle
     of writing does not compile and nothing half-written is drawn. -->
<script module>
  export const uses = ["notes.props", "notes.slot", "notes.watch"];
  const sizes = [[390,844], [768,1024], [1280,800]];
  const validRoute = route => typeof route === "string" && /^#\/[^\s#]*$/.test(route);
  const clamp = z => Math.min(4, Math.max(.125, z));
  const framePrefix = "menger.canvas.frame.";
  const commentPrefix = "menger.comment.";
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
  // A comment is words pinned to a place: on a page (`frame` its id, x and y in the page's own
  // pixels) or on the desk (x and y in the desk's). Oldest first; the number shown is its place.
  function readComments(props) {
    const out = [];
    for (const [key,c] of Object.entries(props ?? {})) {
      if (!key.startsWith(commentPrefix) || !c || typeof c.text !== "string" || !c.text.trim() ||
          ![c.x,c.y].every(Number.isFinite)) continue;
      out.push({id:key.slice(commentPrefix.length),x:c.x,y:c.y,frame:typeof c.frame === "string" ? c.frame : null,
        text:c.text.slice(0,1000),at:Number.isFinite(c.at) ? c.at : 0});
    }
    return out.sort((a,b)=>a.at-b.at || a.id.localeCompare(b.id)).slice(0,200);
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
  import { bus, live } from "plexus-ui/host";
  // `seats`: how many pages this reader may have loaded at once. The note's page says it (it reads
  // members.mine; this component calls only what an editor holds on `*`, so it can be authored).
  let { note, config, seats = "3" } = $props();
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
  const comments = $derived(readComments(slot.rows.find(r => r.id === note)?.props));
  let commenting = $state(false), draft = $state(null);
  const articleOf = id => [...(viewport?.querySelectorAll("article") ?? [])].find(a => a.dataset.frameId === id);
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
    e.preventDefault();
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? bounds.height : 1;
    changeView(e.ctrlKey || e.metaKey ? zoomAt(view,p,p,2**(-e.deltaY*unit/240)) :
      {...view,x:view.x-e.deltaX*unit,y:view.y-e.deltaY*unit});
  }
  // Comments. Where a press landed: on a page, in that page's own pixels; else on the desk.
  function toggleComment() { commenting = !commenting; draft = null; if (commenting) use(null); }
  function spot(e, frame) {
    const glass = frame ? articleOf(frame)?.querySelector(".glass")?.getBoundingClientRect() : null;
    if (glass) return {frame, x:Math.round((e.clientX-glass.left)/view.zoom), y:Math.round((e.clientY-glass.top)/view.zoom)};
    const p = local(e);
    return {frame:null, x:Math.round((p.x-view.x)/view.zoom), y:Math.round((p.y-view.y)/view.zoom)};
  }
  async function saveComment() {
    const kept = draft, text = kept?.text.trim();
    draft = null;
    if (!text) return;
    const id = crypto.randomUUID().slice(0,13);
    const r = await b.call("notes.props",{id:note,patch:{[commentPrefix+id]:{text:text.slice(0,1000),x:kept.x,y:kept.y,frame:kept.frame,at:Date.now()}}});
    error = refusal(r);
    if (error && !draft) draft = kept;
  }
  async function removeComment(id) {
    error = refusal(await b.call("notes.props",{id:note,patch:{[commentPrefix+id]:null}}));
  }
  function draftKey(e) {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); saveComment(); }
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); draft = null; }
  }
  const focusNow = node => { node.focus({preventScroll:true}); };
  const touches = new Map();
  const center = ([a,b]) => ({x:(a.x+b.x)/2,y:(a.y+b.y)/2});
  const span = ([a,b]) => Math.hypot(a.x-b.x,a.y-b.y);
  function start(e, f) {
    if (e.button !== 0 || e.target.closest("button, a, select, input, textarea, form, [data-comment], [data-comment-draft]")) return;
    const cover = f ? null : e.target.closest("[data-frame-cover]")?.closest("article")?.dataset.frameId ?? null;
    if (!f && !cover && e.target.closest("article")) return;
    e.preventDefault(); e.stopPropagation();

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
  function frameWheel(node) {
    let doc;
    const id=node.closest("article").dataset.frameId;
    const edited=()=>dirty.add(id);
    function detach() { doc?.removeEventListener("wheel",zoomFrame,true); doc?.removeEventListener("input",edited,true); }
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
  .canvas { position: relative; height: 100%; overflow: hidden; touch-action: none; background: var(--hover); background-image: radial-gradient(var(--line) 1px, transparent 1px); background-size: 16px 16px; color:var(--ink); }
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
  form { position:absolute; top:10px; left:10px; max-width:calc(100% - 20px); padding:6px 9px; border:1px solid var(--line); border-radius:var(--radius); background:var(--card); }
  form span { font-weight:var(--weight-strong); white-space:nowrap; } label { min-width:0; }
  input { width:10em; min-width:0; }
  button, a, select, input { color:var(--ink); font:inherit; background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); padding:3px 6px; }
  button, a, select { cursor:pointer; text-decoration:none; white-space:nowrap; }
  button[aria-pressed=true] { border-color:var(--ink); }
  output { color:var(--muted); font:12px var(--mono); }
  p { position:absolute; top:48px; left:10px; background:var(--card); color:var(--warn); }
  .pin { position:absolute; z-index:1; display:flex; align-items:flex-start; gap:6px; width:max-content; max-width:240px; padding:5px 7px; transform-origin:0 0; font:13px/1.35 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--ink); border-radius:var(--radius-sm); cursor:default; }
  .pin b { flex:none; min-width:1.5em; padding:0 3px; text-align:center; font:12px/1.5 var(--mono); color:var(--bg); background:var(--ink); border-radius:var(--radius-sm); }
  .pin .words { white-space:pre-wrap; overflow-wrap:anywhere; }
  .pin button { flex:none; padding:0 4px; border:0; background:none; color:var(--muted); }
  .pin textarea { width:210px; font:inherit; color:var(--ink); background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); padding:3px 5px; resize:vertical; }
</style>
{#snippet pin(c, lost)}
  <div class="pin" data-comment={c.id} style:left={c.x+'px'} style:top={c.y+'px'} style:transform={'scale('+1/view.zoom+')'}>
    <b>{comments.indexOf(c)+1}</b><span class="words">{c.text}{lost ? " (its page was removed)" : ""}</span>
    <button type="button" title="Delete comment" aria-label="Delete comment" onclick={()=>removeComment(c.id)}>×</button>
  </div>
{/snippet}
{#snippet composer()}
  <div class="pin" data-comment-draft style:left={draft.x+'px'} style:top={draft.y+'px'} style:transform={'scale('+1/view.zoom+')'}>
    <textarea rows="2" aria-label="Comment" placeholder="Comment, then enter" bind:value={draft.text} onkeydown={draftKey} use:focusNow></textarea>
  </div>
{/snippet}
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="canvas" data-canvas-view data-commenting={commenting ? "" : undefined} tabindex="-1" bind:this={viewport} bind:contentRect={bounds} use:wheels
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
          {#each comments.filter(c=>c.frame===f.id) as c (c.id)}{@render pin(c, false)}{/each}
          {#if draft?.frame===f.id}{@render composer()}{/if}
        </div>
      </article>
    {/each}
    {#each comments.filter(c=>!frames.some(f=>f.id===c.frame)) as c (c.id)}{@render pin(c, c.frame!=null)}{/each}
    {#if draft && draft.frame==null}{@render composer()}{/if}
  </div>
  <form onsubmit={add}>
    <label><span>Live pages</span><input aria-label="App route" bind:value={route} placeholder="#/queue" /></label>
    <button type="submit">Add page</button>
    <button type="button" aria-pressed={commenting} title="Comment: click a place on a page or on the desk, type, enter" onclick={toggleComment}>Comment</button>
    <output>{Math.round(view.zoom*100)}%</output>
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
</div>

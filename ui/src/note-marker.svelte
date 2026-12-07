<!-- APP-122: one pointer path across the note and canvas. Simplify it once,
     then project that same path and its capture-time clip into each touched
     surface. The live viewport clips each copy again as its surface moves.
     Layers (owner, 2026-12-04: "we should be building layers. if a commend comes after a mark it
     should be on top"): the part of a stroke on the desk is drawn by live-canvas, in the desk's own
     stack with its comments, in the order they were made. This component takes the pointer, writes
     the stroke, says it to the canvas as the pen lifts (`canvas.ink`), and draws the part over the
     note's text and the stroke being drawn. A stroke's id begins with the time it was made.
     Resolved (owner, 2026-12-04: "make it so comments and marks can be \"resolved\""): Resolve, beside
     Erase, and a press on a mark writes `menger.resolved.<its id>`: the mark is kept and not drawn.
     live-canvas counts the resolved and says when they are shown (`canvas.resolved`); shown, they
     are faint, and a press with Resolve opens one again. Erase and Undo take a mark's key with it.
     Undo and redo (APP-124; owner: "give me ctrl z to undo comment and marks. also ctrl shift z to
     redo."): the history is live-canvas's, one for marks and comments. Each mark drawn, erased,
     resolved or opened here is said to it once the note has it (`canvas.act`: the patch that takes
     it back and the patch that puts it back). Undo here asks it (`canvas.undo`), as Ctrl+Z does.
     A press on the layer takes the caret out of the note's text, as a press on any other part of
     the page does, so the keys after a mark are the canvas's.
     One tool is open at a time and Escape leaves it (owner: "esc should exit an open tool"). -->
<script module>
  export const uses = ["notes.props"];
  const UNIT = 256; // SVG user units, also the unit of the original stroke format.
  const colors = {accent:"Blue", warn:"Red", live:"Green"};
  const sides = ["note","canvas"];
  const prefix = "menger.ink.";
  const resolvedPrefix = "menger.resolved.";
  const resolvedKey = key => resolvedPrefix+key.slice(prefix.length);
  const pointList = pts => pts.map(p => p.join(",")).join(" ");
  // A stroke's id: `t`, the time in base 36 (nine places), then ten random hex. One written
  // before layers has no time and lies under the rest.
  const inkId = () => "t"+Date.now().toString(36).padStart(9,"0")+crypto.randomUUID().replaceAll("-","").slice(0,10);
  const inkTime = key => { const id=key.slice(prefix.length); return /^t[0-9a-z]{9}/.test(id) ? parseInt(id.slice(1,10),36) : 0; };
  function distance(p,a,b) {
    const dx=b[0]-a[0], dy=b[1]-a[1];
    const t=Math.max(0,Math.min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/(dx*dx+dy*dy || 1)));
    return Math.hypot(p[0]-a[0]-dx*t,p[1]-a[1]-dy*t);
  }
  function simplify(pts) {
    if (pts.length < 3) return pts;
    const keep = new Set([0,pts.length-1]), spans=[[0,pts.length-1]];
    while (spans.length) {
      const [a,b]=spans.pop();
      let far=1, split=0;
      for (let i=a+1;i<b;i++) {
        const d=distance(pts[i],pts[a],pts[b]);
        if (d>far) { far=d; split=i; }
      }
      if (split) { keep.add(split); spans.push([a,split],[split,b]); }
    }
    return pts.filter((_,i)=>keep.has(i));
  }
  const inside = ([x,y],b) => x>=b.x && x<=b.x+b.w && y>=b.y && y<=b.y+b.h;
  // Intersect a segment with both axis intervals. A fast sweep may have no sample inside.
  function crosses(a,b,r) {
    let lo=0, hi=1;
    for (const [axis,min,max] of [[0,r.x,r.x+r.w],[1,r.y,r.y+r.h]]) {
      const d=b[axis]-a[axis];
      if (!d) { if (a[axis]<min || a[axis]>max) return false; continue; }
      const p=(min-a[axis])/d,q=(max-a[axis])/d;
      lo=Math.max(lo,Math.min(p,q)); hi=Math.min(hi,Math.max(p,q));
    }
    return lo<=hi;
  }
  function project(p,s) { return [Math.round((p[0]-s.ox)*UNIT/s.z),Math.round((p[1]-s.oy)*UNIT/s.z)]; }
  // Retain contiguous runs of segments meeting the clip, including the
  // endpoint outside each edge. Both sides therefore use the same tangent.
  function portions(points,box) {
    const runs=[];
    let run=null;
    for(let i=1;i<points.length;i++) {
      if (!crosses(points[i-1],points[i],box)) { run=null; continue; }
      if (!run) { run=[points[i-1]]; runs.push(run); }
      run.push(points[i]);
    }
    if (runs.length>1) {
      const first=runs[0][0], last=runs.at(-1).at(-1);
      if(first[0]===last[0] && first[1]===last[1]) runs.at(-1).push(...runs.shift().slice(1));
    }
    return runs;
  }
  // Signed variable-length integers. Origins and clip edges use 1/64 of a
  // capture pixel; successive pointer samples are whole screen-pixel deltas.
  function pack(numbers) {
    const bytes=[];
    for(let n of numbers) {
      n=n<0 ? -2*n-1 : 2*n;
      while(n>=128) { bytes.push(n%128+128); n=Math.floor(n/128); }
      bytes.push(n);
    }
    let binary="";
    for(let i=0;i<bytes.length;i+=8192) binary+=String.fromCharCode(...bytes.slice(i,i+8192));
    return btoa(binary);
  }
  function unpack(data) {
    const out=[];
    let n=0, mul=1;
    for(const ch of atob(data)) {
      const b=ch.charCodeAt(0);
      n+=(b%128)*mul;
      if (!Number.isSafeInteger(n) || mul>2**49) throw Error();
      if (b<128) { out.push(n%2 ? -(n+1)/2 : n/2); n=0;mul=1; }
      else mul*=128;
    }
    if (mul!==1) throw Error();
    return out;
  }
  function capture(runs,s) {
    const data=[s.x-s.ox,s.y-s.oy,s.w,s.h].map(v=>Math.round(v*64));
    for (const points of runs) {
      const [x,y]=points[0];
      data.push(points.length,Math.round((x-s.ox)*64),Math.round((y-s.oy)*64));
      for(let i=1;i<points.length;i++) data.push(points[i][0]-points[i-1][0],points[i][1]-points[i-1][1]);
    }
    return pack(data);
  }
  function decode(data,z,width) {
    if (typeof data!=="string" || !Number.isFinite(z) || z<.125 || z>4) return [];
    const numbers=unpack(data), scale=UNIT/z, parts=[];
    const clip=numbers.slice(0,4).map(n=>n*scale/64);
    let i=4;
    while(i<numbers.length) {
      const count=numbers[i++];
      if (count<2 || count>(numbers.length-i)/2) return [];
      let x=numbers[i++]/64, y=numbers[i++]/64;
      const p=[[x*scale,y*scale]];
      for(let j=1;j<count;j++) { x+=numbers[i++]; y+=numbers[i++]; p.push([x*scale,y*scale]); }
      parts.push({p,clip,w:width*scale});
    }
    return parts;
  }
  function strokeOf(v) {
    if (!Array.isArray(v)) {
      if (!v || !Object.hasOwn(colors,v.color)) return null;
      return {...v,note:valid(v.note)?[v.note]:[],canvas:valid(v.canvas)?[v.canvas]:[]};
    }
    const [pen,anchor,n,c,z=1]=v;
    if (!Number.isInteger(pen) || pen<0 || pen>=6) return null;
    const width=pen>=3 ? 7 : 3;
    try { return {color:Object.keys(colors)[pen%3],anchor,note:decode(n,1,width),canvas:decode(c,z,width)}; }
    catch { return null; }
  }
  function valid(part) {
    return part && Array.isArray(part.p) && part.p.length>0 &&
      part.p.every(p=>Array.isArray(p) && p.length===2 && p.every(Number.isSafeInteger)) &&
      Array.isArray(part.clip) && part.clip.length===4 && part.clip.every(Number.isSafeInteger) && Number.isSafeInteger(part.w);
  }
</script>
<script>
  import ConfirmContent from "./confirm-content.svelte";

  import {bus} from "plexus-ui/host";
  // `reader` (APP-131): the reader's name, handed down by the note's page; a mark resolved here carries it as `by`.
  let {note,props,reader=""}=$props();
  const b=bus();
  const stored=$derived(JSON.parse(props));
  let sending=$state.raw({});
  // Oldest first, so the newest is drawn last and is the first the eraser meets.
  const ink=$derived(Object.entries({...sending,...stored}).filter(([key])=>key.startsWith(prefix))
    .map(([key,value])=>[key,strokeOf(value)]).filter(([,v])=>v)
    .sort(([a],[b])=>inkTime(a)-inkTime(b) || (a<b ? -1 : a>b ? 1 : 0)));
  // A resolved mark is kept and not drawn, nor met by the eraser, until live-canvas says they are shown.
  const isResolved=key=>{ const v=stored[resolvedKey(key)]; return v!=null && v!==false; };
  let showResolved=$state(false), resolver=$state(false);
  b.on("canvas.resolved",e=>{ if(e.note===note) showResolved=!!e.show; });
  b.emit("canvas.resolved.ask",{note});
  const seen=$derived(showResolved ? ink : ink.filter(([key])=>!isResolved(key)));
  // What this reader did here is in live-canvas's history; it says how much there is to take back.
  let canUndo=$state(false);
  b.on("canvas.history",e=>{ if(e.note===note) canUndo=e.undo>0; });
  b.emit("canvas.history.ask",{note});
  const did=(undo,redo)=>b.emit("canvas.act",{note,undo,redo});
  $effect(()=>{
    const left=Object.entries(sending).filter(([key])=>!Object.hasOwn(stored,key));
    if (left.length!==Object.keys(sending).length) sending=Object.fromEntries(left);
  });
  let active=$state(false), eraser=$state(false), color=$state("warn"), width=$state(3);
  let layer=$state(null), geometry=$state(null), pending=$state([]), error=$state("");
  let pointer=null, captured, editor, column, desk, navigating=false;
  let glyphLocations=new Map();
  function toggle() { active=!active; eraser=false; resolver=false; pending=[]; pointer=null; if (active) b.emit("canvas.tool",{note,tool:"marker"}); }
  b.keys({m:{to:toggle,label:"Toggle note marker"}});
  b.on("canvas.tool",e=>{ if (e.note===note && e.tool!=="marker" && active) toggle(); });
  $effect(()=>{ if (active) return b.keys({escape:{to:()=>{ if (active) toggle(); },in_inputs:true,only:true,label:"Leave the marker"}}); });
  function measure() {
    if (!layer) return;
    const page=layer.closest("[data-two]"), col=page?.querySelector('[data-col="note"]'),
      canvas=page?.querySelector("[data-canvas-view]"), world=canvas?.querySelector("[data-canvas-world]");
    if (!col || !world) return;
    column=col; desk=canvas;
    editor=col.querySelector(".cm-editor")?.parentElement?.inkText;
    const origin=layer.getBoundingClientRect();
    const bounds = el => {
      const r=el.getBoundingClientRect();
      return {x:r.x-origin.x,y:r.y-origin.y,w:r.width,h:r.height};
    };
    const n=bounds(col), c=bounds(canvas), w=bounds(world);
    glyphLocations.clear();
    const form=canvas.querySelector("form");
    geometry={note:{...n,ox:n.x-col.scrollLeft,oy:n.y-col.scrollTop,z:1},
      canvas:{...c,ox:w.x,oy:w.y,z:new DOMMatrix(getComputedStyle(world).transform).a},
      bar:form ? bounds(form) : null};
  }
  // The tools float over the desk (owner, 2026-12-03: "the marker is in the top section. that doesn't
  // really make sense; it belongs as a canvas tool floating above the canvas inside a tool bar"):
  // beside the Live pages bar where there is room, under it where there is not.
  let toolsW=$state(0);
  const dock=$derived.by(()=>{
    const c=geometry?.canvas, bar=geometry?.bar;
    if (!c) return {right:"10px",top:"10px"};
    if (bar && bar.x+bar.w+8+toolsW<=c.x+c.w-10) return {left:(bar.x+bar.w+8)+"px",top:bar.y+"px"};
    return {left:(c.x+10)+"px",top:(bar ? bar.y+bar.h+6 : c.y+10)+"px"};
  });
  function projection(side,stroke) {
    const surface=geometry[side];
    if (side!=="note" || !stroke.anchor) return surface;
    if (!glyphLocations.has(stroke.anchor)) glyphLocations.set(stroke.anchor,editor?.at(stroke.anchor));
    const point=glyphLocations.get(stroke.anchor);
    if (!point) return null;
    const r=layer.getBoundingClientRect();
    return {...surface,ox:point.x-r.x,oy:point.y-r.y};
  }
  b.on("note.text.layout", e=>{ if(e.note===note) measure(); });
  b.on("canvas.view",e=>{if(e.note===note) measure();});
  $effect(()=>{
    if (!layer) return;
    // The engine mounts a bound component off-document, then attaches it.
    // ResizeObserver first runs after layout, when the real column is reachable.
    let col;
    const observer=new ResizeObserver(()=>{
      if (!col) {
        col=layer?.closest("[data-two]")?.querySelector('[data-col="note"]');
        if (col) { observer.observe(col); col.addEventListener("scroll",measure,{passive:true}); }
      }
      measure();
    });
    observer.observe(layer);
    return ()=>{ observer.disconnect(); col?.removeEventListener("scroll",measure); };
  });
  const pos=e=>{
    const r=layer.getBoundingClientRect();
    return [e.clientX-r.left,e.clientY-r.top];
  };
  async function patch(key,value,more) {
    error="";
    let r;
    try { r=await b.call("notes.props",{id:note,patch:{[key]:value,...more}}); }
    catch (e) { error=e.message || "Could not save drawing."; return false; }
    const refusal=r.events.find(e=>["refused","error"].includes(e.type));
    if (r.ok && !refusal) return true;
    const message=refusal?.message ?? r.message ?? "Could not save drawing.";
    error=/65536|64\s*ki?b|too.large|held to/i.test(message) ? "This note’s drawings are full." : message;
  }
  // A mark that goes takes what said it was resolved.
  async function drop(key) {
    const was={[key]:stored[key]}, gone={[key]:null};
    if (isResolved(key)) { was[resolvedKey(key)]=stored[resolvedKey(key)]; gone[resolvedKey(key)]=null; }
    if (await patch(key,null,gone) && was[key]!=null) did(was,gone);
  }
  // The newest mark drawn under a point.
  function hit(p) {
    for (const [key,stroke] of [...seen].reverse()) for (const side of sides) {
      const s=projection(side,stroke);
      if (!s || !inside(p,s)) continue;
      for (const part of stroke[side]) {
      const q=project(p,s), [x,y,w,h]=part.clip;
      if (!inside(q,{x,y,w,h})) continue;
      if (part.p.some((v,i)=>distance(q,v,part.p[i-1]??v)<=part.w/2+5*UNIT/s.z)) return key;
      }
    }
    return null;
  }
  let erasing = $state.raw(null);
  async function resolve(p) {
    const key=hit(p); if (!key) return;
    const at=resolvedKey(key), was=stored[at] ?? null, now=isResolved(key) ? null : {at:Date.now(),...(typeof reader==="string"&&reader.trim() ? {by:reader.trim().slice(0,60)} : {})};
    if (await patch(at,now)) did({[at]:was},{[at]:now});
  }
  function start(e) {
    if (navigating || e.button!==0 || pointer!==null) return;
    measure(); if(!geometry) return;
    e.preventDefault();
    // The press is kept from the page, so the caret would stay in the note's text; a press on the layer takes it out.
    let held=document.activeElement;
    while (held?.shadowRoot?.activeElement) held=held.shadowRoot.activeElement;
    if (held && held!==document.body && (held.isContentEditable || held.matches?.("input, textarea, select"))) held.blur();
    if (eraser) { const key=hit(pos(e)); if (key) erasing={key,x:e.clientX,y:e.clientY}; return; }
    if (resolver) { resolve(pos(e)); return; }
    captured=geometry; pointer=e.pointerId; pending=[pos(e)];
    layer.setPointerCapture(pointer);
  }
  function move(e) {
    if (pointer!==e.pointerId) return;
    const batch=e.getCoalescedEvents?.() ?? [];
    for (const event of batch.length ? batch : [e]) {
      const p=pos(event), prev=pending.at(-1);
      if (p[0]!==prev[0] || p[1]!==prev[1]) pending.push(p);
    }
  }
  function end(e) {
    if (pointer!==e.pointerId) return;
    move(e);
    const pts=simplify(pending.map(p=>p.map(Math.round)));
    if (pts.length===1) pts.push(pts[0]);
    const n=portions(pts,captured.note), c=portions(pts,captured.canvas);
    let surface=captured.note, anchor=null;
    if (n.length && editor) {
      const points=n.flat().filter(p=>inside(p,surface));
      const center=points.length ? points.reduce(([x,y],[a,b])=>[x+a/points.length,y+b/points.length],[0,0]) : n[0][0];
      const r=layer.getBoundingClientRect(), glyph=editor.nearest(center[0]+r.x,center[1]+r.y);
      if (glyph) { anchor=glyph.key; surface={...surface,ox:glyph.x-r.x,oy:glyph.y-r.y}; }
    }
    pending=[]; pointer=null;
    if (!n.length && !c.length) return;
    const key=prefix+inkId();
    const value=[Object.keys(colors).indexOf(color)+(width===7 ? 3 : 0),anchor,n.length ? capture(n,surface) : null];
    if(c.length) { value.push(capture(c,captured.canvas)); if(captured.canvas.z!==1) value.push(captured.canvas.z); }
    sending={...sending,[key]:value};
    b.emit("canvas.ink",{note,key,value});
    patch(key,value).then(ok=>{
      if (ok) { did({[key]:null},{[key]:value}); return; }
      const next={...sending}; delete next[key]; sending=next;
      b.emit("canvas.ink",{note,key,value:null});
    });
  }
  function cancel(e) { if(e.pointerId===pointer){pending=[];pointer=null;} }
  // With one finger the pen draws. With two, abandon that preview and
  // apply the same pan/pinch transform as the surface under the gesture.
  function gestures(node) {
    let previous, onDesk=false;
    const pair=touches=>{
      const [a,b]=touches;
      return {x:(a.clientX+b.clientX)/2,y:(a.clientY+b.clientY)/2,d:Math.hypot(a.clientX-b.clientX,a.clientY-b.clientY)};
    };
    function down(e) {
      if (!active || e.touches.length!==2) return;
      navigating=true; pending=[];pointer=null;previous=pair(e.touches);
      onDesk=previous.x>=desk.getBoundingClientRect().left;
      e.preventDefault();
    }
    function moveTouch(e) {
      if(!navigating || e.touches.length!==2) return;
      e.preventDefault();
      const from=previous,to=pair(e.touches);
      if(onDesk) desk.dispatchEvent(new CustomEvent("markerpinch",{detail:{from,to,factor:to.d/Math.max(1,from.d)}}));
      else column.scrollBy(from.x-to.x,from.y-to.y);
      previous=to;
    }
    function up(e) { if(!e.touches.length) navigating=false; }
    function wheel(e) {
      if(!active || !desk) return;
      if(e.clientX>=desk.getBoundingClientRect().left) desk.dispatchEvent(new CustomEvent("markerwheel",{detail:e}));
      else if(!e.ctrlKey && !e.metaKey) {
        e.preventDefault();
        const unit=e.deltaMode===1?16:e.deltaMode===2?column.clientHeight:1;
        column.scrollBy(e.deltaX*unit,e.deltaY*unit);
      }
    }
    const listeners={touchstart:down,touchmove:moveTouch,touchend:up,touchcancel:up,wheel};
    for(const [type,fn] of Object.entries(listeners)) node.addEventListener(type,fn,{capture:true,passive:false});
    return {destroy(){for(const [type,fn] of Object.entries(listeners)) node.removeEventListener(type,fn,true);}};
  }
</script>
<!-- svelte-ignore a11y_no_static_element_interactions -->
<svg class="ink" aria-label="Note drawings" data-ink-layer data-active={active} bind:this={layer} use:gestures
  onpointerdown={start} onpointermove={move} onpointerup={end} onpointercancel={cancel} onlostpointercapture={cancel}>
  {#if geometry}
    {#each ["note"] as side}
      {@const s=geometry[side]}
      <svg data-ink-surface={side} x={s.x} y={s.y} width={s.w} height={s.h} overflow="hidden">
        {#each seen as [key,stroke] (key)}
          {@const surface=projection(side,stroke)}
          {#if surface && stroke[side].length}
              {@const clip='ink-'+note+'-'+side+'-'+encodeURIComponent(key)}
              {@const box=stroke[side][0].clip}
            <g transform={'translate('+(surface.ox-s.x)+' '+(surface.oy-s.y)+') scale('+s.z/UNIT+')'}>
              <defs><clipPath id={clip}><rect x={box[0]} y={box[1]} width={box[2]} height={box[3]}/></clipPath></defs>
              {#each stroke[side] as part}
                <polyline data-ink={key} data-resolved={isResolved(key) ? "" : undefined} points={pointList(part.p)} clip-path={'url(#'+clip+')'}
                  stroke={'var(--'+stroke.color+')'} stroke-width={part.w}/>
              {/each}
            </g>
          {/if}
        {/each}
      </svg>
    {/each}
  {/if}
  {#if pending.length}<polyline data-preview points={pointList(pending)} stroke={'var(--'+color+')'} stroke-width={width}/>{/if}
</svg>
{#if active && eraser && erasing && stored[erasing.key]}
  <ConfirmContent at={erasing} words="Erase this entire mark?" cancel={()=>erasing=null} accept={()=>{drop(erasing.key); erasing=null;}}/>
{/if}
<div class="tools" role="group" aria-label="Draw on note and Live pages" data-marker-tools bind:clientWidth={toolsW}
  style:left={dock.left} style:right={dock.right} style:top={dock.top}>
  <button aria-pressed={active} title="Toggle marker (M). Escape leaves." onclick={toggle}>Marker <kbd>M</kbd></button>
  {#if active}
    {#each Object.entries(colors) as [token,label]}
      <button class="swatch" style:--swatch={'var(--'+token+')'} aria-label={label} aria-pressed={color===token && !eraser && !resolver} onclick={()=>{color=token;eraser=false;resolver=false;}}></button>
    {/each}
    <select aria-label="Marker width" bind:value={width}><option value={3}>Fine</option><option value={7}>Broad</option></select>
    <button aria-pressed={eraser} onclick={()=>{eraser=!eraser;resolver=false;}}>Erase</button>
    <button aria-pressed={resolver} title="Press a mark to resolve it: it is kept and not drawn. With the resolved shown, a press opens one again." onclick={()=>{resolver=!resolver;eraser=false;}}>Resolve</button>
    <button disabled={!canUndo} title="Take back your last mark or comment (Ctrl+Z; Ctrl+Shift+Z puts it back)" onclick={()=>b.emit("canvas.undo",{note})}>Undo</button>
  {/if}
  {#if error}<span role="alert">{error}</span>{/if}
</div>
<style>
  .ink { z-index:2; position:absolute; inset:0; width:100%; height:100%; pointer-events:none; }
  .ink[data-active=true] { pointer-events:all; touch-action:none; cursor:crosshair; }
  polyline { fill:none; stroke-linecap:round; stroke-linejoin:round; }
  polyline[data-resolved] { opacity:.3; }
  .tools { box-sizing:border-box; position:absolute; z-index:3; display:flex; align-items:center; flex-wrap:wrap; gap:5px; padding:6px 9px; background:var(--card); color:var(--ink); border:1px solid var(--line); border-radius:var(--radius); pointer-events:auto; }
  button, select { font:13px var(--font-text); color:inherit; background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); padding:4px 7px; cursor:pointer; }
  button[aria-pressed=true], button:global([data-sheet~=checked]) { border-color:var(--ink); }
  .swatch { width:24px; height:24px; background:var(--swatch); border:3px solid var(--card); border-radius:50%; }
  .swatch[aria-pressed=true], .swatch:global([data-sheet~=checked]) { outline:1px solid var(--ink); border-color:var(--card); }
  kbd { font:11px var(--mono); color:var(--muted); }
  @media (max-width:760px) {
    .tools { left:8px !important; right:auto !important; top:auto !important; bottom:8px;
      max-width:calc(100% - 16px); padding:4px; gap:4px; }
    button, select { min-width:44px; min-height:44px; }
    .swatch { width:44px; height:44px; }
    kbd { display:none; }
    .ink { user-select:none; -webkit-user-select:none; }
  }
  [role=alert] { color:var(--warn); }
</style>

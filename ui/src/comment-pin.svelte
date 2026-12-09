<script module>
  export const uses = [];

  export const threadPage = key => "#/threads?" + new URLSearchParams({thread:key});
  export const passageKey = (note, thread) => "note:" + note + ":" + thread;
  export const canvasKey = (note, pin) => note + ":menger.comment." + pin;
  const pref="menger.showCommentMarks";
  export function readMarkPreference() {
    try { return localStorage.getItem(pref)!=="false"; } catch { return true; }
  }
  export function setMarkPreference(value) {
    try { localStorage.setItem(pref,String(value)); } catch {}
    window.dispatchEvent(new CustomEvent("menger:comment-visibility",{detail:value}));
  }
  export function watchMarkPreference(set) {
    set(readMarkPreference());
    const changed=e=>set(e.detail), sync=e=>{if(e.key===pref || e.key===null)set(readMarkPreference());};
    window.addEventListener("menger:comment-visibility",changed);
    window.addEventListener("storage",sync);
    return ()=>{window.removeEventListener("menger:comment-visibility",changed);window.removeEventListener("storage",sync);};
  }
  function imagePath(el) {
    if(el?.localName!=="img")return null;
    const url=new URL(el.src,el.ownerDocument.baseURI);
    const hash=url.origin===el.ownerDocument.location.origin && /^\/media\/([a-f0-9]{64})$/.exec(url.pathname)?.[1];
    return hash ? 'img[src$="/media/'+hash+'"]' : null;
  }
  // What an element says of itself that outlasts its place on the page: a thread's row its thread, a ticket's row
  // its ticket, a note's row its note. The first of them that is alone on the page names the element (APP-151).
  const NAMES=["id","data-menu-ticket","data-thread-id","data-id","data-thread","data-note","data-frame-id","href"];
  function nameOf(n,doc) {
    return NAMES.map(k=>n.getAttribute(k) ? n.localName+"["+k+"="+CSS.escape(n.getAttribute(k))+"]" : null).find(s=>s && doc.querySelectorAll(s).length===1) ?? null;
  }
  // A row's own comments (APP-153): where a row of a list draws the comments left on it, by placing this
  // component as its child (`<Pins/>`). page-comment-marks finds it under the element a comment is on and hands
  // it that row's comments; it draws none of them itself.
  export const PINS="[data-comment-pins]";
  /** The place the row an element is in draws its comments, or null: the element is no row's. */
  export function pinsOf(el) {
    for(let n=el;n && n.nodeType===1 && n!==el.ownerDocument.body;n=n.parentElement){
      const pins=n.querySelector(":scope > "+PINS);
      if(pins)return pins;
    }
    return null;
  }
  /** Hands a row its comments, `[{id, text, href, menu}]`: kept on the element for a row drawn after, and said. */
  export function givePins(pins,list) {
    pins.__comments=list;
    pins.dispatchEvent(new CustomEvent("menger:row-comments",{detail:list}));
  }
  const OVER="[data-comment-overlay],[data-page-thread],[data-comment-chat],[data-element-picker],[data-ticket-menu],"+PINS;
  // What a comment left at a point of `el` is on. Inside something that names itself, `el`. Else `el` is a
  // container, a page's whole section, and a share of it is another row tomorrow: the named thing drawn under
  // the point, when there is one (APP-151).
  function anchored(el,x,y) {
    const doc=el.ownerDocument;
    for(let n=el;n && n.nodeType===1 && n!==doc.body;n=n.parentElement)if(nameOf(n,doc))return el;
    const under=doc.elementsFromPoint(x,y).find(n=>n!==el && el.contains(n) && !n.closest(OVER));
    for(let n=under;n && n!==el;n=n.parentElement)if(nameOf(n,doc))return n;
    return el;
  }
  // A path that finds the element again: from the nearest element that names itself, else the nearest component
  // that is alone on its page, else from the body, by tag and place among its kind. No class is in it: a class
  // comes and goes.
  export function pathOf(el, doc) {
    const picture=imagePath(el);
    if(picture && doc.querySelectorAll(picture).length===1)return picture;
    const steps = [];
    let n = el;
    for (; n && n.nodeType === 1 && n !== doc.body && n !== doc.documentElement; n = n.parentElement) {
      const tag = n.localName;
      const named=nameOf(n,doc);
      if(named){steps.unshift(named);break;}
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
  export function pageAnchor(el,win,x,y) {
    // A row's mark is the row: a comment begun on it is on its row.
    el=anchored(el.closest?.(PINS)?.parentElement ?? el,x,y);
    const r=el.getBoundingClientRect();
    return {route:sourceRoute(win.location.hash),path:pathOf(el,el.ownerDocument),
      fx:r.width?Math.max(0,Math.min(1,(x-r.left)/r.width)):0,fy:r.height?Math.max(0,Math.min(1,(y-r.top)/r.height)):0};
  }
  export function sourceRoute(hash){
    if(!hash) return "#/";
    const i=hash.indexOf("?");
    if(i<0) return hash;
    const params=new URLSearchParams(hash.slice(i+1));
    if(!params.has("discussion"))return hash;
    params.delete("discussion");
    return hash.slice(0,i)+(params.size?"?"+params.toString():"");
  }

  // Capture only the handle. A tap still produces its normal accessible click;
  // a release after the drag threshold must never activate that click.
  export function dragPin(node, options) {
    let press, dragged = false;
    const controller = new AbortController(), signal = controller.signal;
    function down(e) {
      if (!e.isPrimary || e.button !== 0) return;
      // A touch drag may produce no click at all. A fresh press on a header
      // button belongs to that button, even just after moving the panel.
      dragged=false;
      const control=e.target.closest("a[href],button,input,textarea,select");
      if (control && control !== node) return;
      const point = options.origin(e);
      if (!point) return;
      press = {id:e.pointerId,x:e.clientX,y:e.clientY,point};
      node.setPointerCapture(e.pointerId);
      e.stopPropagation();
    }
    function destination(e) {
      return {x:press.point.x+e.clientX-press.x, y:press.point.y+e.clientY-press.y};
    }
    function move(e) {
      if (!press || e.pointerId !== press.id) return;
      if (!dragged && Math.hypot(e.clientX-press.x,e.clientY-press.y) < 5) return;
      dragged = true;
      e.stopPropagation();
      options.preview?.(destination(e));
    }
    function end(e) {
      if (!press || e.pointerId !== press.id) return;
      const point = destination(e);
      press = null;
      e.stopPropagation();
      options.preview?.(null);
      if (dragged && e.type === "pointerup") options.drop(point);
    }
    function click(e) {
      if (dragged && e.detail) {e.preventDefault();e.stopImmediatePropagation();}
      dragged = false;
    }
    function key(e) {
      const delta = {ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key];
      if (!delta || !e.altKey || e.target !== node || options.keys === false) return;
      const point = options.origin(e);
      if (!point) return;
      e.preventDefault(); e.stopPropagation();
      options.drop({x:point.x+delta[0]*8,y:point.y+delta[1]*8});
    }
    for (const [name,handler] of Object.entries({pointerdown:down,pointermove:move,pointerup:end,pointercancel:end,lostpointercapture:end,keydown:key})) {
      node.addEventListener(name,handler,{signal});
    }
    node.addEventListener("click",click,{capture:true,signal});
    node.addEventListener("dragstart",e=>e.preventDefault(),{signal});
    return {update(next){options=next;},destroy(){controller.abort();}};
  }

  export function floatingFrame(w,h) {
    return {w:Math.min(390,w*.84),h:Math.min(640,h*.75)};
  }
  // When a full-screen header becomes a handle, keep the grip at the same
  // fraction of its new width. Its controls and conversation scroll separately.
  export function headerOrigin(panel,event,detach) {
    const r=panel.getBoundingClientRect();
    if(!detach)return {x:r.x,y:r.y};
    const grip=Number.isFinite(event.clientX) ? Math.max(0,Math.min(1,(event.clientX-r.x)/r.width)) : .5;
    return {x:r.x+(r.width-floatingFrame(r.width,r.height).w)*grip,y:r.y};
  }
  export function pinMotion(node, origin) {
    const box = node.getBoundingClientRect();
    const x = (origin?.x ?? box.left)-box.left, y = (origin?.y ?? box.top)-box.top;
    return {
      duration:matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 220,
      easing:t=>1-(1-t)**3,
      css:(t,u)=>`transform-origin:0 0;transform:translate(${x*u}px,${y*u}px) scale(${t});opacity:${Math.min(1,t*2)}`
    };
  }
  export function frameMotion() {
    return {
      duration:matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 260,
      easing:t=>t*t*(3-2*t),
      css:t=>`transform-origin:50% 0;scale:1 ${t};opacity:${Math.min(1,t*2)}`
    };
  }
</script>

<!-- A row's comments, drawn by the row (APP-153; owner, 2026-12-09, of the mark that followed its row from a layer
     above the page: "it's a curios little character. might not be suitable for our ui"). A list's row places this
     as its child, `<Pins/>`, and gives it a positioned box and room at its right edge; the browser scrolls and
     clips the mark with the row. page-comment-marks hands it the row's comments (`givePins`) and hears what is
     done with the mark (`menger:row-comment`: open, drag, drop), so the thread, its window on a phone and the
     move are the floating mark's own. Two comments are one mark that says two: each click opens the next. The
     point inside the row a comment was left at is kept and not shown. -->
<script>
  let marks=$state.raw([]), turn=$state(0), dragging=$state(false);
  // The comment the mark stands for: the one last opened, the first before any was.
  const now=$derived(marks.length ? marks[Math.max(0,turn-1)%marks.length] : null);
  function given(node) {
    const take=e=>{marks=e.detail ?? [];};
    marks=node.__comments ?? [];
    node.addEventListener("menger:row-comments",take);
    return {destroy(){node.removeEventListener("menger:row-comments",take);}};
  }
  const middle=node=>{const r=node.getBoundingClientRect();return {x:r.left+r.width/2,y:r.top+r.height/2};};
  const say=(node,action,id,at)=>node.dispatchEvent(new CustomEvent("menger:row-comment",{bubbles:true,detail:{action,id,at}}));
  function open(e) {
    // The row under the mark is not clicked; a modified click is the browser's, on the thread's own link.
    e.stopPropagation();
    if(e.ctrlKey || e.metaKey || e.shiftKey || e.altKey)return;
    e.preventDefault();
    const next=marks[turn%marks.length];
    turn=turn%marks.length+1;
    say(e.currentTarget,"open",next.id,middle(e.currentTarget));
  }
  function drag(node) {
    return dragPin(node,{keys:false,origin:()=>middle(node),
      preview:at=>{dragging=!!at;say(node,"drag",now.id,at);},
      drop:at=>say(node,"drop",now.id,at)});
  }
</script>

<span data-comment-pins use:given>{#if now}<a data-row-comment-mark data-mark-id={now.id} data-mark-ids={marks.map(m=>m.id).join(" ")} data-count={marks.length>1 ? marks.length : undefined} data-dragging={dragging ? "" : undefined}
  data-menu-thread={now.menu} href={now.href} draggable="false" onclick={open} use:drag
  aria-label={marks.length>1 ? marks.length+" comments. Open the next: "+marks[turn%marks.length].text : "Open comment: "+now.text}
  title={marks.length>1 ? marks.length+" comments · click again for the next · drag to move" : now.text+" · Drag to move"}></a>{/if}</span>

<style>
  /* The same place in every row: its right edge, half way down. The row is the positioned box, and may say how
     far from its edge (`.row > :global([data-comment-pins]) { right: … }`). */
  [data-comment-pins] { position:absolute; z-index:1; top:50%; right:4px; translate:0 -50%; line-height:0; }
  a { display:grid; place-items:center; width:26px; height:26px; border-radius:50%; text-decoration:none; touch-action:none; user-select:none; cursor:pointer; }
  a::after { content:""; width:11px; height:9px; border-radius:5px 5px 5px 1px; background:var(--accent); border:2px solid var(--card); box-shadow:0 0 0 1px var(--ink); transition:transform 140ms ease-out; }
  a[data-count]::after { content:attr(data-count); font:var(--weight-bold) 9px/9px var(--mono); text-align:center; color:var(--card); }
  a[data-dragging] { opacity:.35; }
  a:focus-visible, a:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  @media (hover:hover) { a:hover::after, a:global([data-sheet~=hover])::after { transform:scale(1.17); } }
  @media (prefers-reduced-motion:reduce) { a::after { transition:none; } }
</style>

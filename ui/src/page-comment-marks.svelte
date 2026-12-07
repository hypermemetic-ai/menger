<script module>
  export const uses=["notes.list","notes.slot","notes.watch","notes.threads"];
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
  // A path that finds the element again: from the nearest component that is alone on its page,
  // else from the body, by tag and place among its kind. No class is in it: a class comes and goes.
  export function pathOf(el, doc) {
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
  export function pageAnchor(el,win,x,y) {
    const r=el.getBoundingClientRect();
    return {route:win.location.hash || "#/",path:pathOf(el,el.ownerDocument),
      fx:r.width?(x-r.left)/r.width:0,fy:r.height?(y-r.top)/r.height:0};
  }
  export function resultRows(result) {
    const rows=(result.events ?? []).flatMap(e=>e.items ?? [e]);
    const bad=rows.find(e=>["refused","error","forbidden"].includes(e.type));
    if(!result.ok || bad) throw Error(bad?.message || result.message || "Could not load comments");
    return rows;
  }
</script>
<script>
  import {bus} from "plexus-ui/host";
  let {enabled=true}=$props();
  const b=bus();
  let marks=$state.raw([]), route=$state(location.hash || "#/"), points=$state.raw([]);
  $effect(()=>{
    const change=()=>route=location.hash || "#/";
    window.addEventListener("hashchange",change);
    return ()=>window.removeEventListener("hashchange",change);
  });
  $effect(()=>{
    const hash=route;
    if(!enabled) return;
    let active=true;
    const byNote=new Map(), epochs=new Map();
    const publish=()=>{if(active) marks=[...byNote.values()].flat();};
    marks=[];
    async function read(id) {
      const epoch=(epochs.get(id) || 0)+1;epochs.set(id,epoch);
      const rows=resultRows(await b.call("notes.slot",{id}));
      const slot=rows.find(r=>r.slot)?.slot;
      let found=Object.entries(slot?.props ?? {}).filter(([k,v])=>k.startsWith("menger.page-comment.") && v?.route===hash && v.note===id).map(([,v])=>v);
      if(found.some(m=>m.thread)) {
        const threads=resultRows(await b.call("notes.threads",{id})).map(r=>r.thread).filter(t=>t && !t.resolved);
        found=found.filter(m=>!m.thread || threads.some(t=>t.thread===m.thread));
      }
      if(active && epochs.get(id)===epoch){byNote.set(id,found);publish();}
    }
    const sourceNote=hash.match(/^#\/note\/([a-z0-9]{8})(?:[/?]|$)/)?.[1];
    async function load() {
      if(sourceNote) await read(sourceNote);
      let after;
      do {
        const rows=resultRows(await b.call("notes.list",{query:"Comment on ",limit:200,after}));
        for(const row of rows) if(active && row.note && row.note.id!==sourceNote) await read(row.note.id);
        after=rows.find(e=>e.type==="page")?.next;
      } while(active && after);
    }
    const touch=id=>read(id).catch(()=>{if(active){byNote.delete(id);publish();}});
    const sub=b.stream("notes.watch",{},({content:e})=>{
      const id=e?.slot?.id || e?.thread?.id || e?.id;
      if(e?.type==="deleted"){epochs.delete(id);byNote.delete(id);publish();}
      else if(id && (e.slot?.props && Object.keys(e.slot.props).some(k=>k.startsWith("menger.page-comment.")) || byNote.has(id) && ["resolved","props_changed","slot_changed"].includes(e.type))) touch(id);
    });
    const added=e=>touch(e.detail.note);
    window.addEventListener("menger:page-comment",added);
    load().catch(()=>{});
    return ()=>{active=false;sub.stop();window.removeEventListener("menger:page-comment",added);};
  });
  $effect(()=>{
    const all=marks;
    if(!enabled || !all.length){points=[];return;}
    let frame;
    function position(){
      const next=[];
      for(const m of all){
        let el;try{el=document.querySelector(m.path);}catch{}
        if(!el) continue;
        const r=el.getBoundingClientRect(),x=r.left+r.width*m.fx,y=r.top+r.height*m.fy;
        if(r.width && r.height && x>=0 && x<innerWidth && y>=0 && y<innerHeight){
          const hit=document.elementFromPoint(x,y);
          if(el.contains(hit) || hit?.closest("[data-page-comment-mark]")) next.push({m,x,y});
        }
      }
      points=next;
    }
    const schedule=()=>{cancelAnimationFrame(frame);frame=requestAnimationFrame(position);};
    const observer=new MutationObserver(records=>{if(records.some(r=>!r.target.closest?.("[data-comment-overlay]")))schedule();});
    observer.observe(document.body,{childList:true,subtree:true});
    document.addEventListener("scroll",schedule,true);window.addEventListener("resize",schedule);schedule();
    return ()=>{observer.disconnect();cancelAnimationFrame(frame);document.removeEventListener("scroll",schedule,true);window.removeEventListener("resize",schedule);};
  });
</script>
<div data-comment-overlay>
  {#each points as p (p.m.note+":"+(p.m.thread || ""))}
    <a data-page-comment-mark href={"#/note/"+p.m.note+(p.m.thread?"?thread="+encodeURIComponent(p.m.thread):"")}
      aria-label={"Open comment: "+p.m.text} title={p.m.text} style:left={p.x+"px"} style:top={p.y+"px"}></a>
  {/each}
</div>
<style>
  a { position:fixed;z-index:45;width:20px;height:20px;transform:translate(-50%,-50%);display:grid;place-items:center;border-radius:50%; }
  a::after { content:"";width:8px;height:8px;border-radius:50%;background:var(--accent);border:2px solid var(--card);box-shadow:0 0 0 1px var(--ink); }
  a:focus-visible { outline:2px solid var(--focus); }
</style>

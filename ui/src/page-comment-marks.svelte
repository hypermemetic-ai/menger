<script module>
  export const uses=["threads.list","threads.watch","threads.get","threads.reply","threads.resolve","media.put","media.attach","notes.slot","notes.threads"];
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
      const key=["id","data-menu-ticket","data-id","data-thread","data-frame-id","href"].find(k=>n.getAttribute(k));
      if(key){
        const selector=tag+"["+key+"="+CSS.escape(n.getAttribute(key))+"]";
        if(doc.querySelectorAll(selector).length===1){steps.unshift(selector);break;}
      }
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
  export function discussionLink(thread){
    const route=sourceRoute(thread.anchor.route);
    return route+(route.includes("?")?"&":"?")+"discussion="+encodeURIComponent(thread.id);
  }
  export function resultRows(result) {
    const rows=(result.events ?? []).flatMap(e=>e.items ?? [e]);
    const bad=rows.find(e=>["refused","error","forbidden","not_found"].includes(e.type));
    if(!result.ok || bad) throw Error(bad?.message || result.message || "Could not load comments");
    return rows;
  }
</script>
<script>
  import {bus,markdown} from "plexus-ui/host";
  import {mediaLinks} from "./body-blocks.svelte";
  import Files,{commentUploads,fileEvents,appendFile} from "./comment-files.svelte";
  let {enabled=true}=$props();
  const b=bus();
  let marks=$state.raw([]), route=$state(location.hash || "#/"), points=$state.raw([]);
  $effect(()=>{
    const change=()=>route=location.hash || "#/";
    window.addEventListener("hashchange",change);
    return ()=>window.removeEventListener("hashchange",change);
  });
  const discussion=$derived(new URLSearchParams(route.split("?")[1]).get("discussion"));
  const source=$derived(sourceRoute(route));
  let current=$state.raw(null), messages=$state.raw([]), issue=$state(""), writing=$state(""), busy=$state(false), revision=$state(0);
  const uploads=commentUploads(params=>b.call("media.put",params));
  function addFiles(files){
    const id=discussion;
    uploads.add(id,files,{},async (link,hash)=>{
      resultRows(await b.call("media.attach",{thread:id,hash}));
      if(discussion===id)writing=appendFile(writing,link);
    });
  }
  $effect(()=>{
    const sub=b.stream("threads.watch",{},({content:e})=>{
      if(e?.type==="changed" || e?.type==="ready")revision++;
    });
    const updated=()=>revision++;
    window.addEventListener("menger:page-comment",updated);
    return ()=>{sub.stop();window.removeEventListener("menger:page-comment",updated);};
  });
  $effect(()=>{
    const hash=source;
    revision;
    if(!enabled){marks=[];return;}
    let active=true;
    async function read(){
      const found=[];let after;
      do{
        const rows=resultRows(await b.call("threads.list",{route:hash,after}));
        for(const {thread:t} of rows) if(t)found.push({...t.anchor,id:t.id,text:t.text,href:discussionLink(t)});
        after=rows.find(e=>e.type==="page")?.next;
      }while(active && after);
      // Older passage anchors still link directly into their note's editor.
      const note=hash.match(/^#\/note\/([a-z0-9]{8})(?:[/?]|$)/)?.[1];
      if(note){
        const rows=resultRows(await b.call("notes.slot",{id:note}));
        const anchors=Object.entries(rows.find(r=>r.slot)?.slot?.props ?? {}).filter(([k,m])=>k.startsWith("menger.page-comment.") && m?.thread && m.route===hash);
        if(anchors.length){
          const threads=resultRows(await b.call("notes.threads",{id:note}));
          for(const [,m] of anchors)if(threads.some(r=>r.thread?.thread===m.thread && !r.thread.resolved))
            found.push({...m,id:note+"."+m.thread,href:"#/note/"+note+"?thread="+encodeURIComponent(m.thread)});
        }
      }
      if(active) marks=found;
    }
    marks=[];
    read().catch(e=>{if(active)issue=e.message});
    return ()=>active=false;
  });
  $effect(()=>{const id=discussion;writing="";issue="";current=null;messages=[];});
  $effect(()=>{
    const id=discussion;revision;if(!id)return;
    let active=true;
    b.call("threads.get",{id}).then(resultRows).then(rows=>{
      if(!active)return;
      current=rows.find(e=>e.thread)?.thread ?? null;
      messages=rows.filter(e=>e.message && e.type==="message").map(e=>e.message);
      if(!current)issue="This thread is unavailable.";
    }).catch(e=>{if(active)issue=e.message;});
    return ()=>active=false;
  });
  function close(){location.hash=source;}
  async function send(resolve=false){
    if(busy || uploads.sending.has(discussion) || !current)return;
    busy=true;issue="";const id=current.id;
    try{
      if(resolve){resultRows(await b.call("threads.resolve",{id}));close();}
      else{if(!writing.trim())return;resultRows(await b.call("threads.reply",{id,text:writing}));writing="";}
      revision++;
    }catch(e){issue=e.message}finally{busy=false}
  }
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
  {#each points as p (p.m.id)}
    <a data-page-comment-mark href={p.m.href}
      aria-label={"Open comment: "+p.m.text} title={p.m.text} style:left={p.x+"px"} style:top={p.y+"px"}></a>
  {/each}
</div>
{#if discussion}
  <section class="discussion" role="dialog" aria-label="Comment thread" data-page-thread>
    <header><strong>Comment thread</strong><button type="button" onclick={close} aria-label="Close thread">×</button></header>
    {#if current}
      <article><small>{current.by}</small><div>{@html markdown(mediaLinks(current.text))}</div></article>
      {#each messages as m}<article><small>{m.by}</small><div>{@html markdown(mediaLinks(m.text))}</div></article>{/each}
      <form use:fileEvents={addFiles} onsubmit={e=>{e.preventDefault();send();}}>
        <textarea bind:value={writing} rows="2" aria-label="Reply"></textarea><Files choose={addFiles}/>
        <button disabled={busy || uploads.sending.has(discussion) || !writing.trim()}>Reply</button>
        <button type="button" disabled={busy} onclick={()=>send(true)}>Resolve</button>
      </form>
      {#if uploads.errors.has(discussion)}<p role="alert">{uploads.errors.get(discussion)}</p>{/if}
    {/if}
    {#if issue}<p role="alert">{issue}</p>{/if}
  </section>
{/if}
<style>
  .discussion { position:fixed;z-index:55;inset:auto 12px 12px auto;width:min(360px,calc(100vw - 24px));max-height:75dvh;box-sizing:border-box;overflow:auto;overflow-wrap:anywhere;padding:12px;background:var(--card);color:var(--ink);border:1px solid var(--line);border-radius:var(--radius);box-shadow:0 4px 18px var(--shadow); }
  header,form {display:flex;align-items:center;gap:6px;} header {justify-content:space-between;} form {flex-wrap:wrap;}
  textarea {box-sizing:border-box;width:100%;} article {padding:8px 0;} article :global(img){max-width:100%;height:auto;}

  a { position:fixed;z-index:45;width:20px;height:20px;transform:translate(-50%,-50%);display:grid;place-items:center;border-radius:50%; }
  a::after { content:"";width:11px;height:9px;border-radius:5px 5px 5px 1px;background:var(--accent);border:2px solid var(--card);box-shadow:0 0 0 1px var(--ink); }
  a:focus-visible, a:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
</style>

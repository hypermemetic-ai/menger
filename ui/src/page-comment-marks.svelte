<script module>
  export const uses=["threads.list","threads.watch","threads.get","threads.reply","threads.resolve","threads.move","notes.props","notes.reply","notes.resolve","media.put","media.attach","notes.slot","notes.threads"];
  import {pageAnchor,sourceRoute} from "./comment-pin.svelte";
  export {pageAnchor,sourceRoute,readMarkPreference,setMarkPreference,watchMarkPreference,pathOf} from "./comment-pin.svelte";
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
  import Source from "./comment-source.svelte";
  import {bus,markdown} from "plexus-ui/host";
  import {mediaLinks} from "./body-blocks.svelte";
  import Files,{commentUploads,fileEvents,appendFile} from "./comment-files.svelte";
  import {threadPage,passageKey,dragPin,headerOrigin,pinMotion,frameMotion} from "./comment-pin.svelte";
  let {enabled=true}=$props();
  const b=bus();
  let marks=$state.raw([]), route=$state(location.hash || "#/"), points=$state.raw([]);
  $effect(()=>{
    const change=()=>{selection=null;origin=null;panelAt=null;route=location.hash || "#/";};
    window.addEventListener("hashchange",change);
    return ()=>window.removeEventListener("hashchange",change);
  });
  let selection=$state.raw(null), origin=$state.raw(null), panelAt=$state.raw(null), preview=$state.raw(null);
  const discussion=$derived(selection?.id ?? new URLSearchParams(route.split("?")[1]).get("discussion"));
  const source=$derived(sourceRoute(route));
  let current=$state.raw(null), messages=$state.raw([]), issue=$state(""), writing=$state(""), busy=$state(false), revision=$state(0);
  const uploads=commentUploads(params=>b.call("media.put",params));
  function addFiles(files){
    const id=discussion, note=selection?.note;
    uploads.add(id,files,note ? {note} : {},async (link,hash)=>{
      if(!note) resultRows(await b.call("media.attach",{thread:id,hash}));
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
      // Earlier passage pins keep their conversation on the source note.
      const note=hash.match(/^#\/note\/([a-z0-9]{8})(?:[/?]|$)/)?.[1];
      if(note){
        const rows=resultRows(await b.call("notes.slot",{id:note}));
        const anchors=Object.entries(rows.find(r=>r.slot)?.slot?.props ?? {}).filter(([k,m])=>k.startsWith("menger.page-comment.") && m?.thread && m.route===hash);
        if(anchors.length){
          const threads=resultRows(await b.call("notes.threads",{id:note}));
          for(const [key,m] of anchors)if(threads.some(r=>r.thread?.thread===m.thread && !r.thread.resolved))
            found.push({...m,key,note,id:note+"."+m.thread,href:"#/note/"+note+"?thread="+encodeURIComponent(m.thread)});
        }
      }
      if(active) marks=found;
    }
    read().catch(e=>{if(active)issue=e.message});
    return ()=>active=false;
  });
  $effect(()=>{const id=discussion;writing="";issue="";current=null;messages=[];});
  $effect(()=>{
    const id=discussion, legacy=selection?.note && selection;revision;if(!id)return;
    let active=true;
    (legacy ? b.call("notes.threads",{id:legacy.note}) : b.call("threads.get",{id})).then(resultRows).then(rows=>{
      if(!active)return;
      if(legacy) {
        const t=rows.find(e=>e.thread?.thread===legacy.thread)?.thread;
        current=t ? {id,by:t.by,text:t.question,quote:t.quote} : null;
        messages=(t?.replies ?? []).map(r=>({by:r.by,text:r.body}));
      } else {
        current=rows.find(e=>e.thread)?.thread ?? null;
        messages=rows.filter(e=>e.message && e.type==="message").map(e=>e.message);
      }
      if(!current)issue="This thread is unavailable.";
    }).catch(e=>{if(active)issue=e.message;});
    return ()=>active=false;
  });
  function show(e,p){
    if(e.ctrlKey || e.metaKey || e.shiftKey || e.altKey)return;
    e.preventDefault();
    if(discussion===p.m.id){close();return;}
    origin={x:p.x,y:p.y};panelAt=null;selection=p.m;
  }
  function close(){
    const mark=document.querySelector('[data-mark-id="'+CSS.escape(discussion)+'"]');
    if(source!==route){history.replaceState(history.state,"",source);route=source;}
    selection=null;origin=null;panelAt=null;
    mark?.focus({preventScroll:true});
  }
  $effect(()=>{if(discussion)return b.keys({escape:{to:close,in_inputs:true,only:true,label:"Close comment thread"}});});
  async function moveMark(m,p){
    const x=Math.max(1,Math.min(innerWidth-2,p.x)), y=Math.max(1,Math.min(innerHeight-2,p.y));
    const el=document.elementsFromPoint(x,y).find(n=>!n.closest("[data-comment-overlay],[data-page-thread]"));
    if(!el)return;
    const anchor=pageAnchor(el===document.documentElement ? document.body : el,window,x,y);
    try {
      if(m.note){
        const rows=resultRows(await b.call("notes.slot",{id:m.note}));
        const record=rows.find(r=>r.slot)?.slot?.props?.[m.key];
        if(!record)throw Error("This pin is unavailable.");
        resultRows(await b.call("notes.props",{id:m.note,patch:{[m.key]:{...record,...anchor}}}));
      } else resultRows(await b.call("threads.move",{id:m.id,anchor}));
      revision++;
    }catch(e){issue=e.message;}
  }
  function panelDrag(node){
    function position(p){if(p)panelAt=p;}
    return dragPin(node,{
      origin:e=>headerOrigin(node.parentElement,e,!panelAt && matchMedia("(max-width: 760px), (max-height: 520px)").matches),
      preview:position,drop:position});
  }
  async function send(resolve=false){
    if(busy || uploads.sending.has(discussion) || !current)return;
    busy=true;issue="";const id=current.id;
    try{
      const legacy=selection?.note && {id:selection.note,thread:selection.thread};
      if(resolve){resultRows(legacy ? await b.call("notes.resolve",legacy) : await b.call("threads.resolve",{id}));close();}
      else{if(!writing.trim())return;resultRows(legacy ? await b.call("notes.reply",{...legacy,body:writing}) : await b.call("threads.reply",{id,text:writing}));writing="";}
      revision++;
    }catch(e){issue=e.message}finally{busy=false}
  }
  $effect(()=>{
    const all=marks.filter(m=>m.route===source);
    if(!enabled || !all.length){points=[];return;}
    let frame;
    function position(){
      const next=[];
      for(const m of all){
        let el;try{el=document.querySelector(m.path);}catch{}
        if(!el) continue;
        const r=el.getBoundingClientRect(),x=r.left+r.width*m.fx,y=r.top+r.height*m.fy;
        if(r.width && r.height && x>=0 && x<innerWidth && y>=0 && y<innerHeight){
          const hit=document.elementsFromPoint(x,y).find(n=>!n.closest("[data-page-thread],[data-comment-overlay]"));
          if(el.contains(hit)) next.push({m,x,y});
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
    {@const drag=preview?.id===p.m.id ? preview : p}
    <a data-page-comment-mark data-mark-id={p.m.id} href={p.m.href} draggable="false" onclick={e=>show(e,p)}
      use:dragPin={{origin:()=>({x:p.x,y:p.y}),preview:pos=>preview=pos ? {...pos,id:p.m.id} : null,drop:pos=>moveMark(p.m,pos)}}
      aria-keyshortcuts="Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown" aria-label={"Open comment: "+p.m.text} title={p.m.text+" · Drag or Alt + arrow to move"} style:left={drag.x+"px"} style:top={drag.y+"px"}></a>
  {/each}
</div>
{#if discussion}
  {#key discussion}
  <section class="discussion" data-floating={panelAt ? "" : undefined} in:pinMotion|global={origin} out:frameMotion|global
    style:--x={(panelAt?.x ?? origin?.x ?? innerWidth-372)+"px"} style:--y={(panelAt?.y ?? origin?.y ?? 12)+"px"} role="dialog" aria-label="Comment thread" data-page-thread>
    <header use:panelDrag tabindex="0" role="group" aria-label="Move comment thread with Alt and arrow keys"><strong>Comment thread</strong><a class="thread-link" href={threadPage(selection?.note ? passageKey(selection.note,selection.thread) : discussion)}>Open in Threads</a><button type="button" onclick={close} aria-label="Close thread">×</button></header>
    {#if current}
      <Source anchor={current.anchor} quote={current.quote ?? ""}/>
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
  {/key}
{:else if issue}<p class="pin-error" role="alert">{issue}</p>
{/if}
<style>
  .discussion { --x:8px;--y:8px;position:fixed;z-index:55;left:clamp(8px,var(--x),calc(100vw - var(--w) - 8px));top:clamp(8px,var(--y),calc(100dvh - var(--h) - 8px));--w:min(360px,calc(100vw - 16px));--h:min(420px,75dvh);width:var(--w);height:var(--h);box-sizing:border-box;overflow:auto;overflow-wrap:anywhere;padding:12px;background:var(--card);color:var(--ink);border:1px solid var(--line);border-radius:var(--radius);box-shadow:0 4px 18px var(--shadow); }
  header,form {display:flex;align-items:center;gap:6px;} header {justify-content:space-between;cursor:grab;touch-action:none;user-select:none;} form {flex-wrap:wrap;}
  textarea {box-sizing:border-box;width:100%;} article {padding:8px 0;} article :global(img){max-width:100%;height:auto;}

  .thread-link {font-size:13px;color:var(--accent);margin-left:auto;}
  [data-page-comment-mark] { position:fixed;z-index:45;width:26px;height:26px;touch-action:none;user-select:none;transform:translate(-50%,-50%);display:grid;place-items:center;border-radius:50%; }
  [data-page-comment-mark]::after { content:"";width:11px;height:9px;border-radius:5px 5px 5px 1px;background:var(--accent);border:2px solid var(--card);box-shadow:0 0 0 1px var(--ink); }
  a:focus-visible, a:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  [data-page-comment-mark]::after {transition:transform 140ms ease-out;}
  @media (hover:hover) {[data-page-comment-mark]:hover::after, [data-page-comment-mark]:global([data-sheet~=hover])::after {transform:scale(1.17);}}
  @media (prefers-reduced-motion:reduce) {[data-page-comment-mark]::after {transition:none;}}
  @media (max-width:760px), (max-height:520px) {
    .discussion:not([data-floating]) {inset:0;width:100%;height:100dvh;}
    .discussion[data-floating] {--w:min(390px,84vw);--h:min(640px,75dvh);}
  }
  .pin-error {position:fixed;z-index:56;bottom:8px;left:8px;background:var(--card);color:var(--ink);padding:6px;}
</style>

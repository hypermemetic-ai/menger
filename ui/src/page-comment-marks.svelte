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
  import {bus} from "plexus-ui/host";
  import {commentUploads,fileEvents,appendFile} from "./comment-files.svelte";
  import Composer from "./comment-composer.svelte";
  import Words from "./comment-words.svelte";
  import PillTable from "./ticket-pills.svelte";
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
  // The conversation reads from its newest message, and a reader who scrolled up is left there.
  function followNewest(list){
    let following=true;
    const bottom=()=>{if(following)list.scrollTop=list.scrollHeight;};
    const onScroll=()=>{following=list.scrollHeight-list.clientHeight-list.scrollTop<24;};
    const layout=new ResizeObserver(bottom);
    for(const n of [list,...list.children])layout.observe(n);
    list.addEventListener("scroll",onScroll);bottom();
    return {update(){following=true;requestAnimationFrame(()=>{for(const n of list.children)layout.observe(n);bottom();});},
      destroy(){layout.disconnect();list.removeEventListener("scroll",onScroll);}};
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
  <PillTable/>
  <section class="discussion" data-floating={panelAt ? "" : undefined} in:pinMotion|global={origin} out:frameMotion|global use:fileEvents={addFiles}
    style:--x={(panelAt?.x ?? origin?.x ?? innerWidth-372)+"px"} style:--y={(panelAt?.y ?? origin?.y ?? 12)+"px"} role="dialog" aria-label="Comment thread" data-page-thread>
    <header use:panelDrag tabindex="0" role="group" aria-label="Move comment thread with Alt and arrow keys"><strong>Comment thread</strong><a class="thread-link" href={threadPage(selection?.note ? passageKey(selection.note,selection.thread) : discussion)}>Open in Threads</a>{#if current}<button type="button" class="word" disabled={busy} onclick={()=>send(true)}>Resolve</button>{/if}<button type="button" onclick={close} aria-label="Close thread">×</button></header>
    <div class="talk" data-thread-talk use:followNewest={messages.length+":"+!!current}>
      {#if current}
        <div class="source"><Source anchor={current.anchor} quote={current.quote ?? ""}/></div>
        <article><small>{current.by}</small><Words text={current.text}/></article>
        {#each messages as m}<article><small>{m.by}</small><Words text={m.text}/></article>{/each}
      {/if}
      {#if issue}<p role="alert">{issue}</p>{/if}
    </div>
    {#if current}
      <footer>
        <Composer autofocus={false} fieldLabel="Reply" submitLabel="Send reply" placeholder="Reply, then Enter"
          value={writing} edit={text=>writing=text} send={()=>send()} choose={addFiles}
          disabled={busy} sending={uploads.sending.get(discussion) ?? ""} issue={uploads.errors.get(discussion) ?? ""}/>
      </footer>
    {/if}
  </section>
  {/key}
{:else if issue}<p class="pin-error" role="alert">{issue}</p>
{/if}
<style>
  /* A header, the conversation scrolling under it, and the reply field at its foot: the field and the
     header stay in view however long the conversation or its source is (threads qbd4fcw9, bqpvd312). */
  .discussion { --x:8px;--y:8px;position:fixed;z-index:55;left:clamp(8px,var(--x),calc(100vw - var(--w) - 8px));top:clamp(8px,var(--y),calc(100dvh - var(--h) - 8px));--w:min(380px,calc(100vw - 16px));--h:min(520px,80dvh);width:var(--w);height:var(--h);box-sizing:border-box;display:flex;flex-direction:column;overflow:hidden;white-space:normal;text-align:start;font:14px/1.45 var(--font-text);background:var(--card);color:var(--ink);border:1px solid var(--line);border-radius:var(--radius);box-shadow:0 4px 18px var(--shadow); }
  header {flex:none;display:flex;align-items:center;gap:6px;padding:8px 8px 8px 12px;border-bottom:1px solid var(--line);cursor:grab;touch-action:none;user-select:none;}
  header strong {flex:1;min-width:0;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;}
  header button {flex:none;min-width:28px;height:28px;padding:0 6px;font:15px/1 var(--font-text);color:var(--muted);background:none;border:1px solid transparent;border-radius:var(--radius-sm);cursor:pointer;}
  header button.word {font-size:12px;}
  header button:hover, header button:global([data-sheet~=hover]) {border-color:var(--line);color:var(--ink);}
  .talk {flex:1;min-height:0;overflow-x:hidden;overflow-y:auto;overscroll-behavior:contain;padding:10px 12px;overflow-wrap:anywhere;}
  .source {margin-bottom:6px;}
  article {padding:8px 0;min-width:0;border-top:1px solid var(--line);} article:first-of-type {border-top:0;padding-top:0;}
  article small {display:block;font:11px/1.4 var(--mono);color:var(--muted);margin-bottom:2px;}
  footer {flex:none;padding:8px 10px;padding-bottom:max(8px,env(safe-area-inset-bottom));border-top:1px solid var(--line);}

  .thread-link {flex:none;font-size:13px;color:var(--accent);}
  [data-page-comment-mark] { position:fixed;z-index:45;width:26px;height:26px;touch-action:none;user-select:none;transform:translate(-50%,-50%);display:grid;place-items:center;border-radius:50%; }
  [data-page-comment-mark]::after { content:"";width:11px;height:9px;border-radius:5px 5px 5px 1px;background:var(--accent);border:2px solid var(--card);box-shadow:0 0 0 1px var(--ink); }
  a:focus-visible, a:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  [data-page-comment-mark]::after {transition:transform 140ms ease-out;}
  @media (hover:hover) {[data-page-comment-mark]:hover::after, [data-page-comment-mark]:global([data-sheet~=hover])::after {transform:scale(1.17);}}
  @media (prefers-reduced-motion:reduce) {[data-page-comment-mark]::after {transition:none;}}
  @media (max-width:760px), (max-height:520px) {
    .discussion:not([data-floating]) {inset:0;width:100%;height:100dvh;border:0;border-radius:0;font-size:16px;}
    .discussion:not([data-floating]) header {padding-top:max(8px,env(safe-area-inset-top));}
    header button {min-width:44px;height:44px;font-size:20px;} header button.word {font-size:13px;}
    .discussion[data-floating] {--w:min(390px,84vw);--h:min(640px,75dvh);}
  }
  .pin-error {position:fixed;z-index:56;bottom:8px;left:8px;background:var(--card);color:var(--ink);padding:6px;}
</style>

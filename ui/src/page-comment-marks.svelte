<script module>
  export const uses=["threads.list","threads.watch","threads.get","threads.create","threads.reply","threads.resolve","threads.move","notes.props","notes.reply","notes.resolve","media.put","media.attach","notes.slot","notes.threads"];
  // A phone's window: comment-thread's own measure, so the two agree on when a thread is the whole window.
  export const PHONE="(max-width: 760px), (max-height: 520px)";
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
  import {untrack} from "svelte";
  import {commentUploads,fileEvents,appendFile} from "./comment-files.svelte";
  import Composer from "./comment-composer.svelte";
  import Words from "./comment-words.svelte";
  import PillTable from "./ticket-pills.svelte";
  import Thread from "plexus-ui:comment-thread";
  import {threadPage,passageKey,dragPin,headerOrigin,pinMotion,frameMotion,PINS,pinsOf,givePins} from "./comment-pin.svelte";
  // `compose`: a comment begun on a phone (ticket-menu's Add comment): `{anchor, ticket, note, org, about}`,
  // `org` a function answering the organization once it is known; `composed()` says it is done with.
  let {enabled=true,compose=null,composed=()=>{}}=$props();
  const b=bus();
  const phoneQuery=typeof matchMedia==="function" ? matchMedia(PHONE) : null;
  let phone=$state(phoneQuery?.matches ?? false);
  $effect(()=>{
    if(!phoneQuery)return;
    const on=e=>{phone=e.matches;};
    phoneQuery.addEventListener("change",on);
    return ()=>phoneQuery.removeEventListener("change",on);
  });
  let marks=$state.raw([]), route=$state(location.hash || "#/"), points=$state.raw([]);
  $effect(()=>{
    // A comment begun on the page before is the old page's: it goes with the route.
    const change=()=>{selection=null;origin=null;panelAt=null;route=location.hash || "#/";if(compose)composed();};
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
    open(p.m,p);
  }
  function open(m,at){
    if(discussion===m.id){close();return;}
    origin={x:at.x,y:at.y};panelAt=null;selection=m;
  }
  // A mark a row draws itself (comment-pin's `<Pins/>`, APP-153) says what was done with it: the thread, its
  // window on a phone and the move are the floating mark's.
  $effect(()=>{
    if(!enabled)return;
    const said=e=>{
      const d=e.detail, m=marks.find(m=>m.id===d?.id);
      if(!m)return;
      if(d.action==="open")open(m,d.at);
      else if(d.action==="drag")preview=d.at ? {...d.at,id:m.id,row:true} : null;
      else if(d.action==="drop")moveMark(m,d.at);
    };
    window.addEventListener("menger:row-comment",said);
    return ()=>window.removeEventListener("menger:row-comment",said);
  });
  function close(){
    const mark=document.querySelector('[data-mark-id="'+CSS.escape(discussion)+'"]');
    if(source!==route){history.replaceState(history.state,"",source);route=source;}
    selection=null;origin=null;panelAt=null;
    mark?.focus({preventScroll:true});
  }
  $effect(()=>{if(discussion && !phone)return b.keys({escape:{to:close,in_inputs:true,only:true,label:"Close comment thread"}});});
  async function moveMark(m,p){
    const x=Math.max(1,Math.min(innerWidth-2,p.x)), y=Math.max(1,Math.min(innerHeight-2,p.y));
    const el=document.elementsFromPoint(x,y).find(n=>!n.closest("[data-comment-overlay],[data-page-thread],[data-comment-chat],"+PINS));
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

  // On a phone the thread is comment-thread, the window the canvas's chat is (owner, 2026-12-09: "the mobile
  // studio comment box I mean; even that one should be the actual mobile thread ui too"), and so is a comment
  // begun there (`compose`): the same window, whose first Send creates the thread and then holds it.
  const channel="page.thread."+crypto.randomUUID();
  let made=$state(null), composeFiles=[];
  $effect(()=>{if(compose)untrack(()=>{made=null;composeFiles=[];});});
  // The created thread, once read, takes the new comment's place.
  $effect(()=>{if(made && current?.id===made)untrack(()=>{made=null;composed();});});
  const legacyOf=()=>selection?.note && {id:selection.note,thread:selection.thread};
  async function create(text){
    const org=compose.org?.();
    if(!compose.note && org===undefined)return "Your organization is still loading. Send again in a moment.";
    const args={anchor:compose.anchor,text,org:org || null};
    if(compose.ticket)args.ticket=compose.ticket;
    else if(compose.note)args.note=compose.note;
    const thread=resultRows(await b.call("threads.create",args)).find(r=>r.type==="thread")?.thread;
    if(!thread)return "The service did not return the new thread.";
    for(const hash of composeFiles)resultRows(await b.call("media.attach",{thread:thread.id,hash}));
    window.dispatchEvent(new CustomEvent("menger:page-comment",{detail:thread}));
    made=thread.id;origin=null;panelAt=null;selection={id:thread.id,text:thread.text};
    return "";
  }
  async function act(e){
    const said=error=>b.emit(channel+".saved",{id:e.id,request:e.request,error});
    const drafting=e.id==="new";
    if(!drafting && (!current || e.id!==current.id)){
      if(e.action==="reply" || e.action==="answer")said("The thread has closed.");
      return;
    }
    try{
      if(e.action==="close"){if(drafting)composed();else close();}
      else if(e.action==="resolve" && !drafting)await send(true);
      else if(e.action==="attached"){
        if(drafting)composeFiles.push(e.hash);
        else if(!legacyOf())resultRows(await b.call("media.attach",{thread:current.id,hash:e.hash}));
      }
      else if(e.action==="answer")said("A page thread keeps no answers.");
      else if(e.action==="reply"){
        if(drafting){said(await create(e.text));return;}
        const legacy=legacyOf();
        resultRows(legacy ? await b.call("notes.reply",{...legacy,body:e.text}) : await b.call("threads.reply",{id:current.id,text:e.text}));
        revision++;said("");
      }
    }catch(err){if(e.action==="reply")said(err.message || "Could not send this.");else issue=err.message;}
  }
  $effect(()=>b.on(channel,act));
  const marked=$derived(marks.findIndex(m=>m.id===discussion));
  const entry=$derived(!phone ? null
    : discussion && current ? {id:current.id,by:current.by,text:current.text,at:current.at,el:current.anchor ?? null,quote:current.quote ?? "",
        number:marked<0 ? "" : marked+1,resolved:current.resolved ? {} : null,about:"on this page"}
    : compose ? {id:"new",draft:true,el:compose.anchor,about:compose.about || "on this page"} : null);
  // The window stays placed while it closes, so its closing motion plays as the canvas chat's does; then it goes.
  let placed=$state(false);
  $effect(()=>{
    if(entry){placed=true;return;}
    const t=setTimeout(()=>placed=false,400);
    return ()=>clearTimeout(t);
  });
  const said=$derived(messages.map((m,i)=>({id:m.id ?? "m"+i,by:m.by,text:m.text,at:m.at})));
  $effect(()=>{
    const all=marks.filter(m=>m.route===source);
    if(!enabled || !all.length){points=[];return;}
    // Each mark's element, found again when the page's elements change; and where they all were at the last
    // placing. A page moves its rows with no element arriving or leaving, and with no scroll: a row opening its
    // space over a third of a second, a picture loading, a panel's width. So every frame asks where the elements
    // are, and the marks are placed again when one has moved (APP-151: placed once, at the first frame of such a
    // move, a mark was left beside its row until the next scroll).
    // A comment on a row that draws its own (APP-153) is handed to that row and is none of this layer's: the
    // browser scrolls and clips it with the row, and nothing here asks where it is.
    let frame, found=null, seen=null;
    const given=new Map();
    function find(){
      const rows=new Map();
      found=all.map(m=>{
        let el=null;try{el=document.querySelector(m.path);}catch{}
        const pins=el && pinsOf(el);
        if(!pins)return [m,el];
        rows.set(pins,[...(rows.get(pins) ?? []),{id:m.id,text:m.text ?? "",href:m.href,menu:threadPage(m.note ? passageKey(m.note,m.thread) : m.id)}]);
        return [m,el,pins];
      });
      seen=null;
      for(const [pins,list] of rows){
        const now=JSON.stringify(list);
        if(given.get(pins)!==now){given.set(pins,now);givePins(pins,list);}
      }
      for(const pins of [...given.keys()])if(!rows.has(pins)){given.delete(pins);givePins(pins,[]);}
    }
    function position(){
      const next=[];
      for(const [m,el,pins] of found){
        if(!el || pins) continue;
        const r=el.getBoundingClientRect(),x=r.left+r.width*m.fx,y=r.top+r.height*m.fy;
        if(r.width && r.height && x>=0 && x<innerWidth && y>=0 && y<innerHeight){
          const hit=document.elementsFromPoint(x,y).find(n=>!n.closest("[data-page-thread],[data-comment-chat],[data-comment-overlay]"));
          if(el.contains(hit)) next.push({m,x,y});
        }
      }
      points=next;
    }
    function watch(){
      frame=requestAnimationFrame(watch);
      if(!found || found.some(([,el])=>el && !el.isConnected))find();
      let now=innerWidth+"x"+innerHeight;
      for(const [,el,pins] of found){
        if(!el || pins){now+=";";continue;}
        const r=el.getBoundingClientRect();
        now+=";"+r.left+","+r.top+","+r.width+","+r.height;
      }
      if(now!==seen){seen=now;position();}
    }
    // What covers a mark's place, and what element a path finds, change with the page's elements.
    // A row drawn or taken away is given its comments at once, before the page is painted with it.
    const schedule=()=>{found=null;};
    const observer=new MutationObserver(records=>{if(records.some(r=>!r.target.closest?.("[data-comment-overlay]")))find();});
    observer.observe(document.body,{childList:true,subtree:true});
    document.addEventListener("scroll",schedule,true);window.addEventListener("resize",schedule);frame=requestAnimationFrame(watch);
    // The rows have theirs now, in the pass that took the last reading's away: a row's mark never blinks.
    find();
    return ()=>{
      observer.disconnect();cancelAnimationFrame(frame);document.removeEventListener("scroll",schedule,true);window.removeEventListener("resize",schedule);
      for(const pins of given.keys())givePins(pins,[]);
    };
  });
</script>
<div data-comment-overlay>
  {#each points as p (p.m.id)}
    {@const drag=preview?.id===p.m.id ? preview : p}
    <a data-page-comment-mark data-mark-id={p.m.id} data-menu-thread={threadPage(p.m.note ? passageKey(p.m.note,p.m.thread) : p.m.id)} href={p.m.href} draggable="false" onclick={e=>show(e,p)}
      use:dragPin={{origin:()=>({x:p.x,y:p.y}),preview:pos=>preview=pos ? {...pos,id:p.m.id} : null,drop:pos=>moveMark(p.m,pos)}}
      aria-keyshortcuts="Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown" aria-label={"Open comment: "+p.m.text} title={p.m.text+" · Drag or Alt + arrow to move"} style:left={drag.x+"px"} style:top={drag.y+"px"}></a>
  {/each}
  {#if preview?.row}<span data-page-comment-mark data-row-mark-moving style:left={preview.x+"px"} style:top={preview.y+"px"}></span>{/if}
</div>
{#if phone}
  {#if entry || placed}<Thread {channel} can="resolve" entry={JSON.stringify(entry)} replies={JSON.stringify(said)}
    threads={entry && !entry.draft ? threadPage(selection?.note ? passageKey(selection.note,selection.thread) : entry.id) : ""}
    owner={JSON.stringify(entry?.draft ? (compose?.ticket ? {ticket:compose.ticket} : compose?.note ? {note:compose.note} : {}) : selection?.note ? {note:selection.note} : {})}/>{/if}
  {#if issue}<p class="pin-error" role="alert">{issue}</p>{/if}
{:else if discussion}
  {#key discussion}
  <PillTable/>
  <section class="discussion" data-floating={panelAt ? "" : undefined} in:pinMotion|global={origin} out:frameMotion|global use:fileEvents={addFiles}
    style:--x={(panelAt?.x ?? origin?.x ?? innerWidth-372)+"px"} style:--y={(panelAt?.y ?? origin?.y ?? 12)+"px"} role="dialog" aria-label="Comment thread" data-page-thread data-menu-thread={threadPage(selection?.note ? passageKey(selection.note,selection.thread) : discussion)}>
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
  [data-row-mark-moving] { pointer-events:none; }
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

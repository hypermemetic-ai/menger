<!-- Conversations stay in Threads. Each transcript links back to its original source. -->
<script module>
  export const uses = ["threads.list", "threads.watch", "notes.list", "notes.watch", "notes.threads", "notes.slot"];
  function place(thread) {
    const route = thread.anchor.route.split("?")[0];
    if (route === "#/") return "Notes";
    return route.replace(/^#\/(alone\/)?/, "").split("/").map(s => {
      try { return decodeURIComponent(s); } catch { return s; }
    }).join(" / ");
  }
  function localTime(at) {
    return new Intl.DateTimeFormat(undefined, {dateStyle:"medium", timeStyle:"short"}).format(new Date(at));
  }
</script>

<script>
  import { bus } from "plexus-ui/host";
  import Conversation from "./thread-conversation.svelte";
  import { listFlow } from "./motion-watch.svelte";
  import { noteDiscussionIndex, rowsOf, discussionHref } from "./note-discussion-index.svelte";
  const b=bus();
  const getSelection=()=>new URLSearchParams(location.hash.split("?")[1]??"").get("thread")??"";
  let selected=$state(getSelection()),railHidden=$state(true),listPane=$state(),returnFocus="";
  let railOpener;
  function toggleRail() {
    if (!selected) return;
    if (railHidden) railOpener=document.activeElement;
    railHidden=!railHidden;
  }
  function dismissRail() {
    railHidden=true;
    if (railOpener?.isConnected) railOpener.focus({preventScroll:true});
  }
  b.on("threads.sidebar.toggle", toggleRail);
  $effect(()=>{b.emit("threads.sidebar.state", {expanded:selected ? !railHidden : null});});
  $effect(()=>{
    if (!selected || railHidden) return;
    const escape=e=>{if (e.key==="Escape" && !e.defaultPrevented) { e.preventDefault(); dismissRail(); }};
    window.addEventListener("keydown",escape);
    return ()=>window.removeEventListener("keydown",escape);
  });
  // Mobile keyboards can resize the visual viewport without resizing the layout viewport.
  let keyboardInset=$state(0);
  $effect(()=>{
    const view=window.visualViewport;
    if(!selected || !view)return;
    const fit=()=>{keyboardInset=view.scale===1 ? Math.max(0,innerHeight-view.height-view.offsetTop) : 0;};
    fit();
    view.addEventListener("resize",fit);view.addEventListener("scroll",fit);
    return ()=>{view.removeEventListener("resize",fit);view.removeEventListener("scroll",fit);keyboardInset=0;};
  });
  function address(id=""){
    const base=location.hash.split("?")[0] || "#/threads";
    return base+(id?"?"+new URLSearchParams({thread:id}):"");
  }
  function remember(){
    const state={...(history.state??{}),threadsList:{query,top:listPane?.scrollTop??0}};
    history.replaceState(state,"",location.href);
  }
  function openThread(e,id){
    if(e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button)return;
    e.preventDefault();
    if(id===selected){dismissRail();return;}
    railHidden=true;
    if(!selected)remember();
    const state={...(history.state??{}),threadsFromList:selected?history.state?.threadsFromList:true};
    if(selected)history.replaceState(state,"",address(id));
    else history.pushState(state,"",address(id));
    returnFocus=id;selected=id;
  }
  function closeThread(){
    if(history.state?.threadsFromList){history.back();return;}
    history.replaceState(history.state,"",address());selected="";railHidden=true;
  }
  $effect(()=>{
    function follow(){
      const next=getSelection();
      if (next!==selected) railHidden=true;
      selected=next;
      if(!selected && history.state?.threadsList){
        query=history.state.threadsList.query??"";
        const y=history.state.threadsList.top??0;
        requestAnimationFrame(()=>{if(listPane){listPane.scrollTop=y;
          if(returnFocus)listPane.querySelector('[data-thread-id="'+CSS.escape(returnFocus)+'"] a')?.focus({preventScroll:true});}});
      }
    }
    window.addEventListener("popstate",follow);window.addEventListener("hashchange",follow);
    return ()=>{window.removeEventListener("popstate",follow);window.removeEventListener("hashchange",follow);};
  });
  let rows=$state.raw([]), loading=$state(true), issue=$state(""), query=$state("");
  let revision=$state(0);
  const notes=noteDiscussionIndex(b);
  const all=$derived([...rows,...notes.rows.map(t=>({id:t.key,by:t.by,text:t.question,at:t.time,place:t.place,href:t.href,kind:t.kind}))].sort((a,b)=>(b.at??0)-(a.at??0) || a.id.localeCompare(b.id)));
  const pending=$derived(loading || notes.loading);
  const problem=$derived(issue || notes.issue);
  const found=$derived(all.filter(t=>{
    const q=query.trim().toLowerCase();
    return !q || [t.text,t.by,t.place ?? place(t)].some(s=>s?.toLowerCase().includes(q));
  }));
  $effect(()=>{
    revision;
    let active=true, requested=0, running=false, retryTimer;
    async function refresh() {
      if(running)return;
      running=true;
      try {
        while(active) {
          const generation=requested;
          const all=new Map(), cursors=new Set();
          let after=null;
          try {
            do {
              const answer=await b.call("threads.list",after ? {after} : {});
              if(!active)return;
              if(generation!==requested)break;
              const events=rowsOf(answer);
              const page=events.find(e=>e.type==="page");
              if(!page)throw Error("The thread list ended before its page cursor.");
              for(const {thread} of events)if(thread)all.set(thread.id,thread);
              after=page.next;
              if(after && cursors.has(after))throw Error("Could not advance the thread list.");
              if(after)cursors.add(after);
            }while(after);
            if(generation!==requested)continue;
            rows=[...all.values()].sort((a,b)=>b.at-a.at || a.id.localeCompare(b.id));
            issue="";
          }catch(e){
            if(!active)return;
            if(generation!==requested)continue;
            // Never continue showing a snapshot after a refused or incomplete read.
            rows=[];issue=e.message || "Could not load threads.";
          }
          loading=false;
          break;
        }
      }finally{running=false;}
    }
    function reload(){requested++;refresh();}
    const sub=b.stream("threads.watch",{},({content:e})=>{
      if(e?.type==="ready" || e?.type==="changed")reload();
    });
    sub.done.then(end=>{
      if(!active)return;
      active=false;
      rows=[];loading=false;issue=end.message || "Live updates stopped. Try again to refresh the thread list.";
      if(end.type==="dropped")retryTimer=setTimeout(()=>revision++,750);
    });
    reload();
    return ()=>{active=false;clearTimeout(retryTimer);sub.stop();};
  });
</script>

<section class="threads-page" class:workspace={!!selected} style:height={selected && keyboardInset ? `calc(var(--page-height, 100dvh - var(--foot, 0px)) - ${keyboardInset}px)` : undefined} class:railHidden data-surface="threads-page" aria-label="Threads">
  <div class="threads-inner" bind:this={listPane} inert={!!selected && railHidden}>
    <header>
      <div>
        <h1>Threads</h1>
        <p class="intro">Open conversations across the pages and notes you can access.</p>
      </div>
      <a class="queue" href="#/queue">View queue <span aria-hidden="true">↗</span></a>
    </header>
    <div class="toolbar">
      <p class="count" aria-live="polite">{pending ? "Loading…" : problem ? "Unavailable" : found.length === all.length ? all.length + " open " + (all.length===1?"thread":"threads") : found.length+" of "+all.length+" threads"}</p>
      <label class="search">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6.5"/><path d="m15.5 15.5 5 5"/></svg>
        <input type="search" placeholder="Find a thread" aria-label="Find a thread" bind:value={query}/>
      </label>
    </div>
    {#if problem}
      <div class="notice" role="alert"><p>{problem}</p><button onclick={()=>{loading=true;issue="";revision++;notes.retry();}}>Try again</button></div>
    {/if}
    {#if pending && !all.length}
      <p class="notice" role="status" data-loading>Loading conversations…</p>
    {:else}
      <ul aria-label="Open conversations" data-still="rows have explicit in-flow transitions">
        {#each found as t (t.id)}
          <li transition:listFlow data-thread-id={t.id}>
            <a href={address(t.id)} class="thread" aria-current={selected===t.id?"page":undefined} onclick={e=>openThread(e,t.id)}>
              <span class="avatar" aria-hidden="true">{(t.by || "?").slice(0,1).toUpperCase()}</span>
              <span class="conversation">
                <span class="meta"><strong>{t.by || "Unknown author"}</strong><time datetime={new Date(t.at??0).toISOString()}>{t.at ? localTime(t.at) : ""}</time></span>
                <span class="text">{t.text}</span>
                <span class="source"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h9l4 4v14H6zM9 11h7M9 15h7"/></svg>{t.place ?? place(t)}{#if t.kind} · {t.kind}{/if}</span>
              </span>
              <span class="open" aria-hidden="true">Open thread <span>›</span></span>
            </a>
          </li>
        {/each}
      </ul>
      {#if !found.length && !pending && !problem}<p class="notice" data-empty>{query.trim() ? "No threads match your search." : "No open threads. New discussions will appear here."}</p>{/if}
    {/if}
  </div>
  {#if selected && !railHidden}<button type="button" class="rail-scrim" aria-label="Close conversations" tabindex="-1" onclick={dismissRail}></button>{/if}
  {#if selected}{#key selected}<Conversation threadKey={selected} label={all.find(t=>t.id===selected)?.place??""} back={closeThread} {toggleRail} {railHidden}/>{/key}{/if}
  <div data-slot="palette"></div>
</section>

<style>
  .threads-page { height:var(--page-height,calc(100dvh - var(--foot,0px))); overflow:auto; background:var(--bg); color:var(--ink); font:var(--text-size)/1.5 var(--font-text); }
  .threads-inner { box-sizing:border-box; max-width:960px; margin:0 auto; padding:clamp(20px,5vw,56px) clamp(18px,4vw,48px) 60px; }
  header { display:flex; align-items:flex-end; justify-content:space-between; gap:20px; padding-bottom:24px; }
  h1 { margin:0; font:var(--weight-strong) 30px/1.16 var(--font-display); letter-spacing:-.025em; }
  .intro { margin:9px 0 0; color:var(--muted); }
  .queue { flex:none; color:var(--ink); text-decoration:none; min-height:44px; display:flex; gap:8px; align-items:center; }
  .queue span { color:var(--muted); }
  .toolbar { display:flex; justify-content:space-between; align-items:center; gap:12px; min-height:54px; border-top:var(--border) solid var(--line); border-bottom:var(--border) solid var(--line); }
  .count { margin:0; color:var(--muted); font-size:13px; white-space:nowrap; }
  .search { display:flex; gap:7px; color:var(--muted); align-items:center; min-width:0; }
  svg { width:17px;height:17px; fill:none; stroke:currentColor; stroke-width:1.6; flex:none; }
  input { box-sizing:border-box; min-width:0; width:190px; height:40px; font:inherit; color:var(--ink); background:var(--bg); border:0; }
  ul { margin:0; padding:0; list-style:none; }
  li { margin:0; }
  .thread { display:flex; gap:14px; align-items:flex-start; padding:19px 4px; text-decoration:none; color:var(--ink); border-bottom:var(--border) solid var(--line); transition:background-color var(--motion-fast) var(--ease); }
  .thread:hover, .thread:global([data-sheet~=hover]) { background:var(--hover); }
  .avatar { display:grid; width:35px; height:35px; border:var(--border) solid var(--line); border-radius:50%; background:var(--panel); color:var(--muted); place-items:center; flex:none; font-size:13px; }
  .conversation { display:grid; gap:6px; min-width:0; flex:1; overflow-wrap:anywhere; }
  .meta { display:flex; flex-wrap:wrap; align-items:baseline; gap:4px 12px; font-size:13px; }
  .meta strong { font-weight:var(--weight-strong); }
  time { color:var(--muted); font-size:12px; }
  .text { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:3; overflow:hidden; white-space:pre-wrap; }
  .source { color:var(--muted); display:flex; align-items:center; gap:5px; font-size:12px; }
  .source svg { height:14px; width:14px; }
  .open { display:flex; gap:10px; flex:none; align-self:center; color:var(--muted); font-size:12px; }
  .open span { font-size:20px; }
  .thread:hover .open, .thread:global([data-sheet~=hover]) .open, .queue:hover, .queue:global([data-sheet~=hover]) { color:var(--accent); }
  .notice { color:var(--muted); padding:30px 0; margin:0; }
  .notice[role=alert] { color:var(--warn); }
  button { min-height:44px; padding:0 12px; font:inherit; color:var(--ink); background:var(--panel); border:var(--border) solid var(--line); border-radius:var(--radius-sm); cursor:pointer; }
  a:focus-visible,input:focus-visible,button:focus-visible, :is(a,input,button):global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:2px; }
  @media(max-width:720px) {
    .threads-inner { padding:25px 18px 100px; }
    header { align-items:flex-start; flex-direction:column; gap:8px; padding-bottom:12px; }
    .queue { min-height:44px; }
    .thread { gap:10px; padding:18px 2px; }
    .avatar { width:30px;height:30px; }
    input { width:clamp(90px,34vw,155px); font-size:16px; }
    .open { font-size:0; align-self:center; gap:0; }
  }
  @media(prefers-reduced-motion:reduce) { .thread { transition:none; } }

  .threads-inner{height:100%;overflow:auto}
  .workspace{height:var(--page-height, calc(100dvh - var(--foot,0px)));position:relative;isolation:isolate;display:grid;grid-template-columns:minmax(0,1fr);grid-template-rows:minmax(0,1fr) 0;overflow:hidden}
  .workspace .threads-inner{position:absolute;inset:0 auto 0 0;z-index:2;box-sizing:border-box;width:min(280px,82%);margin:0;transition:transform var(--m-panel) var(--e-enter),visibility 0s;padding:12px 8px;min-width:0;border-right:1px solid var(--line);background:var(--panel)}
  .workspace .threads-inner>header{padding:4px 8px 12px;align-items:center}.workspace h1{font-size:18px}
  .workspace .toolbar{padding:4px 8px;border:0}.workspace .search{width:100%}.workspace .search input{width:100%}
  .workspace .intro,.workspace .queue,.workspace .count,.workspace .avatar,.workspace .open{display:none}
  .workspace .thread{padding:9px 10px;gap:0;border:0;border-radius:var(--radius-sm)}.workspace .thread[aria-current=page]{background:var(--row-sel)}
  .workspace .conversation{gap:2px}.workspace .text{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;font-size:14px}
  .workspace.railHidden .threads-inner{transform:translateX(-100%);visibility:hidden;transition:transform var(--m-panel) var(--e-move),visibility 0s var(--m-panel)}
  .rail-scrim{position:absolute;inset:0;z-index:1;background:transparent;border:0;padding:0}
  @media(prefers-reduced-motion:reduce){.workspace .threads-inner,.workspace.railHidden .threads-inner{transition:none}}
  @media(max-width:760px){.workspace .threads-inner,.rail-scrim{display:none}}
</style>

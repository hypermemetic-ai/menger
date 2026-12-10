<!-- Conversations stay in Threads. Each transcript links back to its original source. Threads opens on an empty
     thread with the panel of threads beside it (owner, 2026-12-09; see the head of the instance script).
     The owner, 2026-12-08 (canvas chat ff5b9bdb on note 540tjd3a): "threads should be organized by last
     response, and should have a marker when there is a message the user hasn't read". The list is ordered by
     each conversation's newest message, newest first. What this reader has seen is kept in this browser
     (localStorage, per signed-in principal and thread: the server keeps no read state yet), from the first
     time this browser opens Threads; a conversation whose newest message is later than that, and not the
     reader's own, is marked unread until it is opened. -->
<script module>
  export const uses = ["threads.list", "threads.watch", "threads.get", "notes.list", "notes.watch", "notes.threads", "notes.slot", "members.mine"];
  const SEEN = "menger.threads.seen.";
  /** What this browser has seen of a principal's threads: `since`, when it began keeping, and per thread the newest
   *  message's time when it was last open. */
  export function readSeen(principal) {
    try {
      const kept = JSON.parse(localStorage.getItem(SEEN+principal));
      if (Number.isFinite(kept?.since) && kept.seen && typeof kept.seen === "object") return kept;
    } catch { /* Storage can be unavailable. */ }
    return null;
  }
  export function writeSeen(principal, kept) {
    try { localStorage.setItem(SEEN+principal, JSON.stringify(kept)); } catch { /* Private storage. */ }
  }
  /** Whether a conversation's newest message is one this reader has not seen. */
  export function unread(kept, me, id, last) {
    if (!kept || !last?.at) return false;
    if ((last.principal && last.principal === me.principal) || (last.by && last.by === me.name)) return false;
    return last.at > Math.max(kept.since, kept.seen[id] ?? 0);
  }
  function place(thread) {
    const route = thread.anchor.route.split("?")[0];
    if (route === "#/") return "Notes";
    if (route === "#/threads") return "Threads";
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
  import Pins from "./comment-pin.svelte"; // the comments left on a row, drawn in the row (APP-153)
  import { listFlow } from "./motion-watch.svelte";
  import { noteDiscussionIndex, rowsOf, discussionHref } from "./note-discussion-index.svelte";
  import { untrack, tick } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  const b=bus();
  const getSelection=()=>new URLSearchParams(location.hash.split("?")[1]??"").get("thread")??"";
  // There is no list page (owner, 2026-12-09, page discussion bdk5yypv: "there should be no threads page; the page
  // should open to an empty thread and the side panel open"). The page is always the conversation: the thread the
  // address names, else an empty one to begin; beside it the panel of threads. Wider than a phone the panel is a
  // column, open unless the reader closed it (kept in this browser, `menger.threads.panel`); on a phone it is a
  // drawer over the conversation, open on the empty thread and closed once a thread is chosen. The owner, the same
  // day, of it on a phone: "on mobile drawers should take up the whole page and slide from the right. the ux is like
  // we are sliding to the right and then sliding back to the left." So on a phone the drawer is the whole page: it
  // comes in from the right edge (going on to the list) and leaves to the right (back to the thread), its own back
  // button at its top. It slides only once the page is drawn (`settled`): the page opened on it does not slide.
  // Closed it is out of the layout, so nothing stands past the right edge; while it slides out it is held in it
  // (`leaving`, until its transform's transition ends), which every engine does alike (Firefox does not transition
  // `display`).
  const PANEL="menger.threads.panel";
  const keptPanel=()=>{try{return localStorage.getItem(PANEL)!=="closed";}catch{return true;}};
  const phoneQuery=typeof matchMedia==="function" ? matchMedia("(max-width: 760px)") : null;
  let phone=$state(phoneQuery?.matches ?? false);
  let selected=$state(getSelection()),listPane=$state();
  let panelOpen=$state(phone ? !getSelection() : keptPanel());
  let railOpener, railBack=$state(), settled=$state(false);
  $effect(()=>{const f=requestAnimationFrame(()=>{settled=true;});return ()=>cancelAnimationFrame(f);});
  let leaving=$state(false), wasOpen=panelOpen;
  $effect(()=>{
    const open=panelOpen;
    const going=untrack(()=>{
      const still=typeof matchMedia==="function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
      const was=wasOpen;
      wasOpen=open;
      return leaving=!open && was && phone && settled && !still;
    });
    if(!going)return;
    const done=setTimeout(()=>{leaving=false;},1000); // a transition that never ends (a hidden tab) lets go anyway
    return ()=>clearTimeout(done);
  });
  const left=e=>{if(e.target===listPane && e.propertyName==="transform" && !panelOpen)leaving=false;};
  $effect(()=>{
    if(!phoneQuery)return;
    const on=e=>{phone=e.matches;panelOpen=phone ? !selected : keptPanel();};
    phoneQuery.addEventListener("change",on);
    return ()=>phoneQuery.removeEventListener("change",on);
  });
  function setPanel(open){
    panelOpen=open;
    if(!phone)try{localStorage.setItem(PANEL,open?"open":"closed");}catch{/* Private storage. */}
  }
  function toggleRail() {
    const opening=!panelOpen;
    if (opening) railOpener=document.activeElement;
    setPanel(opening);
    // On a phone the page behind the drawer is inert: the focus goes on to the drawer's back button.
    if (opening && phone && railOpener?.closest?.(".main")) requestAnimationFrame(()=>railBack?.focus({preventScroll:true}));
  }
  function dismissRail() {
    setPanel(false);
    // After the page behind is no longer inert (a focus asked while it is goes nowhere).
    tick().then(()=>{if (railOpener?.isConnected) railOpener.focus({preventScroll:true});});
  }
  b.on("threads.sidebar.toggle", toggleRail);
  $effect(()=>{b.emit("threads.sidebar.state", {expanded:panelOpen});});
  $effect(()=>()=>b.emit("threads.sidebar.state", {expanded:null}));
  $effect(()=>{
    if (!phone || !panelOpen) return;
    const escape=e=>{if (e.key==="Escape" && !e.defaultPrevented) { e.preventDefault(); dismissRail(); }};
    window.addEventListener("keydown",escape);
    return ()=>window.removeEventListener("keydown",escape);
  });
  // Mobile keyboards can resize the visual viewport without resizing the layout viewport.
  let keyboardInset=$state(0);
  $effect(()=>{
    const view=window.visualViewport;
    if(!view)return;
    const fit=()=>{keyboardInset=view.scale===1 ? Math.max(0,innerHeight-view.height-view.offsetTop) : 0;};
    fit();
    view.addEventListener("resize",fit);view.addEventListener("scroll",fit);
    return ()=>{view.removeEventListener("resize",fit);view.removeEventListener("scroll",fit);keyboardInset=0;};
  });
  function address(id=""){
    const base=location.hash.split("?")[0] || "#/threads";
    return base+(id?"?"+new URLSearchParams({thread:id}):"");
  }
  // Choosing a thread: from the empty thread a step in the history (Back returns to it), from another thread in
  // place of it. On a phone the drawer gives the conversation its room.
  function show(id){
    justClosed=null;
    if(phone)panelOpen=false;
    if(id===selected)return;
    if(!selected || !id)history.pushState(history.state,"",address(id));
    else history.replaceState(history.state,"",address(id));
    selected=id;
  }
  function openThread(e,id){
    if(e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button)return;
    e.preventDefault();
    show(id);
  }
  // The empty thread's first message made this one: it takes the empty thread's place in the address.
  function opened(id){
    justClosed=null;
    history.replaceState(history.state,"",address(id));selected=id;
  }
  // APP-154: the open thread closed from its header leaves the list (every page hears it on its watch), and this page
  // shows the empty thread in its place, saying which one was closed and offering it back (Reopen). The drawer is
  // left as it is.
  let justClosed=$state(null);
  function closedThread(key,text){
    history.replaceState(history.state,"",address(""));
    selected="";justClosed={key,text};
  }
  $effect(()=>{
    function follow(){
      const next=getSelection();
      if(next===selected)return;
      selected=next;justClosed=null;
      if(phone)panelOpen=!next;
    }
    window.addEventListener("popstate",follow);window.addEventListener("hashchange",follow);
    return ()=>{window.removeEventListener("popstate",follow);window.removeEventListener("hashchange",follow);};
  });
  let rows=$state.raw([]), loading=$state(true), issue=$state(""), query=$state("");
  let revision=$state(0);
  const notes=noteDiscussionIndex(b);
  // The newest message of each page discussion (threads.list carries only the opening one): read with
  // threads.get once per thread, and again when threads.watch says it changed.
  const latest=new SvelteMap(), stale=new Set(), asking=new Set();
  function readLatest(){
    for(const t of rows){
      if(asking.size>=4)break;
      if(asking.has(t.id) || (latest.has(t.id) && !stale.has(t.id)))continue;
      const id=t.id;asking.add(id);stale.delete(id);
      b.call("threads.get",{id}).then(rowsOf).then(events=>{
        const last=events.filter(e=>e.type==="message").map(e=>e.message).at(-1);
        latest.set(id,last ? {at:last.at,by:last.by} : null);
      }).catch(()=>{}).finally(()=>{asking.delete(id);readLatest();});
    }
  }
  $effect(()=>{void rows;untrack(readLatest);});
  const all=$derived([...rows.map(t=>({...t,last:latest.get(t.id) ?? {at:t.at,by:t.by}})),
    ...notes.rows.map(t=>({id:t.key,by:t.by,text:t.question,at:t.time,last:t.last ?? {at:t.time,by:t.by},place:t.place,href:t.href,kind:t.kind}))]
    .sort((a,b)=>(b.last.at??0)-(a.last.at??0) || a.id.localeCompare(b.id)));
  // Who reads, and what this browser has seen of it (see the head of this file).
  let me=$state({name:"",principal:""}), kept=$state.raw(null);
  $effect(()=>{
    let active=true;
    b.call("members.mine",{}).then(answer=>{
      if(!active)return;
      const mine=rowsOf(answer).find(e=>e.admin_everywhere!=null || e.principal);
      if(!mine?.principal)return;
      me={name:mine.name || "",principal:mine.principal};
      kept=readSeen(mine.principal);
      if(!kept){kept={since:Date.now(),seen:{}};writeSeen(mine.principal,kept);}
    }).catch(()=>{});
    return ()=>{active=false;};
  });
  $effect(()=>{
    const principal=me.principal;
    if(!principal)return;
    const other=e=>{if(e.key===SEEN+principal)kept=readSeen(principal) ?? kept;};
    window.addEventListener("storage",other);
    return ()=>window.removeEventListener("storage",other);
  });
  // Opened is read: the open conversation's newest message is seen, and stays seen as more arrive in it.
  $effect(()=>{
    const id=selected, at=all.find(t=>t.id===id)?.last?.at, principal=me.principal;
    if(!id || !at || !principal)return;
    untrack(()=>{
      if(!kept)return;
      // Another tab may have written since: build on what is stored. Nothing is written (and `kept` is left
      // alone, so this effect does not run again) when it is already seen.
      const fresh=readSeen(principal) ?? kept;
      if((fresh.seen[id] ?? 0)>=at)return;
      kept={...fresh,seen:{...fresh.seen,[id]:at}};
      writeSeen(me.principal,kept);
    });
  });
  const isUnread=t=>t.id!==selected && unread(kept,me,t.id,t.last);
  const unreadCount=$derived(all.filter(isUnread).length);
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
      if(e?.type==="ready")for(const id of latest.keys())stale.add(id);
      if(e?.type==="changed" && e.id)stale.add(e.id);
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


<section class="threads-page" class:open={panelOpen} class:phone class:settled class:leaving style:height={keyboardInset ? `calc(var(--page-height, 100dvh - var(--foot, 0px)) - ${keyboardInset}px)` : undefined} data-surface="threads-page" data-panel={panelOpen ? "open" : "closed"} aria-label="Threads">
  <div class="threads-inner" bind:this={listPane} inert={!panelOpen} data-threads-panel ontransitionend={left}>
    <header>
      <button type="button" class="back" aria-label="Close conversations" bind:this={railBack} onclick={dismissRail}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m14.5 6-6 6 6 6"/></svg></button>
      <h1>Threads</h1>
      <a class="new" href={address()} data-action="new-thread" aria-current={!selected ? "page" : undefined} onclick={e=>openThread(e,"")}><span aria-hidden="true">+</span> New thread</a>
    </header>
    <div class="toolbar">
      <label class="search">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6.5"/><path d="m15.5 15.5 5 5"/></svg>
        <input type="search" placeholder="Find a thread" aria-label="Find a thread" bind:value={query}/>
      </label>
      <p class="count" aria-live="polite">{pending ? "Loading…" : problem ? "Unavailable" : (found.length === all.length ? all.length + " open " + (all.length===1?"thread":"threads") : found.length+" of "+all.length+" threads")+(unreadCount ? " · "+unreadCount+" unread" : "")}</p>
    </div>
    {#if problem}
      <div class="notice" role="alert"><p>{problem}</p><button onclick={()=>{loading=true;issue="";revision++;notes.retry();}}>Try again</button></div>
    {/if}
    {#if pending && !all.length}
      <p class="notice" role="status" data-loading>Loading conversations…</p>
    {:else}
      <ul aria-label="Open conversations" data-still="rows have explicit in-flow transitions">
        {#each found as t (t.id)}
          {@const fresh=isUnread(t)}
          <li transition:listFlow data-menu-thread={address(t.id)} data-thread-id={t.id} data-unread={fresh ? "" : undefined} data-last-at={t.last.at ?? 0}>
            <a href={address(t.id)} class="thread" class:fresh aria-current={selected===t.id?"page":undefined} onclick={e=>openThread(e,t.id)}>
              <span class="conversation">
                <span class="meta">{#if fresh}<span class="dot" data-unread-marker title="Unread"></span><span class="sr">Unread:</span>{/if}<strong>{t.by || "Unknown author"}</strong><time datetime={new Date(t.last.at??0).toISOString()}>{t.last.at ? localTime(t.last.at) : ""}</time>{#if t.last.at!==t.at && t.last.by}<span class="last" data-last-by>last reply {t.last.by}</span>{/if}</span>
                <span class="text">{t.text}</span>
                <span class="source"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h9l4 4v14H6zM9 11h7M9 15h7"/></svg>{t.place ?? place(t)}{#if t.kind} · {t.kind}{/if}</span>
              </span>
            </a>
            <Pins/>
          </li>
        {/each}
      </ul>
      {#if !found.length && !pending && !problem}<p class="notice" data-empty>{query.trim() ? "No threads match your search." : "No open threads yet. Start one here."}</p>{/if}
    {/if}
  </div>
  <div class="main" inert={phone && panelOpen}>
    {#key selected}<Conversation threadKey={selected} label={all.find(t=>t.id===selected)?.place??""} {opened} {toggleRail} railHidden={!panelOpen} closed={selected ? null : justClosed} onclose={closedThread}/>{/key}
  </div>
  <div data-slot="palette"></div>
</section>

<style>
  /* The conversation, and beside it the panel of threads: a column wider than a phone, a drawer over it on one. */
  .threads-page { box-sizing:border-box; height:var(--page-height,calc(100dvh - var(--foot,0px))); position:relative; isolation:isolate; display:grid; grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0,1fr) 0; overflow:hidden; background:var(--bg); color:var(--ink); font:var(--text-size)/1.5 var(--font-text); }
  .threads-page > :global([data-slot=palette]) { grid-column:1 / -1; }
  .threads-inner { box-sizing:border-box; min-width:0; min-height:0; overflow:auto; padding:12px 8px 24px; border-right:var(--border) solid var(--line); background:var(--panel); overscroll-behavior:contain; }
  .main { display:flex; flex-direction:column; min-width:0; min-height:0; }
  /* The column or the drawer follows the width in the stylesheet itself, never a frame later through the `phone`
     class (which matchMedia's change event sets after the resize): a conversation laid out for one frame beside a
     column at a phone's width is tall and narrow, and the browser keeps its distance from the end when it settles. */
  @media(min-width:761px) {
    .threads-page.open { grid-template-columns:minmax(240px,300px) minmax(0,1fr); }
    .threads-page:not(.open) .threads-inner { display:none; }
  }
  /* On a phone the drawer is the whole page (above the app's bar: the page's own height), in from the right edge and
     back out to it. Closed it is out of the layout (display none; held in it by `leaving` while it slides out), so
     nothing stands past the right edge to scroll to; it slides in from where @starting-style puts it. */
  @media(max-width:760px) {
    .threads-inner { position:absolute; inset:0; z-index:2; border-right:0; transition:transform var(--m-panel) var(--e-enter); }
    .threads-page:not(.open) .threads-inner { transform:translateX(100%); transition:transform var(--m-panel) var(--e-leave); }
    .threads-page:not(.open):not(.leaving) .threads-inner { display:none; }
    @starting-style { .threads-page.settled.open .threads-inner { transform:translateX(100%); } }
    header { justify-content:flex-start; }
    header .new { margin-left:auto; }
  }
  header { display:flex; align-items:center; justify-content:space-between; gap:8px; padding:4px 8px 10px; }
  .back { display:none; }
  @media(max-width:760px) {
    .back { display:inline-flex; align-items:center; justify-content:center; flex:none; width:44px; min-height:44px; margin-left:-4px; padding:0; background:transparent; border:0; }
    .back:hover, .back:global([data-sheet~=hover]) { background:var(--hover); }
    .back svg { width:22px; height:22px; }
  }
  h1 { margin:0; font:var(--weight-strong) 18px/1.2 var(--font-display); letter-spacing:-.02em; }
  .new { display:inline-flex; align-items:center; gap:6px; min-height:36px; padding:0 10px; color:var(--ink); text-decoration:none; font-size:13px; border:var(--border) solid var(--line); border-radius:var(--radius-sm); background:var(--card); white-space:nowrap; transition:background-color var(--motion-fast) var(--ease); }
  .new[aria-current=page] { background:var(--row-sel); }
  .new:hover, .new:global([data-sheet~=hover]) { background:var(--hover); }
  .toolbar { display:grid; gap:2px; padding:0 8px 8px; }
  .count { margin:0; color:var(--muted); font-size:12px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .search { display:flex; gap:7px; color:var(--muted); align-items:center; min-width:0; border-bottom:var(--border) solid var(--line); }
  svg { width:17px;height:17px; fill:none; stroke:currentColor; stroke-width:1.6; flex:none; }
  input { box-sizing:border-box; min-width:0; width:100%; height:40px; font:inherit; color:var(--ink); background:transparent; border:0; }
  ul { margin:0; padding:0; list-style:none; }
  li { margin:0; position:relative; }
  li:has(> :global([data-comment-pins] > a)) .thread { padding-right:34px; }
  .thread { display:flex; padding:9px 10px; text-decoration:none; color:var(--ink); border-radius:var(--radius-sm); transition:background-color var(--motion-fast) var(--ease); }
  .thread[aria-current=page] { background:var(--row-sel); }
  .thread:hover, .thread:global([data-sheet~=hover]) { background:var(--hover); }
  .conversation { display:grid; gap:2px; min-width:0; flex:1; overflow-wrap:anywhere; }
  .meta { display:flex; flex-wrap:wrap; align-items:baseline; gap:2px 10px; font-size:13px; }
  .meta strong { font-weight:var(--weight-strong); }
  .dot { align-self:center; flex:none; width:8px; height:8px; border-radius:50%; background:var(--accent); }
  .fresh .text { font-weight:var(--weight-strong); }
  .fresh time { color:var(--ink); }
  .last { color:var(--muted); font-size:12px; }
  .sr { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); white-space:nowrap; }
  time { color:var(--muted); font-size:12px; }
  .text { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:2; overflow:hidden; white-space:pre-wrap; font-size:14px; }
  .source { color:var(--muted); display:flex; align-items:center; gap:5px; font-size:12px; min-width:0; }
  .source svg { height:14px; width:14px; }
  .notice { color:var(--muted); padding:20px 8px; margin:0; font-size:13px; }
  .notice[role=alert] { color:var(--warn); }
  button { min-height:44px; padding:0 12px; font:inherit; color:var(--ink); background:var(--panel); border:var(--border) solid var(--line); border-radius:var(--radius-sm); cursor:pointer; }
  a:focus-visible,input:focus-visible,button:focus-visible, :is(a,input,button):global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:-2px; }
  @media(max-width:760px) {
    .new { min-height:44px; }
    .thread { padding:12px 10px; }
    input { font-size:16px; }
  }
  @media(prefers-reduced-motion:reduce) { .thread, .new, .threads-inner, .threads-page:not(.open) .threads-inner { transition:none; } }
</style>

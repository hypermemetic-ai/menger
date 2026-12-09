<!-- Read and answer the original page, passage or canvas conversation. With no threadKey it is an empty thread
     (Threads opens on one; owner, 2026-12-09, page discussion bdk5yypv: "there should be no threads page; the page
     should open to an empty thread and the side panel open"): the composer alone, whose first Send creates a page
     discussion anchored on Threads itself (`DIRECT`, a mark nothing draws, so no pin) and says `opened(id)`. -->
<script module>
  export const uses = ["threads.create","threads.get","threads.reply","threads.watch","threads.canvas","notes.threads","notes.slot","notes.reply","notes.watch","media.put","media.attach","members.mine"];
</script>
<script>
  import Source from "./comment-source.svelte";
  import { bus } from "plexus-ui/host";
  import { tick } from "svelte";
  import Composer from "./comment-composer.svelte";
  import {appendFile,commentUploads} from "./comment-files.svelte";
  import Words from "./comment-words.svelte";
  import PillTable from "./ticket-pills.svelte";
  import {discussionHref,rowsOf,DIRECT,isDirect} from "./note-discussion-index.svelte";
  import {threadPage} from "./comment-pin.svelte";
  import {activeOrg} from "./ticket-links.svelte";

  let { threadKey="", label="", opened, toggleRail, railHidden=false }=$props();
  const detailsId=$props.id();
  const b=bus(), uploads=commentUploads(params=>b.call("media.put",params));
  const noteRef=$derived(/^note:([^:]+):(.+)$/.exec(threadKey));
  const canvasRef=$derived(/^([^:]+):menger\.comment\.(.+)$/.exec(threadKey));
  const ref=$derived(noteRef ?? canvasRef);
  // The empty thread: nothing to read, a first message to write.
  const fresh=$derived(!threadKey);
  const organization=activeOrg(b);
  let composeFiles=[];
  let messages=$state.raw([]), source=$state(""), resolved=$state(false), home=$state(false);
  let loading=$state(true), issue=$state(""), name=$state(""), principal=$state("");
  let draft=$state(""), busy=$state(false), writeIssue=$state(""), details=$state(false);
  let pane=$state(), input=$state(), pinned=$state(true), revision=$state(0);

  $effect(()=>{
    let active=true;
    b.call("members.mine",{}).then(answer=>{
      if (!active) return;
      const me=rowsOf(answer).find(e=>e.admin_everywhere!=null || e.principal);
      name=me?.name || ""; principal=me?.principal || "";
    }).catch(()=>{});
    return ()=>{active=false;};
  });
  let scrollRestored=false;
  const scrollKey=()=> "menger.thread.scroll."+threadKey;
  const draftKey=()=> "menger.thread.draft."+threadKey;
  $effect(()=>{ const key=draftKey();try{draft=sessionStorage.getItem(key)??"";}catch{} });
  function edit(value){draft=value;try{if(value)sessionStorage.setItem(draftKey(),value);else sessionStorage.removeItem(draftKey());}catch{}}
  $effect(()=>{
    const id=threadKey, address=ref, canvas=!!canvasRef;
    revision;
    if(!id){messages=[];source="";resolved=false;issue="";loading=false;return;}
    let active=true, generation=0, retry;
    async function refresh(){
      const n=++generation;
      try {
        const read=canvas ? b.call("notes.slot",{id:address[1]}) : address ? b.call("notes.threads",{id:address[1]}) : b.call("threads.get",{id});
        const events=rowsOf(await read);
        if(!active || n!==generation)return;
        let root, replies, link, closed;
        if(canvas){
          const props=events.find(e=>e.slot)?.slot.props??{}, pin=address[2];
          root=props["menger.comment."+pin];
          if(root?.frame){
            const item=props["menger.canvas.frame."+root.frame] ?? props["menger.canvas"]?.frames?.find(f=>f.id===root.frame);
            root={...root,content:item?.content};
          } closed=!!props["menger.resolved."+pin];
          replies=Object.entries(props).filter(([k,v])=>k.startsWith("menger.reply."+pin+".") && typeof v?.text==="string").map(([,v])=>v).sort((a,b)=>a.at-b.at);
          link="#/note/"+address[1]+"?comment="+encodeURIComponent(pin);
        }else if(address){
          const t=events.find(e=>e.thread?.thread===address[2])?.thread;
          if(t)root={...t,text:t.question};
          closed=t?.resolved; replies=(t?.replies??[]).map(m=>({...m,text:m.body}));
          link="#/note/"+address[1]+"?thread="+encodeURIComponent(address[2]);
        }else{
          root=events.find(e=>e.thread)?.thread; closed=root?.resolved;
          replies=events.filter(e=>e.type==="message").map(e=>e.message);
          if(root)link=discussionHref(root);
        }
        home=isDirect(root?.anchor);
        if(!root)throw Error("This conversation is unavailable.");
        const follow=pinned || loading;
        messages=[root,...replies]; source=link; resolved=closed; issue="";
        await tick();
        if(active && n===generation && pane){
          if(!scrollRestored){
            let saved=null;try{saved=sessionStorage.getItem(scrollKey());}catch{}
            pane.scrollTop=saved===null?pane.scrollHeight:Number(saved);
            scrollRestored=true;rememberScroll();
          }else if(follow)pane.scrollTop=pane.scrollHeight;
        }
      }catch(e){if(active && n===generation){messages=[];source="";issue=e.message;}}
      finally{if(active && n===generation)loading=false;}
    }
    const changed=({content:e})=>{
      if(e?.type==="ready" || e?.type==="lagged" || (address ? (e?.slot?.id??e?.thread?.id??e?.id)===address[1] : e?.id===id))refresh();
    };
    const sub=address ? b.stream("notes.watch",{},changed) : b.stream("threads.watch",{},changed);
    sub.done.then(()=>{if(active)retry=setTimeout(()=>revision++,750);});
    refresh();
    return ()=>{active=false;clearTimeout(retry);sub.stop();};
  });
  function attach(files){
    const key=threadKey, note=ref?.[1];
    uploads.add(key,files,note?{note}:{},async(link,hash)=>{
      // A file in the empty thread's first message is attached once the thread exists.
      if(!key)composeFiles.push(hash);
      else if(!note)rowsOf(await b.call("media.attach",{thread:key,hash}));
      if(key===threadKey)edit(appendFile(draft,link));
    });
  }
  async function send(){
    if(busy || uploads.sending.has(threadKey) || !draft.trim() || resolved)return;
    const text=draft.trim(), id=threadKey;
    if(fresh && organization.name===undefined){writeIssue="Your organization is still loading. Send again in a moment.";return;}
    busy=true;writeIssue="";
    try{
      let answer, expected;
      if(fresh){
        const events=rowsOf(await b.call("threads.create",{anchor:DIRECT,text,org:organization.name || null}));
        const thread=events.find(e=>e.type==="thread")?.thread;
        if(!thread)throw Error("The service did not return the new thread.");
        for(const hash of composeFiles)rowsOf(await b.call("media.attach",{thread:thread.id,hash}));
        composeFiles=[];edit("");opened?.(thread.id);
        return;
      }else if(canvasRef){
        const key="menger.reply."+canvasRef[2]+"."+crypto.randomUUID();
        answer=await b.call("threads.canvas",{id:canvasRef[1],patch:{[key]:{text,at:Date.now(),...(name?{by:name}:{})}}});expected="props";
      }else if(noteRef){
        answer=await b.call("notes.reply",{id:noteRef[1],thread:noteRef[2],body:text});expected="replied";
      }else{
        answer=await b.call("threads.reply",{id,text});expected="message";
      }
      const events=rowsOf(answer);
      if(!events.some(e=>e.type===expected))throw Error(events.find(e=>e.message)?.message || "The reply could not be saved.");
      if(id===threadKey){edit("");pinned=true;revision++;input?.focus({preventScroll:true});}
    }catch(e){if(id===threadKey)writeIssue=e.message;}finally{busy=false;}
  }
  function rememberScroll(){
    if(!pane || !scrollRestored)return;
    pinned=pane.scrollHeight-pane.scrollTop-pane.clientHeight<48;
    try{if(pinned)sessionStorage.removeItem(scrollKey());else sessionStorage.setItem(scrollKey(),String(pane.scrollTop));}catch{}
  }
  function latest(){if(pane){pane.scrollTop=pane.scrollHeight;pinned=true;}}
  function timestamp(at){return at?new Date(at).toLocaleString(undefined,{dateStyle:"short",timeStyle:"short"}):"";}
</script>

<PillTable/>
<section class="chat" aria-label="Thread conversation" data-thread-conversation data-menu-thread={threadKey ? threadPage(threadKey) : undefined}>
  <header>
    {#if toggleRail}<button class="rail" aria-label={railHidden?"Show conversations":"Hide conversations"} aria-expanded={!railHidden} onclick={toggleRail}><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M9 5v14"/></svg></button>{/if}
    <div class="title" data-new-thread={fresh ? "" : undefined}>{fresh ? "New thread" : messages[0]?.text || label || "Conversation"}</div>
    {#if !fresh}<button aria-label="Conversation details" aria-controls={detailsId} aria-expanded={details} onclick={()=>details=!details}><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-10v1"/></svg></button>{/if}
  </header>
  <div id={detailsId} class="details-reveal" class:expanded={details} inert={!details}>
    <div class="details-clip">
      <aside aria-label="Conversation details">
        <strong>{label || "Conversation"}</strong>
        <p>{messages.length} {messages.length===1?"message":"messages"}</p>
        {#if source && !home}<a href={source}>Open original location ↗</a>{/if}
      </aside>
    </div>
  </div>
  <div class="body">
    <div class="column">
      <div class="scroll" bind:this={pane} onscroll={rememberScroll}>
        <div class="transcript" aria-live="polite">
          {#if issue}<p role="alert">{issue} <button onclick={()=>revision++}>Retry</button></p>
          {:else if loading}<p role="status">Loading conversation…</p>{/if}
          {#if messages[0]}<Source content={messages[0].content} note={ref?.[1]} quote={messages[0].quote ?? ""} anchor={messages[0].el ?? (noteRef || home ? null : messages[0].anchor)}/>{/if}
          {#each messages as m,i}
            <article class:own={!!(m.by && m.by===name || m.principal && m.principal===principal)} data-message={i}>
              <div class="meta"><strong>{m.by || "Unknown author"}</strong><time>{timestamp(m.at)}</time></div>
              <div class="message"><Words text={m.text ?? ""}/></div>
            </article>
          {/each}
        </div>
      </div>
      {#if !pinned && messages.length}<button class="latest" onclick={latest}>Jump to latest ↓</button>{/if}
      {#if fresh || source && !resolved}
        <div class="reply">
          <Composer bind:input autofocus={false} roomy value={draft} {edit} {send} choose={attach}
            fieldLabel={fresh ? "New thread" : "Reply"} submitLabel={fresh ? "Start thread" : "Send reply"} placeholder={fresh ? "Start a new thread…" : "Reply to this thread…"}
            disabled={busy} sending={uploads.sending.get(threadKey)} issue={writeIssue || uploads.errors.get(threadKey)}/>
        </div>
      {:else if resolved}<p class="closed">Resolved</p>{/if}
    </div>
  </div>
</section>

<style>
  .chat{display:flex;flex-direction:column;min-width:0;min-height:0;height:100%;background:var(--bg);color:var(--ink);font:var(--text-size)/1.5 var(--font-text)}
  header{display:flex;align-items:center;gap:10px}header{min-height:48px;padding:0 16px;border-bottom:1px solid var(--line)}
  .title{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:var(--weight-medium)}
  button{font:inherit;color:var(--ink);cursor:pointer;border:0;background:transparent;min-height:36px;padding:0 8px;border-radius:var(--radius-sm)}
  button:hover,button:global([data-sheet~=hover]){background:var(--hover)}button:focus-visible,a:focus-visible,button:global([data-sheet~=focus]){outline:2px solid var(--focus)}
  header svg{display:block;width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.6}
  .latest{align-self:center;flex:none;margin:3px 0;border:1px solid var(--line);background:var(--card);font-size:13px}
  .body,.column{display:flex;min-height:0;min-width:0;flex:1}.column{flex-direction:column}
  .scroll{min-height:0;overflow:auto;flex:1;overscroll-behavior:contain}.transcript,.reply,.closed{box-sizing:border-box;width:min(100%,784px);margin-inline:auto}
  .transcript{padding:20px 24px 40px;display:flex;flex-direction:column;gap:24px}article{max-width:100%;overflow-wrap:anywhere}
  article.own{align-self:flex-end;max-width:88%}.meta{display:flex;align-items:baseline;gap:8px;color:var(--muted);font-size:12px}.own .meta{justify-content:flex-end}
  .message{padding:2px 0}.own .message{padding:9px 14px;background:var(--hover);border-radius:var(--radius)}
  .message{min-width:0}
  .reply { width:min(calc(100% - 24px),736px); flex:none; margin-bottom:max(12px,env(safe-area-inset-bottom)); }
  .details-reveal{flex:none;display:grid;grid-template-rows:0fr;transition:grid-template-rows var(--m-small) var(--ease)}
  .details-reveal.expanded{grid-template-rows:1fr}
  .details-clip{min-height:0;overflow:clip}
  aside{box-sizing:border-box;max-height:35dvh;overflow:auto;padding:12px 16px;border-bottom:1px solid var(--line);background:var(--card);overflow-wrap:anywhere}
  aside p{margin:4px 0}aside p,.closed{color:var(--muted)}aside a{color:var(--accent)}
  @media(max-width:760px){header{padding:0 8px}.transcript{padding:16px}button{min-height:44px}}
  @media(prefers-reduced-motion:reduce){.details-reveal{transition:none}}
</style>

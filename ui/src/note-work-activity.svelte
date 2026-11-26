<script module>
  export const uses=["tickets.list","tickets.watch"];
  const done=["Complete","Canceled","Superseded"];
  const active=["Coding","In Review","Blocked"];
</script>
<script>
  import {bus} from "plexus-ui/host";
  let {parent:scope}=$props();
  const b=bus();
  let rows=$state([]),past=$state(false),error=$state(""),loading=$state(true);
  $effect(()=>{
    const parent=scope;
    rows=[]; error=""; loading=!!parent;
    if(!parent)return;
    let alive=true, sequence=0,timer;
    async function load(){
      const seq=++sequence;
      try{
        const items=[]; let at=0;
        for(;;){
          const r=await b.call("tickets.list",{parent,summary:true,limit:100,at,fields:["id","uid","parent","title","status","updated_unix"]});
          if(!alive || seq!==sequence)return;
          const events=(r.events??[]).flatMap(e=>e.items??[e]);
          const err=events.find(e=>["error","refused","forbidden"].includes(e.type));
          if(!r.ok || err)throw new Error(err?.message || r.message || "Could not load tickets.");
          const batch=events.filter(e=>e.type==="summary").map(e=>e.summary);
          items.push(...batch);at+=batch.length;
          if(!batch.length || !events.find(e=>e.type==="page")?.remaining)break;
        }
        rows=items.sort((a,b)=>b.updated_unix-a.updated_unix || a.id.localeCompare(b.id));error="";
      }catch(e){if(alive && seq===sequence)error=e.message;}
      finally{if(alive && seq===sequence)loading=false;}
    }
    const stream=b.stream("tickets.watch",{},event=>{
      if(!event.content?.type || ["watching","subscribed"].includes(event.content.type))return;
      if(!timer)timer=setTimeout(()=>{timer=null;load();},120);
    });
    load();return ()=>{alive=false;clearTimeout(timer);stream.stop();};
  });
  const now=$derived(rows.filter(r=>active.includes(r.status)));
  const next=$derived(rows.filter(r=>!active.includes(r.status) && !done.includes(r.status)));
  const history=$derived(rows.filter(r=>done.includes(r.status)));
  const displayStatus=s=>s==="Coding"?"In progress":s;
</script>
{#snippet tickets(list)}
  {#each list as t (t.uid)}
    <a class="row" href={"#/t/"+encodeURIComponent(t.uid)} ><i data-status={t.status}></i><span>{t.title}<small>{t.id}</small></span><em>{displayStatus(t.status)}</em></a>
  {/each}
{/snippet}
{#if scope}
  <section class="activity" aria-label={"Work in "+scope}>
    <div class="scope"><a href={"#/ticket/"+encodeURIComponent(scope)}>{scope}</a><span>{loading ? "Loading…" : now.length+" active"}</span></div>
    <div class="drawer">
      {#if error}<p role="alert">{error}</p>{/if}
      {@render tickets(now)}
      {#if next.length}<h4>Up next</h4>{@render tickets(next)}{/if}
      {#if history.length}<button class="history" aria-expanded={past} onclick={()=>past=!past}>Completed and closed · {history.length} {past?"▴":"▾"}</button>{#if past}{@render tickets(history)}{/if}{/if}
      {#if !loading && !error && !rows.length}<p>No tickets in this scope yet.</p>{/if}
    </div>
  </section>
{/if}
<style>
  .activity { color:var(--ws-dock-ink); font:12px/1.4 var(--sans); }
  button { color:inherit; background:none; border:0; cursor:pointer; font:inherit; }
  .head { display:flex; width:100%; min-height:30px; align-items:center; gap:7px; padding:3px 7px; text-align:left; }
  .dots { display:flex; gap:3px; } .dots:empty { display:none; }
  i[data-status] { display:inline-block; flex:none; width:7px; height:7px; border-radius:50%; background:var(--st-draft-fg); }
  i[data-status="Pending"] { background:var(--st-pending-fg); }
  i[data-status="Ready"] { background:var(--st-ready-fg); }
  i[data-status="Coding"] { background:var(--st-coding-fg); }
  i[data-status="In Review"] { background:var(--st-in-review-fg); }
  i[data-status="Complete"] { background:var(--st-complete-fg); }
  i[data-status="Blocked"] { background:var(--st-blocked-fg); }
  i[data-status="Canceled"] { background:var(--st-canceled-fg); }
  i[data-status="Superseded"] { background:var(--st-superseded-fg); }
  i[data-status="Epic"] { background:var(--st-epic-fg); }
  i[data-status="Doc"] { background:var(--st-doc-fg); }
  .caption { white-space:nowrap; } .latest { min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; color:var(--muted); }
  .head>span:last-child { margin-left:auto; } .drawer { max-height:183px; overflow:auto; overscroll-behavior:contain; padding:4px 8px 8px; border:1px solid var(--line); border-radius:6px; background:var(--bg); color:var(--ink); }
  .scope,.row { display:flex; gap:8px; align-items:baseline; } .scope { justify-content:space-between; font-weight:600; padding:3px 0; }
  a { color:inherit; } .row { padding:5px 2px; text-decoration:none; } .row:hover, .row:global([data-sheet~=hover]) { background:var(--sel); }
  .row em,.row small,.history,h4 { color:var(--muted); font-size:11px; font-style:normal; } .row em { margin-left:auto; white-space:nowrap; }
  .row small { display:block; } h4 { margin:6px 0 2px; } .history { padding:5px 0; }
  a:focus-visible,button:focus-visible,a:global([data-sheet~=focus]),button:global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:-2px; }
  .scope {font-size:12px;padding:6px 3px 9px;align-items:center;border-bottom:1px solid var(--line);}
  .scope a {font-weight:650;} .scope span {font-weight:400;color:var(--muted);}
  .drawer {max-height:none;overflow:visible;padding:3px 0;border:0;background:transparent;}
  .row {padding:8px 3px;border-bottom:1px solid var(--line);align-items:baseline;}
  .row span {min-width:0;overflow-wrap:anywhere;} .row small {padding-top:2px;} .history {padding:9px 3px;}
</style>

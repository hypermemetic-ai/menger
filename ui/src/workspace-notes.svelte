<script module>
  export const uses = ["ui.versions","ui.watch","notes.get","notes.list","notes.watch"];
</script>
<script>
  import {onMount,tick} from "svelte";
  import {bus,live} from "plexus-ui/host";
  import {untrack} from "svelte";
  let {note,workspace="",contextnav="",opentarget=""}=$props();
  const storageKey=untrack(()=>workspace ? workspace+".notes" : "");
  const saved=untrack(()=>{
    try{return JSON.parse(sessionStorage.getItem(storageKey)) || {};}catch{return {};}
  });

  const b=bus();
  let app=$state(null), problem=$state("");
  $effect(()=>{
    let generation=0;
    async function refresh(){
      const own=++generation;
      try {
        const reply=await b.call("ui.versions",{live:true});
        if(own!==generation)return;
        const version=reply.events?.find(row=>row.live && row.type==="version");
        if(!version)throw new Error(reply.message || "Could not load the note editor.");
        app=version.hash; problem="";
      } catch(e){if(own===generation) problem=e.message;}
    }
    const stream=b.stream("ui.watch",{},e=>{if(e.content?.type==="live")refresh();});
    refresh(); return ()=>{generation++;stream.stop();};
  });
  const context=live({snapshot:"notes.get",params:()=>({id:note}),when:()=>!!note,key:"id"});
  const org=$derived(context.rows.find(r=>r.id===note)?.org);
  let query=$state(typeof saved.query==="string" ? saved.query : "");
  const notes=live({snapshot:"notes.list",params:()=>({query:query.trim()||null,limit:1000}),debounce_ms:120,changes:"notes.watch",changes_params:{},key:"id",
    on:{created:"upsert:note",updated:"upsert:note",renamed:"upsert:note",deleted:"remove:id"}});
  let choice=$state(typeof saved.choice==="string" ? saved.choice : null);
  let picking=$state(saved.picking===true), tab=$state(saved.tab==="Slot" ? "Slot" : "Note"), width=$state(0);
  $effect(()=>{
    const snapshot=JSON.stringify({query,choice,picking,tab});
    if(storageKey)try{sessionStorage.setItem(storageKey,snapshot);}catch{/* storage unavailable */}
  });

  const rows=$derived(notes.rows.filter(r=>r.id && r.title!=null && (!org || r.org===org) && query.trim().toLocaleLowerCase().split(/\s+/).every(word=>r.title.toLocaleLowerCase().includes(word))));
  const selected=$derived(choice ?? note);
  function open(id){choice=id;picking=false;tab="Note";}
  $effect(()=>{
    if(!opentarget)return;
    const [,id]=JSON.parse(opentarget);if(id)untrack(()=>open(id));
  });
  let surface;
  onMount(()=>{
    const host=surface;
    function navigate(e){if(e.detail==="browse"){picking=true;tick().then(()=>surface.querySelector("aside input")?.focus());}
      else {picking=false;tab=e.detail==="slot"?"Slot":"Note";tick().then(()=>{const el=surface.querySelector(tab==="Slot"?".own-slot":".paper");el?.focus({preventScroll:true});});}}
    host?.addEventListener("workspace-navigate",navigate);
    return ()=>host?.removeEventListener("workspace-navigate",navigate);
  });
</script>
<section bind:this={surface} class="notes" aria-label="Notes workspace" data-picking={picking} data-tab={tab} bind:clientWidth={width}>
  {#if app}<div data-slot="workspace-image-zoom" data-component="image-zoom" data-version={app}></div>{/if}
  <header><h2>Notes</h2>
    <button class="browse" aria-expanded={picking} onclick={()=>picking=!picking}>Browse notes</button>
    <div class="mobile-tabs" role="group" aria-label="Note panes">
      {#each ["Note","Slot"] as name}<button aria-pressed={tab===name && !picking} onclick={()=>{tab=name;picking=false;}}>{name}</button>{/each}
    </div>
  </header>
  <div class="panes">
    <aside aria-label="Browse notes">
      <input type="search" aria-label="Filter note titles" placeholder="Filter note titles" bind:value={query}/>
      {#each rows as item (item.id)}
        <button class="entry" aria-pressed={item.id===selected} onclick={()=>open(item.id)}>{item.title || "Untitled"}</button>
      {:else}<p>{notes.message || (notes.status==="pending"?"Loading notes…":"No matching notes.")}</p>{/each}
    </aside>
    <div tabindex="-1" class="paper" role="region" aria-label="Note editor">
      {#if app && selected}{#key selected}<div data-slot="workspace-editor" data-component="editor-body" data-version={app} data-id={selected} data-kind="note"></div>{/key}
      {:else if problem}<p role="alert">{problem}</p>{/if}
    </div>
    <section tabindex="-1" class="own-slot" aria-label="Selected note’s slot">
      {#if selected && app && (width>=610 || tab==="Slot")}
        {#key selected}
          <div data-slot="selected-build" data-component="slot-build-marks" data-note={selected}></div>
          <div class="native-slot" data-slot="selected-slot" data-component="workspace-note-slot" data-note={selected}></div>
        {/key}
      {/if}
    </section>
  </div>
</section>
<style>
  .notes { position:absolute; inset:0; container:notes / inline-size; box-sizing:border-box; display:flex; flex-direction:column; border:1px solid var(--line); border-radius:8px; overflow:hidden; background:var(--bg); color:var(--ink); font:13px/1.45 var(--sans); }
  header { display:flex; align-items:center; justify-content:space-between; min-height:30px; padding:0 11px; border-bottom:1px solid var(--line); background:var(--panel); }
  h2 { margin:0; font:600 13px/1.3 var(--sans); } button,input { font:inherit; color:inherit; }
  button { background:none; border:0; cursor:pointer; } .browse { display:none; font-size:12px; }
  .panes { flex:1; min-height:0; display:grid; grid-template-columns:minmax(0,34%) minmax(0,1fr); }
  aside,.paper { min-width:0; min-height:0; overflow:auto; overscroll-behavior:contain; scrollbar-width:thin; }
  aside { padding:8px; border-right:1px solid var(--line); }
  input { display:block; width:100%; box-sizing:border-box; margin-bottom:8px; padding:5px 8px; background:var(--bg); border:1px solid var(--line); border-radius:6px; }
  .entry { display:block; width:100%; text-align:left; padding:6px 8px; border:1px solid transparent; border-radius:5px; overflow-wrap:anywhere; }
  .entry:hover, .entry:global([data-sheet~=hover]) { background:var(--panel); } .entry[aria-pressed=true], .entry:global([data-sheet~=checked]) { background:var(--sel); border-color:var(--accent); }
  .paper { padding:12px clamp(10px,2.3cqw,24px) 24px; }
  button:focus-visible,input:focus-visible,button:global([data-sheet~=focus]),input:global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:-2px; }
  header { gap:8px; justify-content:flex-start; }
  .mobile-tabs { margin-left:auto; display:none; }
  .mobile-tabs button,.browse { min-height:28px; border-radius:4px; font-size:12px; }
  .mobile-tabs button[aria-pressed=true] { background:var(--sel); }
  .panes { position:relative; grid-template-columns:minmax(140px,18%) minmax(0,38fr) minmax(0,44fr); }
  .own-slot { min-width:0; min-height:0; overflow:auto; border-left:1px solid var(--line); display:flex; flex-direction:column; }
  .native-slot { flex:1; min-height:0; min-width:0; }
  .native-slot :global(.note-slot) { padding:6px; gap:5px; }
  @container notes (max-width:919px) {
    .panes { grid-template-columns:minmax(0,43fr) minmax(0,57fr); }
    .browse { display:inline-block; }
    aside { display:none; }
    .notes[data-picking=true] aside { display:block; position:absolute; inset:0 auto 0 0; width:min(75%,260px); box-sizing:border-box; background:var(--bg); z-index:3; }
  }
  @container notes (max-width:609px) {
    .panes { display:flex; } .mobile-tabs { display:flex; }
    .paper,.own-slot { flex:1; border:0; }
    .notes[data-tab=Note] .own-slot,.notes[data-tab=Slot] .paper { display:none; }
    .notes[data-picking=true] aside { width:100%; }
  }
</style>

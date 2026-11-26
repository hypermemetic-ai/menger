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
  const names=["Browse","Note","Slot"];
  const minimum={Browse:152,Note:272,Slot:240};
  const gutter=12;
  let width=$state(0), surface, strip;
  let active=$state(names.includes(saved.active) ? saved.active : saved.picking ? "Browse" : saved.tab==="Slot" ? "Slot" : (saved.choice || note ? "Note" : "Browse"));
  let closed=$state(names.filter(name=>name!==active && saved.closed?.includes(name)));
  let weights=$state({Browse:.16,Note:.47,Slot:.37});
  for(const name of names)if(Number.isFinite(saved.weights?.[name]) && saved.weights[name]>=0)weights[name]=saved.weights[name];

  const visible=$derived.by(()=>{
    const order=[active,...["Note","Slot","Browse"].filter(name=>name!==active && !closed.includes(name))];
    const fit=[order[0]];
    let used=minimum[order[0]];
    for(const name of order.slice(1)){
      if(used+gutter+minimum[name]<=width){fit.push(name);used+=gutter+minimum[name];}
    }
    return names.filter(name=>fit.includes(name));
  });
  const sizes=$derived.by(()=>{
    if(visible.length===1)return {[visible[0]]:width};
    const spare=width-(visible.length-1)*gutter-visible.reduce((sum,n)=>sum+minimum[n],0);
    const total=visible.reduce((sum,n)=>sum+weights[n],0);
    return Object.fromEntries(visible.map(n=>[n,minimum[n]+spare*(total ? weights[n]/total : 1/visible.length)]));
  });
  let slotOpened=$state(false);
  $effect(()=>{if(width>0 && visible.includes("Slot"))slotOpened=true;});
  const rows=$derived(notes.rows.filter(r=>r.id && r.title!=null && (!org || r.org===org) && query.trim().toLocaleLowerCase().split(/\s+/).every(word=>r.title.toLocaleLowerCase().includes(word))));
  const selected=$derived(choice ?? note);
  $effect(()=>{
    const snapshot=JSON.stringify({query,choice,active,closed,weights});
    if(storageKey)try{sessionStorage.setItem(storageKey,snapshot);}catch{/* storage unavailable */}
  });
  function show(name){closed=closed.filter(n=>n!==name);active=name;}
  function hide(name){
    if(visible.length<2)return;
    if(active===name)active=visible.find(n=>n!==name && n==="Note") ?? visible.find(n=>n!==name);
    closed=[...closed,name];
  }
  function open(id){choice=id;show("Note");}
  $effect(()=>{
    if(!opentarget)return;
    const [,id]=JSON.parse(opentarget);if(id)untrack(()=>open(id));
  });
  onMount(()=>{
    const host=surface;
    function navigate(e){
      const name=e.detail==="browse"?"Browse":e.detail==="slot"?"Slot":"Note";
      show(name);
      tick().then(()=>surface.querySelector({Browse:"aside input",Note:".paper",Slot:".own-slot"}[name])?.focus({preventScroll:true}));
    }
    host.addEventListener("workspace-navigate",navigate);
    return ()=>host.removeEventListener("workspace-navigate",navigate);
  });

  let drag=$state(null);
  function pair(left){
    const right=visible[visible.indexOf(left)+1];
    return {left,right,l:sizes[left],r:sizes[right],weight:weights[left]+weights[right]};
  }
  function resize(pair,delta){
    const {left,right,l,r,weight}=pair;
    if(l+delta<minimum[left]-8){hide(left);return true;}
    if(r-delta<minimum[right]-8){hide(right);return true;}
    const spare=l+r-minimum[left]-minimum[right];
    if(spare>0){
      const share=Math.max(0,Math.min(1,(l+delta-minimum[left])/spare));
      weights[left]=weight*share;weights[right]=weight*(1-share);
    }
    return false;
  }
  function start(ev,left){
    if(ev.button!==0 || drag)return;
    ev.preventDefault();ev.currentTarget.focus();
    strip.setPointerCapture(ev.pointerId);
    drag={...pair(left),x:ev.clientX,id:ev.pointerId};
  }
  function end(ev){if(drag?.id===ev.pointerId){drag=null;if(strip.hasPointerCapture(ev.pointerId))strip.releasePointerCapture(ev.pointerId);}}
  function move(ev){if(drag?.id===ev.pointerId && resize(drag,ev.clientX-drag.x))end(ev);}
  function key(ev,left){
    const p=pair(left);
    if(ev.key==="Home")hide(left);
    else if(ev.key==="End")hide(p.right);
    else if(ev.key==="ArrowLeft" || ev.key==="ArrowRight")resize(p,(ev.key==="ArrowLeft"?-1:1)*24);
    else return;
    ev.preventDefault();
  }
</script>
{#snippet divider(left)}
  {@const right=visible[visible.indexOf(left)+1]}
  {#if visible.includes(left) && right}
    <div class="divider" role="separator" tabindex="0" aria-orientation="vertical" aria-label={left+" and "+right+" pane widths"}
      aria-valuemin={minimum[left]} aria-valuemax={Math.round(sizes[left]+sizes[right]-minimum[right])} aria-valuenow={Math.round(sizes[left])}
      onpointerdown={ev=>start(ev,left)} onkeydown={ev=>key(ev,left)}></div>
  {/if}
{/snippet}
<section bind:this={surface} class="notes" aria-label="Notes workspace">
  {#if app}<div data-slot="workspace-image-zoom" data-component="image-zoom" data-version={app}></div>{/if}
  <header><h2>Notes</h2>
    <div class="switches" role="group" aria-label="Visible panes">
      {#each names as name}
        <button class:browse={name==="Browse"} aria-pressed={visible.includes(name)} disabled={visible.length===1 && visible[0]===name}
          onclick={()=>visible.includes(name)?hide(name):show(name)}>{name}</button>
      {/each}
    </div>
  </header>
  <div class="panes" bind:this={strip} bind:clientWidth={width} class:dragging={!!drag}
    onpointermove={move} onpointerup={end} onpointercancel={end} onlostpointercapture={end}>
    <aside hidden={!visible.includes("Browse")} style:width={sizes.Browse+"px"} aria-label="Browse notes">
      <input type="search" aria-label="Filter note titles" placeholder="Filter note titles" bind:value={query}/>
      {#each rows as item (item.id)}
        <button class="entry" aria-pressed={item.id===selected} onclick={()=>open(item.id)}>{item.title || "Untitled"}</button>
      {:else}<p>{notes.message || (notes.status==="pending"?"Loading notes…":"No matching notes.")}</p>{/each}
    </aside>
    {@render divider("Browse")}
    <div hidden={!visible.includes("Note")} style:width={sizes.Note+"px"} tabindex="-1" class="paper" role="region" aria-label="Note editor">
      {#if app && selected}{#key selected}<div data-slot="workspace-editor" data-component="editor-body" data-version={app} data-id={selected} data-kind="note"></div>{/key}
      {:else if problem}<p role="alert">{problem}</p>{/if}
    </div>
    {@render divider("Note")}
    <section hidden={!visible.includes("Slot")} style:width={sizes.Slot+"px"} tabindex="-1" class="own-slot" aria-label="Selected note’s slot">
      {#if selected && app && slotOpened}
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
  button { background:none; border:0; cursor:pointer; }
  .panes { flex:1; min-height:0; display:flex; }
  aside,.paper { min-width:0; min-height:0; overflow:auto; overscroll-behavior:contain; scrollbar-width:thin; }
  aside { padding:8px; border-right:1px solid var(--line); }
  input { display:block; width:100%; box-sizing:border-box; margin-bottom:8px; padding:5px 8px; background:var(--bg); border:1px solid var(--line); border-radius:6px; }
  .entry { display:block; width:100%; text-align:left; padding:6px 8px; border:1px solid transparent; border-radius:5px; overflow-wrap:anywhere; }
  .entry:hover, .entry:global([data-sheet~=hover]) { background:var(--panel); } .entry[aria-pressed=true], .entry:global([data-sheet~=checked]) { background:var(--sel); border-color:var(--accent); }
  .paper { padding:12px clamp(10px,2.3cqw,24px) 24px; }
  button:focus-visible,input:focus-visible,button:global([data-sheet~=focus]),input:global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:-2px; }
  .notes { border:0; border-radius:0; background:var(--ws-window,var(--bg)); }
  header { gap:8px; padding-inline:8px; background:transparent; border:0; }
  .switches { display:flex; gap:2px; }
  .switches button { min-height:26px; padding:2px 8px; font-size:12px; border-radius:4px; color:var(--muted); }
  .switches button[aria-pressed=true] { background:var(--panel); color:var(--ink); box-shadow:inset 0 -2px var(--accent); }
  .switches button:disabled { opacity:1; cursor:default; }
  .panes { display:flex; margin:3px 8px 8px; }
  .panes > :is(aside,.paper,.own-slot) { box-sizing:border-box; flex:none; background:var(--bg); border:1px solid var(--line); border-radius:8px; box-shadow:0 2px 4px var(--shadow); }
  .panes > [hidden] { display:none; }
  .divider { flex:0 0 12px; display:grid; place-items:center; cursor:col-resize; touch-action:none; outline-offset:-2px; }
  .divider::after { content:""; width:3px; height:28px; background:var(--line); border-radius:3px; }
  .divider:hover::after,.divider:focus-visible::after { background:var(--accent); }
  .dragging { cursor:col-resize; user-select:none; }
  .own-slot { min-width:0; min-height:0; overflow:auto; display:flex; flex-direction:column; }
  .native-slot { flex:1; min-height:0; min-width:0; }
  .native-slot :global(.note-slot) { padding:6px; gap:5px; }
</style>

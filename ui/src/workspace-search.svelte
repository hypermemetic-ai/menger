<script module>
  export const uses=["ui.versions","ui.watch","notes.list"];
</script>
<script>
  import {bus,live} from "plexus-ui/host";
  let {query=""}=$props();
  const b=bus();
  let app=$state(""),problem=$state(""),term=$state(""),archived=$state(false);
  $effect(()=>{
    const next=query.trim();if(!next){term="";return;}
    const timer=setTimeout(()=>{term=next;},160);return ()=>clearTimeout(timer);
  });
  $effect(()=>{
    let seq=0;
    async function load(){
      const n=++seq;
      try{const r=await b.call("ui.versions",{live:true});
        if(n!==seq)return;
        const current=r.events?.find(v=>v.type==="version" && v.live);
        if(!current)throw new Error(r.message || "Search could not load.");
        app=current.hash;problem="";
      }catch(e){if(n===seq)problem=e.message;}
    }
    const stream=b.stream("ui.watch",{},e=>{if(e.content?.type==="live")load();});
    load();return ()=>{seq++;stream.stop();};
  });
  let count=$state(12);
  $effect(()=>{void term;count=12;});
  const notes=live({snapshot:"notes.list",params:()=>({query:term,limit:count+1}),key:"id",when:()=>!!term});
  function archive(e){
    if(!e.target.matches('input[data-action="archived"]'))return;
    e.stopPropagation();archived=e.target.checked;
  }
</script>
{#if term}
  <div class="results" onchangecapture={archive}>
    {#if problem}<p role="alert">{problem}</p>{:else if app}
      <div data-slot="ticket-search-results" data-component="search-page" data-version={app} data-q={term} data-include={archived?"archived":undefined}></div>
    {/if}
    <section aria-label="Note titles">
      <h3>Note titles</h3>
      {#if notes.status==="error" || notes.status==="refused"}<p role="alert">{notes.message}</p>
      {:else if notes.status==="pending"}<p>Searching notes…</p>
      {:else}
        {#each notes.rows.slice(0,count) as item (item.id)}<a href={"#/note/"+encodeURIComponent(item.id)}>{item.title || "Untitled note"}</a>
        {:else}<p>No matching note titles.</p>{/each}
        {#if notes.rows.length>count}<button onclick={()=>count+=12}>More notes</button>{/if}
      {/if}
    </section>
  </div>
{/if}
<style>
  .results {container:search-results / inline-size;}
  .results :global(.search-page) {padding:8px 0;}
  .results :global(.search-page .sp-grid) {grid-template-columns:minmax(0,1fr) minmax(0,1.5fr);gap:10px;}
  @container search-results (max-width:740px) {.results :global(.search-page .sp-grid) {grid-template-columns:minmax(0,1fr);}}
  section {margin:8px 0;padding:8px 12px;border:1px solid var(--line);border-radius:var(--radius);background:var(--panel);}
  h3 {margin:0 0 5px;font:600 13px/1.4 var(--sans);}
  a {display:block;padding:6px 0;color:var(--ink);overflow-wrap:anywhere;}
  p {margin:4px 0;color:var(--muted);} button {font:inherit;}
</style>

<script module>
  export const uses=["ui.versions","ui.watch","ui.routes.list"];
  const workPages=["board","queue","ready","waves","filters","new","bulk"];
  const labels={new:"New ticket",bulk:"Bulk edit",orgs:"Organizations",ready:"Ready to start"};
  function destinations(routes) {
    // The same argument-free, canonical pages that Menger's Pages menu can open.
    const candidates=Object.entries(routes).filter(([href,c])=>typeof c==="string" && href.startsWith("#/") &&
      !href.split("/").some(s=>s.startsWith(":")) && !/^#\/(rhx|sv)(\/|$)/.test(href));
    const rank=href=>{const n=workPages.indexOf(href.slice(2));return n<0 ? 99 : n;};
    candidates.sort(([a],[b])=>rank(a)-rank(b) || a.localeCompare(b));
    const seen=new Set(), result=[];
    for(const [href,component] of candidates){
      if(seen.has(component))continue;
      seen.add(component);
      if(href==="#/" || href==="#/search")continue;
      const key=href.slice(2).replace(/\/$/,""), words=key.replace(/[-_/]+/g," ");
      result.push({href,work:workPages.includes(key),name:labels[key] ?? words.charAt(0).toUpperCase()+words.slice(1)});
    }
    return result;
  }
</script>
<script>
  import {bus,live} from "plexus-ui/host";
  import {untrack} from "svelte";
  let {workspace=""}=$props();
  const key=untrack(()=>workspace ? workspace+".pageGroups" : "");
  const saved=untrack(()=>{try{return JSON.parse(sessionStorage.getItem(key)) || {};}catch{return {};}});
  let groups=$state({ticket:saved.ticket!==false,other:saved.other!==false});
  $effect(()=>{const value=JSON.stringify(groups);if(key)try{sessionStorage.setItem(key,value);}catch{}});
  const b=bus();
  const overrides=live({snapshot:"ui.routes.list",params:{},changes:"ui.watch",key:"pattern",on:{route_changed:"upsert:."}});
  let manifest=$state(null), error=$state(""), query=$state("");
  $effect(()=>{
    let n=0;
    async function read(){
      const id=++n;
      try{
        const r=await b.call("ui.versions",{live:true});
        const version=r.events?.find(x=>x.live && x.type==="version")?.hash;
        if(!/^[a-f0-9]{64}$/.test(version ?? ""))throw new Error("The live page list is unavailable.");
        const asset=await fetch("/app/"+version+"/manifest.json");
        if(!asset.ok)throw new Error("Could not load the live page list.");
        const next=await asset.json();if(id===n){manifest=next;error="";}
      }catch(e){if(id===n)error=e.message;}
    }
    const stream=b.stream("ui.watch",{},ev=>{if(ev.content?.type==="live")read();});
    read();return ()=>{n++;stream.stop();};
  });
  const pages=$derived.by(()=>{
    const routes={...manifest?.routes};
    for(const row of overrides.rows){
      if(typeof row.pattern!=="string")continue;
      if(row.component && (!manifest?.components || row.component in manifest.components))routes[row.pattern]=row.component;
    }
    return destinations(routes).filter(x=>x.name.toLowerCase().includes(query.trim().toLowerCase()));
  });
</script>
<div class="destinations">
  <input type="search" bind:value={query} placeholder="Find a page" aria-label="Filter Menger pages"/>
  {#each [true,false] as work}
    {@const group=pages.filter(x=>x.work===work)}
    {@const id=work?"ticket":"other"}
    {#if group.length}
      <section aria-label={work?"Ticket pages":"Other pages"}>
        <h3><button aria-expanded={groups[id]} onclick={()=>groups[id]=!groups[id]}>{work?"Ticket pages":"Other pages"} <span aria-hidden="true">{groups[id]?"−":"+"}</span></button></h3>
        <div hidden={!groups[id]}>
        {#each group as page (page.href)}<a href={page.href}>{page.name}</a>{/each}</div>
      </section>
    {/if}
  {/each}
  {#if !pages.length}<p role="status">{error || (manifest?"No matching pages.":"Loading pages…")}</p>{/if}
</div>
<style>
  .destinations { font:12px/1.35 var(--sans); color:var(--ws-dock-ink); }
  input { width:100%; box-sizing:border-box; margin:2px 0 4px; padding:6px 7px; background:var(--bg); border:1px solid var(--line); border-radius:5px; font:inherit; color:var(--ink); }
  h3 { margin:8px 7px 3px; font:600 10px/1.4 var(--sans); color:var(--muted); }
  h3 {margin:4px 0 1px;}
  h3 button {display:flex;align-items:center;justify-content:space-between;width:100%;padding:6px 7px;text-align:left;color:inherit;background:none;border:0;border-radius:4px;font:inherit;cursor:pointer;}
  h3 button:hover, h3 button:global([data-sheet~=hover]) {background:var(--ws-dock-selected);}
  h3 button:focus-visible, h3 button:global([data-sheet~=focus]) {outline:2px solid var(--focus);outline-offset:-2px;}
  a { display:block; padding:5px 7px; border-radius:4px; text-decoration:none; color:inherit; }
  a:hover { background:var(--ws-dock-selected); } a:focus-visible,input:focus-visible { outline:2px solid var(--focus); outline-offset:-2px; }
  p { margin:6px; color:var(--muted); }
</style>

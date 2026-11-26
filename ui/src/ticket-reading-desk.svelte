<script module>
  export const uses = ["ui.versions","ui.watch","tickets.list","tickets.get","tickets.watch","tickets.search"];
  const changes = { amended: "upsert:ticket", status_changed: "upsert:ticket", updated: "upsert:ticket",
    severity_changed: "upsert:ticket", kind_changed: "upsert:ticket", parent_changed: "upsert:ticket", revision_restored: "upsert:ticket", deleted: "upsert:." };
</script>

<script>
  import {onMount} from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { tick,untrack } from "svelte";

  let {workspace="",contextnav="",opentarget=""}=$props();
  const storageKey=untrack(()=>workspace ? workspace+".tickets" : "");
  const saved=untrack(()=>{
    try{return JSON.parse(sessionStorage.getItem(storageKey)) || {};}catch{return {};}
  });
  const b = bus();
  let app = $state(null);
  let versionError = $state("");
  $effect(() => {
    let generation = 0;
    async function readVersion() {
      const request = ++generation;
      try {
        const reply = await b.call("ui.versions", {live:true});
        if (request !== generation) return;
        const version = reply.events?.find(v => v.type === "version" && v.live);
        if (!reply.ok || !version) throw new Error(reply.message || "The live interface is unavailable.");
        app = version.hash;
        versionError = "";
      } catch (err) { if (request === generation) versionError = err.message; }
    }
    const stream = b.stream("ui.watch", {}, event => {
      if (event.content?.type === "live") readVersion();
    });
    readVersion();
    return () => { generation++; stream.stop(); };
  });
  let view = $state(["Open","Closed","All","Tree"].includes(saved.view) ? saved.view : "Open");
  let query = $state(typeof saved.query==="string" ? saved.query : "");
  let choice = $state(typeof saved.choice==="string" ? saved.choice : null);
  let rows = $state([]);
  let hasMore = $state(false);
  let pages = $state(1);
  let problem = $state("");
  let searching = $state(false);
  let revision = $state(0);
  let counts = $state({});
  const filters = {Open:"not (category done or category dropped)", Closed:"(category done or category dropped)", All:""};
  const selected = $derived(choice ?? rows[0]?.uid ?? rows[0]?.id);
  const fields = ["id","uid","title","kind","status","severity","updated_unix"];
  function changeView(next) {
    view = next; pages = 1;
    if (next === "Tree") query = "";
    else choice = null;
  }
  function search(event) {
    query = event.currentTarget.value;
    if (view === "Tree") view = "All";
    pages = 1; choice = null;
  }
  $effect(() => {
    let timer;
    const stream = b.stream("tickets.watch", {}, event => {
      if (!event.content?.type || ["watching","subscribed","error"].includes(event.content.type)) return;
      if (!timer) timer = setTimeout(() => { timer = null; revision++; }, 250);
    });
    return () => {clearTimeout(timer); stream.stop();};
  });
  async function eventsOf(request) {
    const result = await request;
    const events = (result.events ?? []).flatMap(e => e.items ?? [e]);
    const err = events.find(e => e.type === "error" || e.type === "refused");
    if (!result.ok || err) throw new Error(err?.message || result.message || "Could not read tickets.");
    return events;
  }
  $effect(() => {
    void revision;
    let active = true;
    Promise.all(["Open","Closed"].map(async mode => {
      const events = await eventsOf(b.call("tickets.list",{filter:filters[mode],fields:["id"],summary:true,limit:0}));
      return events.find(e => e.type === "page")?.remaining;
    })).then(([open,closed]) => { if (active && open != null && closed != null) counts = {Open:open,Closed:closed,All:open+closed}; })
      .catch(() => { if (active) counts = {}; });
    return () => { active = false; };
  });
  $effect(() => {
    const scope=view, text=query.trim(), number=pages;
    void revision;
    if (scope === "Tree") return;
    let active=true;
    const timer=setTimeout(async () => {
      searching=true;
      try {
        const gathered=[];
        let offset=0, more=false;
        for(let i=0; i<number; i++) {
          const events=text
            ? await eventsOf(b.call("tickets.search",{query:text,filter:filters[scope] || null,limit:24,offset,order:"recent"}))
            : await eventsOf(b.call("tickets.list",{filter:(filters[scope]+" · order changed").trim(),fields,summary:true,limit:24,at:offset}));
          if (!active) return;
          const batch=events.filter(e => e.type === (text?"hit":"summary")).map(e => e.summary);
          gathered.push(...batch);
          const end=events.find(e => e.type === (text?"searched":"page"));
          more=text ? end?.next != null : end?.remaining > 0;
          if (!more || !batch.length) break;
          offset=text ? end.next : offset+batch.length;
        }
        rows=gathered; hasMore=more; problem="";
      } catch (err) { if(active) { problem=err.message;rows=[];hasMore=false; } }
      finally { if(active) searching=false; }
    }, text ? 150 : 0);
    return () => { active=false;clearTimeout(timer); };
  });
  function shortDate(seconds) {
    return new Date(seconds*1000).toLocaleDateString(undefined,{month:"short",day:"numeric",year:"numeric"});
  }
  const detail = live({snapshot:"tickets.get", params:() => ({id:selected}), when:() => !!selected, key:"id"});
  const resolved = $derived(detail.rows.find(t => (t.uid === selected || t.id === selected || t.address === selected) && t.title != null));
  // The route resolves a UID once, then follows the ticket by the key carried on watch events.
  const named = live({snapshot:"tickets.get", params:() => ({id:resolved?.id}), when:() => !!resolved, changes:"tickets.watch", key:"id", on:changes});
  const collision = $derived(named.rows.some(t => Array.isArray(t.choices) || Array.isArray(t.candidates)));
  const bodyKey = $derived(collision ? resolved?.address : resolved?.id);
  const gone = $derived(!!resolved && named.rows.some(t => t.ids?.includes(resolved.id)));
  const current = $derived(gone ? null : named.rows.find(t => resolved && t.uid === resolved.uid && t.title != null) ?? resolved);
  let reader, searchField, panes;
  let split=$state(Number.isFinite(saved.split) ? Math.max(29,Math.min(58,saved.split)) : 39);
  let lastList=$state(["Open","Closed","All"].includes(saved.lastList) ? saved.lastList : "Open");
  function browse(mode) {
    reading=false;
    if (view === mode) return;
    const keep=choice ?? selected;
    changeView(mode);
    choice=keep;
    if (mode !== "Tree") lastList=mode;
  }
  async function focusSearch() {
    browse(view === "Tree" ? lastList : view);
    await tick();
    searchField?.focus();
  }
  function resize(event) {
    const el=event.currentTarget;
    if (!el.hasPointerCapture(event.pointerId)) return;
    const bounds=panes.getBoundingClientRect();
    split=Math.max(29, Math.min(58, Math.round(100*(event.clientX-bounds.left)/bounds.width)));
  }
  function sizeKey(event) {
    const positions={ArrowLeft:split-2,ArrowRight:split+2,Home:29,End:58};
    if (!(event.key in positions)) return;
    event.preventDefault();split=Math.max(29,Math.min(58,positions[event.key]));
  }
  async function showFamily() {
    reading=true;
    await tick();
    const family=reader?.querySelector(".relations");
    family?.focus({preventScroll:true});
    family?.scrollIntoView({block:"nearest"});
  }
  let reading = $state(saved.reading===true);
  $effect(()=>{
    const snapshot=JSON.stringify({view,query,choice,reading,lastList,split});
    if(storageKey)try{sessionStorage.setItem(storageKey,snapshot);}catch{/* storage unavailable */}
  });

  async function openTicket(id) {
    choice = id; reading = true;
    await tick();
    if (reader) { reader.scrollTop = 0; reader.focus({preventScroll:true}); }
  }
  function selectFromTree(event) {
    if (event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const link = event.target.closest?.("a[href]");
    const route = link?.hash.match(/^#\/(?:sv\/)?(t|ticket)\/([^/?#]+)/);
    if (!route) return;
    event.preventDefault(); event.stopPropagation();
    openTicket(decodeURIComponent(route[2]));
  }
  $effect(()=>{
    if(!opentarget)return;
    const [,id]=JSON.parse(opentarget);if(id)untrack(()=>openTicket(id));
  });
  let surface;
  onMount(()=>{
    const host=surface;
    function navigate(e){if(e.detail==="tree")browse("Tree");
      if(e.detail==="find")focusSearch();
      if(e.detail==="family" && current)showFamily();}
    host?.addEventListener("workspace-navigate",navigate);
    return ()=>host?.removeEventListener("workspace-navigate",navigate);
  });
</script>

{#snippet statusBadge(status)}
  <span class="status" data-status={status}>{status}</span>
{/snippet}
{#snippet severityBars(value)}
  <span class="sev" data-severity={value}>
    <span class="bars" aria-hidden="true"><i></i><i></i><i></i></span>{value}
  </span>
{/snippet}
<div class="ticket-palette">
<section bind:this={surface} class="desk" aria-label="Ticket reading desk" data-reading={reading}>
  <div class="workspace">
    <div class="window">
      <header class="mast"><h2>Tickets</h2><span class="location">{current?.id ?? ""}</span>
        <nav hidden={contextnav==="open"} class="local-tools" aria-label="Ticket navigation">
          <button aria-pressed={view==="Tree"} aria-label="Ticket tree" onclick={()=>browse(view==="Tree" ? lastList : "Tree")}>Tree</button>
          <button title="Find a ticket" aria-label="Search tickets" onclick={focusSearch}>Find</button>
          <button disabled={!current} aria-label="Related tickets" onclick={showFamily}>Family</button>
        </nav>
        <div class="switch" aria-label="Ticket view" role="group">
          <button aria-pressed={!reading} onclick={()=>reading=false}>Browse</button>
          <button aria-pressed={reading} disabled={!selected} onclick={()=>openTicket(selected)}>Read</button>
        </div>
      </header>
      <div class="panes" bind:this={panes} style:--split={split+"%"}>
    <section class="index" aria-label="Browse tickets">
      <div class="tools">
        <input bind:this={searchField} aria-label="Search tickets" type="search" placeholder="Search ID, title, or text" value={query} oninput={search}/>
        <div class="views" role="group" aria-label="Ticket list">
          {#each ["Open","Closed","All"] as mode}
            <button aria-pressed={view===mode} onclick={() => { changeView(mode); lastList=mode; }}>{mode}{#if counts[mode]!=null}<small>{counts[mode]}</small>{/if}</button>
          {/each}
        </div>
      </div>
      {#if view === "Tree"}
        <div class="tree" onclickcapture={selectFromTree}>
          {#if app}<div data-slot="desk-tree" data-component="nav-tree-sv" data-version={app} data-current={current?.id} data-filter="· order code"></div>{:else}<p class="message">{versionError || "Loading tree…"}</p>{/if}
        </div>
      {:else}
        <div class="results" aria-label={view+" tickets"} aria-busy={searching}>
          {#each rows as t (t.uid || t.id)}
            <button class="hit" aria-pressed={t.uid ? selected===t.uid || current?.uid===t.uid : current?.id===t.id} onclick={() => openTicket(t.uid || t.id)} title={t.title}>
              <i class="kmark" data-kind={t.kind} aria-hidden="true"></i>
              <span class="row-title">{t.title}</span>{#if t.severity}<small class="severity">{@render severityBars(t.severity)}</small>{/if}
              <span class="sub"><span class="code">{t.id}</span><span>{t.kind}</span>{@render statusBadge(t.status)}</span>
            </button>
          {:else}<p class="message">{problem || (searching ? "Loading…" : "No matching tickets.")}</p>{/each}
          {#if hasMore}<button class="more" onclick={() => pages++}>Show more tickets</button>{/if}
        </div>
      {/if}
    </section>
    <div class="splitter" role="separator" aria-label="Resize ticket list" aria-orientation="vertical" aria-valuemin="29" aria-valuemax="58" aria-valuenow={split} tabindex="0"
      onpointerdown={event=>{event.currentTarget.setPointerCapture(event.pointerId);resize(event);}} onpointermove={resize} onkeydown={sizeKey}><i></i></div>
    <section class="reader" tabindex="-1" aria-label="Ticket reader" bind:this={reader}>
      {#if current && app}
        {#key current.uid ?? current.id}
          <div class="folio">{current.id}</div>
          <h3>{current.title}</h3>
          <dl class="facts">
            <dt>Status</dt><dd>{@render statusBadge(current.status)}</dd>
            <dt>Type</dt><dd class="kind"><i class="kmark" data-kind={current.kind} aria-hidden="true"></i>{current.kind}</dd>
            {#if current.severity}<dt>Severity</dt><dd>{@render severityBars(current.severity)}</dd>{/if}
            {#if current.created_unix}<dt>Created</dt><dd>{shortDate(current.created_unix)}</dd>{/if}
            {#if current.updated_unix}<dt>Changed</dt><dd>{shortDate(current.updated_unix)}</dd>{/if}
            {#if current.labels?.length}<dt>Labels</dt><dd class="tags">{#each current.labels as label}<span>{label}</span>{/each}</dd>{/if}
          </dl>
          <div class="relations" tabindex="-1" onclickcapture={selectFromTree}>
            <div data-slot="desk-family" data-component="ticket-family" data-version={app} data-id={current.id} data-parent={current.parent} data-parentuid={current.uid_of?.[current.parent]}></div>
          </div>
          <div class="body" data-slot="desk-body" data-component="ticket-body" data-version={app} data-id={bodyKey}></div>
        {/key}
      {:else if detail.rows.some(r => r.choices?.length)}
        <p class="message">Choose the ticket by its full address.</p>
        {#each detail.rows.flatMap(r => r.choices ?? []) as t}<button class="hit" onclick={() => openTicket(t.uid || t.address)}>{t.address ?? t.id}</button>{/each}
      {:else}
        <p class="message" role="status">{detail.message || versionError || (searching || detail.status === "pending" || detail.status === "resyncing" || (current && !app) ? "Opening ticket…" : selected ? "This ticket is unavailable." : "Select a ticket to read.")}</p>
      {/if}
    </section>
      </div>
    </div>
  </div>
</section>
</div>

<style>
  .ticket-palette { display:contents; --ticket-code:var(--accent); --ticket-bars-track:var(--line); }
  .desk { --bg:var(--ws-bg); --card:var(--ws-card); --panel:var(--ws-panel); --ink:var(--ws-ink); --muted:var(--ws-muted); --accent:var(--ws-accent); --focus:var(--ws-focus); --line:var(--ws-line); --hover:var(--ws-hover); --row-sel:var(--ws-row-sel); --sel:var(--ws-sel); position:absolute; inset:0; display:flex; flex-direction:column; min-width:0; container:desk / inline-size; background:var(--bg); color:var(--ink); font:13px/1.45 var(--sans); }
  .mast,.tools { flex:none; background:var(--panel); border-bottom:1px solid var(--line); }
  .mast { display:flex; align-items:center; justify-content:space-between; min-height:30px; padding:0 11px; }
  h2 { margin:0; font:600 13px/1.3 var(--sans); }
  button,input { font:inherit; color:inherit; }
  button { border:0; background:none; cursor:pointer; }
  .switch { display:none; }
  .views,.switch { align-items:center; gap:2px; }
  .views { display:flex; margin-top:5px; }
  .views button,.switch button { padding:4px 7px; border-radius:5px; color:var(--muted); font-size:12px; }
  
  .views button[aria-pressed=true],.switch button[aria-pressed=true],.views button:global([data-sheet~=checked]),.switch button:global([data-sheet~=checked]) { color:var(--ink); background:var(--row-sel); }
  .views small { margin-inline-start:4px; font-size:10px; font-variant-numeric:tabular-nums; }
  .panes { display:grid; grid-template-columns:minmax(205px,39%) minmax(0,1fr); flex:1; min-height:0; }
  .index,.reader { min-width:0; min-height:0; overflow:auto; overscroll-behavior:contain; }
  .index { border-right:1px solid var(--line); }
  .tools { position:sticky; top:0; z-index:1; padding:8px 7px 5px; background:var(--bg); }
  .tools input { width:100%; box-sizing:border-box; padding:5px 8px; background:var(--bg); border:1px solid var(--line); border-radius:6px; }
  .results { padding:4px; }
  .hit { display:grid; grid-template-columns:9px minmax(0,1fr) auto; align-items:baseline; gap:2px 7px; box-sizing:border-box; width:100%; padding:5px 7px; text-align:left; border:1px solid transparent; border-radius:6px; }
  .hit:hover, .hit:global([data-sheet~=hover]) { background:var(--hover); }
  .hit[aria-pressed=true] { border-color:var(--accent); background:var(--row-sel); }
  .row-title,.sub { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .sub { grid-column:2/-1; color:var(--muted); font-size:11px; }
  .message,.severity { color:var(--muted); }
  .severity { font-size:10px; white-space:nowrap; }
  .sub { display:flex; align-items:center; gap:7px; }
  .folio,.code { color:var(--ticket-code); }
  .kind { display:flex; align-items:center; gap:5px; }
  .status { display: inline-block; padding: 0 7px; font-size: 11px; line-height: 18px; border-radius: var(--radius-md); background: var(--st-draft-bg); color: var(--st-draft-fg); }
  .status[data-status=Pending] { background: var(--st-pending-bg); color: var(--st-pending-fg); }
  .status[data-status=Ready] { background: var(--st-ready-bg); color: var(--st-ready-fg); }
  .status[data-status=Coding] { background: var(--st-coding-bg); color: var(--st-coding-fg); }
  .status[data-status="In Review"] { background: var(--st-in-review-bg); color: var(--st-in-review-fg); }
  .status[data-status=Complete] { background: var(--st-complete-bg); color: var(--st-complete-fg); }
  .status[data-status=Blocked] { background: var(--st-blocked-bg); color: var(--st-blocked-fg); }
  .status[data-status=Superseded] { background: var(--st-superseded-bg); color: var(--st-superseded-fg); }
  .status[data-status=Canceled] { background: var(--st-canceled-bg); color: var(--st-canceled-fg); }
  .status[data-status="Draft"] { background: var(--st-draft-bg); color: var(--st-draft-fg); }
  .status[data-status="Epic"] { background: var(--st-epic-bg); color: var(--st-epic-fg); }
  .status[data-status="Doc"] { background: var(--st-doc-bg); color: var(--st-doc-fg); }
  .kmark { display: inline-block; width: 8px; height: 8px; flex: none; background: var(--kind-build); border-radius: 50%; }
  .kmark[data-kind=scope] { background: var(--kind-scope); border-radius: var(--radius-xs); transform: rotate(45deg) scale(.85); }
  .kmark[data-kind=gap] { background: var(--kind-gap); border-radius: 0; clip-path: polygon(50% 0, 100% 100%, 0 100%); }
  .kmark[data-kind=spike] { background: none; border: 2px solid var(--kind-spike); }
  .kmark[data-kind=execution] { background: var(--kind-execution); border-radius: var(--radius-xs); }
  .kmark[data-kind=doc] { width: 7px; height: 9px; background: none; border: var(--border) solid var(--kind-doc); border-radius: var(--radius-xs); }
  .sev { display: inline-flex; gap: 5px; align-items: center; }
  .bars { display: inline-flex; gap: 2px; align-items: flex-end; width: 14px; height: 12px; }
  .bars i { display: block; width: 3px; background: var(--ticket-bars-track); border-radius: var(--radius-xs); }
  .bars i:nth-child(1) { height: 5px; }
  .bars i:nth-child(2) { height: 8px; }
  .bars i:nth-child(3) { height: 11px; }
  .sev[data-severity=Low] .bars i:nth-child(1) { background: var(--sev-low); }
  .sev[data-severity=Medium] .bars i:nth-child(-n+2) { background: var(--sev-medium); }
  .sev[data-severity=High] .bars i { background: var(--sev-high); }
  .sev[data-severity=Critical] .bars i { background: var(--sev-critical); }
  .reader { padding:14px clamp(12px,2cqw,24px) 24px; overflow-wrap:anywhere; }
  .reader:focus, .reader:global([data-sheet~=focus]) { outline:0; }
  .folio { font:11px/1.5 var(--font-text); }
  h3 { margin:9px 0 12px; font:620 clamp(17px,2.3cqw,23px)/1.2 var(--sans); letter-spacing:-.025em; }
  .facts { display:grid; grid-template-columns:max-content minmax(0,1fr); gap:3px 14px; margin:0; font-size:12px; }
  .facts dt { color:var(--muted); }
  .facts dd { margin:0; }
  .tags { display:flex; flex-wrap:wrap; gap:4px; }
  .tags span { padding:0 6px; border-radius:4px; background:var(--row-sel); }
  .relations { margin:9px 0 13px; }
  .body { max-width:75ch; }
  .more,.message { padding:7px; font-size:12px; }
  button:focus-visible,input:focus-visible { outline:2px solid var(--focus); outline-offset:-2px; }
  @container desk (max-width:560px) { .panes { display:flex; } .index,.reader { flex:1; border:0; } .switch { display:flex; } .desk[data-reading=true] .index,.desk[data-reading=false] .reader { display:none; } }

  .desk { --window:var(--ws-window); --rail:var(--ws-rail); --active:var(--ws-active); --thumb:var(--ws-thumb); background:var(--window); }
  .workspace { flex:1; display:flex; min-height:0; gap:8px; padding:4px 8px 8px; }
  .window { flex:1; min-width:0; display:flex; flex-direction:column; overflow:hidden; border:1px solid var(--line); border-radius:8px; background:var(--bg); }
  .window:focus-within { border-color:var(--active); }
  .mast { justify-content:flex-start; gap:11px; background:var(--panel); min-height:30px; border-bottom:1px solid var(--line); }
  .mast .location { color:var(--muted); font:10px/1.3 var(--font-text); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .switch { margin-left:auto; }
  .panes { --split:40%; /* the list's share, set on the panes as the splitter is dragged */ position:relative; grid-template-columns:minmax(0,var(--split)) minmax(0,1fr); }
  .index,.reader { scrollbar-width:thin; scrollbar-color:var(--thumb) transparent; }
  @supports selector(::-webkit-scrollbar) {
    .index,.reader { scrollbar-width:auto; scrollbar-color:auto; }
    .index::-webkit-scrollbar,.reader::-webkit-scrollbar { width:9px; height:9px; }
    .index::-webkit-scrollbar-track,.reader::-webkit-scrollbar-track { background:transparent; }
    .index::-webkit-scrollbar-thumb,.reader::-webkit-scrollbar-thumb { border:3px solid transparent; border-radius:9px; background:var(--thumb); background-clip:padding-box; }
  }
  .index { border:0; margin-right:4px; } .reader { border-left:1px solid var(--line); }
  .splitter { position:absolute; z-index:2; left:var(--split); top:0; bottom:0; width:9px; transform:translateX(-50%); display:grid; place-items:center; cursor:col-resize; touch-action:none; }
  .splitter i { width:3px; height:27px; border-radius:8px; background:var(--thumb); }
  .splitter:focus-visible { outline:0; } .splitter:is(:hover,:focus-visible) i { width:5px; background:var(--active); }
  .tools { padding:8px 8px 5px; } .results { padding:4px 5px; } .hit { padding:5px 6px; }
  .body { padding-bottom:8px; } .relations:focus-visible { outline:1px solid var(--focus); outline-offset:3px; }
  @container desk (max-width:560px) { .workspace { gap:4px; padding:2px 4px 4px; } .reader { border:0; } .index { margin-right:0; } .splitter { display:none; } }
  .workspace { padding:0; }
  .local-tools { display:flex; align-items:center; gap:1px; margin-left:auto; }
  .local-tools button { padding:5px 6px; border-radius:4px; color:var(--muted); font-size:12px; }
  .local-tools button[aria-pressed=true],.local-tools button:hover { color:var(--ink); background:var(--row-sel); }
  .switch { margin-left:0; } .location { min-width:0; }
  @container desk (max-width:430px) { .location { display:none; } .mast { gap:3px; padding-inline:5px; } .local-tools button,.switch button { padding-inline:4px; } }
  .local-tools[hidden] {display:none;}
</style>

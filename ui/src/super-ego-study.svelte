<script module>
  export const uses = ["notes.slot","notes.watch"];
  const refs=[
    ["f3aa3a458cbdec6de445002e4a1bdfe85bd9d0a417e363b38a8bdd3a7400855f",2048,1255],
    ["417234067bdfd8a432b078650ac18bba08a7d573f94586beb2293d314e6fc99b",130,1558],
    ["10a538535c80068a79f922f4bf23fb061b361454093980f05468c7f7b851918f",130,1558],
    ["f00795d58f21b5074af2c5c069c12622b11385d7b5ff841c4f57167bbcdf5fc1",2782,82],
    ["eef0cc2389f00fe84ffc87b821114bd67bcc097903dacd599a8bf1d68a1b2672",576,102]
  ];
  const studies=[
    {tab:"Spacing",title:"The gutter belongs to the window",overview:"Thread, Board and Tickets each have their own top edge. A strip of the window background stays visible between them. Inside Tickets, the result list and the reader touch at a thin rule. You can tell which panes belong together before reading their names.",
     figures:[
       [0,25,28,1995,320,"Three panes, two kinds of boundary","Follow the top edges. The rail, Thread and Board start separately. The blue contour encloses the whole Tickets pane, including both its list and its reader."],
       [0,541,89,167,230,"Thread meets Board","At y=260 in the source image, the white Thread surface ends at x=576. White resumes in Board at x=592. The intervening 15 image pixels carry the gutter and both edge treatments."],
       [0,1391,134,163,210,"List meets reader","Inside Tickets, the vertical separator has no matching strip of window background. This tighter joint makes selection on the left and its consequence on the right feel like one action."]],
     apply:"Keep the note and its live slot on separate surfaces. Within the slot, join the ticket list and body with one divider. Leave the space under short lists empty so the tops of adjacent panes stay aligned."},
    {tab:"Rail",title:"Small marks share a spine",overview:"The sidebar has three rhythms. Two large controls establish the top, a sequence of much smaller marks runs down one centerline, and two utility controls sit near the foot. The long blank stretch above those utilities is part of the layout.",
     figures:[
       [1,0,0,130,166,"The two top controls","The circle is mostly empty space. The conversation glyph carries blue ink and a rounded gray backing. The backing is inset from both sides of the rail."],
       [1,8,184,98,245,"Activity along the spine","Faint ticks, a broken ring and a filled blue dot occupy almost the same horizontal position. Changes in shape and contrast distinguish events without asking for more width."],
       [1,0,1365,130,193,"Utilities at the foot","The circular arrow has a blue dot offset to its upper right. The gear stays neutral. Neither needs the gray selection backing used at the top."]],
     apply:"Give Menger’s persistent destinations the top positions and utilities the bottom positions. Keep the space between them flexible. Use a small attached dot for an update and reserve a filled tile for the destination being viewed."},
    {tab:"Scrolling",title:"Two narrow marks at different depths",overview:"The vertical reference contains two different gray marks. One is a short lozenge centered in the pale gutter. Lower down, a longer thumb sits inside the white content surface. They do not share an axis. A still image establishes their positions; revealing, dragging and fading would need a motion reference.",
     figures:[
       [2,0,685,130,195,"Short mark in the gutter","At y=765, the short mark is darkest around x=88. White space separates nearby content from the pale strip behind it. It reads as part of the pane boundary."],
       [2,0,1190,130,284,"Long thumb inside the pane","Near y=1310, the long thumb is darkest around x=73, to the left of the gutter mark. White continues between its right edge and the pane edge. There is no dark full-height track."],
       [2,0,895,130,110,"The same seam at rest","Compare the bare seam with the two crops above. The pane boundary remains legible without either mark."]],
     apply:"Keep a narrow inset thumb over the scrollable content. Give the divider its own hit target and visual treatment if Menger offers resizing. Keep scroll position and pane width as separate controls."},
    {tab:"Toolbar",title:"Space separates context from commands",overview:"The left end answers where you are. The right end holds view selection and commands. In the 2,782-pixel toolbar capture, a scan across y=38 finds the same background color from x=799 through at least x=1709. That uninterrupted center keeps the two clusters legible.",
     figures:[
       [3,0,0,820,82,"The context cluster","Muted history arrows and breadcrumb text lead to the darker Chief label. The role sits in a low-contrast inset field; the small edit and pin icons follow it."],
       [3,1710,0,625,82,"The view selector","Thread and Board share a gray surface. Tickets sits on a white insert with a small icon and a shallow edge. The insert alone communicates the active view."],
       [3,2320,0,462,82,"The utility end","A second, smaller control group, a count in amber, Run and a blue count form short phrases separated by gaps. Their individual controls have different widths."]],
     apply:"Group Menger’s location and organization on one side and its view selector on the other. Protect the middle gap at wide sizes. When width runs out, collapse the less-used commands before truncating the active location."},
    {tab:"Tree",title:"A row has fixed landmarks",overview:"The dark Menger crop shows why its tree is worth keeping. Reading left to right gives you branch geometry, disclosure, kind, identity, title, progress and status. Each encodes something different, even at this density.",
     figures:[
       [4,0,15,576,76,"One complete tree row","The line, triangle and gold diamond stay separate. The blue ID and near-white title carry the words. The title gives up width with an ellipsis before it displaces the count or the lilac dot."],
       [4,0,19,234,61,"Structure and identity","The connector is low contrast, the triangle is gray and the diamond is solid gold. The blue ID begins at about x=98. The three shapes remain recognizable without reading the text."],
       [4,400,19,176,61,"Progress and state","The 0/4 has a quiet rectangular enclosure. The dot sits outside it with its own clear space. Progress is readable as a fraction, and status remains visible at the far edge."]],
     apply:"Preserve separate columns for disclosure, kind, ID, count and status in Menger’s tree. Let the title truncate first. Keep the existing color meanings, and expose the full title and status to keyboard and assistive-technology users."},
    {tab:"Selection",title:"Selection has more than one scale",overview:"A thin blue contour picks out the active Tickets pane from the neighboring Board. A second blue outline identifies one list row inside it. The Open filter and the active toolbar tab use neutral fills. Blue therefore stays useful even when several selections coexist.",
     figures:[
       [0,1045,174,403,258,"The selected ticket","Other rows have no enclosure. The active row gains a rounded blue outline and pale fill. Its second line keeps ID, kind and state quiet; priority stays on the far right."],
       [0,1438,178,540,259,"Metadata before prose","The bold title spans the reader. The lighter labels below it share a left edge, their values start on a second axis, and tags sit together on one row. A single rule introduces the body."]],
     apply:"Keep the selected ticket visible while traversing its family. Use a quiet treatment for Open, Closed and All, and a clearer outline for the ticket being read. Align parent, siblings and children with the metadata above the real rendered body."}
  ];
</script>
<script>
  import {tick,untrack} from "svelte";
  import {bus,live} from "plexus-ui/host";
  import {onMount} from "svelte";
  let { note, navopen="false", navtab="Pages", instance="" } = $props();
  const workspace=untrack(()=>"menger.design.workspace."+(note ? encodeURIComponent(note) : "app")+(instance ? "."+encodeURIComponent(instance) : ""));
  const storageKey=workspace ? workspace+".shell" : "";
  const saved=untrack(()=>{
    try{return JSON.parse(sessionStorage.getItem(storageKey)) || {};}catch{return {};}
  });

  let expanded=$state(untrack(()=>typeof saved.expanded==="boolean" ? saved.expanded : navopen==="true")), paneWidth=$state(0), toggleButton;
  let view=$state(untrack(()=>saved.view==="Work" || (!saved.view && navtab==="Work") ? "Work" : "Pages"));
  let mainOpen=$state(saved.mainOpen!==false), pagesOpen=$state(saved.pagesOpen!==false), finderOpen=$state(saved.finderOpen!==false);
  let width=$state(untrack(()=>Number.isFinite(saved.width) ? Math.max(216,Math.min(saved.width,480)) : 320));
  let dragging=$state(false), shell, grip;
  const narrow=$derived(paneWidth<720);
  const maximum=$derived(Math.max(216,Math.min(480,paneWidth-(narrow?30:288))));
  const shownWidth=$derived(Math.min(width,maximum));

  const slot=live({snapshot:"notes.slot",params:()=>({id:note}),changes:"notes.watch",changes_params:()=>({id:note}),when:()=>!!note,key:"id",on:{props_changed:"upsert:slot",slot_changed:"upsert:slot"}});
  const scope=$derived(slot.rows.find(row=>row.id===note)?.props?.workScope || "");
  let principal=$state(""), registry=$state({});
  const scopes=$derived([...new Set([scope,...Object.keys(registry)].filter(Boolean))]);
  async function openWork(){
    view="Work";expanded=true;await tick();
    const area=shell?.querySelector(":scope > nav .session-area");
    const list=area?.parentElement;
    if(list && area.getBoundingClientRect().top>list.getBoundingClientRect().top)
      list.scrollTop+=area.getBoundingClientRect().top-list.getBoundingClientRect().top;
  }
  onMount(()=>{
    function identity(){principal=window.mengerWorkPrincipal || "";}
    identity();window.addEventListener("menger.work-session",identity);
    function requested(){
      if(instance)return;
      try{if(sessionStorage.getItem("menger.session.work.open")!==note)return;
        sessionStorage.removeItem("menger.session.work.open");openWork();
      }catch{}
    }
    requested();window.addEventListener("menger.open-work",requested);
    return ()=>{window.removeEventListener("menger.open-work",requested);window.removeEventListener("menger.work-session",identity);};
  });
  $effect(()=>{
    if(instance || !principal){registry={};return;}
    const key="menger.session.work."+principal;
    try{
      const data=JSON.parse(sessionStorage.getItem(key)||"{}");
      if(scope && note && data[scope]!==note){data[scope]=note;sessionStorage.setItem(key,JSON.stringify(data));window.dispatchEvent(new Event("menger.work-changed"));}
      registry=data;
    }catch{registry={};}
  });
  function togglePages(){if(expanded){closeNav();return;}expanded=true;}
  const mainItems=$derived(mode==="Tickets"?[["tree","Ticket tree"],["find","Find a ticket"],["family","Related tickets"]]:mode==="Notes"?[["browse","Browse notes"],["note","Note body"],["slot","Selected note’s slot"]]:mode==="Search"?[["find","Search query"]]:studies.map((row,i)=>[String(i),row.tab]));
  async function navigateMain(action){
    if(narrow)await closeNav();
    if(mode==="Search"){queryField?.focus();return;}
    if(mode==="Study"){pick(Number(action));return;}
    const surface=shell.querySelector(":scope > .stage > .live:not([hidden]) > [data-slot] :is(.desk,.notes)");
    surface?.dispatchEvent(new CustomEvent("workspace-navigate",{detail:action}));
  }
  function resize(value){
    if(value<192){dragging=false;closeNav();return;}
    width=Math.max(216,Math.min(maximum,value));
  }
  function startDrag(event){
    if(event.button!==0)return;
    event.preventDefault();grip.focus({preventScroll:true});
    grip.setPointerCapture(event.pointerId);dragging=true;
  }
  function moveGrip(event){
    if(dragging && grip?.hasPointerCapture(event.pointerId))resize(event.clientX-shell.getBoundingClientRect().left-5);
  }
  function gripKeys(event){
    const by=event.shiftKey?48:16;
    if(event.key==="Home" || event.key==="Enter")closeNav();
    else if(event.key==="End")width=maximum;
    else if(event.key==="ArrowRight")resize(shownWidth+by);
    else if(event.key==="ArrowLeft"){if(shownWidth<=216)closeNav();else resize(shownWidth-by);}
    else return;
    event.preventDefault();
  }
  async function choose(name){
    mode=name;
    if(name==="Notes")openedNotes=true;
    if(narrow && expanded)await closeNav();
    if(name==="Search"){await tick();queryField?.focus({preventScroll:true});}
  }
  async function closeNav(){
    expanded=false;await tick();toggleButton?.focus({preventScroll:true});
  }
  function dockKeys(e){
    if(e.key==="Escape" && expanded){e.preventDefault();e.stopPropagation();closeNav();}
  }

  let active=$state(Number.isInteger(saved.active) && saved.active>=0 && saved.active<studies.length ? saved.active : 0);
  let mode=$state(["Tickets","Notes","Study","Search"].includes(saved.mode) ? saved.mode : "Tickets");
  let openedNotes=$state(saved.mode==="Notes"), native=$state(saved.native===true), scroller;
  $effect(()=>{
    const snapshot=JSON.stringify({active,mode,native,expanded,view,width,mainOpen,pagesOpen,finderOpen,query});
    if(storageKey)try{sessionStorage.setItem(storageKey,snapshot);}catch{/* storage unavailable */}
  });

  let queryField, query=$state(typeof saved.query==="string"?saved.query:"");
  let ticketsTarget=$state(""),notesTarget=$state(""),selection=0;
  function selectResult(e){
    if(e.defaultPrevented || e.button!==0 || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey)return;
    const href=e.target.closest?.("a[href]")?.getAttribute("href")||"";
    const match=href.match(/^#\/(?:sv\/)?(t|ticket|note|doc)\/([^/?#]+)(?:\/[^?#]*)?$/);
    if(!match)return;
    e.preventDefault();e.stopPropagation();
    const target=JSON.stringify([++selection,decodeURIComponent(match[2])]);
    if(match[1]==="note" || match[1]==="doc"){notesTarget=target;choose("Notes");}
    else {ticketsTarget=target;choose("Tickets");}
  }
  const study=$derived(studies[active]);
  function pick(i){ active=i; if(scroller) scroller.scrollTop=0; }
</script>
<section class="study-shell" class:phone={paneWidth>0 && paneWidth<=600} data-nav={expanded?"open":"compact"} aria-label="Super Ego interface study" bind:clientWidth={paneWidth} bind:this={shell} class:dragging style:--open-width={shownWidth+"px"}>
  {#if expanded && narrow}<button class="dock-shade" aria-label="Close navigation" tabindex="-1" onclick={closeNav}></button>{/if}
  <nav class="workspace-dock" aria-label="Menger workspace" onkeydown={dockKeys}>
    <button class="nav-toggle" bind:this={toggleButton} aria-expanded={expanded} aria-label={expanded?"Collapse navigation":"Expand navigation"} title={expanded?"Collapse navigation":"Expand navigation"} onclick={togglePages}>
      <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"><path d="M3 4h18v16H3z M9 4v16"/><path d={expanded?"m16 9-3 3 3 3":"m13 9 3 3-3 3"}/></svg>
      <span>{expanded?"Collapse sidebar":"Menu"}</span>
    </button>
    {#if expanded}
      <div class="sections">
        <section class="pages-area" aria-label="Pages">
          <h3><button class="group-toggle" aria-expanded={pagesOpen} onclick={()=>pagesOpen=!pagesOpen}>Pages <span aria-hidden="true">{pagesOpen?"−":"+"}</span></button></h3>
          <div hidden={!pagesOpen}>
    {#each ["Tickets","Notes"] as name}
      <button aria-pressed={mode===name} onclick={()=>choose(name)}>
        <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"><path d={name==="Tickets" ? "M3 6h18v4a2 2 0 0 0 0 4v4H3v-4a2 2 0 0 0 0-4z M15 8v2m0 2v2m0 2v1" : "M5 3h10l4 4v14H5z M14 3v5h5 M8.5 12h7m-7 4h5"}/></svg>
        <span>{name}</span>
      </button>
    {/each}
    <button aria-pressed={mode==="Search"} onclick={()=>choose("Search")} title="Search Menger"><svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6"><circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/></svg><span>Search</span></button>
    <button class="study-tool" aria-pressed={mode==="Study"} onclick={()=>choose("Study")}><svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"><path d="M3 5q5-2 9 1 4-3 9-1v14q-5-2-9 1-4-3-9-1z M12 6v14"/></svg><span>Study</span></button>
          </div>
        </section>
        <section class="page-finder" aria-label="Page finder">
          <h3><button class="group-toggle" aria-expanded={finderOpen} onclick={()=>finderOpen=!finderOpen}>Page finder <span aria-hidden="true">{finderOpen?"−":"+"}</span></button></h3>
          <div hidden={!finderOpen} class="finder-scroll"><div data-slot="dock-pages" data-component="workspace-destinations" data-workspace={workspace}></div></div>
        </section>
        <section class="main-links" aria-label="Main">
          <h3><button class="group-toggle" aria-expanded={mainOpen} onclick={()=>mainOpen=!mainOpen}>Main <span aria-hidden="true">{mainOpen?"−":"+"}</span></button></h3>
          <div hidden={!mainOpen}><div class="context-name">{mode}</div>
          {#each mainItems as item}<button onclick={()=>navigateMain(item[0])}>{item[1]}</button>{/each}</div>
        </section>
        <section class="session-area" aria-label="Work">
          <button class="group-toggle" aria-label="Session work" aria-expanded={view==="Work"} onclick={()=>view=view==="Work"?"Pages":"Work"}>Work <span aria-hidden="true">{view==="Work"?"−":"+"}</span></button>
          {#if view==="Work"}
            <div class="work-list" aria-label="Session work">
              {#each scopes as item (item)}<div data-slot={"session-work-"+item} data-component="note-work-activity" data-parent={item}></div>{:else}<p>No work scopes in this session yet.</p>{/each}
            </div>
          {/if}
        </section>
      </div>
    {:else}
    {#each ["Tickets","Notes"] as name}
      <button aria-pressed={mode===name} onclick={()=>choose(name)}>
        <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"><path d={name==="Tickets" ? "M3 6h18v4a2 2 0 0 0 0 4v4H3v-4a2 2 0 0 0 0-4z M15 8v2m0 2v2m0 2v1" : "M5 3h10l4 4v14H5z M14 3v5h5 M8.5 12h7m-7 4h5"}/></svg>
        <span>{name}</span>
      </button>
    {/each}
    <button aria-pressed={mode==="Search"} onclick={()=>choose("Search")} title="Search Menger"><svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6"><circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/></svg><span>Search</span></button>
    <button class="study-tool" aria-pressed={mode==="Study"} onclick={()=>choose("Study")}><svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"><path d="M3 5q5-2 9 1 4-3 9-1v14q-5-2-9 1-4-3-9-1z M12 6v14"/></svg><span>Study</span></button>
    <button class="work-toggle" aria-label="Session work" aria-pressed={expanded && view==="Work"} onclick={()=>expanded && view==="Work"?closeNav():openWork()}>
      <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7h18v13H3z M8 7V4h8v3 M3 12q9 4 18 0 M11 13h2"/></svg><span>Work</span>
    </button>
    {/if}
    {#if expanded}<div class="grip" role="separator" tabindex="0" aria-label="Sidebar width" aria-orientation="vertical" aria-valuemin="216" aria-valuemax={maximum} aria-valuenow={shownWidth} bind:this={grip} onkeydown={gripKeys} onpointerdown={startDrag} onpointermove={moveGrip} onpointerup={()=>dragging=false} onlostpointercapture={()=>dragging=false}></div>{/if}
  </nav>
  <div class="stage">
  <div class="live" hidden={mode!=="Tickets"}><div data-slot="working-tickets" data-component="ticket-reading-desk" data-opentarget={ticketsTarget} data-contextnav={expanded?"open":"compact"} data-workspace={workspace}></div></div>
  {#if openedNotes}<div class="live notes-live" hidden={mode!=="Notes"}><div data-slot="working-notes" data-component="workspace-notes" data-opentarget={notesTarget} data-contextnav={expanded?"open":"compact"} data-workspace={workspace} data-note={note}></div></div>{/if}
  {#if mode==="Search"}
    <section class="search-pane" aria-label="Workspace search" onclickcapture={selectResult}>
      <h2>Search</h2>
      <input type="search" aria-label="Search tickets and note titles" placeholder="Search tickets and note titles" bind:value={query} bind:this={queryField}/>
      <div data-slot="workspace-search" data-component="workspace-search" data-query={query}></div>
    </section>
  {/if}
  {#if mode==="Study"}
    <nav hidden={expanded} class="chapters" aria-label="Study section">{#each studies as row,i}<button aria-pressed={i===active} onclick={()=>pick(i)}>{row.tab}</button>{/each}</nav>
    <article bind:this={scroller}>
      <h2>{study.title}</h2><p class="intro">{study.overview}</p>
      <label><input type="checkbox" bind:checked={native}/> Inspect at source size</label>
      {#each study.figures as f}
        {@const ref=refs[f[0]]}
        <figure>
          <div class="sample"><div class="cut" style:width={native ? f[3]+"px" : "min(100%, "+f[3]+"px)"} style:aspect-ratio={f[3]+" / "+f[4]}>
            <img alt={f[5]} src={"/media/"+ref[0]} style:width={100*ref[1]/f[3]+"%"} style:left={-100*f[1]/f[3]+"%"} style:top={-100*f[2]/f[4]+"%"}/>
          </div></div>
          <figcaption><b>{f[5]}</b><p>{f[6]}</p></figcaption>
        </figure>
      {/each}
      <aside><h3>For Menger</h3><p>{study.apply}</p></aside>
    </article>
  {/if}
  </div>
</section>
<style>
  .study-shell { position:absolute; inset:0; min-width:0; display:flex; flex-direction:column; background:var(--card); color:var(--ink); font:14px/1.52 var(--sans); }
  header,.chapters,header nav { display:flex; align-items:center; gap:4px; }
  header { padding:7px 12px; justify-content:space-between; border-bottom:1px solid var(--line); }
  header strong { font-size:14px; } button { background:none; color:var(--muted); border:0; padding:5px 9px; cursor:pointer; border-radius:4px; font:inherit; font-size:12px; }
  button[aria-pressed=true] { background:var(--sel); color:var(--ink); font-weight:600; }
  button:focus-visible,input:focus-visible,button:global([data-sheet~=focus]),input:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  .chapters { padding:5px 9px; border-bottom:1px solid var(--line); overflow-x:auto; flex:none; }
  article { padding:16px clamp(12px,4%,30px) 30px; min-height:0; overflow:auto; overscroll-behavior:contain; }
  h2 { margin:0; font:600 clamp(19px,2.2vw,27px)/1.16 var(--sans); letter-spacing:-.025em; } p { margin:4px 0 0; max-width:70ch; }
  .intro { margin:8px 0 10px; } label { font-size:12px; color:var(--muted); } label input { vertical-align:middle; }
  figure { margin:18px 0 22px; } .sample { width:100%; overflow-x:auto; background:var(--panel); border:1px solid var(--line); box-sizing:border-box; padding:10px; } .cut { position:relative; overflow:hidden; margin-inline:auto; }
  .cut img { position:absolute; height:auto; max-width:none; } figcaption { margin-top:7px; } figcaption b,h3 { font-size:14px; }
  aside { padding:12px; background:var(--sel); } h3 { margin:0; } .live { flex:1; min-height:0; position:relative; }

  .study-shell { flex-direction:row; gap:7px; box-sizing:border-box; padding:5px; background:var(--ws-window); --dock-bg:var(--ws-dock); --dock-ink:var(--ws-dock-ink); --dock-on:var(--ws-dock-on); --dock-selected:var(--ws-dock-selected); }
  .workspace-dock { flex:0 0 49px; display:flex; flex-direction:column; align-items:center; gap:3px; padding:5px 2px; box-sizing:border-box; background:var(--dock-bg); border-radius:9px; border:1px solid var(--line); }
  .workspace-dock :is(button,a) { display:grid; place-content:center; justify-items:center; gap:2px; width:100%; min-height:43px; box-sizing:border-box; padding:3px 0; border-radius:6px; color:var(--dock-ink); text-decoration:none; font:500 10px/1.2 var(--sans); }
  .workspace-dock svg { height:18px; width:18px; }
  .workspace-dock :is(button,a):hover, .workspace-dock :is(button,a):global([data-sheet~=hover]) { background:var(--dock-selected); }
  .workspace-dock button[aria-pressed=true], .workspace-dock button:global([data-sheet~=checked]) { color:var(--dock-on); background:var(--dock-selected); }
  .workspace-dock a:focus-visible { outline:2px solid var(--focus); }
  .study-tool { margin-top:auto; } .stage { flex:1; min-width:0; min-height:0; display:flex; flex-direction:column; }
  .live[hidden] { display:none; } .chapters,article { background:var(--card); } article { border-radius:0 0 8px 8px; } .chapters { border-radius:8px 8px 0 0; }
  .study-shell { container:workspace / inline-size; }
  .workspace-dock { min-height:0; }
  .workspace-dock>button,.workspace-dock>a { flex-shrink:0; }
  .workspace-dock .nav-toggle { margin-bottom:4px; border-bottom:1px solid var(--line); border-radius:0; }
  .study-shell { --open-width:320px; } /* the sidebar's width, set on the shell as it is dragged */
  .study-shell[data-nav=open] .workspace-dock { flex-basis:var(--open-width); align-items:stretch; padding:5px; }
  .study-shell[data-nav=open] .workspace-dock>:is(button,a) { display:flex; justify-content:flex-start; align-items:center; min-height:29px; gap:9px; padding:4px 7px; font-size:12px; }
  .study-shell[data-nav=open] .nav-toggle { min-height:35px; font-weight:650; }
  .other-pages { min-height:35px; overflow:auto; flex:1; margin:3px 0; padding-top:5px; border-top:1px solid var(--line); scrollbar-width:thin; overscroll-behavior:contain; }
  .dock-shade { position:absolute; z-index:3; inset:0; width:100%; height:100%; border-radius:0; background:var(--ws-shade); }
  @container workspace (max-width:719px) {
    .study-shell[data-nav=open] .workspace-dock { position:absolute; z-index:4; inset:5px auto 5px 5px; width:min(var(--open-width),calc(100% - 16px)); box-shadow:0 3px 12px var(--shadow); }
    .study-shell[data-nav=open] .stage { margin-left:56px; }
  }
  .workspace-dock {position:relative;transition:flex-basis .18s ease;}
  .study-shell[data-nav=open] .workspace-dock {padding:8px 12px 8px 8px;}
  .study-shell[data-nav=open] .workspace-dock>:is(button,a) {min-height:34px;font-size:13px;}
  .work-list {min-width:0;min-height:0;flex:1;overflow:auto;overscroll-behavior:contain;padding:5px 3px;scrollbar-width:thin;}
  .work-list p {color:var(--muted);font-size:12px;}
  .grip {position:absolute;inset:0 -4px 0 auto;width:12px;touch-action:none;cursor:ew-resize;z-index:1;}
  .grip::after {content:"";position:absolute;inset:calc(50% - 18px) 5px auto auto;height:36px;width:3px;border-radius:2px;background:var(--dock-ink);opacity:.28;}
  .grip:is(:focus-visible,:hover)::after,.dragging .grip::after {background:var(--dock-on);opacity:1;}
  .dragging .workspace-dock {transition:none;user-select:none;}
  @container workspace (max-width:719px){.study-shell[data-nav=open] .workspace-dock {animation:open-dock .18s ease-out;}}
  @keyframes open-dock {from{transform:translateX(-22px);opacity:.8;}}
  @media(prefers-reduced-motion:reduce){.workspace-dock {transition:none;} .study-shell[data-nav=open] .workspace-dock {animation:none;}}
  .sections {min-height:0;overflow-y:auto;overscroll-behavior:contain;scrollbar-width:thin;padding:0 2px 9px;}
  .finder-scroll {max-height:clamp(120px,30vh,290px);overflow:auto;overscroll-behavior:contain;scrollbar-width:thin;}
  .sections section {padding:6px 0;}
  .sections section+section {border-top:1px solid var(--line);}
  .sections h3 {font:650 13px/1.5 var(--sans);margin:0 7px 3px;color:var(--ink);}
  .sections h3:has(.group-toggle) {margin:0;}
  .context-name {font:500 11px/1.4 var(--sans);color:var(--muted);margin:3px 7px;}
  .workspace-dock .sections :is(button,a) {display:flex;align-items:center;justify-content:flex-start;min-height:30px;padding:4px 8px;gap:8px;font:500 12px/1.35 var(--sans);}
  .workspace-dock .sections .group-toggle {font-size:13px;font-weight:650;color:var(--ink);justify-content:space-between;}
  .workspace-dock .sections .study-tool {margin:0;} .work-list {overflow:visible;}
  .chapters[hidden] {display:none;}
  .search-pane {flex:1;min-width:0;min-height:0;overflow:auto;padding:14px clamp(10px,3%,24px);background:var(--card);border:1px solid var(--line);border-radius:8px;}
  .search-pane input {box-sizing:border-box;width:100%;margin:10px 0 4px;padding:8px 10px;font:inherit;border:1px solid var(--line);border-radius:5px;color:var(--ink);background:var(--bg);}

  .study-shell.phone { flex-direction:column-reverse; gap:4px; padding:0; }
  .phone[data-nav=compact] .workspace-dock { flex:0 0 auto; width:100%; flex-direction:row; align-items:stretch; justify-content:space-around; gap:0; padding:2px 3px max(2px,env(safe-area-inset-bottom)); border-radius:0; border-width:1px 0 0; }
  .phone[data-nav=compact] .workspace-dock > button { flex:1; min-width:0; width:auto; min-height:44px; margin:0; border:0; }
  .phone[data-nav=open] .stage { margin-left:0; }
  .phone[data-nav=open] .workspace-dock { inset:auto 0 0; width:auto; max-height:85%; height:auto; padding:8px 8px max(8px,env(safe-area-inset-bottom)); border-radius:12px 12px 0 0; animation:none; }
  .phone[data-nav=open] .grip { display:none; }
</style>

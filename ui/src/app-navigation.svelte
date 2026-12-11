<!-- The app and embedded views pass their route and destinations to the same navigation surface.
     A shared thing's visitor (shared-thing; the owner, 2026-12-09: the shared page is the notes page, "only difference
     is the side bar only has the open tab that we are in … and the ability to log in") passes `only`, the hrefs of the
     places drawn (each as the app draws it; no search, no More, no tools), and `signin`, where a sign-in goes: one
     more place, at the foot of the column and in the phone's bar. -->
<script module>
  export const uses = [];
</script>
<script>
  import { tick } from "svelte";
  let { route=$bindable("#/"), here="board", filter=null, pages=[], embedded=false,
    onnavigate, keys, thin=false, onfold, typing=false, tree=false, ontickets, onnotes, onthreads, threadsExpanded,
    organization, tools, accessories, children, only=null, signin=null, waiting=0 }=$props();
  // The owner, 2026-12-11: "make the queue icon change smoothly into yellow then red as there are more and more
  // messages there. make it glow a little bit too". `waiting` is how many things wait in the queue (app-top counts
  // them). The icon keeps its own colour at none, is the pending yellow at 5 and the warning red at 10 and past it,
  // mixed between; its glow, in that colour, grows with it.
  const heat=$derived(Math.max(0,Math.min(1,(Number(waiting)||0)/10)));
  const heatColour=$derived(heat<=.5
    ? `color-mix(in oklab, var(--st-pending-fg) ${Math.round(heat*200)}%, currentColor)`
    : `color-mix(in oklab, var(--warn) ${Math.round((heat-.5)*200)}%, var(--st-pending-fg))`);
  const heatStyle=$derived(heat>0 ? `--heat: ${heatColour}; --glow: ${(1.5+heat*4.5).toFixed(1)}px` : undefined);
  const uid=$props.id();
  const listId=$derived(embedded ? uid+"-pages" : "top-pages-list");
  const hash=$derived(route || "#/");
  const onTickets=$derived(/^#\/(board|f|ticket|t)\b/.test(hash));
  const available=href=>only ? only.includes(href) : (!embedded || pages.some(p=>p.href===href));
  const plain=e=>!e.button && !e.metaKey && !e.ctrlKey && !e.shiftKey && !e.altKey;
  let header=$state(), localThin=$state(false);
  const folded=$derived(onfold ? thin : localThin);
  function fold(){if(onfold)onfold(!thin);else localThin=!localThin;}
  function navigate(href) {
    if (!href?.startsWith("#/")) return;
    if (onnavigate) onnavigate(href);
    else if (embedded) route = href;
    else location.hash = href;
  }
  function localLink(e){
    if(!embedded || e.defaultPrevented)return;
    const link=e.target.closest?.("a[href^='#/']");
    if(!link || link.closest("[data-navigation-host]") !== e.currentTarget || link.target || link.hasAttribute("download"))return;
    e.preventDefault();
    if (plain(e)) navigate(link.getAttribute("href"));
  }
  function localKey(e){
    if(!open || keys || e.isComposing || !header?.contains(e.target))return;
    const action={ArrowDown:()=>step(1),ArrowUp:()=>step(-1),Enter:()=>go(shown[at]),Escape:()=>hide(true)}[e.key];
    if(action){e.preventDefault();e.stopPropagation();action();}
  }
  $effect(()=>{void hash; open=false;});
  // The mark of where you are slides to it; it never jumps.
  let sideNav = $state(null), mark = $state("none"), markOn = $state(false);
  $effect(() => {
    void hash; void folded;
    const place = () => {
      const currentLink = sideNav?.querySelector(".side-link[aria-current=page]"), n = sideNav?.getBoundingClientRect();
      const row = sideNav && getComputedStyle(sideNav).flexDirection === "row";
      const a = row && !currentLink?.offsetWidth ? sideNav.querySelector(".top-pages-toggle") : currentLink;
      markOn = !!a;
      if (!a) return;
      const r = a.getBoundingClientRect();
      // In a row the mark is centred on its place, whatever its own width.
      mark = row ? `translateX(${r.left - n.left + (r.width - (sideNav.querySelector(".side-mark")?.offsetWidth ?? 0)) / 2}px)` : `translateY(${r.top - n.top + (r.height - 46) / 2}px)`;
    };
    tick().then(place);
    const observer = new ResizeObserver(place);
    if (sideNav) observer.observe(sideNav);
    return () => observer.disconnect();
  });
  // The page you are on: the listed one the hash names, else the page's own word (`here`).
  const current = $derived(pages.find((p) => p.href === hash.split("?")[0])?.name ?? (pages.some((p) => p.name === here) ? here : null) ?? here);

  // The dropdown: open, what is typed, the option the arrows are on.
  let open = $state(false);
  let typed = $state("");
  let at = $state(0);
  let toggle = $state(null);
  let field = $state(null);
  let menu = $state(null);
  const shown = $derived.by(() => {
    const q = typed.trim().toLowerCase();
    return q === "" ? pages : pages.filter((p) => p.name.toLowerCase().includes(q) || p.href.toLowerCase().includes(q));
  });
  function revealMenu(node) {
    const ms = parseFloat(getComputedStyle(node).getPropertyValue("--m-small")) || 320;
    return { duration: matchMedia("(prefers-reduced-motion:reduce)").matches ? 0 : ms,
      css: t => `opacity:${t};clip-path:inset(0 0 ${(1-t)*100}% 0);` };
  }
  function show() {
    typed = "";
    at = Math.max(0, pages.findIndex((p) => p.name === current));
    open = true;
    tick().then(() => field?.focus());
  }
  function hide(refocus) {
    open = false;
    if (refocus) toggle?.focus();
  }
  function go(p) {
    if (!p) return;
    hide(false);
    navigate(p.href);
  }
  function toggled(ev) {
    if (ev.key === "Enter" || ev.key === " " || ev.key === "ArrowDown") {
      ev.preventDefault();
      show();
    }
  }
  const step = (d) => { const n = shown.length; if (n) at = (at + d + n) % n; };
  // The open dropdown's keys, the host's while it is open (as the palette's): they run alone, in its filter too.
  $effect(() => {
    if (!open) return;
    if (!keys) return;
    return keys({
      "arrowdown": { to: () => step(1), in_inputs: true, only: true, label: "the next page" },
      "arrowup": { to: () => step(-1), in_inputs: true, only: true, label: "the page before" },
      "enter": { to: () => go(shown[at]), in_inputs: true, only: true, label: "go to the page" },
      "escape": { to: () => hide(true), in_inputs: true, only: true, label: "close the pages" },
    });
  });
  $effect(() => {
    if (shown.length && at >= shown.length) at = shown.length - 1;
  });
  $effect(() => {
    if (!open) return;
    menu?.querySelector("[data-active]")?.scrollIntoView?.({ block: "nearest" });
  });
  // A press outside closes it.
  $effect(() => {
    if (!open) return;
    // APP-130: the tools drawn under the open menu on a phone are its own: a press on one is not a press away
    // (closed at the press, the tool was gone before its click landed); the tool's own action closes the menu.
    const away = (e) => { if (!e.composedPath().some((n) => n === menu || n === toggle || (n?.classList?.contains("side-tools") && header?.contains(n)))) hide(false); };
    addEventListener("pointerdown", away, true);
    return () => removeEventListener("pointerdown", away, true);
  });
  let searchField=$state(), openingSearch=false;
  function syncSearch() {
    const match=/^#\/search(?:\/([^/?#]+))?/.exec(hash);
    if(!searchField)return;
    if(match && openingSearch){openingSearch=false;return;}
    try { searchField.value=decodeURIComponent(match?.[1] ?? ""); } catch { searchField.value=""; }
  }
  $effect(syncSearch);
  $effect(()=>{
    if(embedded)return;
    const change=e=>{if(searchField && document.activeElement!==searchField)searchField.value=e.detail;};
    window.addEventListener("menger:search-page",change);
    return ()=>window.removeEventListener("menger:search-page",change);
  });
  function openSearch() {
    if(!/^#\/search(?:[/?]|$)/.test(hash)){openingSearch=true;navigate("#/search");}
  }
  function searchInput(e) {
    if(!embedded)window.dispatchEvent(new CustomEvent("menger:search-nav",{detail:e.currentTarget.value}));
  }
  function searched(e) {
    if(e.key!=="Enter" || e.isComposing)return;
    e.preventDefault();
    const value=e.currentTarget.value.trim();
    if(embedded)navigate(value ? "#/search/"+encodeURIComponent(value) : "#/search");
    else document.querySelector("[data-place=page] [data-palette-input]")?.focus();
  }

</script>
<!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events (native links and controls delegate to their nearest navigation host) -->
<div class="nav-viewport" data-navigation-host class:embedded class:folded onclick={localLink} onkeydown={localKey}>
<header class="app-top" bind:this={header} data-surface="app-top" data-thin={folded ? "" : undefined} data-open={open ? "" : undefined} data-typing={typing ? "" : undefined}>
  <div class="side-head">
    <button class="side-fold" type="button" aria-expanded={!folded} aria-label={folded ? "Open sidebar" : "Fold sidebar"} onclick={fold}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v14H4z"/><path class="fold-bar" d="M9 5v14"/></svg></button>
    <a class="brand" href={available("#/")?"#/":pages[0]?.href}>menger</a>
  </div>
  {#if organization}<div class="top-org">{@render organization()}</div>{/if}
  {#if available("#/search")}<div class="top-search" data-form="search" role="search">
    <input type="search" name="q" placeholder="search titles and bodies" aria-label="search" spellcheck="false" autocomplete="off" bind:this={searchField} onfocus={openSearch} oninput={searchInput} onkeydown={searched}/>
  </div>
  {/if}
  <nav class="side-main" aria-label="Main" bind:this={sideNav}>
    <i class="side-mark" aria-hidden="true" style:transform={mark} style:opacity={markOn ? 1 : 0}></i>
    {#if available("#/board")}<a class="side-link" href="#/board" aria-expanded={onTickets && ontickets ? tree : undefined} onclick={(e) => { if (onTickets && ontickets && plain(e)) { e.preventDefault(); ontickets(); } }} aria-current={/^#\/(board|f|ticket|t)\b/.test(hash) ? "page" : undefined} title={folded ? "Tickets" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h10"/></svg><span>Tickets</span></a>{/if}
    {#if available("#/")}<a class="side-link" href="#/" onclick={(e) => { if (/^#\/(note\b|$)/.test(hash) && onnotes && plain(e)) { e.preventDefault(); onnotes(); } }} aria-current={hash === "#/" || /^#\/(note|edit|doc)\b/.test(hash) ? "page" : undefined} title={folded ? "Notes" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h9l4 4v14H6zM9 11h7M9 15h7"/></svg><span>Notes</span></a>{/if}
    {#if available("#/queue")}<a class="side-link" href="#/queue" aria-current={hash === "#/queue" || hash.startsWith("#/queue") ? "page" : undefined} title={heat>0 ? `Queue: ${waiting} waiting` : folded ? "Queue" : undefined} data-waiting={heat>0 ? waiting : undefined}><svg class="queue-icon" viewBox="0 0 24 24" aria-hidden="true" style={heatStyle}><path d="M4 5h16v11H9l-5 4z"/></svg><span>Queue</span></a>{/if}
    {#if available("#/threads")}<a class="side-link" href="#/threads" aria-expanded={/^#\/threads\b/.test(hash) ? threadsExpanded : undefined} onclick={(e) => { if (/^#\/threads\b/.test(hash) && onthreads && threadsExpanded != null && plain(e)) { e.preventDefault(); onthreads(); } }} aria-current={/^#\/threads\b/.test(hash) ? "page" : undefined} title={folded ? "Threads" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h16v10H9l-5 4zM10 18h7l3 3v-5M8 9h8"/></svg><span>Threads</span></a>{/if}
    {#if available("#/search")}<a class="side-link" href="#/search" aria-current={hash === "#/search" || hash.startsWith("#/search") ? "page" : undefined} title={folded ? "Search" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM16 16l5 5"/></svg><span>Search</span></a>{/if}
    {#if available("#/studio")}<a class="side-link" href="#/studio" aria-current={hash === "#/studio" || hash.startsWith("#/studio") ? "page" : undefined} title={folded ? "Studio" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h7v7H4zM13 4h7v4h-7zM13 11h7v9h-7zM4 14h7v6H4z"/></svg><span>Studio</span></a>{/if}
  {#if signin}<a class="side-link side-signin" href={signin} data-action="sign-in" title={folded ? "Sign in" : undefined}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 4h5v16h-5M4 12h11M11 8l4 4-4 4"/></svg><span>Sign in</span></a>{/if}
  {#if !only}<nav class="top-pages" aria-label="pages" data-pages>
    <button class="top-pages-toggle" type="button" bind:this={toggle} data-action="pages.open" aria-haspopup="listbox" aria-expanded={open ? "true" : "false"}
            title="Every page" onclick={() => (open ? hide(true) : show())} onkeydown={toggled}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 11h2v2H4zM11 11h2v2h-2zM18 11h2v2h-2z"/></svg><span class="top-pages-lbl">More</span><b class="sr" data-pages-here>{current}</b>
    </button>
    {#if open}
      <div class="top-pages-menu" transition:revealMenu inert={!open} bind:this={menu} data-pages-menu>
        <input type="text" bind:this={field} bind:value={typed} oninput={() => (at = 0)} onkeydown={(e) => e.key === "Tab" && hide(false)} placeholder="filter pages" aria-label="filter pages"
               spellcheck="false" autocomplete="off" role="combobox" aria-expanded="true" aria-controls={listId} aria-activedescendant={shown[at] ? listId + "-" + shown[at].name : undefined} data-pages-filter/>
        <div class="top-pages-list" id={listId} role="listbox" aria-label="pages">
          {#each shown as p, i (p.href)}
            <a id={listId + "-" + p.name} href={p.href} role="option" aria-selected={i === at ? "true" : "false"} data-page={p.name} data-active={i === at ? "" : undefined}
               aria-current={p.name === current ? "page" : undefined} tabindex="-1" onmousemove={() => (at = i)} onclick={(e) => { if (plain(e)) { e.preventDefault(); go(p); } }}>
              <span class="top-page-name">{p.name}</span><code class="top-page-href">{p.href}</code>
            </a>
          {:else}
            <p class="top-pages-none" data-pages-none>{pages.length ? "no page matches" : "no pages yet"}</p>
          {/each}
        </div>
      </div>
    {/if}
  </nav>{/if}
  </nav>
  <div class="side-tools">
  {@render tools?.(hide)}
  </div>
  {@render accessories?.()}
</header>
  {#if children}<div class="nav-content">{@render children(hash,navigate)}</div>{/if}
</div>
<style>
  .nav-viewport { position:fixed; inset:0; z-index:20; pointer-events:none; container:menger-navigation / size; }
  .nav-viewport.embedded { position:relative; inset:auto; z-index:auto; isolation:isolate; contain:layout paint; width:100%; height:100%; pointer-events:auto; --side:224px; --foot:0px; }
  .nav-content { position:absolute; inset:0 0 0 var(--side); min-width:0; min-height:0; overflow:auto; transition:left var(--m-panel) var(--e-move); }
  @container menger-navigation (max-width:720px) { .nav-content { inset:0 0 60px; } }
  @container menger-navigation (max-height:520px) and (orientation:landscape) and (min-width:721px) { .nav-content { left:72px; } .embedded .app-top { --side:72px; } }
  @media (prefers-reduced-motion:reduce) { .nav-content { transition:none; } }
  .embedded.folded { --side:72px; }
  .embedded .app-top { view-transition-name:none; }
  @container menger-navigation (max-width:720px) { .embedded .app-top { --foot:60px; } }

  /* Taller than wide: the frame is a phone held upright, not on its side. */

  .app-top { pointer-events:auto; view-transition-name: side; position: fixed; z-index: 20; inset: 0 auto 0 0; width: var(--side); box-sizing: border-box; display: flex; flex-direction: column; overflow: hidden; background: var(--panel); border-right: var(--border) solid var(--line); white-space: nowrap; font-size: 16px; transition: width var(--m-panel) cubic-bezier(.2,.7,.1,1); }
  .side-head { display: flex; align-items: center; flex: none; height: 62px; }
  .side-fold { flex: none; width: 72px; height: 46px; display: grid; place-items: center; background: none; border: 0; }
  .app-top svg { width: 22px; height: 22px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; }
  /* The queue's icon warms with what waits in it; the change is slow enough to be seen as one. */
  .app-top svg.queue-icon { transition: stroke 900ms ease, filter 900ms ease; }
  .app-top [data-waiting] svg.queue-icon { stroke: var(--heat); filter: drop-shadow(0 0 var(--glow) var(--heat)); }
  @media (prefers-reduced-motion: reduce) { .app-top svg.queue-icon { transition: none; } }
  .fold-bar { transition: transform var(--m-panel) cubic-bezier(.2,.7,.1,1); transform-origin: 9px 12px; }
  .app-top[data-thin] .fold-bar { transform: translateX(-2px); }
  .brand { font-size: 23px; line-height: 1; font-family: var(--font-display); font-stretch: var(--title-stretch); font-weight: var(--title-weight); letter-spacing: var(--title-track); color: var(--ink); margin-left: -10px; }
  .top-org { margin: 0 20px 10px 22px; }
  .top-search { margin: 0 20px 16px 22px; }
  .top-search input { width: 100%; height: 38px; padding: 0 2px; background: none; border: 0; border-bottom: 2px solid var(--ink); }
  .side-main { position: relative; display: flex; flex-direction: column; flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: none; }
  .side-link, .top-pages-toggle { position: relative; flex: none; display: flex; align-items: center; gap: 14px; height: 46px; padding: 0 0 0 25px; color: var(--muted); background: none; border: 0; text-align: left; transition: color var(--motion-fast) var(--ease), background-color var(--motion-fast) var(--ease); }
  .side-link[aria-current=page] { color: var(--ink); font-weight: 640; }
  .side-signin { margin-top: auto; }
  .side-link,.brand { text-decoration:none; }
  .side-link:hover, .top-pages-toggle:hover, .side-link:global([data-sheet~=hover]), .top-pages-toggle:global([data-sheet~=hover]) { color: var(--ink); background: var(--hover); }
  .side-link span, .top-pages-lbl, .brand, .top-org, .top-search, .side-tools { transition: opacity var(--m-small) linear; }
  .top-pages { display: flex; flex-direction: column; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .side-tools { flex: none; display: flex; flex-direction: column; align-items: stretch; gap: 2px; padding: 10px 14px 16px; }
  .app-top :global(.top-jump), .side-tools :global(.top-edit), .side-tools :global(.tp-toggle), .app-top :global(.top-health) { display: flex; align-items: center; gap: 6px; min-height: 36px; padding: 0 11px; font-size: 14px; color: var(--muted); background: none; border: 0; text-align: left; }
  .side-tools :global(.top-edit) { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .side-tools :global(.tp-toggle) { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .app-top :global(.top-jump):hover, .side-tools :global(.top-edit:hover), .side-tools :global(.tp-toggle:hover), .app-top :global(.top-jump):global([data-sheet~=hover]) { color: var(--ink); background: var(--hover); }
  .side-tools :global(.top-tip) { display: none !important; }
  .side-tools :global(.tp-panel) { position: fixed; left: calc(var(--side) + 8px); right: auto; top: auto; bottom: 12px; }
  .app-top :global(.top-kbd) { margin-left: 2px; padding: 0 4px; font: 12px/18px var(--font-text); color: var(--muted); border: var(--border) solid var(--line); }
  .app-top :global(.top-jump) :global(.top-kbd):first-of-type { margin-left: auto; }
  .app-top :global(.top-health) :global(b) { color: var(--ink); font-weight: 640; font-variant-numeric: tabular-nums; }
  .app-top :global(.top-health)::before { content: ""; width: 7px; height: 7px; background: var(--live); margin: 0 4px 0 2px; }
  .app-top :global(.top-health)[data-state=offline]::before { background: var(--warn); }
  .app-top > :global([data-slot=note-quick]), .app-top > :global([data-slot=keys-global]), .app-top > :global([data-slot=image-zoom]), .app-top > :global([data-slot=ticket-menu]) { display: contents; }
  .side-link:focus-visible, .side-fold:focus-visible, .top-pages-toggle:focus-visible, .brand:focus-visible, .app-top :global(.top-jump):focus-visible, .side-link:global([data-sheet~=focus]), .side-fold:global([data-sheet~=focus]), .top-pages-toggle:global([data-sheet~=focus]), .brand:global([data-sheet~=focus]), .app-top :global(.top-jump):global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -3px; }
  .top-pages-menu { position: fixed; left: calc(var(--side) + 8px); top: 72px; z-index: 40; display: flex; flex-direction: column; gap: 4px; width: 320px; padding: 10px; background: var(--card); border: var(--border) solid var(--line); box-shadow: 0 10px 30px var(--shadow); }
  .side-tools :global(.tp-panel) { animation: menu-in var(--m-small) var(--e-enter); transform-origin: 0 100%; }
  @keyframes menu-in { from { opacity: 0; transform: scale(.97) translateX(-8px); } }
  .app-top :global(.tree) { position: fixed; z-index: 30; left: var(--side); top: 0; bottom: var(--foot); width: min(380px, calc(100vw - var(--side))); box-sizing: border-box; overflow: auto; scrollbar-width: none; padding: 18px 12px 28px; white-space: normal; background: var(--bg); border-right: var(--border) solid var(--line); animation: tree-in var(--m-panel) var(--e-enter); }
  .app-top :global(.tree-scrim) { position: fixed; z-index: 29; inset: 0 0 var(--foot) var(--side); padding: 0; background: var(--shadow); border: 0; animation: scrim-in var(--m-panel) linear; }
  .app-top :global(.tree-head) { display: flex; gap: 4px; margin: 0 0 8px; }
  .app-top :global(.tree-head) :global(a) { display: flex; align-items: center; min-height: 44px; padding: 0 12px; font-size: 15px; color: var(--ink); }
  .app-top :global(.tree-head) :global(a):hover, .app-top :global(.tree-head) :global(a):global([data-sheet~=hover]) { background: var(--hover); }
  @keyframes tree-in { from { opacity: 0; translate: -14px 0; } }
  @keyframes scrim-in { from { opacity: 0; } }
  .side-mark { position: absolute; left: 0; top: 0; width: 3px; height: 20px; margin-top: 13px; background: var(--ink); transition: transform var(--m-panel) var(--e-move), opacity var(--m-small) linear; }
  .top-pages-menu input { padding: 4px 8px; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .top-pages-menu input:focus-visible, .top-pages-menu input:global([data-sheet~=focus]) { outline: none; border-color: var(--focus); box-shadow: 0 0 0 2px var(--sel); }
  .top-pages-list { display: flex; flex-direction: column; max-height: min(60vh, 420px); overflow-y: auto; }
  .top-pages-list a { display: flex; gap: 10px; justify-content: space-between; align-items: baseline; padding: 4px 8px; color: var(--ink); text-decoration: none; border-radius: var(--radius-sm); }
  .top-pages-list a[data-active] { background: var(--sel); }
  .top-pages-list a[aria-current=page] .top-page-name { font-weight: var(--weight-bold); }
  .top-page-href { font-size: 13px; color: var(--muted); }
  .top-pages-none { margin: 4px 8px; font-size: 13px; color: var(--muted); }
  @container menger-navigation (min-width: 721px) and (min-height: 521px) {
    .app-top[data-thin] .side-link span, .app-top[data-thin] .top-pages-lbl, .app-top[data-thin] .brand { opacity: 0; }
    .app-top[data-thin] .top-org, .app-top[data-thin] .top-search, .app-top[data-thin] .side-tools { opacity: 0; visibility: hidden; }
  }
  @container menger-navigation ((max-width: 720px) or ((max-height: 520px) and (orientation: landscape))) {
    .side-head, .top-org, .top-search, .side-tools { display: none; }
    .app-top[data-open] .side-tools { display: flex; position: fixed; z-index: 41; left: 0; right: 0; bottom: var(--foot); background: var(--card); border-top: var(--border) solid var(--line); }
    .app-top[data-open] .top-org { display: block; position: fixed; z-index: 42; left: 0; right: 0; top: 0; margin: 0; padding: 12px 16px; background: var(--card); }
    .app-top :global(.top-kbd) { display: none; }
  }
  @container menger-navigation (max-width: 720px) {
    .app-top { inset: auto 0 0 0; width: auto; height: calc(54px + env(safe-area-inset-bottom, 0px)); padding: 0 10px calc(6px + env(safe-area-inset-bottom, 0px)); background: var(--bg); border: 0; }
    .app-top[data-typing] { height: 0; padding: 0; border-width: 0; box-shadow: none; }
    .side-main { flex-direction: row; overflow: hidden; }
    .side-link, .top-pages { flex: 1 1 0; min-width: 0; }
    .side-link, .top-pages-toggle { height: 46px; justify-content: center; gap: 0; padding: 0; }
    .side-link span, .top-pages-lbl { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    .side-link[href="#/threads"], .side-link[href="#/search"], .side-link[href="#/studio"] { display: none; }
    .side-main { align-items:center; -webkit-tap-highlight-color:transparent; }
    .side-signin { margin-top:0; }
    .side-link:active,.top-pages-toggle:active { transform:none; }
    .side-mark { pointer-events:none; left:0; top:2px; width:min(18%,68px); height:44px; margin:0; border-radius:24px; background:var(--hover); }
    .side-link,.top-pages-toggle { border-radius:24px; }
    .top-pages-toggle { width:100%; }
    .top-pages-menu { left: 0; right: 0; width: auto; top: 64px; bottom: calc(var(--foot) + 168px); }
    .top-pages-list { max-height: none; }
    .top-pages-list a { min-height: 44px; align-items: center; }
  }
  @container menger-navigation (max-height: 520px) and (orientation: landscape) {
    .side-link, .top-pages-toggle { flex: 1 1 44px; height: auto; min-height: 44px; padding: 0; justify-content: center; }
    .side-link span, .top-pages-lbl { position: absolute; clip-path: inset(50%); }
    .top-pages-menu { top: 8px; bottom: 8px; }
  }
  @media (prefers-reduced-motion: reduce) { .app-top, .fold-bar, .side-link, .top-pages-toggle, .side-mark { transition: none; } .top-pages-menu { animation: none; } }
</style>

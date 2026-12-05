<!-- A clipped viewport around the existing drawing. Opening changes the layer
     of its box, so even an opaque iframe keeps its document and its input. -->
<script module>
  export const uses = [];

  // The ticket mockup's "as a site" layer, also used by the chat. A fixed
  // element alone can still be clipped by a transformed or contained parent.
  export function showPageLayer(box) {
    let frame;
    function show() {
      if (!box.isConnected) { frame = requestAnimationFrame(show); return; }
      if (!box.matches(":popover-open")) box.showPopover();
    }
    show();
    return () => cancelAnimationFrame(frame);
  }
</script>

<script>
  import { bus } from "plexus-ui/host";
  import { tick } from "svelte";
  import ImageZoom from "./image-viewer.svelte";
  let {kind, content = null, fence = null, picture = null, children} = $props();
  const b = bus();
  let box, button, expanded = $state(false);
  let heldHeight = $state(0);
  let right = $state(false), below = $state(false), left = $state(false), above = $state(false);
  let inlineScroll;
  const step = crypto.randomUUID();
  function attach(node) {
    const scroller = node.parentElement;
    if (content) {
      if (node.moveBefore && content.isConnected && node.isConnected) node.moveBefore(content,null);
      else node.append(content);
      if (fence) node.append(fence);
    }
    // Only a table wider than its viewport needs a two-axis pan. Compact tables
    // keep the same responsive header/cell layout as the rest of the body.
    let tableWidth = 0;
    if (kind === "table" && content) {
      node.classList.add("wide-table");
      tableWidth = content.getBoundingClientRect().width;
    }
    const measure = () => {
      if (tableWidth) node.classList.toggle("wide-table", tableWidth > scroller.clientWidth);
      const svg = kind==="diagram" && node.querySelector("svg[viewBox]");
      if (svg && svg.viewBox.baseVal.width>0) {
        const width = svg.viewBox.baseVal.width+"px";
        if (svg.style.width!==width) svg.style.width=width;
      }
      left = scroller.scrollLeft > 1; above = scroller.scrollTop > 1;
      right = scroller.scrollLeft + scroller.clientWidth < scroller.scrollWidth-1;
      below = scroller.scrollTop + scroller.clientHeight < scroller.scrollHeight-1;
    };
    const layout = new ResizeObserver(measure);
    layout.observe(node); layout.observe(scroller);
    const changes = new MutationObserver(measure);
    changes.observe(node,{childList:true,subtree:true,attributes:true});
    node.addEventListener("load",measure,true);
    scroller.addEventListener("scroll",measure);
    const pictureClick = e => {
      if (!picture || e.target!==picture || picture.closest("a") || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
      e.preventDefault(); open();
    };
    scroller.addEventListener("click",pictureClick);
    return {destroy(){layout.disconnect(); changes.disconnect(); node.removeEventListener("load",measure,true); scroller.removeEventListener("scroll",measure); scroller.removeEventListener("click",pictureClick);}};
  }
  function open() {
    if (expanded) return;
    const pan = box.querySelector(".pan");
    heldHeight = box.getBoundingClientRect().height;
    inlineScroll = [pan.scrollLeft,pan.scrollTop];
    history.pushState({...history.state, messageArtifact:step},"");
    expanded = true;
  }
  function close() {
    if (!expanded) return;
    expanded = false;
    if (history.state?.messageArtifact === step) history.back();
    tick().then(()=>{
      if (inlineScroll) box?.querySelector(".pan")?.scrollTo(...inlineScroll);
      button?.focus({preventScroll:true});
    });
  }
  $effect(() => {
    if (!expanded) return;
    const back = () => { if (history.state?.messageArtifact !== step) close(); };
    window.addEventListener("popstate",back);
    const keys = b.keys({escape:{to:close,only:true,in_inputs:true,label:"Close artifact"}});
    const told = e => {
      if (e.data?.type==="menger:mockup-key" && e.data.key==="Escape" &&
          [...box.querySelectorAll('iframe[data-buffer=shown]')].some(f=>f.contentWindow===e.source)) close();
    };
    window.addEventListener("message",told);
    const stop = kind !== "picture" ? showPageLayer(box) : null;
    if (stop) {
      box.querySelector(".pan").scrollTo(0,0);
      button.focus({preventScroll:true});
    }
    return () => {
      stop?.(); keys(); window.removeEventListener("popstate",back); window.removeEventListener("message",told);
      if (!box?.isConnected && history.state?.messageArtifact === step) history.back();
    };
  });
</script>

{#if expanded && kind!=="picture"}<div aria-hidden="true" class="space" style:height={heldHeight+"px"}></div>{/if}
<div class="artifact" data-artifact={kind} bind:this={box} popover={expanded && kind!=="picture" ? "manual" : undefined}
  class:right class:below class:left class:above class:large={expanded && kind!=="picture"}>
  <div class="pan" tabindex="0" role="region" aria-label={kind+" content"}>
    <div class="drawing" use:attach>{@render children?.()}</div>
  </div>
  <button type="button" class="enlarge" bind:this={button} aria-label={(expanded?"Close ":"Enlarge ")+kind}
    title={(expanded?"Close ":"Enlarge ")+kind} aria-expanded={expanded} onclick={e=>{e.preventDefault(); if (expanded) close(); else open();}}></button>
</div>
{#if expanded && kind==="picture"}
  <ImageZoom natural {picture} onleave={close}/>
{/if}

<style>
  .space { margin:4px 0; }
  .artifact { box-sizing:border-box; position:relative; isolation:isolate; max-width:100%; margin:4px 0; border:0; box-shadow:inset 0 0 0 1px var(--line); border-radius:var(--radius-sm); color:var(--ink); background:var(--card); }
  .pan { box-sizing:border-box; max-height:calc(var(--artifact-limit,40dvh) - 2px); min-height:44px; overflow:auto; scrollbar-width:none; }
  .pan::-webkit-scrollbar { display:none; }
  .drawing { display:flow-root; min-width:100%; }
  .artifact:not([data-artifact=table],[data-artifact=mockup],[data-artifact=page],[data-artifact=live],[data-artifact=html]) .drawing { width:max-content; }
  .enlarge { position:absolute; z-index:2; top:0; right:0; width:44px; height:44px; display:grid; place-items:center; border:none; background:transparent; color:var(--ink); cursor:pointer; padding:0; }
  .enlarge::after { content:"⛶"; display:grid; place-items:center; width:26px; height:26px; font:18px/1 var(--font-text); border:1px solid var(--line); border-radius:var(--radius-sm); background:var(--card); }
  .large .enlarge::after { content:"×"; }
  .left { --edge-left:var(--line); } .right { --edge-right:var(--line); }
  .above { --edge-top:var(--line); } .below { --edge-bottom:var(--line); }
  .left::before, .right::before, .above::after, .below::after { content:""; position:absolute; inset:var(--edge-inset,0) 0 0; z-index:1; pointer-events:none; }
  .artifact::before { background:linear-gradient(to right,var(--edge-left,transparent),transparent 14px,transparent calc(100% - 14px),var(--edge-right,transparent)); }
  .artifact::after { background:linear-gradient(to bottom,var(--edge-top,transparent),transparent 12px,transparent calc(100% - 12px),var(--edge-bottom,transparent)); }
  .large { --edge-inset:44px; pointer-events:auto; position:fixed; inset:0; width:100%; height:100dvh; max-height:100dvh; max-width:none; margin:0; padding:44px 0 0; border:0; border-radius:0; }
  .large .pan { height:100%; max-height:none; }
  .artifact[data-artifact=code]:not(.large) .drawing :global(.code-card .edge) { padding-right:44px; }
  .artifact:is([data-artifact=file],[data-artifact=audio]):not(.large) .drawing { box-sizing:border-box; padding-right:44px; }
  [data-artifact=picture] .drawing :global(img), [data-artifact=video] .drawing :global(video) { width:auto!important; height:auto!important; max-width:none!important; max-height:none!important; }
  .drawing :global(.mx[data-media=pdf] iframe), .drawing :global(.mx-embed iframe) { width:720px; max-width:none; }
  .drawing :global(.mx[data-media=pdf] iframe) { height:560px; }
  .drawing:global(.wide-table) :global(table) { display:table!important; width:max-content!important; overflow:visible!important; }
  .drawing:global(.wide-table) :global(thead) { display:table-header-group!important; }
  .drawing:global(.wide-table) :global(tbody) { display:table-row-group!important; }
  .drawing:global(.wide-table) :global(tr) { display:table-row!important; }
  .drawing:global(.wide-table) :global(:is(td,th)) { display:table-cell!important; padding:3px 8px!important; }
  .drawing:global(.wide-table) :global(td[data-label])::before { display:none; }
  .drawing :global(pre) { max-width:none; }
  .drawing :global(.svg svg) { width:auto; max-width:none!important; }
</style>

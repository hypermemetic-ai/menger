<!-- Shared by the thread, frame controls and eraser. Keep the choice beside
     the press, in screen pixels even when the canvas underneath is zoomed. -->
<script module>
  export const uses = [];
  export function positionOf(node) {
    const r = node.getBoundingClientRect();
    return {x:r.left, y:r.bottom, anchor:node};
  }
</script>

<script>
  import { bus } from "plexus-ui/host";
  // SURFACE-10: `sheet`, drawn on the sheet — the choice in the flow where it is placed, not over the page.
  let { at, words, accept = () => {}, cancel = () => {}, sheet = null } = $props();
  const b = bus();
  function show(node) {
    if (sheet) return;
    node.showPopover();
    const rect = node.getBoundingClientRect();
    node.style.left = Math.max(4, Math.min(at.x, innerWidth-rect.width-4))+"px";
    node.style.top = Math.max(4, Math.min(at.y+4, innerHeight-rect.height-4))+"px";
    queueMicrotask(()=>{ if (node.isConnected) node.querySelector("button").focus({preventScroll:true}); });
    const keep = () => { cancel(); at.anchor?.focus({preventScroll:true}); };
    const outside = e => { if (!node.contains(e.target)) cancel(); };
    const off = b.keys({escape:{to:keep, in_inputs:true, only:true, label:"Keep the content"}});
    document.addEventListener("pointerdown",outside,true);
    window.addEventListener("blur", cancel);
    return {destroy() {
      off(); document.removeEventListener("pointerdown",outside,true);
      window.removeEventListener("blur",cancel);
    }};
  }
</script>
<div popover="manual" class:sheet={sheet} role="alertdialog" aria-label={words} data-confirm-content use:show>
  <p>{words}</p>
  <button type="button" onclick={() => { cancel(); at.anchor?.focus({preventScroll:true}); }}>Keep</button>
  <button type="button" data-confirm onclick={accept}>Confirm</button>
</div>
<style>
  [popover] { pointer-events:auto; position:fixed; inset:auto; margin:0; box-sizing:border-box; width:max-content; max-width:min(20rem,calc(100vw - 8px)); padding:10px; color:var(--ink); background:var(--card); border:1px solid var(--line); border-radius:var(--radius); box-shadow:0 4px 14px var(--shadow); font:14px/1.4 var(--font-text); }
  .sheet[popover] { display:block; position:static; }
  p { margin:0 0 6px; }
  button { min-width:44px; min-height:46px; padding:0 12px; color:var(--ink); background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); cursor:pointer; }
  [data-confirm] { color:var(--warn); }
</style>

<!-- One message of a thread, drawn: its markdown (sanitized by the host), its media where this page can
     fetch them, and every ticket id in it a pill linking to the ticket (ticket-pills' pass, EDITOR-20).
     The owner, 2026-12-07 (thread qbd4fcw9): "the threads themselves should highlight ticket names and
     turn them into links"; "make sure text wraps not overflows". The caller places `<PillTable/>` once. -->
<script module>
  export const uses = [];
</script>
<script>
  import { markdown } from "plexus-ui/host";
  import { mediaLinks } from "./body-blocks.svelte";
  import { drawPills } from "./ticket-pills.svelte";
  let { text = "" } = $props();
</script>

<div class="words" data-comment-words use:drawPills={text}>{@html markdown(mediaLinks(text ?? ""))}</div>

<style>
  .words { min-width:0; max-width:100%; white-space:normal; overflow-wrap:anywhere; word-break:break-word; }
  .words :global(:is(p,li)) { white-space:pre-line; }
  .words :global(p) { margin:4px 0; }
  .words :global(p:first-child) { margin-top:0; }
  .words :global(p:last-child) { margin-bottom:0; }
  .words :global(img) { display:block; max-width:100%; max-height:36vh; height:auto; object-fit:contain; border-radius:var(--radius-sm); }
  .words :global(pre) { max-width:100%; overflow:auto; white-space:pre-wrap; }
  .words :global(code) { overflow-wrap:anywhere; }
  .words :global(table) { display:block; max-width:100%; overflow:auto; }
  .words :global(a:not(.tpill)) { color:var(--accent); }
  .words :global(a.tpill[data-pill]) { display:inline-flex; align-items:baseline; max-width:100%; padding:0 7px; font-family:var(--font-text); font-size:.92em; line-height:1.45; white-space:nowrap; color:var(--chip-fg); text-decoration:none; background:var(--chip-bg); border:var(--border) solid var(--chip-line); border-radius:var(--radius-pill); }
  .words :global(a.tpill[data-pill]:hover), .words :global(a.tpill[data-pill][data-sheet~=hover]) { border-color:var(--line); }
  .words :global(a.tpill[data-pill]:focus-visible), .words :global(a.tpill[data-pill][data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:1px; }
  .words :global(a.tpill[data-stage=draft]) { color:var(--st-draft-fg); background:var(--st-draft-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=pending]) { color:var(--st-pending-fg); background:var(--st-pending-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=ready]) { color:var(--st-ready-fg); background:var(--st-ready-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=coding]) { color:var(--st-coding-fg); background:var(--st-coding-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=in-review]) { color:var(--st-in-review-fg); background:var(--st-in-review-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=complete]) { color:var(--st-complete-fg); background:var(--st-complete-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=blocked]) { color:var(--st-blocked-fg); background:var(--st-blocked-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=superseded]) { color:var(--st-superseded-fg); background:var(--st-superseded-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=canceled]) { color:var(--st-canceled-fg); background:var(--st-canceled-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=epic]) { color:var(--st-epic-fg); background:var(--st-epic-bg); border-color:transparent; }
  .words :global(a.tpill[data-stage=doc]) { color:var(--st-doc-fg); background:var(--st-doc-bg); border-color:transparent; }
</style>

<!-- FRAME-14: board-layout's own part in real Svelte (svelte/1) — the top bar
     and its filter line, filter-line-sv (SURFACE-6: filter-line.rhx's twin,
     a sibling component of its own; the app's name and link are app-top's,
     SURFACE-2). The sections are board-frame's (SV-4: a svelte/1 layout,
     its sections DOM marks the host fills; board-layout.rhx is retired to
     ui/retired-rhx/). SHELL.176-3: the filter's chips (filter-chips, a
     sibling) under the line, the line kept for what chips cannot say. -->
<script module>
  export const uses = [];
</script>

<script>
  import FilterLine from "./filter-line-sv.svelte";
  import FilterChips from "./filter-chips.svelte";

  let { filter = null } = $props();
</script>

<header class="topbar">
  <h1>Ticket board</h1>
  <div class="lines">
    <FilterLine {filter}/>
    <FilterChips {filter}/>
  </div>
  <span class="hint" data-palette-hint>press / to jump</span>
</header>

<style>
  .topbar { display: flex; align-items: center; gap: clamp(16px, 3vw, 44px); min-height: 62px; padding: 10px max(18px, env(safe-area-inset-left)); background: var(--panel); border-bottom: var(--border) solid var(--line); }
  h1 { margin: 0; color: var(--ink); font: normal clamp(30px, 3.2vw, 48px)/1.05 var(--editorial); letter-spacing: -.05em; }
  .lines { display: flex; flex-direction: column; gap: 6px; flex: 1; min-width: 0; }
  .hint { margin-left: auto; padding-top: 7px; font-size: 11px; color: var(--muted); white-space: nowrap; }
  @media (max-width: 720px) {
    .topbar { flex-direction: column; align-items: stretch; gap: 8px; }
    .hint { display: none; }
  }
</style>

<!-- FRAME-14: board-layout's own part in real Svelte (svelte/1) — the top bar
     and its filter line, filter-line-sv (SURFACE-6: filter-line.rhx's twin,
     a sibling component of its own; the app's name and link are app-top's,
     SURFACE-2). The sections are board-frame's (SV-4: a svelte/1 layout,
     its sections DOM marks the host fills; board-layout.rhx is retired to
     ui/retired-rhx/). SHELL.176-3: the filter's chips (filter-chips, a
     sibling) under the line, the line kept for what chips cannot say.
     APP-132: the board says what its sidebar holds (`side.page`, app-top): its tree, under the route's
     filter (the Recent view the board shows by default does not cut the tree). -->
<script module>
  export const uses = [];
</script>

<script>
  import FilterLine from "./filter-line-sv.svelte";
  import FilterChips, { RECENT } from "./filter-chips.svelte";
  import { bus } from "plexus-ui/host";

  let { filter = null } = $props();
  const b = bus();
  $effect(() => { b.emit("side.page", { here: "board", holds: { label: "Tree", component: "nav-tree-sv", props: { filter: filter === RECENT ? null : filter } } }, { sticky: true }); });
</script>

<header class="topbar">
  <div class="lines">
    <FilterLine {filter}/>
    <FilterChips {filter}/>
  </div>
  <span class="hint" data-palette-hint>press / to jump</span>
</header>

<style>
  .topbar { display: flex; align-items: flex-start; gap: 14px; min-height: 46px; padding: 16px 40px 8px 56px; background: var(--panel); border: 0; }
  .lines { display: flex; flex-direction: column; gap: 6px; flex: 1; min-width: 0; }
  .hint { margin-left: auto; padding-top: 7px; font-size: 13px; color: var(--muted); white-space: nowrap; }
  @media (max-width: 720px) {
    .topbar { gap: 8px; padding: 10px 14px; }
    .hint { display: none; }
  }
</style>

<script module>
  export const uses = [];
  const destinations = [
    { label: "Tickets", href: "#/board", icon: "M3 6h18v4a2 2 0 0 0 0 4v4H3v-4a2 2 0 0 0 0-4z M15 7.5v2m0 2v2m0 2v1" },
    { label: "Notes", href: "#/", icon: "M5 3h10l4 4v14H5z M14 3v5h5 M8.5 12h7m-7 4h5" },
    { label: "Search", href: "#/search", icon: "M16 16l5 5 M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0z" }
  ];
  function section(hash) {
    const [page = ""] = hash.replace(/^#\/(?:sv\/|rhx\/)?/, "").split("/");
    if (["", "note", "doc"].includes(page)) return "Notes";
    if (page === "search") return "Search";
    if (["board", "f", "ticket", "t", "edit", "form", "new", "bulk", "actions", "queue", "ready", "waves", "blockers", "filters", "facets", "counts"].includes(page)) return "Tickets";
    return null;
  }
</script>

<script>
  import { onMount } from "svelte";
  let { sheet = null, children } = $props();
  let selected = $state(null);
  let height = $state(0);
  let bar = $state(null);
  onMount(() => {
    const moved = () => { selected = section(location.hash || "#/"); };
    moved();
    window.addEventListener("hashchange", moved);
    window.addEventListener("menger.address", moved);
    return () => {
      window.removeEventListener("hashchange", moved);
      window.removeEventListener("menger.address", moved);
    };
  });
  $effect(() => {
    if (sheet || !bar || !height) return;
    const host = bar.closest("[data-slot=agent-follow]")?.parentElement;
    host?.style.setProperty("--menger-dock-height", height + "px");
    return () => host?.style.removeProperty("--menger-dock-height");
  });
</script>

{#if !sheet}<div aria-hidden="true" style:height={height + "px"}></div>{/if}
<div class="bar" class:sample={!!sheet} bind:this={bar} bind:offsetHeight={height}>
  <nav aria-label="Menger" data-surface="app-dock">
    {#each destinations as item (item.href)}
      <a href={item.href} aria-current={selected === item.label ? "location" : undefined}>
        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d={item.icon}/></svg>
        <span>{item.label}</span>
      </a>
    {/each}
    {@render children?.()}
  </nav>
</div>

<style>
  .bar { position: fixed; inset: auto 0 0; z-index: 18; background: var(--panel); border-top: 1px solid var(--line); padding: 3px max(6px, env(safe-area-inset-right)) calc(3px + env(safe-area-inset-bottom)) max(6px, env(safe-area-inset-left)); }
  .bar.sample { position: relative; inset: auto; }
  nav { display: flex; align-items: stretch; justify-content: center; gap: 4px; max-width: 32rem; margin: auto; }
  a { display: flex; align-items: center; justify-content: center; gap: 7px; flex: 1 1 0; min-width: 0; min-height: 44px; color: var(--muted); border-radius: var(--radius); font: 600 13px/1.15 var(--font-text); }
  a:hover, a:global([data-sheet~=hover]) { background: var(--bg); color: var(--ink); }
  a[aria-current] { color: var(--accent); background: var(--bg); box-shadow: inset 0 -2px var(--accent); }
  a:focus-visible, a:global([data-sheet~=focus]) { outline: 2px solid var(--accent); outline-offset: -2px; }
  @media (max-width: 600px) {
    a { flex-direction: column; gap: 3px; min-height: 48px; font-size: 12px; }
  }
</style>

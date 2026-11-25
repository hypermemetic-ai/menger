<script module>
  export const uses = ["session.whoami"];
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
  import { live } from "plexus-ui/host";
  let { sheet = null, sampleWorkNote = "", children } = $props();
  const identity = live({ snapshot: "session.whoami", params: {}, key: "principal", when: () => !sheet });
  const principal = $derived(identity.rows.find(row => row.principal)?.principal ?? "");
  let workNote = $state("");
  function updateWork() {
    if (sheet) { workNote = sampleWorkNote; return; }
    workNote = "";
    if (!principal) return;
    try {
      const registry = JSON.parse(sessionStorage.getItem("menger.session.work." + principal));
      if (!registry || Array.isArray(registry) || typeof registry !== "object") return;
      const notes = Object.values(registry).filter(id => typeof id === "string" && id);
      const current = location.hash.match(/^#\/(?:note|doc)\/([^/?]+)$/)?.[1];
      workNote = notes.includes(current) ? current : notes.at(-1) || "";
    } catch { /* Storage is optional. */ }
  }
  $effect(updateWork);
  $effect(() => {
    if (sheet) return;
    window.mengerWorkPrincipal = principal;
    window.dispatchEvent(new Event("menger.work-session"));
  });
  function openWork(event) {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    try { sessionStorage.setItem("menger.session.work.open", workNote); } catch { /* same-page activation still works */ }
    window.dispatchEvent(new CustomEvent("menger.open-work", { detail: { note: workNote } }));
  }
  let selected = $state(null);
  let height = $state(0);
  let bar = $state(null);
  onMount(() => {
    const moved = () => { selected = section(location.hash || "#/"); updateWork(); };
    moved();
    window.addEventListener("menger.work-changed", updateWork);
    window.addEventListener("hashchange", moved);
    window.addEventListener("menger.address", moved);
    return () => {
      window.removeEventListener("menger.work-changed", updateWork);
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
    {#if workNote}
      <a href={"#/note/" + encodeURIComponent(workNote)} onclick={openWork}>
        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="7" width="18" height="13" rx="2"/><path d="M8 7V5a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2 M3 12a24 24 0 0 0 18 0 M10 13v2h4v-2"/></svg>
        <span>Work</span>
      </a>
    {/if}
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

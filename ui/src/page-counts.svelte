<!-- STUDIO-12: a component alone, for its browser cases — a page like every
     route's, placing one svelte/1 component by its bound mark
     (`plexus-ui:nav-counts`) and nothing else (no top: the app's pages
     carry it). #/counts/:filter: nav-counts. SV-4: real Svelte (svelte/1),
     page-counts.rhx's port (ui/retired-rhx/ keeps that one). -->
<script module>
  export const uses = [];
</script>

<script>
  import NavCounts from "plexus-ui:nav-counts";
  let { filter = null } = $props();
</script>

<section class="page page-counts">
  <span data-slot="studio" data-component="studio-open" data-standalone="true"></span>
  <NavCounts filter={filter}/>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-counts { color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
</style>

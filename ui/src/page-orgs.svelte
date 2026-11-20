<!-- STUDIO-12: the orgs page, placing its svelte/1 component by its bound mark, the app's top in its `top` section and the palette in its `palette` section (app-top by ui/slots.json). #/orgs: orgs-list. SV-4: real Svelte (svelte/1), page-orgs.rhx's port (ui/retired-rhx/). -->
<script module>
  export const uses = [];
</script>

<script>
  import OrgsList from "plexus-ui:orgs-list";
</script>

<section class="page page-orgs">
  <div data-slot="top" data-here="orgs"></div>
  <header class="page-title"><h1>organizations</h1><a href="#/permissions">Manage permissions</a></header>
  <OrgsList/>
  <div data-slot="palette"></div>
</section>

<style>
  .page-orgs { min-height: 100vh; min-height: 100dvh; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-title { max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title a { color: var(--accent); }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
</style>

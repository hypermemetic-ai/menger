<!-- DESIGN.200-27: the first screen — the Design notes workspace as the app
     (owner, 2026-11-26: "deploy the design notes version of menger"; then, of
     it on test: "deploy it to prod"). A page like every route's (STUDIO-12),
     placing super-ego-study by its bound mark: the shell fills the window and
     carries its own navigation (its sidebar: Tickets, Notes, Search, the page
     finder, Work), so this page marks no top and no palette. The editor's own
     screen is still `#/note/:note` and `#/edit/:id` (page-editor). -->
<script module>
  export const uses = [];
</script>

<section class="page page-workspace">
  <div data-slot="super-ego-study" data-component="super-ego-study"></div>
</section>

<style>
  .page-workspace { position: relative; height: 100vh; height: 100dvh; overflow: hidden; background: var(--ws-window); }
</style>

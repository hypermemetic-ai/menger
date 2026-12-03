<!-- ACCESS-71: the users page, #/users — everyone who reaches menger, who they are and what they
     hold: users-list by its bound mark, the app's top in its `top` section and the palette in its
     `palette` section (app-top and jump-palette-sv by ui/slots.json); its sibling is page-orgs's
     permissions view, which a row opens on its member. -->
<script module>
  export const uses = [];
</script>

<script>
  import UsersList from "plexus-ui:users-list";
</script>

<section class="page page-users">
  <div data-slot="top" data-here="users"></div>
  <header class="page-title">
    <h1>users</h1>
    <nav><a href="#/orgs">Organizations</a><a href="#/permissions">Permissions</a></nav>
  </header>
  <UsersList/>
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-users { min-height: 100vh; min-height: calc(100dvh - var(--foot, 0px)); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-title { display: flex; align-items: baseline; gap: 18px; flex-wrap: wrap; max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
  .page-title nav { display: flex; gap: 14px; }
  .page-title a { color: var(--accent); }
  @media (max-width: 720px) { .page-title { padding: 12px 12px 0; } }
</style>

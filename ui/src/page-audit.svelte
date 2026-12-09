<!-- ACCESS-77: the record of every call, for an admin of everything — #/audit, #/audit/:member (one
     member's, by the users page's opaque id): audit-log by its bound mark, the palette in its own section. -->
<script module>
  export const uses = [];
</script>

<script>
  import AuditLog from "plexus-ui:audit-log";
  let { member = null } = $props();
</script>

<section class="page page-audit">
  <header class="page-title">
    <h1>record of calls</h1>
    <nav><a href="#/users">Users</a></nav>
  </header>
  <AuditLog {member}/>
  <div data-slot="palette"></div>
</section>

<style>
  .page-audit { min-height: 100vh; min-height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-title { display: flex; align-items: baseline; gap: 18px; max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
  .page-title a { color: var(--accent); }
  @media (max-width: 720px) { .page-title { padding: 12px 12px 0; } }
</style>

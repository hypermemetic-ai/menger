<!-- ACCESS-77: where each view as you went — #/views (the notice's link), #/views/:view (one opened):
     views-record by its bound mark, the palette in its own section. -->
<script module>
  export const uses = [];
</script>

<script>
  import ViewsRecord from "plexus-ui:views-record";
  let { view = null } = $props();
</script>

<section class="page page-views">
  <header class="page-title"><h1>views as you</h1></header>
  <ViewsRecord {view}/>
  <div data-slot="palette"></div>
</section>

<style>
  .page-views { min-height: 100vh; min-height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-title { max-width: 880px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
  @media (max-width: 720px) { .page-title { padding: 12px 12px 0; } }
</style>

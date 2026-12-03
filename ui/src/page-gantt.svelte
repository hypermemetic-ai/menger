<!-- APP-118: the Gantt page, `#/gantt` and `#/gantt/:filter` — the app's top
     in its `top` section and the palette in its `palette` section (app-top
     and jump-palette-sv by ui/slots.json), a filter line, and gantt-chart by
     its bound mark under the route's filter (`#/gantt`: the board's default,
     gantt-chart's RECENT). Enter on the line moves the address to
     `#/gantt/<the text>` (empty: `#/gantt`), so a chart is a link; the
     chart says a refusal itself. A route because the owner asked for a page
     that takes a filter (APP-118, "It should take in a filter and then
     render all tickets on the chart"), reached by its address. -->
<script module>
  export const uses = [];
  const RECENT = "changed within 24h · order changed";
</script>

<script>
  import { untrack } from "svelte";
  import { bus } from "plexus-ui/host";
  import GanttChart from "plexus-ui:gantt-chart";

  let { filter = null } = $props();
  const b = bus();
  const shown = $derived(filter == null || String(filter).trim() === "" ? RECENT : filter);
  let q = $state(untrack(() => shown));
  $effect(() => {
    const f = shown;
    untrack(() => { q = f; });
  });
  function go(ev) {
    ev.preventDefault();
    const t = q.trim();
    b.navigate(t === "" || t === RECENT ? "#/gantt" : "#/gantt/" + encodeURIComponent(t));
  }
</script>

<section class="page page-gantt">
  <div data-slot="top" data-here="gantt"></div>
  <header class="page-title">
    <h1>gantt</h1>
    <form class="pg-filter" onsubmit={go}>
      <label for="pg-filter-q">filter</label>
      <input id="pg-filter-q" data-field="filter" spellcheck="false" autocomplete="off" bind:value={q} placeholder="a filter, e.g. under APP and not category done"/>
    </form>
  </header>
  <GanttChart filter={shown}/>
  <div data-slot="palette"></div>
</section>

<style>
  .page-gantt { display: flex; flex-direction: column; height: 100vh; height: calc(100dvh - var(--foot, 0px)); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-gantt > [data-slot=top] { flex: none; }
  .page-title { flex: none; display: flex; gap: 14px; align-items: center; padding: 8px 14px; background: var(--panel); border-bottom: var(--border) solid var(--line); }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 16px; font-weight: var(--weight-strong); color: var(--ink); }
  .pg-filter { flex: 1; min-width: 0; display: flex; gap: 8px; align-items: center; }
  .pg-filter label { color: var(--muted); }
  .pg-filter input { flex: 1; min-width: 0; padding: 4px 8px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .pg-filter input:focus, .pg-filter input:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -1px; }
  .page-gantt > :global([data-slot=gantt-chart]) { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .page-gantt > :global([data-slot=gantt-chart]) > :global(*) { flex: 1; min-width: 0; min-height: 0; display: flex; }
  @media (max-width: 600px) {
    .page-title h1 { display: none; }
  }
</style>

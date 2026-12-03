<!-- FRAME-14: the frame the board is drawn in. SV-4: a layout in real Svelte
     (svelte/1, board-frame.rhx's port; ui/retired-rhx/ keeps that one): its
     sections are DOM marks, `<div data-slot="…">`, which the host fills
     (CONTRACT.md "A layout in any profile"; ui/slots.json the defaults). It
     places its sections and nothing else (tests/apart.rs holds it to that).
     SURFACE-2: the board is `#/board` and `#/f/:filter` (`#/sv/…` and
     `#/rhx/…` kept as aliases); `top` the app's top (app-top), `bar` the top
     bar and its filter line (board-layout-sv), then the nav column — the
     nav, the facets (nav-facets) and the saved filters (filters-saved,
     compact; SURFACE-6) and the board's keymap (keys-help) — the board with
     the bulk bar under it (bulk-bar, SURFACE-5: it hears `board.selected`),
     and the palette. A section is placed only with its default: one with
     none costs the first row ~0.3 s (SURFACE-2's probe). The route gives the
     filter (`#/board` none, `#/f/:filter` the text); every section gets it
     as `data-filter`. FRAME-50: the facets and the saved filters wait for
     `board.drawn` (`after`): a section cannot assume the board beside it is
     mounted yet. SHELL.176-3: the route with no filter is the Recent view —
     `changed within 24h · order changed`, the board's default (owner,
     2026-11-13: "give me a recent tickets page, or filter on the board. make
     that the default board view") — and every section gets that text, so it
     is shown, changed and cleared as any filter is. The All view,
     `#/f/· order code` (every ticket in the store's order), is the board with
     no filter, as `#/board` was: its sections get none. The top (its search
     carries the board's filter) gets only a filter the route names, so a
     search from the default board is not cut to the last 24 hours.
     UI-20: `tile`, over the board's body, the loading tile (menger-tile by
     ui/slots.json) until the rows say `board.drawn` and the nav `nav.drawn`
     (both sticky; on a phone the body is the nav). -->
<script module>
  export const uses = [];
  /** SHELL.176-3: the board's filter when the route names none (filter-chips' RECENT). */
  const RECENT = "changed within 24h · order changed";
</script>

<script>
  let { filter: routed = null } = $props();
  const filter = $derived(routed == null ? RECENT : /^\s*·\s*order code\s*$/i.test(routed) ? null : routed);
</script>

<div class="board-layout" data-board-layout data-filter={filter}>
  <div data-slot="top" data-filter={routed == null ? null : filter} data-here="board"></div>
  <div data-slot="bar" data-filter={filter}></div>
  <div class="board-body">
    <div class="board-side">
      <div class="nav" data-slot="nav" data-filter={routed ?? RECENT}></div>
      <div data-slot="facets" data-filter={filter} data-after="board.drawn"></div>
      <div data-slot="saved" data-filter={filter} data-compact="true" data-after="board.drawn"></div>
      <div data-slot="keys" hidden></div>
    </div>
    <div class="board-main">
      <div class="main" data-slot="main" data-filter={filter}></div>
      <div data-slot="bulk"></div>
    </div>
    <div class="tile" data-slot="tile" data-until="board.drawn nav.drawn"></div>
  </div>
  <div data-slot="palette"></div>
</div>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .board-layout { display: flex; flex-direction: column; height: 100vh; height: calc(100dvh - var(--foot, 0px)); background: var(--bg); color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .board-body { position: relative; flex: 1; min-height: 0; display: flex; }
  /* UI-20: the loading tile over the board's body until the rows and the nav are drawn. */
  .tile { position: absolute; inset: 0; z-index: 3; pointer-events: none; }
  .board-side { order: 2; width: 330px; flex: none; display: flex; flex-direction: column; border: 0; padding: 22px 28px 40px 12px; overflow: auto; scrollbar-width: thin; background: var(--panel); }
  .nav { flex: 1 0 auto; }
  .board-side > [data-slot=keys] { display: none; }
  .board-main { padding-left: 42px; flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .main { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .main > :global(*) { flex: 1; min-width: 0; display: flex; }
  .board-layout > [data-slot=top] > :global(*), .board-layout > [data-slot=bar] > :global(*) { display: block; }
  /* On a phone the board is the tree nav: the side column takes the width,
     its nav alone (no facets, saved filters or keymap), and the rows and the
     bulk bar are not drawn; a shortcode or a child opens its ticket. */
  @media (max-width: 720px) {
    .board-side { flex: 1; width: auto; border-right: 0; }
    .board-side > :not(.nav) { display: none; }
    .board-main { display: none; }
    .board-side { padding: 0 8px; }
  }
</style>

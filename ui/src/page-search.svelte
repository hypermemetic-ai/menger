<!-- STUDIO-12: the search page, placing search-page (svelte/1: the query's
     two lists, find and search, and its pager) by its bound mark, the palette in its own section, so ctrl+k jumps from
     here too. #/search, #/search/:q and #/search/:q/f/:filter: the query and
     the filter from the route. SV-4: real Svelte (svelte/1), page-search.rhx's
     port (ui/retired-rhx/). ARCHIVE-8: #/search/:q/include/archived (and
     …/include/archived/f/:filter) — `include`, the archive switch.
     APP-130: the page is the app's one search, drawn in it: its `palette` section (jump-palette-sv, as on
     every page) told `place="page"`, with the route's words, filter and archive switch. search-page's two
     lists are no longer placed here. -->
<script module>
  export const uses = [];
</script>

<script>
  let { q = null, filter = null, include = null } = $props();
</script>

<section class="page page-search">
  <div data-slot="palette" data-place="page" data-q={q ?? undefined} data-filter={filter ?? undefined} data-include={include ?? undefined}></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-search { min-height: 100vh; min-height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
</style>

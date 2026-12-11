<!-- EDITOR-4: the first screen — a page like every route's (STUDIO-12),
     placing editor-screen by its bound mark: `#/` for an empty note, made
     when it is written in (owner, 2026-12-09), `#/edit/:id` for a given ticket; the palette stays in its page section. A full-height column: the two halves
     scroll in their own boxes under the bar (EDITOR-8: one surface and the
     notes beside it). The board is at `#/board`. V2-29, NOTES-3:
     `#/note/:note` opens a note of the notes service on the same surface,
     and `#/doc/:doc` — the link a note had before — opens the same note. V2-42:
     `#/t/:uid/:tail/edit` — a ticket by its uid; editor-screen resolves it.
     SV-4: real Svelte (svelte/1), page-editor.rhx's port (ui/retired-rhx/).
     UI-20: the `tile` section (menger-tile by ui/slots.json) covers the
     surface until editor-screen says what it opened is drawn. ACCESS-73: for someone who holds
     nothing (waiting-note's sticky `access.waiting`), neither is drawn: the top's notice is the page,
     and under it (DOCS-14) start-here draws the start page, the first thing a new person reads. -->
<script module>
  export const uses = [];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { id = null, note = null, doc = null, uid = null } = $props();
  const b = bus();
  // UI-20: ready once editor-screen says what it opened is drawn (`editor.ready { id }`, sticky) for the
  // note or ticket the route names (any, at `#/` and by a uid); until then the loading tile covers it.
  let said = $state(null);
  b.on("editor.ready", (d) => (said = d ?? {}), { last: true });
  const want = $derived(note ?? doc ?? id ?? null);
  const ready = $derived(said != null && (want == null || said.id === want));
  // ACCESS-73: someone who holds nothing has no notes to write here: waiting-note (in the top) says so,
  // and the surface is not drawn under it.
  let waiting = $state(false);
  b.on("access.waiting", (d) => (waiting = !!d?.waiting), { last: true });
</script>

<section class="page page-editor">
  {#if !waiting}
    <div data-slot="editor-screen" data-component="editor-screen" data-id={id} data-note={note ?? doc} data-uid={uid}></div>
    <div class="pe-tile" data-slot="tile" data-ready={ready ? "true" : "false"}></div>
  {:else}
    <div data-slot="start-here" data-component="start-here"></div>
  {/if}
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-editor { position: relative; display: flex; flex-direction: column; height: 100vh; height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-editor > :global([data-slot=editor-screen]) { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .page-editor > :global([data-slot=start-here]) { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .page-editor > :global([data-slot=editor-screen]) > :global(*) { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  /* UI-20: the loading tile over the surface (below the top) until what it opens is drawn. */
  .pe-tile { position: absolute; inset: 0; z-index: 3; pointer-events: none; }
</style>

<!-- DOCS-14: the start page, drawn where a new person lands. The owner, 2026-12-11: "we need a docs
     page starting with how to use menger that a person can read … publically accessible and the first
     thing that loads in for a new user". The page is the doc labelled `start-here` (on the
     tracker DOCS-1 itself, which opens with it — the owner: "we don't want further doc numbers. we
     want to update the original docs" — in DOCS, which everyone signed in reads); this finds the first such doc the
     caller reads (`tickets.list`, as them) and draws its body read-only, without the tracker's own
     first line (`**Fulfils:** …`). None read: nothing drawn. Placed by page-editor at `#/` for a
     person who waits for access (ACCESS-73), under waiting-note. `sample` (JSON text: `{ title, body }`)
     draws a given page and calls nothing, for the sheet.
     Marks: `[data-surface=start-here]`, `[data-field=page]`. -->
<script module>
  export const uses = ["tickets.list", "tickets.get"];
  /** The doc a new person is shown first. */
  export const FILTER = "label start-here and kind doc";
  /** A body without the line that ties it to its spec, which is the tracker's bookkeeping. */
  export const words = (body) => (body ?? "").replace(/^\s*\*\*Fulfils:\*\*[^\n]*\n+/, "");
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";
  import BodyRenderer from "./body-renderer.svelte";

  let { sample = null } = $props();
  const b = bus();
  let page = $state(null);

  onMount(async () => {
    if (sample != null) { page = JSON.parse(sample); return; }
    try {
      const r = await b.call("tickets.list", { filter: FILTER, limit: 1 });
      page = r.events?.find((e) => e.type === "rows")?.items?.[0]?.ticket ?? null;
    } catch { /* nothing to draw */ }
  });
</script>

{#if page?.body}
  <section class="start-here" data-surface="start-here" aria-label={page.title}>
    <div class="sh-page" data-field="page">
      <BodyRenderer body={words(page.body)} pills={{ kind: "tickets" }} attachments={{ kind: "authenticated" }}/>
    </div>
  </section>
{/if}

<style>
  .start-here { flex: 1; min-height: 0; overflow-y: auto; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .sh-page { max-width: 720px; margin: 0 auto; padding: 4px 20px 48px; }
  @media (max-width: 720px) { .sh-page { padding: 0 12px 32px; } }
</style>

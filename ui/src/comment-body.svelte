<!-- APP-131. A message has no ticket id. The page already has a media-draw
     that takes body text. Its mockups need the message width and its frame
     reads, so draw those pieces in the authored component's own context. -->
<script module>
  import { blocks, pageTag, rawPieces, refDefs } from "./body-blocks.svelte";
  export const uses = ["tickets.get", "tickets.list"];

  function sections(body) {
    const pages = blocks(body).filter(p => p.page);
    if (!pages.length) return [{body}];
    const defs = refDefs(body);
    const parts = [];
    let start = 0;
    const prose = end => {
      const text = body.slice(start, end);
      if (text.trim()) parts.push({body:text + defs});
    };
    for (const page of pages) {
      prose(page.from);
      parts.push({page});
      start = page.to;
    }
    prose(body.length);
    return parts;
  }
</script>

<script>
  import { setContext } from "svelte";
  import Mockup from "./m-mockup.svelte";
  import LivePage from "./m-live.svelte";
  import RawPage from "./m-page.svelte";

  let { body = "" } = $props();
  const version = document.querySelector('meta[name="menger-ui-version"]')?.content;
  setContext("menger:inline-pages", () => true);
  const parts = $derived(sections(body));
</script>

{#each parts as part}
  {#if part.page}
    {@const p = part.page}
    <div data-message-part="page">
      {#if p.raw}<RawPage source={p.text} pieces={rawPieces(p.text)} diagramVersion={version}/>
      {:else if pageTag(p) === "m-live"}<LivePage source={p.text}/>
      {:else}<Mockup source={p.text}/>{/if}
    </div>
  {:else}
    <div data-message-part="prose" data-slot="prose" data-component="media-draw" data-version={version} data-body={part.body}></div>
  {/if}
{/each}

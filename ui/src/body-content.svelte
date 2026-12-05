<script module>
  import { blocks, bodyQuestions, pageTag, rawPieces, refDefs } from "./body-blocks.svelte";
  import { descriptor } from "./body-renderer.svelte";
  import { markdown } from "plexus-ui/host";
  export const uses = ["tickets.get", "tickets.list"];

  function artifactKind(page) {
    if (page.raw) return "html";
    if (pageTag(page) === "m-live") return "live";
    const fence = /^\s*(?:`{3,}|~{3,})(\w+)/.exec(page.text)?.[1]?.toLowerCase();
    if (fence === "html") return "html";
    return fence === "page" || /^\s*<(?:!doctype|html)\b/i.test(page.text) ? "page" : "mockup";
  }

  function sections(body) {
    const pages = blocks(body).filter(p => p.page);
    if (!pages.length && !/<m-(?:input|decision)[\s>]/i.test(body)) return [{body}];
    let order = 0, decision = 0;
    const defs = refDefs(body);
    const parts = [];
    let start = 0;
    const prose = end => {
      const region = body.slice(start, end);
      if (!region.trim()) return;
      let pos = 0, text = "";
      const questions = new Map();
      for (const {from, to, input, legacy} of bodyQuestions(region, markdown)) {
        if (from < pos) continue;
        if (legacy) order++; else decision++;
        const mark = crypto.randomUUID();
        questions.set(mark, {...input, id:input.id || (legacy ? "q"+order : "decision:"+decision), declared:input.id});
        text += region.slice(pos,from)+'<m-input data-message-question="'+mark+'"></m-input>';
        pos = to;
      }
      parts.push({body:text+region.slice(pos)+defs, questions});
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
  import { getAllContexts, mount, setContext, unmount } from "svelte";
  import QuestionCard from "./question-card.svelte";
  import Artifact from "./message-artifact.svelte";
  import Mockup from "./m-mockup.svelte";
  import LivePage from "./m-live.svelte";
  import RawPage from "./m-page.svelte";

  let { body = "", answers = null, layout = null, interface: version = document.querySelector('meta[name="menger-ui-version"]')?.content } = $props();
  const boxed = $derived(descriptor(layout)?.artifacts === "boxed");
  setContext("menger:inline-pages", () => true);
  const contexts = getAllContexts();
  const provider = $derived(descriptor(answers));
  const parts = $derived(sections(body));

  // media-draw owns the Markdown layout, including lists and folds. Mount the
  // controls only at the private marks made for this render of the message.
  function placeQuestions(node, questions) {
    if (!questions?.size) return;
    const mounted = new Map();
    function place() {
      for (const [target, app] of mounted) if (!node.contains(target)) {
        unmount(app);
        mounted.delete(target);
      }
      for (const target of node.querySelectorAll("m-input[data-message-question]")) {
        const input = questions.get(target.dataset.messageQuestion);
        if (!input || mounted.has(target)) continue;
        const app = mount(QuestionCard, {target, context:contexts, props:{
          declaration:input, get provider() { return provider; }
        }});
        mounted.set(target,app);
      }
    }
    const watcher = new MutationObserver(place);
    watcher.observe(node, {childList:true, subtree:true});
    place();
    return {destroy() { watcher.disconnect(); for (const app of mounted.values()) unmount(app); }};
  }
</script>

{#each parts as part (part)}
  {#if part.page}
    {@const p = part.page}
    <div data-message-part="page">
      {#snippet frame()}
        {#if p.raw}<RawPage source={p.text} pieces={rawPieces(p.text)} diagramVersion={version}/>
        {:else if pageTag(p) === "m-live"}<LivePage source={p.text}/>
        {:else}<Mockup source={p.text}/>{/if}
      {/snippet}
      {#if boxed}<Artifact kind={artifactKind(p)}>{@render frame()}</Artifact>{:else}{@render frame()}{/if}
    </div>
  {:else}
    <div data-message-part="prose" data-questions={part.questions?.size || undefined} use:placeQuestions={part.questions}>
      <div data-slot="prose" data-component="media-draw" data-version={version} data-body={part.body}></div>
    </div>
  {/if}
{/each}

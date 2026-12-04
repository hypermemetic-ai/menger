<!-- APP-131. A message has no ticket id. The page already has a media-draw
     that takes body text. Its mockups need the message width and its frame
     reads, so draw those pieces in the authored component's own context. -->
<script module>
  import { blocks, pageTag, rawPieces, refDefs } from "./body-blocks.svelte";
  import { messageQuestions } from "./message-question.svelte";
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
    if (!pages.length && !/<m-input[\s>]/i.test(body)) return [{body}];
    let order = 0;
    const defs = refDefs(body);
    const parts = [];
    let start = 0;
    const prose = end => {
      const region = body.slice(start, end);
      if (!region.trim()) return;
      let pos = 0, text = "";
      const questions = new Map();
      for (const {from, to, input} of messageQuestions(region, markdown)) {
        if (from < pos) continue;
        order++;
        const mark = crypto.randomUUID();
        questions.set(mark, {...input, id:input.id || "q"+order});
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
  import MessageQuestion from "./message-question.svelte";
  import Artifact from "./message-artifact.svelte";
  import Mockup from "./m-mockup.svelte";
  import LivePage from "./m-live.svelte";
  import RawPage from "./m-page.svelte";

  let { body = "", answers = "{}", channel = "", thread = "", message = "open", access = "read" } = $props();
  const version = document.querySelector('meta[name="menger-ui-version"]')?.content;
  setContext("menger:inline-pages", () => true);
  const contexts = getAllContexts();
  const records = $derived(JSON.parse(answers));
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
        const app = mount(MessageQuestion, {target, context:contexts, props:{
          input, get channel() { return channel; }, get comment() { return thread; },
          get message() { return message; }, get access() { return access; },
          get record() { return Object.hasOwn(records,input.id) ? records[input.id] : null; }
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
      <Artifact kind={artifactKind(p)}>
        {#if p.raw}<RawPage source={p.text} pieces={rawPieces(p.text)} diagramVersion={version}/>
        {:else if pageTag(p) === "m-live"}<LivePage source={p.text}/>
        {:else}<Mockup source={p.text}/>{/if}
      </Artifact>
    </div>
  {:else}
    <div data-message-part="prose" data-questions={part.questions?.size || undefined} use:placeQuestions={part.questions}>
      <div data-slot="prose" data-component="media-draw" data-version={version} data-body={part.body}></div>
    </div>
  {/if}
{/each}

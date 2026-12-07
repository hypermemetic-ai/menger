<script module>
  import TaskRow, { tasks, blocks, bodyQuestions, pageTag, rawPieces, refDefs } from "./body-blocks.svelte";
  import { idsIn, SKIP } from "./ticket-links.svelte";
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

  function sections(body, piece, definitions, media) {
    const pieces = blocks(body);
    const defs = definitions || refDefs(body);
    const parts = [];
    let order = 0, decisions = 0;
    const ids = new Map();
    const scoped = pieces.filter(p => p.src);
    let start = 0;
    function prose(end) {
      const fullRegion = body.slice(start, end);
      const from = piece ? Math.max(piece.from,start) : start;
      const to = piece ? Math.min(piece.to,end) : end;
      const region = body.slice(from,to);
      if (!fullRegion.trim()) return;
      const controls = new Map(), edits = [];
      const inTag = offset => scoped.some(p => p.from <= start+offset && start+offset < p.to);
      for (const q of bodyQuestions(fullRegion, markdown)) {
        if (inTag(q.from)) continue;
        const ordinal = q.legacy ? "q"+(++order) : "decision:"+(++decisions);
        const id = q.input.id || ordinal;
        const input = {...q.input, id, declared:q.input.id};
        if (ids.has(id)) { ids.get(id).duplicate = true; input.duplicate = true; }
        ids.set(id,input);
        if (start+q.from >= from && start+q.to <= to) edits.push({from:start+q.from-from, to:start+q.to-from, input});
      }
      if (!region.trim()) return;
      for (const row of tasks(fullRegion).rows) {
        if (row.i == null || inTag(row.from)) continue;
        const absolute = start+row.from;
        if (absolute >= from && absolute+row.line.length <= to)
          edits.push({from:absolute-from, to:absolute-from+row.line.length, row:{...row, from:absolute}});
      }
      let pos = 0, text = "";
      const changes = [];
      for (const edit of edits.sort((a,b) => a.from-b.from)) {
        if (edit.from < pos) continue;
        const key = crypto.randomUUID();
        controls.set(key,edit);
        const tag = edit.input ? "m-input" : "m-field";
        const attr = edit.input ? "message-question" : "body-task";
        text += region.slice(pos,edit.from)+'<'+tag+' data-'+attr+'="'+key+'"></'+tag+'>';
        changes.push({at:text.length, delta:edit.to-text.length});
        pos = edit.to;
      }
      text += region.slice(pos);
      if (media?.kind !== "authenticated") {
        text = text.replace(/!?\[([^\]]*)\]\(\s*media:([0-9a-f]{64})\s*\)/gi, (match,label,hash) =>
          media?.kind === "share" && media.files?.[hash] ? match.replace("media:"+hash,media.base+"/media/"+hash) :
          (label || "Attachment")+" (Media unavailable here.)");
      }
      const original = scoped.filter(p => p.from >= from && p.from < to);
      let index = 0;
      const fragments = piece ? [{...piece,text}] : blocks(text,false);
      const absolute = n => from+n+(changes.findLast(c => c.at <= n)?.delta ?? 0);
      for (const p of fragments) {
        if (p.src && original[index]) p.src = original[index++].src;
        if (!piece) { p.from = absolute(p.from); p.to = absolute(p.to); }
      }
      const template = document.createElement("template");
      template.innerHTML = markdown(region);
      const walker = document.createTreeWalker(template.content, NodeFilter.SHOW_TEXT);
      let hasIds = !!template.content.querySelector("m-ticket[ref]");
      while (!hasIds && walker.nextNode()) {
        const n = walker.currentNode;
        hasIds = !n.parentElement?.closest(SKIP) && idsIn(n.data).length > 0;
      }
      parts.push({body:text+defs, fragments, defs, controls, hasIds});
    }
    for (const p of pieces) if (p.page) {
      prose(p.from);
      if (!piece || p.from === piece.from) parts.push({page:p});
      start = p.to;
    }
    prose(body.length);
    return parts;
  }
</script>

<script>
  import { bus } from "plexus-ui/host";
  import { getAllContexts, mount, setContext, unmount } from "svelte";
  import QuestionCard from "./question-card.svelte";
  import Artifact from "./message-artifact.svelte";
  import Mockup from "./m-mockup.svelte";
  import LivePage from "./m-live.svelte";
  import RawPage from "./m-page.svelte";

  let { body = "", owner = null, pills = null, attachments = null, piece = null, definitions = "", answers = null, bounds = null, interface: version = document.querySelector('meta[name="menger-ui-version"]')?.content } = $props();
  const boxed = $derived(descriptor(bounds)?.artifacts === "boxed");
  setContext("menger:inline-pages", () => boxed);
  const contexts = getAllContexts();
  const provider = $derived(descriptor(answers));
  const documentOwner = $derived(descriptor(owner));
  const b = bus();
  const parts = $derived(sections(body, descriptor(piece), definitions, descriptor(attachments)));
  const waiting = new Map();
  $effect(() => {
    const channel = documentOwner?.channel;
    if (!channel) return;
    const off = b.on(channel+".saved", e => { waiting.get(e.request)?.(e.error); waiting.delete(e.request); });
    return () => { off(); for (const done of waiting.values()) done("This body has changed."); waiting.clear(); };
  });
  function toggle(row) {
    const request = crypto.randomUUID();
    return new Promise(done => {
      waiting.set(request,done);
      b.emit(documentOwner.channel, {request,id:documentOwner.id, from:row.from, line:row.line, original:body});
    });
  }

  // media-draw owns the Markdown layout, including lists and folds. Mount the
  // controls only at the private marks made for this render of the message.
  function placeControls(node, controls) {

    const mounted = new Map();
    function place() {
      for (const [target, app] of mounted) if (!node.contains(target)) {
        unmount(app);
        mounted.delete(target);
      }
      for (const target of node.querySelectorAll("[data-message-question],[data-body-task]")) {
        const edit = controls.get(target.dataset.messageQuestion ?? target.dataset.bodyTask);
        if (!edit || mounted.has(target)) continue;
        const app = edit.input ? mount(QuestionCard, {target, context:contexts, props:{
          declaration:edit.input, get provider() { return provider; }
        }}) : mount(TaskRow, {target, context:contexts, props:{
          row:edit.row, get ontoggle() { return documentOwner?.access === "write" ? () => toggle(edit.row) : null; },
          get reason() { return documentOwner?.readReason; }
        }});
        mounted.set(target,app);
      }
    }
    const watcher = new MutationObserver(place);
    watcher.observe(node, {childList:true, subtree:true});
    place();
    return {
      update(next) { controls = next; place(); },
      destroy() { watcher.disconnect(); for (const app of mounted.values()) unmount(app); }
    };
  }
</script>

<article data-surface="ticket-view">
<div data-field="body" data-ticket-body>
{#each parts as part, i (part.page ? pageTag(part.page)+":"+i : "prose:"+i)}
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
    <div data-message-part="prose" data-controls={part.controls.size}>
      <div use:placeControls={part.controls}><div data-slot="prose" data-component="media-draw" data-version={version} data-body={part.body} data-fragments={JSON.stringify(part.fragments)} data-definitions={part.defs}
        data-owner={owner} data-pills={pills} data-attachments={attachments}></div></div>
      {#if part.hasIds && !descriptor(pills)}<small data-pill-reason>Ticket details unavailable here.</small>{/if}
    </div>
  {/if}
{/each}
</div>
</article>

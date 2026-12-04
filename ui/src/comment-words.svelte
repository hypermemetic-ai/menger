<!-- APP-131. The words are part of the thread itself. A kept renderer can
     arrive late or disappear while the conversation is still being read. -->
<script module>
  export const uses = [];
  const MEDIA = /\]\(\s*media:([0-9a-f]{64})\s*\)/gi;
</script>

<script>
  import { markdown } from "plexus-ui/host";

  let { text, answers, channel, comment, message, access } = $props();
  const html = $derived(markdown(text.replace(MEDIA, (_, hash) => "]("+location.origin+"/media/"+hash.toLowerCase()+")")));
  let drawn = $state(false);

  function watch(node) {
    function inspect() {
      const parts = [...node.querySelectorAll("[data-message-part]")];
      drawn = parts.length > 0 && parts.every(part => {
        if (!part.getBoundingClientRect().height) return false;
        if (part.dataset.messagePart === "page") {
          return part.querySelector('[data-state=drawn] iframe[data-buffer=shown], [data-kind=live] iframe[data-loaded], [data-state=note] [data-field=note]');
        }
        if (part.dataset.questions && part.querySelectorAll("m-input[data-message-question] > .tq-item").length < Number(part.dataset.questions)) return false;
        const body = part.querySelector("[data-ticket-body]");
        return body?.getBoundingClientRect().height > 0 &&
          (body.innerText.trim() || body.querySelector("img, svg, hr, video, audio, iframe"));
      });
    }
    const observer = new MutationObserver(inspect);
    observer.observe(node, {subtree:true, childList:true, characterData:true, attributes:true,
      attributeFilter:["data-buffer", "data-state", "data-loaded", "hidden", "class", "style"]});
    const layout = new ResizeObserver(inspect);
    layout.observe(node);
    inspect();
    return {destroy() { observer.disconnect(); layout.disconnect(); }};
  }

  // Some messages consist solely of markup the sanitizer removes. In that
  // case the source itself is readable as text until the sandbox draws.
  function readable(node) {
    for (const image of node.querySelectorAll("img")) if (!image.alt) image.alt = "Image";
    if (!node.textContent.trim() && !node.querySelector("img, hr")) node.textContent = text;
  }
</script>

<div class="words">
  {#if !drawn}<div class="fallback" use:readable>{@html html}</div>{/if}
  <div class:pending={!drawn} inert={!drawn} use:watch>
    <div data-slot="message-body" data-component="comment-body" data-body={text} data-answers={answers} data-channel={channel} data-thread={comment} data-message={message} data-access={access}></div>
  </div>
</div>

<style>
  .words { position:relative; }
  /* Lay frames out at the final width while the fallback occupies the row. */
  .pending { position:absolute; inset:0 0 auto; opacity:0; pointer-events:none; }
  .fallback { overflow-wrap:anywhere; }
  .fallback :global(p) { margin:2px 0 6px; }
  .fallback :global(img) { max-width:100%; height:auto; border-radius:var(--radius-sm); }
  .fallback :global(a) { color:var(--accent); }
  .fallback :global(ul), .fallback :global(ol) { margin:2px 0 6px; padding-left:1.4em; }
  .fallback :global(pre) { margin:4px 0 6px; padding:6px 8px; overflow-x:auto; font:12px/1.45 var(--mono); background:var(--hover); border-radius:var(--radius-sm); }
  .fallback :global(code) { font-family:var(--mono); font-size:.92em; }
  .fallback :global(blockquote) { margin:2px 0 6px; padding-left:8px; border-left:2px solid var(--line); color:var(--muted); }
  .fallback :global(table) { border-collapse:collapse; display:block; max-width:100%; overflow-x:auto; }
  .fallback :global(td), .fallback :global(th) { padding:2px 6px; border:1px solid var(--line); }
</style>

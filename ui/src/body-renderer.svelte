<script module>
  export const uses = [];
  export function descriptor(value) {
    if (typeof value === "string") {
      try { value = JSON.parse(value); } catch { return null; }
    }
    return value && typeof value === "object" && !Array.isArray(value) ? value : null;
  }
  const MEDIA = /\]\(\s*media:([0-9a-f]{64})\s*\)/gi;
</script>

<script>
  import { mount, unmount, getAllContexts } from "svelte";
  import Artifact from "./message-artifact.svelte";
  import { markdown } from "plexus-ui/host";

  let { body = "", owner = null, answers = null, pills = null, attachments = null, bounds = null,
    interface: interfaceVersion = document.querySelector('meta[name="menger-ui-version"]')?.content, piece = null, definitions = "" } = $props();
  const limits = $derived(descriptor(bounds));
  const boxed = $derived(limits?.artifacts === "boxed");
  const wire = value => JSON.stringify(descriptor(value));
  // The body with its media linked where this page can fetch them; HTML reaches the page only through markdown (sanitized).
  const source = $derived(body.replace(MEDIA, (_, hash) => {
    const media = descriptor(attachments), key = hash.toLowerCase();
    if (media?.kind === "authenticated") return "]("+location.origin+"/media/"+key+")";
    if (media?.kind === "share" && media.files?.[key]) return "]("+media.base+"/media/"+key+")";
    return "] (Media unavailable here.)";
  }));
  let drawn = $state(false);

  const contexts = getAllContexts();
  // The interface's ticket renderer may arrive later or replace a bare link
  // with a player. Keep its actual element, controls and bound marks alive.
  function artifacts(node) {
    if (!boxed) return;
    const selector = "[data-media], m-diagram, m-dag, .diagram, .code, pre, table, img, audio, video, iframe";
    const mounted = new Map();
    function scan() {
      for (const [el, {host,app}] of mounted) {
        if (host.contains(el) && node.contains(host)) continue;
        unmount(app); host.remove(); mounted.delete(el);
      }
      for (const el of node.querySelectorAll(selector)) {
        if (el.closest("dialog, [data-artifact], [data-message-part=page], [data-confirm-content]") ||
            el.parentElement.closest(selector)) continue;
        if (el.matches("pre") && el.previousElementSibling?.matches(".code,.diagram")) continue;
        const kind = el.dataset.media || ({IMG:"picture",TABLE:"table",PRE:"code",IFRAME:"file",AUDIO:"audio",VIDEO:"video"}[el.tagName]) ||
          (el.matches(".diagram,m-diagram,m-dag") ? "diagram" : "code");
        const host = document.createElement("span");
        // Keep a rendered card beside its source fence. The ticket's own CSS
        // reveals that source while a diagram is loading or when drawing fails.
        const fence = el.matches(".code,.diagram") && el.nextElementSibling?.matches("pre") ? el.nextElementSibling : null;
        const link = el.matches("img") && el.parentElement.closest("a");
        const content = link && link.childNodes.length===1 ? link : el;
        content.before(host);
        const app = mount(Artifact,{target:host,context:contexts,props:{kind,content,fence,picture:kind==="picture" ? el : null}});
        mounted.set(el,{host,app});
      }
    }
    const changes = new MutationObserver(scan);
    changes.observe(node,{childList:true,subtree:true});
    scan();
    return {destroy(){changes.disconnect(); for (const {app} of mounted.values()) unmount(app);}};
  }

  function watch(node) {
    function inspect() {
      const parts = [...node.querySelectorAll("[data-message-part]")];
      // A discussion grows from its pin. The body is laid out even while
      // the opening transform gives it a screen height of zero.
      drawn = parts.length > 0 && parts.every(part => {
        if (!part.offsetHeight) return false;
        if (part.dataset.messagePart === "page") {
          return part.querySelector('[data-state=drawn] iframe[data-buffer=shown], [data-kind=live] iframe[data-loaded], [data-state=note] [data-field=note]');
        }
        if (part.querySelectorAll("[data-message-question] > .tq-item, [data-body-task] [data-task]").length < Number(part.dataset.controls)) return false;
        const body = part.querySelector("[data-prose-drawing], [data-ticket-body]");
        return body?.offsetHeight > 0 &&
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
    if (!node.textContent.trim() && !node.querySelector("img, hr")) node.textContent = body;
  }
</script>

<div class="words" data-body-renderer style:--artifact-limit={Number(limits?.height) > 0 ? 0.4 * limits.height + "px" : undefined}>
  {#if body && !drawn}{#key body}<div class="fallback" use:readable>{@html markdown(source)}</div>{/key}{/if}
  <div class:pending={!drawn} inert={!drawn} use:watch>
    <div use:artifacts><div data-slot="message-body" data-component="body-content" data-body={body} data-answers={wire(answers)} data-owner={wire(owner)}
      data-pills={wire(pills)} data-attachments={wire(attachments)} data-bounds={wire(bounds)} data-interface={interfaceVersion} data-piece={wire(piece)} data-definitions={definitions}></div></div>
  </div>
</div>

<style>
  .words { position:relative; }
  /* Lay frames out at the final width while the fallback occupies the row. */
  .pending { position:absolute; inset:0 0 auto; opacity:0; pointer-events:none; }
  .pending :global([data-pill-reason]) { visibility:hidden; }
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

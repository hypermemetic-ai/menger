<!-- Draw a quoted passage, or the selected element in its own source page and permissions. -->
<script module>
  export const uses=[];
</script>
<script>
  import CanvasContent,{contentOf} from "./canvas-content.svelte";
  import {markdown} from "plexus-ui/host";
  import {mediaLinks} from "./body-blocks.svelte";
  let {anchor=null,quote="",content=null,note=""}=$props();
  const nested=new URLSearchParams(location.search).has("comment-preview");
  const hash=$derived(/img\[src\$="\/media\/([a-f0-9]{64})"\]$/.exec(anchor?.path ?? "")?.[1]);
  const quotedImage=$derived(/^!\[([^\]]*)\]\(media:([a-f0-9]{64})\)$/.exec(quote.trim()));
  const page=$derived(anchor?.route?.startsWith("#/") && anchor.path && !["body","html"].includes(anchor.path)
    ? "/app/?comment-preview=1"+anchor.route : "");
  let rect=$state(null), state=$state("Loading source…");
  function crop(frame,path) {
    let observer, resize, pending, target;
    // Centre the element inside the framed page alone. scrollIntoView also scrolls every box of this page
    // that holds the frame (the clip, the conversation, the page), which cut the crop and pushed the thread
    // out of its own panel (thread bqpvd312); each of those is put back where it was.
    function centre(el){
      const held=[];
      for(let n=frame.parentElement;n;n=n.parentElement)held.push([n,n.scrollLeft,n.scrollTop]);
      const page=document.scrollingElement;
      if(page && !held.some(([n])=>n===page))held.push([page,page.scrollLeft,page.scrollTop]);
      el.scrollIntoView({block:"center",inline:"center"});
      for(const [n,x,y] of held)if(n.scrollLeft!==x || n.scrollTop!==y){n.scrollLeft=x;n.scrollTop=y;}
    }
    function stop(){observer?.disconnect();resize?.disconnect();cancelAnimationFrame(pending);}
    function load(){
      stop();target=null;rect=null;
      const doc=frame.contentDocument;
      if(!doc || doc.location.pathname!=="/app/"){state="Source unavailable";return;}
      function measure(){
        pending=0;
        let el;
        try{el=doc.querySelector(path);}catch{}
        if(!el){rect=null;state="Source element unavailable";return;}
        if(target!==el){resize.unobserve(target ?? frame);target=el;centre(el);resize.observe(el);}
        const r=el.getBoundingClientRect();
        if(!r.width || !r.height){rect=null;state="Source element unavailable";return;}
        const scale=Math.min(1,(frame.parentElement.parentElement.clientWidth || 320)/r.width,300/r.height);
        rect={x:-r.left*scale,y:-r.top*scale,h:r.height*scale,w:r.width*scale,scale};
      }
      const schedule=()=>{if(!pending)pending=requestAnimationFrame(measure);};
      observer=new MutationObserver(schedule);observer.observe(doc.documentElement,{subtree:true,childList:true,attributes:true});
      resize=new ResizeObserver(schedule);resize.observe(frame.parentElement.parentElement);measure();
    }
    frame.addEventListener("load",load);
    return {destroy(){stop();frame.removeEventListener("load",load);}};
  }
</script>
{#if !nested}
  {#if quotedImage || hash}
    <img class="picture" data-comment-source="image" src={"/media/"+(quotedImage?.[2] || hash)} alt={quotedImage?.[1] || "Commented image"}/>
  {:else if contentOf(content)}
    <div class="canvas-item" inert data-comment-source="component"><CanvasContent content={contentOf(content)} {note}/></div>
  {:else if quote}
    <blockquote data-comment-source="passage">{@html markdown(mediaLinks(quote))}</blockquote>
  {:else if page}
    {#key page+" "+anchor.path}
      <div class="preview" data-comment-source="element" style:height={rect ? rect.h+"px" : undefined}>
        <div class="clip" inert style:width={rect ? rect.w+"px" : "0"} style:height={rect ? rect.h+"px" : "0"}>
          <iframe src={page} use:crop={anchor.path} tabindex="-1" title="Commented element" style:transform={rect ? "translate("+rect.x+"px,"+rect.y+"px) scale("+rect.scale+")" : undefined}></iframe>
        </div>
        {#if !rect}<small>{state}</small>{/if}
      </div>
    {/key}
  {/if}
{/if}
<style>
  .canvas-item {position:relative;height:240px;max-height:40dvh;}
  .picture { display:block; max-width:100%; max-height:300px; width:auto; height:auto; object-fit:contain; }
  blockquote { margin:0; padding-inline-start:12px; border-inline-start:2px solid var(--line); color:var(--muted); overflow-wrap:anywhere; }
  .preview { position:relative; width:100%; min-height:1px; color:var(--muted); }
  .clip { overflow:hidden; position:absolute; inset:0 auto auto 0; pointer-events:none; }
  iframe { border:0; display:block; width:100vw; height:100vh; transform-origin:top left; }
</style>

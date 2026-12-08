<script module>
  export const uses=[];
  export function contentOf(value){
    if(value?.kind==="browser")return {kind:"browser"};
    if(value?.kind==="html" && typeof value.html==="string" && value.html.length<=48000)return {kind:"html",html:value.html};
    if(value?.kind==="component" && /^[a-z][a-z0-9-]{0,95}$/.test(value.name) && /^[a-f0-9]{64}$/.test(value.version))
      return {kind:"component",name:value.name,version:value.version};
    return null;
  }
</script>
<script>
  import BrowserSession from "./browser-session.svelte";
  import {bus} from "plexus-ui/host";
  let {content,note=""}=$props();
  const b=bus();
  let problem=$state("");
  function render(node){
    try{
      const spec=content.kind==="html" ? {html:content.html,uses:[]} : {component:{name:content.name,version:content.version},props:{note}};
      const f=b.frame(node,{...spec,theme:true,fill:true,title:content.name || "HTML element",onstate:(state,msg)=>{problem=state==="failed" ? msg || "Could not draw this element" : "";}});
      return {destroy(){f.destroy();}};
    }catch(e){problem=e.message;}
  }
</script>
{#key JSON.stringify([content,note])}
  {#if content.kind==="browser"}<BrowserSession/>{:else}<div class="content" data-canvas-content={content.kind} use:render></div>{/if}
{/key}
{#if problem}<p role="alert">{problem}</p>{/if}
<style>
  .content { width:100%;height:100%; }
  .content :global(iframe) { width:100%;height:100%;display:block;border:0; }
  p { position:absolute;inset:0;margin:0;padding:8px;color:var(--warn);background:var(--bg); }
</style>

<script module>
  import {website} from "./iframe-browser.svelte";
  export const uses=[];
  export function contentOf(value){
    if(value?.kind==="iframe-browser" && value.src==="")return {kind:"iframe-browser",src:""};
    if(value?.kind==="iframe-browser" && website(value.src))return {kind:"iframe-browser",src:website(value.src)};
    if(value?.kind==="browser")return {kind:"browser"};
    if(value?.kind==="html" && typeof value.html==="string" && value.html.length<=48000)return {kind:"html",html:value.html};
    if(value?.kind==="component" && /^[a-z][a-z0-9-]{0,95}$/.test(value.name) && /^[a-f0-9]{64}$/.test(value.version))
      return {kind:"component",name:value.name,version:value.version};
    return null;
  }
</script>
<script>
  import WasmBrowser from "./wasm-browser.svelte";
  import IframeBrowser from "./iframe-browser.svelte";
  import {bus} from "plexus-ui/host";
  let {content=null, placed="", pin="", note=""}=$props();
  const item = $derived(content ?? contentOf({kind:"component",name:placed,version:pin}));
  const b=bus();
  let problem=$state("");
  function render(node){
    try{
      const spec=item.kind==="html" ? {html:item.html,uses:[]} : {component:{name:item.name,version:item.version},props:{note}};
      const f=b.frame(node,{...spec,theme:true,fill:true,title:item.name || "HTML element",onstate:(state,msg)=>{problem=state==="failed" ? msg || "Could not draw this element" : "";}});
      return {destroy(){f.destroy();}};
    }catch(e){problem=e.message;}
  }
</script>
{#if item}
{#key JSON.stringify([item,note])}
  {#if !content}<div data-slot="placed-component" data-component={item.name} data-version={item.version} data-note={note}></div>
  {:else if item.kind==="browser"}<WasmBrowser/>{:else if item.kind==="iframe-browser"}<IframeBrowser src={item.src}/>{:else}<div class="content" data-canvas-content={item.kind} use:render></div>{/if}
{/key}
{/if}
{#if problem}<p role="alert">{problem}</p>{/if}
<style>
  .content { width:100%;height:100%; }
  .content :global(iframe) { width:100%;height:100%;display:block;border:0; }
  p { position:absolute;inset:0;margin:0;padding:8px;color:var(--warn);background:var(--bg); }
</style>

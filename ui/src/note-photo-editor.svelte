<script module>
  export const uses = ["notes.slot","notes.props","media.put"];
</script>
<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";

  let {note,hash,alt="Photo"}=$props();
  const b=bus();
  let canvas, original, layers=[];
  let strokes=$state([]), active=null, pointer=null;
  let ready=$state(false), saving=$state(false), error=$state(""), status=$state(""), color=$state("#ff453a");
  let disposed=false;

  function image(src){
    return new Promise((resolve,reject)=>{
      const im=new Image();im.onload=()=>resolve(im);im.onerror=()=>reject(new Error("Could not load the photo or one of its annotations."));im.src=src;
    });
  }
  function result(reply,type){
    const event=reply.events?.find(e=>e.type===type);
    if(!event)throw new Error(reply.events?.find(e=>e.reason)?.reason || reply.message || "The server could not save this change.");
    return event;
  }
  function draw(ctx,line){
    const [first,...rest]=line.points;
    ctx.fillStyle=ctx.strokeStyle=line.color;ctx.lineWidth=line.width;ctx.lineCap=ctx.lineJoin="round";
    ctx.beginPath();ctx.arc(first.x,first.y,line.width/2,0,Math.PI*2);ctx.fill();
    if(!rest.length)return;
    ctx.beginPath();ctx.moveTo(first.x,first.y);for(const p of rest)ctx.lineTo(p.x,p.y);ctx.stroke();
  }
  function paint(){
    if(!original || !canvas)return;
    const ctx=canvas.getContext("2d");ctx.clearRect(0,0,canvas.width,canvas.height);ctx.drawImage(original,0,0);
    for(const layer of layers)ctx.drawImage(layer,0,0,canvas.width,canvas.height);
    for(const line of strokes)draw(ctx,line);
    if(active)draw(ctx,active);
  }
  async function load(){
    if(!note || !/^[a-f0-9]{64}$/.test(hash || "")){status="Open a photo in a note to annotate it.";return;}
    try{
      const [photo,event]=await Promise.all([image("/media/"+hash),b.call("notes.slot",{id:note}).then(r=>result(r,"slot"))]);
      const prefix="photo_"+hash+"_";
      const entries=Object.entries(event.slot.props || {}).filter(([k])=>k.startsWith(prefix) && /^[a-f0-9]{64}$/.test(k.slice(prefix.length))).sort((a,b)=>a[1]-b[1] || a[0].localeCompare(b[0]));
      const saved=await Promise.all(entries.map(([k])=>image("/media/"+k.slice(prefix.length))));
      if(disposed)return;original=photo;layers=saved;
      canvas.width=photo.naturalWidth;canvas.height=photo.naturalHeight;ready=true;paint();
    }catch(e){if(!disposed)error=e.message;}
  }
  onMount(()=>{load();return ()=>{disposed=true;};});

  function point(e){
    const rect=canvas.getBoundingClientRect();
    return {x:(e.clientX-rect.left)*canvas.width/rect.width,y:(e.clientY-rect.top)*canvas.height/rect.height};
  }
  function start(e){
    if(!ready || saving || pointer!==null || e.button!==0)return;
    canvas.setPointerCapture(e.pointerId);pointer=e.pointerId;
    active={color,width:Math.max(1,3*canvas.width/canvas.getBoundingClientRect().width),points:[point(e)]};status="";paint();
  }
  function move(e){
    if(pointer!==e.pointerId)return;
    active.points.push(point(e));paint();
  }
  function finish(e){
    if(pointer!==e.pointerId)return;
    if(e.type==="pointerup"){active.points.push(point(e));strokes=[...strokes,active];}
    pointer=null;active=null;paint();
  }
  function undo(){strokes=strokes.slice(0,-1);status="";paint();}
  async function save(){
    if(!strokes.length || saving)return;
    saving=true;error="";
    try{
      const layer=document.createElement("canvas");layer.width=canvas.width;layer.height=canvas.height;
      const ctx=layer.getContext("2d");for(const line of strokes)draw(ctx,line);
      const data=layer.toDataURL("image/png");
      const stored=result(await b.call("media.put",{note,name:"Photo annotations.png",mime:"image/png",data}),"stored");
      const saved=await b.call("notes.props",{id:note,patch:{["photo_"+hash+"_"+stored.hash]:new Date().getTime()}});
      if(!saved.events?.some(e=>e.slot))throw new Error(saved.message || "Could not attach the annotations to this photo.");
      layers=[...layers,layer];strokes=[];status="Annotations saved";paint();
    }catch(e){error=e.message;}finally{saving=false;}
  }
  function download(){
    canvas.toBlob(blob=>{
      if(!blob){error="Could not export the image.";return;}
      const link=document.createElement("a");const url=URL.createObjectURL(blob);link.href=url;
      link.download=(alt.trim().replace(/[^\p{L}\p{N} _-]/gu,"").slice(0,80) || "Photo")+"-annotated.png";
      link.click();ownedUrls.push(url);
    },"image/png");
  }
  const ownedUrls=[];
  onMount(()=>()=>{for(const url of ownedUrls)URL.revokeObjectURL(url);});
</script>
<section class="photo-editor" aria-label="Photo annotation editor" data-dirty={strokes.length>0 || undefined} data-saving={saving || undefined}>
  <div class="tools">
    <label>Ink <input type="color" aria-label="Ink color" bind:value={color}/></label>
    <button disabled={!strokes.length || saving} onclick={undo}>Undo</button>
    <button disabled={!strokes.length || saving} onclick={save}>{saving?"Saving…":"Save annotations"}</button>
    <button disabled={!ready || saving} onclick={download}>Export PNG</button>
  </div>
  <div class="stage"><canvas bind:this={canvas} aria-label={"Draw on "+alt} onpointerdown={start} onpointermove={move} onpointerup={finish} onpointercancel={finish} onlostpointercapture={finish}></canvas></div>
  {#if error}<p role="alert">{error}</p>{:else if status || !ready}<p role="status">{status || "Loading photo…"}</p>{/if}
</section>
<style>
  .photo-editor { display:flex; flex-direction:column; width:100%; height:100%; min-height:0; color:var(--ink); background:var(--bg); }
  .tools { display:flex; flex-wrap:wrap; align-items:center; gap:6px; padding:5px 8px; background:var(--panel); }
  .tools :is(button,label) { display:inline-flex; align-items:center; gap:5px; min-height:36px; padding:0 8px; border:1px solid var(--line); border-radius:5px; background:var(--bg); color:var(--ink); font:13px var(--sans); }
  .tools input { width:24px; height:24px; border:0; padding:0; }
  button:disabled { opacity:.5; } .stage { flex:1; min-height:0; min-width:0; display:flex; align-items:center; justify-content:center; overflow:hidden; }
  canvas { display:block; max-width:100%; max-height:100%; touch-action:none; cursor:crosshair; }
  p { margin:0; padding:5px 8px; font:13px var(--sans); }
</style>

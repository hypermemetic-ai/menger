<script module>
  import { SvelteMap } from "svelte/reactivity";
  export const uses = [];

  // One ordered upload queue per draft. A late upload appends to the draft that accepted it.
  export function commentUploads(call) {
    const sending = new SvelteMap(), errors = new SvelteMap(), queues = new Map();
    async function add(key, files, owner, append) {
      if (!files.length) return;
      if (queues.has(key)) { queues.get(key).push(...files); return; }
      const queue = [...files];
      queues.set(key, queue);
      errors.delete(key);
      try {
        while (queue.length) {
          const file = queue.shift(), name = (file.name || "file").slice(0,120);
          sending.set(key, name);
          try {
            if (file.size > 7*1024*1024) { errors.set(key,name+" is larger than 7 MiB and was not sent."); continue; }
            const data = await new Promise((done,fail) => {
              const r = new FileReader();
              r.onload = () => done(String(r.result).split(",")[1]);
              r.onerror = () => fail(r.error ?? Error("could not be read"));
              r.readAsDataURL(file);
            });
            const result = await call({...owner,data,name,mime:file.type || undefined});
            const stored = result.events?.find(e => e.type === "stored");
            if (!stored) throw Error(result.events?.find(e => e.message)?.message || result.message || "upload refused");
            const label=name.replace(/\.[a-z0-9]+$/i,"").replace(/[\[\]\n]/g," ") || "file";
            await append((stored.kind === "image" || file.type.startsWith("image/") ? "!" : "")+"["+label+"](media:"+stored.hash+")", stored.hash);
          } catch(e) { errors.set(key, name+" was not sent: "+e.message); }
        }
      } finally { queues.delete(key); sending.delete(key); }
    }
    return {add,sending,errors};
  }

  export function appendFile(text, link) {
    const before=(text ?? "").trimEnd();
    return (before ? before+"\n\n" : "")+link+"\n";
  }

  // Plain clipboard text keeps its normal editing behavior.
  export function fileEvents(node, receive) {
    const files=e=>Array.from((e.clipboardData ?? e.dataTransfer)?.files ?? []);
    const take=e=>{ const chosen=files(e); if(chosen.length){e.preventDefault();e.stopPropagation();receive(chosen);} };
    const over=e=>{ if(Array.from(e.dataTransfer?.types ?? []).includes("Files")) e.preventDefault(); };
    node.addEventListener("paste",take);node.addEventListener("drop",take);node.addEventListener("dragover",over);
    return {destroy(){node.removeEventListener("paste",take);node.removeEventListener("drop",take);node.removeEventListener("dragover",over);}};
  }
</script>

<script>
  let { choose, paperclip = false } = $props();
</script>
<label class="file" class:paperclip title="Add a picture or a file"><input type="file" multiple aria-label="Add a picture or a file" data-chat-file onchange={e=>{const files=[...e.currentTarget.files];e.currentTarget.value="";choose(files);}}/>{#if paperclip}
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m8 13 6-6a2.1 2.1 0 0 1 3 3l-7.5 7.5a4 4 0 0 1-5.7-5.7l8-8a5.4 5.4 0 0 1 7.7 7.6l-8.3 8.3"/></svg>
  {:else}<span aria-hidden="true">+</span>{/if}</label>
<style>
  .file { position:relative; display:inline-grid; place-items:center; flex:none; box-sizing:border-box; width:32px; height:32px; border:1px solid var(--line); border-radius:var(--radius-sm); color:var(--ink); background:var(--card); cursor:pointer; }
  .paperclip { border:0; border-radius:50%; background:transparent; color:var(--muted); }
  .paperclip:hover, .paperclip:global([data-sheet~=hover]) { color:var(--ink); background:var(--hover); }
  .paperclip svg { width:17px; height:17px; fill:none; stroke:currentColor; stroke-width:1.6; stroke-linecap:round; pointer-events:none; }
  .file input { position:absolute; inset:0; width:100%; height:100%; opacity:0; cursor:pointer; }
  .file:focus-within, .file:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  @media(pointer:coarse),(max-width:760px) { .file { width:44px; height:44px; } }
</style>

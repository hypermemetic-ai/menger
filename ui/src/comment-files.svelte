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
  let { choose } = $props();
</script>
<label class="file" title="Add a picture or a file"><input type="file" multiple aria-label="Add a picture or a file" data-chat-file onchange={e=>{const files=[...e.currentTarget.files];e.currentTarget.value="";choose(files);}}/><span aria-hidden="true">+</span></label>
<style>
  .file { position:relative; display:inline-grid; place-items:center; flex:none; box-sizing:border-box; width:32px; height:32px; border:1px solid var(--line); border-radius:var(--radius-sm); color:var(--ink); background:var(--card); cursor:pointer; }
  .file input { position:absolute; inset:0; width:100%; height:100%; opacity:0; cursor:pointer; }
  .file:focus-within, .file:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  @media(pointer:coarse),(max-width:760px) { .file { width:44px; height:44px; } }
</style>

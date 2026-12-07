<!-- V2-20: the queue's page, placing its svelte/1 component by its bound
     mark, the palette in its own section; a full-height column, so
     the list scrolls in its own box under its head. #/queue: queue-page.
     APP-121: the page supplies the signed-in reader’s waiting note threads and their titles.
     APP-123: each with its note and thread, so the queue groups them by note and answers in place.
     SV-4: real Svelte (svelte/1), page-queue.rhx's port (ui/retired-rhx/). -->
<script module>
  export const suite = "questions";
  export const uses = ["members.mine", "notes.watch", "notes.waiting", "notes.list"];
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  import QueuePage from "plexus-ui:queue-page";

  const b = bus();
  const me = live({ snapshot: "members.mine", key: "principal" });
  const identity=$derived(me.rows.find(r=>r.admin_everywhere!=null));
  const reader=$derived(identity?.name || identity?.principal);
  // Thread.to is a text offset. A live snapshot parameter named to would
  // make the host compare that offset with a recipient on every watch upsert.
  const waiting=live({snapshot:"notes.waiting",when:()=>!!reader,
    changes:"notes.watch",key:"thread",on:{asked:"upsert:thread",resolved:"upsert:thread"}});
  const notes=live({snapshot:"notes.list",params:{limit:1000},changes:"notes.watch",key:"id",
    on:{page:"upsert:.",created:"upsert:note",renamed:"upsert:note",deleted:"upsert:."}});
  const page=$derived(notes.rows.find(r=>"remaining" in r));
  let older=$state.raw(new Map()), issue=$state("");
  $effect(()=>{
    if(notes.status!=="live") return;
    const cursor=page?.next;
    let current=true;
    async function read() {
      const found=new Map();
      let after=cursor;
      while(current && after) {
        const reply=await b.call("notes.list",{limit:1000,after});
        const error=reply.events.find(e=>e.type==="error" || e.type==="refused");
        if (!reply.ok || error) throw Error(error?.message || reply.message);
        for(const event of reply.events.flatMap(e=>e.items??[e])) if(event.note) found.set(event.note.id,event.note.title);
        after=reply.events.find(e=>e.type==="page")?.next;
      }
      if(current) { older=found;issue=""; }
    }
    read().catch(e=>{if(current) issue=e.message;});
    return ()=>{current=false;};
  });
  // The first page and subsequent watch changes override the older pages.
  // A deleted id is a tombstone, including an id initially past page one.
  const names=$derived.by(()=>{
    const all=new Map(older);
    for(const n of notes.rows) if(n.id) {
      if(n.title!=null) all.set(n.id,n.title);
      else all.delete(n.id);
    }
    return all;
  });
  const threads=$derived(waiting.rows.filter(t=>!t.resolved && (t.to_whom===reader || t.to_whom===identity?.principal) && names.has(t.id)).map(t=>({
    key:"note:"+t.thread,note:t.id,thread:t.thread,place:names.get(t.id),question:t.question,kind:"note thread",time:t.at,
    href:"#/note/"+t.id+"?thread="+encodeURIComponent(t.thread)
  })));
</script>

<section class="page page-queue">
  <QueuePage threads={JSON.stringify(threads)} noteissue={issue || notes.message || waiting.message || ""}/>
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-queue { display: flex; flex-direction: column; height: 100vh; height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-queue > :global([data-slot=queue-page]) { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .page-queue > :global([data-slot=queue-page]) > :global(*) { flex: 1; min-width: 0; min-height: 0; display: flex; }
</style>

<!-- V2-20: the queue's page, placing its svelte/1 component by its bound
     mark, the palette in its own section; a full-height column, so
     the list scrolls in its own box under its head. #/queue: queue-page.
     APP-121: the page supplies the signed-in reader’s waiting note threads and their titles.
     APP-123: each with its note and thread, so the queue groups them by note and answers in place.
     SV-4: real Svelte (svelte/1), page-queue.rhx's port (ui/retired-rhx/). -->
<script module>
  export const suite = "questions";
  export const uses = ["members.mine", "notes.watch", "notes.list", "notes.slot", "notes.threads", "notes.get", "threads.list", "threads.watch"];
</script>

<script>
  import {discussionLink,resultRows} from "./page-comment-marks.svelte";
  import { bus, live } from "plexus-ui/host";
  import QueuePage from "plexus-ui:queue-page";

  const b = bus();
  const me = live({ snapshot: "members.mine", key: "principal" });
  const identity=$derived(me.rows.find(r=>r.admin_everywhere!=null));
  const reader=$derived(identity?.name || identity?.principal);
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
  let indexed=$state.raw(new Map()), commentIssue=$state("");
  // Read each visible note once on entry. Keep changes heard during the initial read
  // behind that read, so an older snapshot cannot put a resolved comment back.
  $effect(()=>{
    if (!reader || notes.status!=="live") return;
    const titles=names, pending=new Set(titles.keys()), found=new Map();
    let active=true,running=0,scheduled=false;
    indexed=new Map();commentIssue="";
    function publish(){if(active && !scheduled){scheduled=true;queueMicrotask(()=>{scheduled=false;if(active) indexed=new Map(found);});}}
    async function read(id){
      const base="#/note/"+id,place=titles.get(id);
      const [threadEvents,slotEvents]=await Promise.all([b.call("notes.threads",{id}).then(resultRows),b.call("notes.slot",{id}).then(resultRows)]);
      const out=[],props=slotEvents.find(e=>e.slot)?.slot?.props ?? {};
      for(const {thread:t} of threadEvents) if(t && !t.resolved && (!t.to_whom || t.to_whom===reader || t.to_whom===identity?.principal)){
        out.push({key:"note:"+id+":"+t.thread,note:id,thread:t.thread,place,question:t.question,kind:t.to_whom?"note thread":"note comment",time:t.at,href:base+"?thread="+encodeURIComponent(t.thread)});
      }
      for(const [key,c] of Object.entries(props)){
        if(!c?.text) continue;
        if(key.startsWith("menger.comment.")){
          const pin=key.slice("menger.comment.".length);
          if(!props["menger.resolved."+pin]) out.push({key:id+":"+key,note:id,place,question:c.text,kind:"canvas comment",time:c.at,href:base+"?comment="+encodeURIComponent(pin)});
        }
      }
      if(place?.startsWith("Comment on ") && !Object.keys(props).some(k=>k.startsWith("menger.page-comment."))){
        const row=resultRows(await b.call("notes.get",{id})).find(e=>e.note)?.note;
        if(row?.body) out.push({key:id+":body",note:id,place,question:row.body.replace(/\n\nhttps?:\/\/\S+\s*$/,""),kind:"page comment",time:row.created_at*1000,href:base});
      }
      return out;
    }
    const busy=new Set();
    function pump(){
      for(const id of pending){
        if(!active || running>=4) break;
        if(busy.has(id)) continue;
        pending.delete(id);busy.add(id);running++;
        read(id).then(rows=>{if(active){found.set(id,rows);publish();}}).catch(e=>{if(active){found.delete(id);commentIssue=e.message;publish();}}).finally(()=>{running--;busy.delete(id);if(active)pump();});
      }
    }
    const sub=b.stream("notes.watch",{},({content:e})=>{
      const id=e?.thread?.id || e?.slot?.id || e?.id;
      if(titles.has(id) && ["asked","resolved","props_changed","slot_changed","saved","updated"].includes(e.type)){pending.add(id);pump();}
    });
    pump();
    return ()=>{active=false;sub.stop();};
  });
  let pageThreads=$state.raw([]), legacy=$state.raw(new Set()), threadIssue=$state("");
  $effect(()=>{
    if(!reader)return;
    let active=true,seq=0;
    async function refresh(){
      const n=++seq,found=[],replaced=new Set();let after;
      do{
        const rows=resultRows(await b.call("threads.list",{after}));
        for(const {thread:t} of rows)if(t){
          if(t.legacy_doc)replaced.add(t.legacy_doc);
          found.push({key:"thread:"+t.id,group:"page:"+t.anchor.route,route:t.anchor.route,place:t.anchor.route,question:t.text,kind:"page comment",time:t.at,href:discussionLink(t)});
        }
        after=rows.find(e=>e.type==="page")?.next;
      }while(active && seq===n && after);
      if(active && seq===n){pageThreads=found;legacy=replaced;threadIssue="";}
    }
    const reload=()=>refresh().catch(e=>{if(active)threadIssue=e.message;});
    const sub=b.stream("threads.watch",{},({content:e})=>{if(e?.type==="ready" || e?.type==="changed")reload();});
    reload();return ()=>{active=false;sub.stop();};
  });
  const threads=$derived([...indexed.values()].flat().filter(t=>!(t.kind==="page comment" && legacy.has(t.note))).concat(pageThreads));
</script>

<section class="page page-queue">
  <QueuePage threads={JSON.stringify(threads)} noteissue={issue || threadIssue || commentIssue || notes.message || ""}/>
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-queue { display: flex; flex-direction: column; height: 100vh; height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-queue > :global([data-slot=queue-page]) { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .page-queue > :global([data-slot=queue-page]) > :global(*) { flex: 1; min-width: 0; min-height: 0; display: flex; }
</style>

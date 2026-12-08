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
  import {noteDiscussionIndex, discussionHref, rowsOf} from "./note-discussion-index.svelte";
  import { bus, live } from "plexus-ui/host";
  import QueuePage from "plexus-ui:queue-page";

  const b = bus();
  const me = live({ snapshot: "members.mine", key: "principal" });
  const identity=$derived(me.rows.find(r=>r.admin_everywhere!=null));
  const reader=$derived(identity?.name || identity?.principal);
  const comments=noteDiscussionIndex(b,{legacyNotes:true,waitingFor:()=>reader?[reader,identity?.principal]:false});
  let pageThreads=$state.raw([]), legacy=$state.raw(new Set()), threadIssue=$state("");
  $effect(()=>{
    if(!reader)return;
    let active=true,seq=0;
    async function refresh(){
      const n=++seq,found=[],replaced=new Set();let after;
      do{
        const rows=rowsOf(await b.call("threads.list",{after}));
        for(const {thread:t} of rows)if(t){
          if(t.legacy_doc)replaced.add(t.legacy_doc);
          found.push({key:"thread:"+t.id,group:"page:"+t.anchor.route,route:t.anchor.route,place:t.anchor.route,question:t.text,kind:"page comment",time:t.at,href:discussionHref(t)});
        }
        after=rows.find(e=>e.type==="page")?.next;
      }while(active && seq===n && after);
      if(active && seq===n){pageThreads=found;legacy=replaced;threadIssue="";}
    }
    const reload=()=>refresh().catch(e=>{if(active)threadIssue=e.message;});
    const sub=b.stream("threads.watch",{},({content:e})=>{if(e?.type==="ready" || e?.type==="changed")reload();});
    reload();return ()=>{active=false;sub.stop();};
  });
  const threads=$derived(comments.rows.filter(t=>!(t.kind==="page comment" && legacy.has(t.note))).concat(pageThreads));
</script>

<section class="page page-queue">
  <QueuePage threads={JSON.stringify(threads)} noteissue={threadIssue || comments.issue || ""}/>
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-queue { display: flex; flex-direction: column; height: 100vh; height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-queue > :global([data-slot=queue-page]) { flex: 1; min-height: 0; min-width: 0; display: flex; }
  .page-queue > :global([data-slot=queue-page]) > :global(*) { flex: 1; min-width: 0; min-height: 0; display: flex; }
</style>

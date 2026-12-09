<!-- Read accessible note conversations for Queue and Threads, keeping one
     snapshot per note. Both destinations use the original note's deep link. -->
<script module>
  import {passageKey,canvasKey} from "./comment-pin.svelte";
  export const uses = ["notes.list", "notes.watch", "notes.threads", "notes.slot", "notes.get"];
  /** Where a thread begun on Threads' empty thread is anchored: Threads itself, at a mark nothing draws (so no pin
   *  is placed on the page). Its link is its own place in Threads. */
  export const DIRECT = { route: "#/threads", path: "[data-direct-thread]", fx: 0, fy: 0 };
  export const isDirect = (anchor) => !!anchor && anchor.route?.split("?")[0] === DIRECT.route && anchor.path === DIRECT.path;
  export function discussionHref(thread) {
    if (isDirect(thread.anchor)) return DIRECT.route + "?" + new URLSearchParams({ thread: thread.id });
    let route = thread.anchor.route;
    const i = route.indexOf("?");
    if (i >= 0) {
      const params = new URLSearchParams(route.slice(i + 1));
      if (params.has("discussion")) {
        params.delete("discussion");
        route = route.slice(0, i) + (params.size ? "?" + params : "");
      }
    }
    return route + (route.includes("?") ? "&" : "?") + "discussion=" + encodeURIComponent(thread.id);
  }
  export function rowsOf(answer) {
    const rows=(answer.events??[]).flatMap(e=>e.items??[e]);
    const bad=rows.find(e=>["refused","error","forbidden","not_found"].includes(e.type));
    if(!answer.ok || bad)throw Error(bad?.message || answer.message || "Could not read discussions.");
    return rows;
  }

  export function noteDiscussionIndex(b, {waitingFor=()=>null, legacyNotes=false}={}) {
    let rows=$state.raw([]),loading=$state(true),issue=$state(""),revision=$state(0);
    $effect(()=>{
      revision;
      const reader=waitingFor();
      if(reader===false)return;
      let active=true, indexReady=false, running=0, watch, retryTimer;
      const notes=new Map(), pending=new Set(), busy=new Set(), found=new Map(), dirty=new Map(), failures=new Map();
      const publish=()=>{
        rows=[...found.values()].flat();
        loading=!indexReady || pending.size>0 || running>0;
        issue=[...failures.values()][0]??"";
      };
      rows=[];loading=true;issue="";
      async function read(id,title) {
        const [threadEvents,slotEvents]=await Promise.all([
          b.call("notes.threads",{id}).then(rowsOf),b.call("notes.slot",{id}).then(rowsOf)
        ]);
        const base="#/note/"+id, out=[], props=slotEvents.find(e=>e.slot)?.slot?.props??{};
        // `last`: the newest message of each conversation, its opening one when nothing answered it (Threads
        // orders by it and marks what the reader has not seen; owner, 2026-12-08, canvas chat ff5b9bdb).
        for(const {thread:t} of threadEvents)if(t && !t.resolved &&
            (!reader || !t.to_whom || reader.includes(t.to_whom))){
          const r=t.replies?.length ? t.replies[t.replies.length-1] : t;
          out.push({key:passageKey(id,t.thread), note:id, thread:t.thread, place:title,
            question:t.question, by:t.by, kind:t.to_whom?"note thread":"note comment", time:t.at,
            last:{at:r.at,by:r.by,principal:r.principal}, href:base+"?thread="+encodeURIComponent(t.thread)});
        }
        for(const [key,c] of Object.entries(props))if(key.startsWith("menger.comment.") && c?.text){
          const pin=key.slice("menger.comment.".length);
          if(!props["menger.resolved."+pin]){
            let last={at:c.at,by:c.by};
            for(const [k,r] of Object.entries(props))if(k.startsWith("menger.reply."+pin+".") && typeof r?.text==="string" &&
                Number.isFinite(r.at) && !(r.at<=(last.at??0)))last={at:r.at,by:r.by};
            out.push({key:canvasKey(id,pin),note:id,place:title,question:c.text,by:c.by,
              kind:"canvas comment",time:c.at,last,href:base+"?comment="+encodeURIComponent(pin)});
          }
        }
        if(legacyNotes && title?.startsWith("Comment on ") && !Object.keys(props).some(k=>k.startsWith("menger.page-comment."))){
          const row=rowsOf(await b.call("notes.get",{id})).find(e=>e.note)?.note;
          if(row?.body)out.push({key:id+":body",note:id,place:title,question:row.body.replace(/\n\nhttps?:\/\/\S+\s*$/,""),
            by:row.by,kind:"page comment",time:row.created_at*1000,href:base});
        }
        return out;
      }
      function pump(){
        for(const id of pending){
          if(!active || running>=4)break;
          if(busy.has(id))continue;
          pending.delete(id);
          if(!notes.has(id))continue;
          const title=notes.get(id);busy.add(id);running++;
          read(id,title).then(next=>{
            // A watch event received while this call was in flight wins.
            if(active && notes.has(id) && !pending.has(id)){found.set(id,next);failures.delete(id);}
          }).catch(e=>{
            if(active && notes.has(id) && !pending.has(id)){found.delete(id);failures.set(id,e.message);}
          }).finally(()=>{
            running--;busy.delete(id);if(active){pump();publish();}
          });
        }
      }
      async function list(){
        let after=null;
        const cursors=new Set();
        do{
          const events=rowsOf(await b.call("notes.list",after?{limit:1000,after}:{limit:1000}));
          if(!active)return;
          const page=events.find(e=>e.type==="page");
          if(!page)throw Error("The note list ended before its page cursor.");
          for(const {note} of events)if(note)notes.set(note.id,note.title);
          after=page.next;
          if(after && cursors.has(after))throw Error("Could not advance the note list.");
          if(after)cursors.add(after);
        }while(after);
        for(const [id,title] of dirty)if(title===null)notes.delete(id);else if(title!==undefined)notes.set(id,title);
        for(const id of notes.keys())pending.add(id);
        dirty.clear();indexReady=true;pump();publish();
      }
      function changed(e){
        const id=e?.note?.id || e?.thread?.id || e?.slot?.id || e?.id;
        if(!id)return;
        if(e.type==="deleted"){
          notes.delete(id);pending.delete(id);found.delete(id);failures.delete(id);
          if(!indexReady)dirty.set(id,null);
        }else if(e.type==="created" || e.type==="renamed"){
          const title=e.note?.title??e.title;
          if(!indexReady)dirty.set(id,title);
          else{notes.set(id,title);pending.add(id);}
        }else if(["asked","resolved","replied","props_changed","slot_changed","saved","updated"].includes(e.type) && notes.has(id)){
          pending.add(id);
        }
        if(indexReady){pump();publish();}
      }
      watch=b.stream("notes.watch",{},({content:e})=>{
        if(e?.type==="lagged"){revision++;return;}
        changed(e);
      });
      watch.done.then(end=>{
        if(!active)return;active=false;rows=[];loading=false;
        issue=end.message || "Note discussion updates stopped.";
        if(end.type==="dropped")retryTimer=setTimeout(()=>revision++,750);
      });
      list().catch(e=>{if(active){rows=[];loading=false;issue=e.message;}});
      return ()=>{active=false;clearTimeout(retryTimer);watch.stop();};
    });
    return {get rows(){return rows;},get loading(){return loading;},get issue(){return issue;},retry(){revision++;}};
  }
</script>

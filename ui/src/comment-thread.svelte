<!-- APP-131. The owner on a pin's thread: "this can be our general agent chat and comment interface."
     One dialog owns the exchange, draft and attachments. Its parent supplies JSON entry, replies and
     area through a bound mark. Actions go to its channel. A reply carries the page's reader name;
     the parent persists it and acknowledges the request on channel.saved. Keeping the component
     mounted with a null entry preserves each thread's draft across close and reopen. -->
<script module>
  export const uses = ["media.put"];
  const CHAT_W = 390, CHAT_H = 640;
  const SIZE_KEY = "menger.comment-thread.size";
  const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
  function savedSize() {
    try {
      const size = JSON.parse(localStorage.getItem(SIZE_KEY));
      if (size === "full" || (Number.isFinite(size?.w) && Number.isFinite(size?.h))) return size;
    } catch { /* Storage can be unavailable. */ }
    return null;
  }
  // How long ago, in a few letters.
  function ago(at, now) {
    const s = Math.max(0,(now-at)/1000);
    return !at ? "" : s < 60 ? "now" : s < 3600 ? Math.floor(s/60)+"m" : s < 86400 ? Math.floor(s/3600)+"h" : Math.floor(s/86400)+"d";
  }
</script>

<script>
  import { tick } from "svelte";
  import ConfirmContent, { positionOf } from "./confirm-content.svelte";
  import BodyRenderer from "./body-renderer.svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { bus } from "plexus-ui/host";

  let { channel, artifacts = "boxed", resume = "null", entry = "null", replies = "[]", area = "null", access = "read", reader = "", note = "", ticket = "" } = $props();
  const b = bus();
  const c = $derived(JSON.parse(entry)), said = $derived(JSON.parse(replies));
  const bounds = $derived(JSON.parse(area)), chat = $derived(c?.id);
  const act = (action, detail = {}) => b.emit(channel, {action, id:chat, ...detail});
  const answerChannel = "body.answers."+crypto.randomUUID();
  function answerStore(message, key) {
    const records = Object.fromEntries(Object.entries(message.answers ?? {}).filter(([,r]) =>
      typeof r?.value === "string" || (Array.isArray(r?.value) && r.value.every(v => typeof v === "string"))).map(([id,r]) =>
      [id,{state:"answered", answer:{value:Array.isArray(r.value) ? {type:"multi", options:r.value} :
        {type:"choice", option:r.value, text:r.value}, name:r.by || "no name", at:Number.isFinite(new Date(r.at).getTime()) ? r.at : null}}]));
    return {kind:"canvas", id:c.id, note, message:key, access, channel:answerChannel, records,
      readReason:"You can read this note. Editing access is required to answer."};
  }
  $effect(() => b.on(answerChannel, e => {
    if (!c || e.id !== c.id) return;
    const value = e.value;
    act("answer", {...e, action:"answer", value:value?.text ?? value?.option ?? value?.options ?? null});
  }));
  $effect(() => b.on(channel+".saved", e => b.emit(answerChannel+".saved",e)));
  const drafts = new SvelteMap(), pending = new SvelteMap();
  let carried = JSON.parse(resume);
  if (carried?.draft) drafts.set(carried.id, carried.draft);
  let tall = $state.raw(null), clock = $state(Date.now());
  const phoneQuery = typeof matchMedia === "function" ? matchMedia("(max-width: 760px), (max-height: 520px)") : null;
  let phone = $state(phoneQuery?.matches ?? false);
  $effect(() => {
    if (!phoneQuery) return;
    const on = e => { phone = e.matches; };
    phoneQuery.addEventListener("change", on);
    return () => phoneQuery.removeEventListener("change", on);
  });
  $effect(() => {
    if (!chat) return;
    clock = Date.now();
    const timer = setInterval(() => { clock = Date.now(); }, 30000);
    return () => clearInterval(timer);
  });
  function saveReply(c) {
    const text = (drafts.get(c.id) ?? "").trim();
    if (!text || sending.get(c.id) || pending.get(c.id)) return;
    const request = crypto.randomUUID();
    pending.set(c.id, {request, draft:drafts.get(c.id)});
    unsent.delete(c.id);
    act("reply", {text, by:reader, request});
  }
  $effect(() => b.on(channel+".saved", ({id, request, error}) => {
    const sent = pending.get(id);
    if (!sent || request !== sent.request) return;
    if (error) unsent.set(id, error);
    else if (drafts.get(id) === sent.draft) drafts.delete(id);
    pending.delete(id);
  }));
  function replyKey(e, c) {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); saveReply(c); }
  }
  // APP-131 (owner, 2026-12-04: "make sure this chat can accept media"): a picture or file pasted, dropped or
  // picked into the chat's field is kept by the media service for this note (`media.put { note }`, as the note's
  // margin does) and its link is put into the words being written: `![name](media:<hash>)` for an image,
  // `[name](media:<hash>)` for anything else. While it is sent the foot says so; one that is refused says why
  // and the words written so far stay. One message carries a file whole, so 7 MiB at most.
  const MEDIA_MAX = 7*1024*1024;
  const sending = new SvelteMap(), unsent = new SvelteMap();
  const uploads = new Map();
  async function attach(c, files) {
    if (uploads.has(c.id)) { uploads.get(c.id).push(...files); return; }
    const queue = [...files];
    const owner = note ? {note} : {ticket};
    uploads.set(c.id, queue);
    unsent.delete(c.id);
    while (queue.length) {
      const file = queue.shift();
      const name = (file.name || "file").slice(0,120);
      if (file.size > MEDIA_MAX) { unsent.set(c.id, name+" is larger than 7 MiB and was not sent."); continue; }
      sending.set(c.id, name);
      let stored = null, why = "";
      try {
        const data = await new Promise((done,fail) => { const r = new FileReader(); r.onload = () => done(String(r.result).replace(/^data:[^,]*,/,"")); r.onerror = () => fail(r.error ?? Error("could not be read")); r.readAsDataURL(file); });
        const r = await b.call("media.put",{...owner,data,name,mime:file.type || undefined});
        stored = r.events?.find(e => e.type === "stored") ?? null;
        if (!stored) why = String(r.events?.find(e => e.message)?.message ?? r.message ?? r.events?.[0]?.reason ?? r.events?.[0]?.type ?? "refused");
      } catch (e) { why = String(e?.message ?? e); }
      if (!stored) { unsent.set(c.id, name+" was not sent: "+why); continue; }
      const label = name.replace(/\.[a-z0-9]+$/i,"").replace(/[[\]\n]/g," ");
      const was = (drafts.get(c.id) ?? "").replace(/\s+$/,"");
      drafts.set(c.id, (was ? was+"\n\n" : "")+(stored.kind === "image" || file.type.startsWith("image/") ? "!" : "")+"["+label+"](media:"+stored.hash+")\n");
    }
    sending.delete(c.id);
    uploads.delete(c.id);
  }
  function pastedInto(e, c) {
    const files = [...(e.clipboardData?.files ?? [])];
    if (!files.length) return;
    e.preventDefault(); attach(c,files);
  }
  function droppedOn(e, c) {
    const files = [...(e.dataTransfer?.files ?? [])];
    if (!files.length) return;
    e.preventDefault(); e.stopPropagation(); attach(c,files);
  }
  // Scale the mounted surface around its own top edge, including inside a zoomed canvas.
  function frameMotion() {
    return {
      duration: matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 260,
      easing: t => t * t * (3 - 2 * t),
      css: t => `transform-origin:50% 0;scale:1 ${t};opacity:${Math.min(1, t * 2)};`
    };
  }

  // A phone dialog can be opened from a clipped or hidden slot. Move the
  // component element with it: the engine observes this element for bound marks.
  // Its parent's mark stays in place to deliver replies and close the thread.
  function windowed(node, on) {
    if (!on) return;
    let root, home, frame;
    function move(parent) {
      if (parent.moveBefore && parent.isConnected && root.isConnected) parent.moveBefore(root, null);
      else parent.appendChild(root);
    }
    const show = () => {
      if (!node.isConnected) { frame = requestAnimationFrame(show); return; }
      root = node.closest("comment-thread");
      if (root) { home = root.parentElement; move(document.body); }
    };
    show();
    return {destroy() { cancelAnimationFrame(frame); if (home) move(home); }};
  }

  let deleting = $state.raw(null);
  let size = $state.raw(savedSize());
  let chatMoved = $state.raw(null), chatDrag = null;
  $effect(() => { void chat; deleting = null; chatMoved = null; chatDrag = null; });
  const chatAt = $derived.by(() => {
    if (!bounds || bounds.id !== chat || phone) return null;
    const maxW = Math.max(1, bounds.width-16), maxH = Math.max(1, bounds.height-16);
    const w = size === "full" ? maxW : clamp(size?.w ?? CHAT_W, CHAT_W, maxW);
    const h = size === "full" ? maxH : clamp(size?.h ?? CHAT_H, CHAT_H, maxH);
    const at = chatMoved ?? bounds;
    return {w, h, x:Math.round(clamp(at.x, 8, maxW-w+8)), y:Math.round(clamp(at.y, 8, maxH-h+8))};
  });
  function rememberSize() {
    try { localStorage.setItem(SIZE_KEY, JSON.stringify(size)); } catch { /* Private storage. */ }
  }
  function toggleSize() {
    size = size === "full" ? null : "full";
    rememberSize();
  }
  // The opposite edge stays put while sizing. Only the reader's dimensions
  // survive a close. A maximized preference follows subsequent canvas resizes.
  function resizeGrab(e, edge) {
    if (e.button !== 0 || !chatAt) return;
    e.preventDefault(); e.stopPropagation();
    e.currentTarget.setPointerCapture(e.pointerId);
    chatDrag = {id:e.pointerId, edge, at:chatAt, x:e.clientX, y:e.clientY};
  }
  // Dragged by its head, anywhere inside the canvas. The press is the head's alone: the desk does not pan,
  // no stroke or comment starts, and no text is selected.
  function chatGrab(e) {
    if (phone || e.button !== 0 || !chatAt || e.target.closest("button")) return;
    e.preventDefault(); e.stopPropagation();
    e.currentTarget.setPointerCapture(e.pointerId);
    chatDrag = {id:e.pointerId, x:e.clientX-chatAt.x, y:e.clientY-chatAt.y};
  }
  function chatDragged(e) {
    if (!chatDrag || chatDrag.id !== e.pointerId) return;
    e.stopPropagation();
    const {edge, at, x, y} = chatDrag;
    const dx = e.clientX-x, dy = e.clientY-y;
    if (!edge) { chatMoved = {x:dx, y:dy}; return; }
    const right = at.x+at.w, bottom = at.y+at.h;
    const minW = Math.min(CHAT_W, bounds.width-16), minH = Math.min(CHAT_H, bounds.height-16);
    const left = edge.includes("w") ? clamp(at.x+dx, 8, right-minW) : at.x;
    const top = edge.includes("n") ? clamp(at.y+dy, 8, bottom-minH) : at.y;
    const w = edge.includes("e") ? clamp(at.w+dx, minW, bounds.width-left-8) : right-left;
    const h = edge.includes("s") ? clamp(at.h+dy, minH, bounds.height-top-8) : bottom-top;
    if (w === chatAt.w && h === chatAt.h && left === chatAt.x && top === chatAt.y) return;
    size = {w, h};
    chatMoved = {x:left, y:top};
  }
  function chatDropped(e) { if (chatDrag?.id === e.pointerId) { e.stopPropagation(); if (chatDrag.edge) rememberSize(); chatDrag = null; } }
  $effect(() => {
    if (chat) return b.keys({escape:{to:() => act("close"), in_inputs:true, only:true, label:"Close the comment"}});
  });
  // In a phone's window it is the window, as much of it as the keyboard leaves.
  $effect(() => {
    if (chat == null || !phone) { tall = null; return; }
    const vv = window.visualViewport;
    const fit = () => {
      tall = vv ? {top:Math.round(vv.offsetTop), h:Math.round(vv.height)} : {top:0, h:window.innerHeight};
    };
    fit();
    vv?.addEventListener("resize", fit); vv?.addEventListener("scroll", fit); window.addEventListener("resize", fit);
    return () => { vv?.removeEventListener("resize", fit); vv?.removeEventListener("scroll", fit); window.removeEventListener("resize", fit); };
  });
  // Body marks, images and frames can draw after the reply itself. Follow their
  // final height while reading at the bottom, and leave a scrolled-up reader be.
  let chatHeight = $state(0);
  let talk, earlier = $state(false);
  function followNewest(list) {
    const restore = carried?.id === c.id ? carried : null;
    carried = null;
    let following = restore?.position == null, previousTop = restore?.position ?? 0;
    let restoreFrame = requestAnimationFrame(() => {
      if (restore?.position != null) list.scrollTop = restore.position;
      if (restore?.focus) list.parentElement.querySelector("footer textarea")?.focus({preventScroll:true});
    });
    const scroll = () => {
      if (!following) return;
      list.scrollTop = list.scrollHeight;
      previousTop = list.scrollTop;
      earlier = list.scrollTop >= list.firstElementChild.firstElementChild.offsetHeight;
    };
    const onScroll = () => {
      if (list.scrollHeight-list.clientHeight-list.scrollTop < 2) following = true;
      else if (list.scrollTop < previousTop) following = false;
      previousTop = list.scrollTop;
      earlier = list.scrollTop >= list.firstElementChild.firstElementChild.offsetHeight;
    };
    list.addEventListener("scroll", onScroll);
    const layout = new ResizeObserver(scroll);
    layout.observe(list);
    layout.observe(list.firstElementChild);
    return {
      update() { following = true; tick().then(scroll); },
      destroy() { cancelAnimationFrame(restoreFrame); layout.disconnect(); list.removeEventListener("scroll", onScroll); }
    };
  }
</script>

<style>
  /* The open chat: a phone's screen on the desk, the window on a phone. */
  .chat { position:absolute; z-index:6; box-sizing:border-box; display:flex; flex-direction:column; max-width:calc(100% - 16px); max-height:calc(100% - 16px); font:14px/1.45 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--ink); border-radius:var(--radius); box-shadow:0 6px 18px var(--shadow); cursor:default; touch-action:auto; }
  .chat[data-phone] { position:fixed; margin:0; padding:0; bottom:auto; z-index:1000; left:0; right:0; top:0; width:auto; height:100dvh; max-width:none; max-height:none; border:0; border-radius:0; box-shadow:none; font-size:16px; }
  .chat header { display:flex; align-items:center; flex:none; gap:6px; padding:8px 10px; border-bottom:1px solid var(--line); cursor:grab; background:none; font:inherit; user-select:none; touch-action:none; }
  .chat[data-phone] header { cursor:default; touch-action:auto; }
  .chat header b { flex:none; min-width:1.5em; padding:0 3px; text-align:center; font:12px/1.5 var(--mono); color:var(--bg); background:var(--ink); border-radius:var(--radius-sm); }
  .chat .about { flex:1; min-width:0; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; font:11px/1.4 var(--mono); color:var(--muted); }
  .chat header button { flex:none; min-width:28px; height:28px; padding:0 6px; font:15px/1 var(--font-text); color:var(--muted); background:none; border:1px solid transparent; border-radius:var(--radius-sm); cursor:pointer; }
  .chat header button.word, .chat[data-phone] header button.word { font:12px/1 var(--font-text); margin-right:6px; }
  .chat header button:hover { border-color:var(--line); color:var(--ink); }
  .chat[data-phone] header { padding:6px 6px 6px 12px; padding-top:max(6px, env(safe-area-inset-top)); }
  .chat[data-phone] header button { min-width:44px; height:44px; font-size:20px; }
  .chat .talk { flex:1; min-height:0; overflow-y:auto; overscroll-behavior:contain; overflow-x:hidden; padding:10px 12px; }
  .chat .turn { padding:8px 0; border-top:1px solid var(--line); }
  .chat .turn.first { padding-top:0; border-top:0; }
  .chat .who { display:flex; align-items:baseline; gap:6px; }
  .chat .who i { font:11px/1.4 var(--mono); font-style:normal; color:var(--ink); }
  .chat .who em { font:11px/1.4 var(--mono); font-style:normal; color:var(--muted); }
  .chat small { font:11px/1.4 var(--mono); color:var(--muted); }
  .message { min-width:0; max-width:100%; overflow-x:clip; overflow-wrap:anywhere; }
  .chat[data-phone] .message :global(:is(button,input:not([type=checkbox]),select,textarea)) { min-width:44px; min-height:44px; }
  .grip { position:absolute; z-index:1; touch-action:none; }
  .grip.n, .grip.s { left:8px; right:8px; height:8px; cursor:ns-resize; }
  .grip.e, .grip.w { top:8px; bottom:8px; width:8px; cursor:ew-resize; }
  .grip.n, .grip.ne, .grip.nw { top:-4px; }
  .grip.s, .grip.se, .grip.sw { bottom:-4px; }
  .grip.e, .grip.ne, .grip.se { right:0; }
  .grip.w, .grip.nw, .grip.sw { left:0; }
  .grip:is(.ne,.se,.sw,.nw) { width:14px; height:14px; }
  .grip.ne, .grip.sw { cursor:nesw-resize; }
  .grip.nw, .grip.se { cursor:nwse-resize; }
  .grip.se::after { content:""; position:absolute; right:5px; bottom:5px; width:6px; height:6px; border-right:2px solid var(--muted); border-bottom:2px solid var(--muted); }
  .chat footer { flex:none; display:flex; align-items:flex-end; gap:6px; padding:8px 10px; border-top:1px solid var(--line); }
  .chat[data-phone] footer { padding-bottom:max(8px, env(safe-area-inset-bottom)); }
  .chat footer textarea { flex:1; min-width:0; box-sizing:border-box; max-height:9em; padding:6px 8px; font:inherit; color:var(--ink); background:var(--bg); border:1px solid var(--line); border-radius:var(--radius-sm); resize:none; }
  .chat[data-phone] footer textarea { min-height:44px; padding:10px; }
  .chat footer .send { flex:none; height:32px; padding:0 10px; font:13px var(--font-text); color:var(--bg); background:var(--ink); border:1px solid var(--ink); border-radius:var(--radius-sm); cursor:pointer; }
  .chat footer .send:disabled { opacity:.4; cursor:default; }
  .chat footer .pick { flex:none; position:relative; display:grid; place-items:center; width:32px; height:32px; font:18px/1 var(--font-text); color:var(--ink); border:1px solid var(--line); border-radius:var(--radius-sm); cursor:pointer; overflow:hidden; }
  .chat footer .pick input { position:absolute; inset:0; opacity:0; cursor:pointer; font-size:0; }
  .chat footer .pick:focus-within { box-shadow:0 0 0 2px var(--sel); }
  .chat[data-phone] footer .pick { width:44px; height:44px; }
  .chat .media { flex:none; margin:0; padding:6px 12px; font:12px/1.4 var(--font-text); color:var(--muted); border-top:1px solid var(--line); overflow-wrap:anywhere; }
  .chat .media[data-chat-unsent] { color:var(--ink); }
  .chat .media .bar { display:block; height:2px; margin-top:4px; background:var(--ink); animation:chat-sending var(--m-page) var(--e-move) infinite alternate; transform-origin:left; }
  @keyframes chat-sending { from { transform:scaleX(.08); } to { transform:scaleX(1); } }
  .chat[data-phone] footer .send { height:44px; padding:0 16px; font-size:15px; }
  @media (any-pointer: coarse) {
    .chat header button, .chat footer .send, .chat footer .pick,
    .chat footer textarea { min-width:44px; min-height:44px; }
  }
</style>

{#snippet turn(message, first)}
  <div class="turn" class:first data-comment-by={first && message.by || undefined}
    data-reply={first ? undefined : message.id} data-reply-by={!first && message.by || undefined}>
    <div class="who">
      {#if message.by}<i>{message.by}</i>{:else}<em>no name</em>{/if}
      <small title={message.at ? new Date(message.at).toLocaleString() : undefined}>{ago(message.at,clock)}</small>
    </div>
    <div class="message" data-chat-words={first ? "" : undefined} data-reply-text={first ? undefined : ""}>
      {#key JSON.stringify([message.text,artifacts])}<BodyRenderer body={message.text} answers={answerStore(message, first ? "open" : message.id)}
        attachments={{kind:"authenticated"}} bounds={{artifacts, height:chatHeight}}/>{/key}
    </div>
  </div>
{/snippet}

{#if c}
{#key phone}
  {@const r = c.resolved}
  <section transition:frameMotion|global data-frame-motion class="chat" bind:clientHeight={chatHeight} use:windowed={phone} role="dialog" aria-label={"Comment "+c.number} data-comment-chat={c.id} data-phone={phone ? "" : undefined} data-resolved={r ? "" : undefined} ondragover={e=>{ if ([...(e.dataTransfer?.types ?? [])].includes("Files")) e.preventDefault(); }} ondrop={e=>droppedOn(e,c)}
    style:--artifact-limit={0.4*(phone ? tall?.h ?? window.innerHeight : chatAt?.h ?? CHAT_H)+"px"} style:left={phone ? undefined : (chatAt?.x ?? 8)+'px'} style:top={phone ? (tall?.top ?? 0)+'px' : (chatAt?.y ?? 8)+'px'}
    style:width={phone ? undefined : (chatAt?.w ?? CHAT_W)+'px'} style:height={phone ? (tall ? tall.h+'px' : undefined) : (chatAt?.h ?? CHAT_H)+'px'} style:visibility={phone || chatAt ? undefined : 'hidden'}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header data-chat-head onpointerdown={chatGrab} onpointermove={chatDragged} onpointerup={chatDropped} onpointercancel={chatDropped}>
      <b>{c.number}</b>
      <span class="about">{#if c.about}<span data-comment-on>{c.about}</span>{/if}{#if c.missing}<span data-comment-lost> {c.missing}</span>{/if}{#if r}<span data-comment-resolved>resolved{r.by ? " by "+r.by : ""}{r.say ? ": "+r.say : ""}</span>{/if}</span>
      {#if earlier}<button type="button" class="word" aria-label="Read earlier messages" title="Read from the opening comment" onclick={() => { talk.scrollTop = 0; }}>↑ Earlier</button>{/if}
      {#if !phone}<button type="button" title={size === "full" ? "Phone size" : "Fill canvas"} aria-label={size === "full" ? "Phone size" : "Fill canvas"} onclick={toggleSize}>{size === "full" ? "↙" : "⛶"}</button>{/if}
      {#if r}<button type="button" title="Open again" aria-label="Open comment again" onclick={()=>act("reopen")}>↺</button>
      {:else}<button type="button" title="Resolve comment" aria-label="Resolve comment" onclick={()=>act("resolve")}>✓</button>{/if}
      <button type="button" title="Delete comment" class="word" aria-label="Delete comment" onclick={e=>deleting={at:positionOf(e.currentTarget), id:c.id}}>Delete</button>
      <button type="button" class="close" title="Close (Escape)" aria-label="Close comment" onclick={()=>act("close")}>×</button>
    </header>
    <div class="talk" data-chat-talk bind:this={talk} use:followNewest={c.id+":"+said.length}>
      <div>
        {@render turn(c, true)}
        {#each said as reply (reply.id)}{@render turn(reply, false)}{/each}
      </div>
    </div>
    {#if sending.get(c.id)}<p class="media" data-chat-sending role="status">Sending {sending.get(c.id)}…<span class="bar"></span></p>{/if}
    {#if unsent.get(c.id)}<p class="media" data-chat-unsent role="alert">{unsent.get(c.id)}</p>{/if}
    {#if deleting?.id === c.id}
      {@const n = c.replyCount ?? said.length}
      <ConfirmContent at={deleting.at} words={"Delete this comment, its pin"+(n ? " and its "+n+" response"+(n===1?"":"s") : "")+", including saved answers?"}
        cancel={()=>deleting=null} accept={()=>{ act("delete"); deleting=null; }}/>
    {/if}
    <footer>
      <label class="pick" title="Add a picture or a file"><input type="file" multiple aria-label="Add a picture or a file" data-chat-file onchange={e=>{ const f=[...e.currentTarget.files]; e.currentTarget.value=""; attach(c,f); }}/><span aria-hidden="true">+</span></label>
      <textarea rows={phone ? 1 : 2} aria-label="Respond" placeholder={phone ? "Respond" : "Respond, then enter"} value={drafts.get(c.id) ?? ""} oninput={e=>drafts.set(c.id,e.currentTarget.value)} onkeydown={e=>replyKey(e,c)} onpaste={e=>pastedInto(e,c)}></textarea>
      <button type="button" class="send" aria-label="Send response" disabled={!(drafts.get(c.id) ?? "").trim() || !!sending.get(c.id) || !!pending.get(c.id)} onclick={()=>saveReply(c)}>Send</button>
    </footer>
    {#if !phone}
      {#each ["n","s","e","w","ne","nw","se","sw"] as edge}
        <div class={"grip "+edge} data-resize={edge} aria-hidden="true" onpointerdown={e=>resizeGrab(e,edge)} onpointermove={chatDragged} onpointerup={chatDropped} onpointercancel={chatDropped}></div>
      {/each}
    {/if}
  </section>
{/key}
{/if}

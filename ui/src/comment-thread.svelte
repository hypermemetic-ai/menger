<!-- APP-131. The owner on a pin's thread: "this can be our general agent chat and comment interface."
     One dialog owns the exchange, draft and attachments. Its parent supplies JSON entry, replies and
     area through a bound mark. Actions go to its channel. A reply carries the page's reader name;
     the parent persists it and acknowledges the request on channel.saved. Keeping the component
     mounted with a null entry preserves each thread's draft across close and reopen. -->
<script module>
  export const uses = ["media.put"];
  const CHAT_W = 390, CHAT_H = 640;
  // A file kept by the media service, as a body names it: `](media:<64 hex>)` is its address on this origin.
  const MEDIA = /\]\(\s*media:([0-9a-fA-F]{64})\s*\)/g;
  // How long ago, in a few letters.
  function ago(at, now) {
    const s = Math.max(0,(now-at)/1000);
    return !at ? "" : s < 60 ? "now" : s < 3600 ? Math.floor(s/60)+"m" : s < 86400 ? Math.floor(s/3600)+"h" : Math.floor(s/86400)+"d";
  }
</script>

<script>
  import { tick } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { bus, markdown } from "plexus-ui/host";

  let { channel, entry = "null", replies = "[]", area = "null", reader = "", note = "", ticket = "" } = $props();
  const b = bus();
  const c = $derived(JSON.parse(entry)), said = $derived(JSON.parse(replies));
  const bounds = $derived(JSON.parse(area)), chat = $derived(c?.id);
  const body = text => markdown(String(text ?? "").replace(MEDIA, (_,hash) => "]("+location.origin+"/media/"+hash.toLowerCase()+")"));
  const act = (action, detail = {}) => b.emit(channel, {action, id:chat, ...detail});
  const drafts = new SvelteMap(), pending = new SvelteMap();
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
  // In a phone's window the chat is the window's, not the canvas's: it is drawn in the page's body, so nothing
  // the canvas sits in can clip it, hide it or offset it.
  function windowed(node, on) {
    if (on) document.body.appendChild(node);
    return { destroy() { node.remove(); } };
  }

  let chatMoved = $state.raw(null), chatDrag = null;
  $effect(() => { void chat; chatMoved = null; chatDrag = null; });
  const chatAt = $derived.by(() => {
    if (!bounds || bounds.id !== chat || phone) return null;
    const w = Math.min(CHAT_W, bounds.width-16), h = Math.min(CHAT_H, bounds.height-16);
    const at = chatMoved ?? bounds;
    return {w, h, x:Math.round(Math.max(8, Math.min(bounds.width-w-8, at.x))),
      y:Math.round(Math.max(8, Math.min(bounds.height-h-8, at.y)))};
  });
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
    chatMoved = {x:e.clientX-chatDrag.x, y:e.clientY-chatDrag.y};
  }
  function chatDropped(e) { if (chatDrag?.id === e.pointerId) { e.stopPropagation(); chatDrag = null; } }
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
  // The flex list can shrink after visualViewport reports the keyboard. Scroll after its
  // actual layout change, and after a different thread or a new reply is drawn.
  function followNewest(list) {
    const scroll = () => { list.scrollTop = list.scrollHeight; };
    const size = new ResizeObserver(scroll);
    size.observe(list);
    return {update() { tick().then(scroll); }, destroy() { size.disconnect(); }};
  }
</script>

<style>
  /* The open chat: a phone's screen on the desk, the window on a phone. */
  .chat { position:absolute; z-index:6; box-sizing:border-box; display:flex; flex-direction:column; max-width:calc(100% - 16px); max-height:calc(100% - 16px); font:14px/1.45 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--ink); border-radius:var(--radius); box-shadow:0 6px 18px var(--shadow); cursor:default; touch-action:auto; }
  .chat[data-phone] { position:fixed; z-index:1000; left:0; right:0; top:0; width:auto; height:100dvh; max-width:none; max-height:none; border:0; border-radius:0; box-shadow:none; font-size:16px; }
  .chat header { display:flex; align-items:center; flex:none; gap:6px; padding:8px 10px; border-bottom:1px solid var(--line); cursor:grab; background:none; font:inherit; user-select:none; touch-action:none; }
  .chat[data-phone] header { cursor:default; touch-action:auto; }
  .chat header b { flex:none; min-width:1.5em; padding:0 3px; text-align:center; font:12px/1.5 var(--mono); color:var(--bg); background:var(--ink); border-radius:var(--radius-sm); }
  .chat .about { flex:1; min-width:0; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; font:11px/1.4 var(--mono); color:var(--muted); }
  .chat header button { flex:none; min-width:28px; height:28px; padding:0 6px; font:15px/1 var(--font-text); color:var(--muted); background:none; border:1px solid transparent; border-radius:var(--radius-sm); cursor:pointer; }
  .chat header button.word, .chat[data-phone] header button.word { font:12px/1 var(--font-text); margin-right:6px; }
  .chat header button:hover { border-color:var(--line); color:var(--ink); }
  .chat[data-phone] header { padding:6px 6px 6px 12px; padding-top:max(6px, env(safe-area-inset-top)); }
  .chat[data-phone] header button { min-width:44px; height:44px; font-size:20px; }
  .chat .talk { flex:1; min-height:0; overflow-y:auto; overscroll-behavior:contain; touch-action:pan-y; padding:10px 12px; }
  .chat .turn { padding:8px 0; border-top:1px solid var(--line); }
  .chat .turn.first { padding-top:0; border-top:0; }
  .chat .who { display:flex; align-items:center; gap:6px; min-height:20px; }
  .chat .who i { font:11px/1.4 var(--mono); font-style:normal; color:var(--ink); }
  .chat .who em { font:11px/1.4 var(--mono); font-style:normal; color:var(--muted); }
  .chat small { font:11px/1.4 var(--mono); color:var(--muted); }
  .chat .who button { margin-left:auto; padding:0 6px; font:14px/1.2 var(--font-text); color:var(--muted); background:none; border:0; cursor:pointer; }
  .chat[data-phone] .who button { min-width:44px; min-height:44px; }
  .chat .md { overflow-wrap:anywhere; }
  .chat .md :global(p) { margin:2px 0 6px; }
  .chat .md :global(img) { max-width:100%; height:auto; border-radius:var(--radius-sm); }
  .chat .md :global(a) { color:var(--accent); }
  .chat .md :global(ul), .chat .md :global(ol) { margin:2px 0 6px; padding-left:1.4em; }
  .chat .md :global(pre) { margin:4px 0 6px; padding:6px 8px; overflow-x:auto; font:12px/1.45 var(--mono); background:var(--hover); border-radius:var(--radius-sm); }
  .chat .md :global(code) { font-family:var(--mono); font-size:.92em; }
  .chat .md :global(blockquote) { margin:2px 0 6px; padding-left:8px; border-left:2px solid var(--line); color:var(--muted); }
  .chat .md :global(table) { border-collapse:collapse; display:block; max-width:100%; overflow-x:auto; }
  .chat .md :global(td), .chat .md :global(th) { padding:2px 6px; border:1px solid var(--line); }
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
    .chat header button, .chat .who button, .chat footer .send, .chat footer .pick,
    .chat footer textarea { min-width:44px; min-height:44px; }
  }
</style>

{#snippet turn(message, first)}
  <div class="turn" class:first data-comment-by={first && message.by || undefined}
    data-reply={first ? undefined : message.id} data-reply-by={!first && message.by || undefined}>
    <div class="who">
      {#if message.by}<i>{message.by}</i>{:else}<em>no name</em>{/if}
      <small title={message.at ? new Date(message.at).toLocaleString() : undefined}>{ago(message.at,clock)}</small>
      {#if !first}
        <button type="button" title="Delete response" aria-label="Delete response"
          onclick={()=>act("delete-reply", {reply:message.id})}>×</button>
      {/if}
    </div>
    <div class="md" data-chat-words={first ? "" : undefined} data-reply-text={first ? undefined : ""}>{@html body(message.text)}</div>
  </div>
{/snippet}

{#if c}
{#key phone}
  {@const r = c.resolved}
  <section class="chat" use:windowed={phone} role="dialog" aria-label={"Comment "+c.number} data-comment-chat={c.id} data-phone={phone ? "" : undefined} data-resolved={r ? "" : undefined} ondragover={e=>{ if ([...(e.dataTransfer?.types ?? [])].includes("Files")) e.preventDefault(); }} ondrop={e=>droppedOn(e,c)}
    style:left={phone ? undefined : (chatAt?.x ?? 8)+'px'} style:top={phone ? (tall?.top ?? 0)+'px' : (chatAt?.y ?? 8)+'px'}
    style:width={phone ? undefined : (chatAt?.w ?? CHAT_W)+'px'} style:height={phone ? (tall ? tall.h+'px' : undefined) : (chatAt?.h ?? CHAT_H)+'px'} style:visibility={phone || chatAt ? undefined : 'hidden'}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header data-chat-head onpointerdown={chatGrab} onpointermove={chatDragged} onpointerup={chatDropped} onpointercancel={chatDropped}>
      <b>{c.number}</b>
      <span class="about">{#if c.about}<span data-comment-on>{c.about}</span>{/if}{#if c.missing}<span data-comment-lost> {c.missing}</span>{/if}{#if r}<span data-comment-resolved>resolved{r.by ? " by "+r.by : ""}{r.say ? ": "+r.say : ""}</span>{/if}</span>
      {#if r}<button type="button" title="Open again" aria-label="Open comment again" onclick={()=>act("reopen")}>↺</button>
      {:else}<button type="button" title="Resolve comment" aria-label="Resolve comment" onclick={()=>act("resolve")}>✓</button>{/if}
      <button type="button" title="Delete comment" class="word" aria-label="Delete comment" onclick={()=>act("delete")}>Delete</button>
      <button type="button" class="close" title="Close (Escape)" aria-label="Close comment" onclick={()=>act("close")}>×</button>
    </header>
    <div class="talk" data-chat-talk use:followNewest={[c.id, said.length]}>
      {@render turn(c, true)}
      {#each said as reply (reply.id)}{@render turn(reply, false)}{/each}
    </div>
    {#if sending.get(c.id)}<p class="media" data-chat-sending role="status">Sending {sending.get(c.id)}…<span class="bar"></span></p>{/if}
    {#if unsent.get(c.id)}<p class="media" data-chat-unsent role="alert">{unsent.get(c.id)}</p>{/if}
    <footer>
      <label class="pick" title="Add a picture or a file"><input type="file" multiple aria-label="Add a picture or a file" data-chat-file onchange={e=>{ const f=[...e.currentTarget.files]; e.currentTarget.value=""; attach(c,f); }}/><span aria-hidden="true">+</span></label>
      <textarea rows={phone ? 1 : 2} aria-label="Respond" placeholder={phone ? "Respond" : "Respond, then enter"} value={drafts.get(c.id) ?? ""} oninput={e=>drafts.set(c.id,e.currentTarget.value)} onkeydown={e=>replyKey(e,c)} onpaste={e=>pastedInto(e,c)}></textarea>
      <button type="button" class="send" aria-label="Send response" disabled={!(drafts.get(c.id) ?? "").trim() || !!sending.get(c.id) || !!pending.get(c.id)} onclick={()=>saveReply(c)}>Send</button>
    </footer>
  </section>
{/key}
{/if}

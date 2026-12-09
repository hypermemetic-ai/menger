<!-- The initial comment field, whether opened in a page's menu or over the
     canvas. The caller owns the draft and its write; both paths share the
     keyboard, attachment and submit controls.
     The owner, 2026-12-07 (thread qbd4fcw9): "I should see previews of the image above the input and the
     media text should vanish"; "enter should send; standard key + enter should make it a new line". The
     draft still carries each attachment as its `![name](media:<hash>)` link, after the words; the field shows
     the words alone and each attachment is a preview above the field, removable. Enter sends; Shift, Ctrl,
     Cmd or Alt with Enter makes a new line; an IME's Enter commits its text. -->
<script module>
  export const uses = [];
  // A link with the blank line before it, and the one newline that ends the draft after it. The newline
  // after a link is left where another follows: it is half of that link's blank line, and taking it here
  // left the other half in the words, a new line typed for every letter once two files were attached
  // (the owner, 2026-12-09, thread bdk5yypv: "the height is increasing with each letter").
  const LINK = /(?:\n\n)?(!?)\[([^\]\n]*)\]\(media:([0-9a-f]{64})\)(?:\n(?!\n))?/g;
  /** A draft as the field shows it: its words, and its attachments' links in order. */
  export function splitDraft(value) {
    const files = [];
    const words = String(value ?? "").replace(LINK, (link, bang, name, hash) => {
      files.push({ link: link.replace(/^\n+|\n+$/g, ""), image: !!bang, name: name || "file", hash });
      return "";
    });
    return { words: files.length ? words : String(value ?? ""), files };
  }
  /** The draft again from its words and the links of its attachments, as `appendFile` writes them. */
  export function joinDraft(words, files) {
    if (!files.length) return words;
    return (words ? words + "\n\n" : "") + files.map(f => f.link).join("\n\n") + "\n";
  }
</script>
<script>
  import Files, { fileEvents } from "./comment-files.svelte";

  let { value="", edit, send, choose, disabled=false, sending="", issue="", label="",
    placeholder="Comment, then Enter", about="", cancel=null, input=$bindable(),
    autofocus=true, fieldLabel="", submitLabel="Post comment", roomy=false }=$props();
  const draft=$derived(splitDraft(value));
  const blocked=$derived(disabled || !!sending || !value.trim());
  const focusNow=node=>{if(autofocus)node.focus({preventScroll:true});};
  // One line: the +, the words and the send in a row. Past one line the words take the whole width and
  // the two buttons sit under them, the field's corners as they were (the owner's reference, thread
  // bdk5yypv, 2026-12-09). It goes tall when the words first need a second line, and back only once
  // they are clearly shorter than that, so the wider field of the tall shape cannot flip it each letter.
  let tall=$state(false), wrapAt=0;
  $effect(()=>{
    const words=draft.words;
    if(!input)return;
    if(!tall){
      const line=parseFloat(getComputedStyle(input).lineHeight) || 22;
      if(input.scrollHeight>line*1.8+8){ wrapAt=words.includes("\n") ? 0 : words.length; tall=true; }
    }else if(!words.includes("\n") && words.length<Math.max(1,wrapAt-3)) tall=false;
  });
  function submit(e) {
    e.preventDefault();
    if(!blocked)send();
  }
  function key(e) {
    // IME Enter commits the composing text; Shift+Enter remains a normal
    // textarea edit, including its native selection and undo behavior.
    if(e.key!=="Enter" || e.shiftKey || e.isComposing || e.keyCode===229)return;
    e.preventDefault();
    e.stopPropagation();
    // Ctrl, Cmd or Alt with Enter: a new line where the caret is, kept in the field's undo.
    if(e.ctrlKey || e.metaKey || e.altKey){
      const field=e.currentTarget;
      if(!document.execCommand?.("insertText",false,"\n")){
        field.setRangeText("\n",field.selectionStart,field.selectionEnd,"end");
        field.dispatchEvent(new Event("input",{bubbles:true}));
      }
      return;
    }
    if(!blocked && !e.repeat)send();
  }
  const drop=f=>edit(joinDraft(draft.words,draft.files.filter(x=>x!==f)));
</script>

<form class="composer" data-comment-composer use:fileEvents={choose} onsubmit={submit}>
  {#if label}<span>{label}</span>{/if}
  {#if draft.files.length}
    <ul class="attached" aria-label="Attached">
      {#each draft.files as f, i (f.hash+":"+i)}
        <li data-comment-attached={f.hash} class:image={f.image}>
          {#if f.image}<img src={"/media/"+f.hash} alt={f.name}/>{:else}<span class="name">{f.name}</span>{/if}
          <button type="button" class="drop" aria-label={"Remove "+f.name} title={"Remove "+f.name} onclick={()=>drop(f)}>×</button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="entry" class:roomy class:tall data-composer-shape={tall ? "tall" : "row"}>
    <Files {choose}/>
    <textarea bind:this={input} rows="1" aria-label={fieldLabel || label || "Comment"} {placeholder} value={draft.words}
      enterkeyhint="send" oninput={e=>edit(joinDraft(e.currentTarget.value,draft.files))} onkeydown={key} use:focusNow></textarea>
    <button class="post" data-comment-post type="submit" aria-label={submitLabel} title={submitLabel} disabled={blocked}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5m-6 6 6-6 6 6"/></svg>
    </button>
  </div>
  {#if about}<small class="about" data-comment-on>on {about}</small>{/if}
  {#if sending}<small role="status">Sending {sending}…</small>{/if}
  {#if issue}<small role="alert">{issue}</small>{/if}
  {#if cancel}<button type="button" class="cancel" onclick={cancel} aria-label="Cancel comment">Cancel</button>{/if}
</form>

<style>
  .composer { box-sizing:border-box; white-space:normal; display:grid; gap:6px; width:100%; min-width:0; max-width:100%; margin:0; font:inherit; color:var(--ink); }
  /* The pill: a round + at its start, the words, a round send at its end (the owner's reference, note thread b8hqasyz). */
  .entry { box-sizing:border-box; display:grid; grid-template-columns:auto minmax(0,1fr) auto; grid-template-areas:"file text post"; align-items:end; gap:8px; --round:34px; --pad:5px; padding:var(--pad); min-width:0; border:1px solid var(--line); border-radius:calc(var(--round) / 2 + var(--pad) + 1px); background:var(--card); box-shadow:inset 0 0 0 1px var(--hover); transition:border-color var(--motion-fast) var(--ease); }
  .entry:focus-within, .entry:global([data-sheet~=focus]) { border-color:var(--focus); }
  textarea { box-sizing:border-box; align-self:center; display:block; width:100%; min-width:0; min-height:24px; max-height:min(9em,25dvh); field-sizing:content; overflow:auto; overflow-wrap:anywhere; word-break:break-word; white-space:pre-wrap; resize:none; padding:4px 2px; font:inherit; line-height:1.45; color:var(--ink); background:transparent; border:0; outline:0; }
  textarea::placeholder { color:var(--muted); }
  textarea { grid-area:text; } .entry :global(.file) { grid-area:file; } .post { grid-area:post; }
  .entry.tall { grid-template-areas:"text text text" "file . post"; row-gap:4px; }
  .entry.tall textarea { padding:6px 10px 2px; }
  .entry :global(.file),.post { box-sizing:border-box; display:grid; place-items:center; flex:none; width:var(--round); height:var(--round); min-width:var(--round); padding:0; background:var(--hover); color:var(--ink); border:0; border-radius:50%; font-size:20px; line-height:1; }
  .entry :global(.file) { background:transparent; font-size:24px; font-weight:300; }
  .entry :global(.file:hover), .entry :global(.file[data-sheet~=hover]) { background:var(--hover); }
  .post { background:var(--ink); color:var(--bg); cursor:pointer; }
  .post svg { width:18px; height:18px; fill:none; stroke:currentColor; stroke-width:2; stroke-linecap:round; stroke-linejoin:round; }
  .post:disabled, .post:global([data-sheet~=disabled]) { color:var(--muted); background:var(--hover); cursor:default; }
  .attached { display:flex; flex-wrap:wrap; gap:6px; margin:0; padding:0 4px; list-style:none; min-width:0; }
  .attached li { position:relative; display:grid; place-items:center; box-sizing:border-box; max-width:100%; min-width:0; height:56px; padding:0 30px 0 10px; border:1px solid var(--line); border-radius:var(--radius); background:var(--card); }
  .attached li.image { width:56px; padding:0; overflow:hidden; }
  .attached img { display:block; width:100%; height:100%; object-fit:cover; }
  .attached .name { min-width:0; max-width:24ch; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; font-size:13px; }
  .drop { position:absolute; top:3px; right:3px; display:grid; place-items:center; width:20px; height:20px; padding:0; font:14px/1 var(--font-text); color:var(--ink); background:var(--card); border:1px solid var(--line); border-radius:50%; cursor:pointer; }
  .cancel { justify-self:end; border:0; color:var(--muted); background:transparent; cursor:pointer; font:inherit; }
  button:focus-visible, button:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  small { color:var(--muted); overflow-wrap:anywhere; }
  small[role=alert] { color:var(--warn); }
  @media (min-width:761px) {
    .entry.roomy { --pad:7px; }
    .roomy textarea { min-height:30px; }
  }
  @media (pointer:coarse),(max-width:760px) { textarea { font-size:16px; } .entry { --round:44px; } .drop { width:28px; height:28px; } }
  @media (prefers-reduced-motion:reduce) { .entry { transition:none; } }
</style>

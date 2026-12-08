<!-- The initial comment field, whether opened in a page's menu or over the
     canvas. The caller owns the draft and its write; both paths share the
     keyboard, attachment and submit controls. -->
<script module>
  export const uses = [];
</script>
<script>
  import Files, { fileEvents } from "./comment-files.svelte";

  let { value="", edit, send, choose, disabled=false, sending="", issue="", label="",
    placeholder="Comment, then Enter", about="", cancel=null, input=$bindable(),
    autofocus=true, fieldLabel="", submitLabel="Post comment", roomy=false }=$props();
  const blocked=$derived(disabled || !!sending || !value.trim());
  const focusNow=node=>{if(autofocus)node.focus({preventScroll:true});};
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
    if(!blocked && !e.repeat)send();
  }
</script>

<form class="composer" data-comment-composer use:fileEvents={choose} onsubmit={submit}>
  {#if label}<span>{label}</span>{/if}
  <div class="entry" class:roomy>
    <Files {choose}/>
    <textarea bind:this={input} rows="1" aria-label={fieldLabel || label || "Comment"} {placeholder} {value}
      oninput={e=>edit(e.currentTarget.value)} onkeydown={key} use:focusNow></textarea>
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
  .composer { box-sizing:border-box; display:grid; gap:4px; width:100%; min-width:0; max-width:100%; margin:0; font:inherit; color:var(--ink); }
  .entry { box-sizing:border-box; display:grid; grid-template-columns:auto minmax(0,1fr) auto; align-items:end; gap:6px; padding:4px; min-width:0; border:1px solid var(--line); border-radius:28px; background:var(--card); transition:border-color var(--motion-fast) var(--ease); }
  .entry:focus-within, .entry:global([data-sheet~=focus]) { border-color:var(--focus); }
  textarea { box-sizing:border-box; align-self:center; display:block; width:100%; min-width:0; min-height:24px; max-height:min(9em,25dvh); field-sizing:content; overflow:auto; resize:none; padding:2px 3px; font:inherit; color:var(--ink); background:transparent; border:0; outline:0; }
  .entry :global(.file),.post { box-sizing:border-box; display:grid; place-items:center; width:32px; height:32px; padding:0; background:var(--hover); color:var(--ink); border:0; border-radius:50%; }
  .post { background:var(--ink); color:var(--bg); cursor:pointer; }
  .post svg { width:18px; height:18px; fill:none; stroke:currentColor; stroke-width:2; stroke-linecap:round; stroke-linejoin:round; }
  .post:disabled, .post:global([data-sheet~=disabled]) { color:var(--muted); background:var(--hover); cursor:default; }
  .cancel { justify-self:end; border:0; color:var(--muted); background:transparent; cursor:pointer; font:inherit; }
  button:focus-visible, button:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  small { color:var(--muted); overflow-wrap:anywhere; }
  small[role=alert] { color:var(--warn); }
  @media (min-width:761px) {
    .entry.roomy { grid-template-columns:1fr auto; padding:10px; border-radius:16px; }
    .roomy textarea { grid-column:1/-1; grid-row:1; min-height:46px; }
  }
  @media (pointer:coarse),(max-width:760px) { textarea { font-size:16px; } .entry :global(.file),.post { width:44px; height:44px; } }
  @media (prefers-reduced-motion:reduce) { .entry { transition:none; } }
</style>

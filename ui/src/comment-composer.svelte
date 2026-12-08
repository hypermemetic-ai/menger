<!-- The initial comment field, whether opened in a page's menu or over the
     canvas. The caller owns the draft and its write; both paths share the
     keyboard, attachment and submit controls. -->
<script module>
  export const uses = [];
</script>
<script>
  import Files, { fileEvents } from "./comment-files.svelte";

  let { value="", edit, send, choose, disabled=false, sending="", issue="", label="",
    placeholder="Comment, then Enter", about="", cancel=null }=$props();
  const blocked=$derived(disabled || !!sending || !value.trim());
  const focusNow=node=>node.focus({preventScroll:true});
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
  <label>
    {#if label}<span>{label}</span>{/if}
    <textarea rows="2" aria-label={label || "Comment"} {placeholder} {value}
      oninput={e=>edit(e.currentTarget.value)} onkeydown={key} use:focusNow></textarea>
  </label>
  {#if about}<small class="about" data-comment-on>on {about}</small>{/if}
  {#if sending}<small role="status">Sending {sending}…</small>{/if}
  {#if issue}<small role="alert">{issue}</small>{/if}
  <div class="actions">
    <Files {choose}/>
    {#if cancel}<button type="button" onclick={cancel} aria-label="Cancel comment">Cancel</button>{/if}
    <button class="post" data-comment-post type="submit" disabled={blocked}>Post comment</button>
  </div>
</form>

<style>
  .composer { box-sizing:border-box; display:grid; gap:5px; width:100%; min-width:0; max-width:100%; font:inherit; color:var(--ink); }
  label { display:grid; gap:4px; min-width:0; }
  textarea { display:block; box-sizing:border-box; width:100%; min-width:0; max-width:100%; max-height:40dvh; min-height:52px; resize:vertical; padding:5px 7px; font:inherit; color:var(--ink); background:var(--bg); border:var(--border) solid var(--line); border-radius:var(--radius-sm); }
  .actions { display:flex; align-items:center; gap:5px; min-width:0; }
  button { box-sizing:border-box; min-width:0; min-height:32px; padding:3px 8px; font:inherit; color:var(--ink); background:var(--card); border:var(--border) solid var(--line); border-radius:var(--radius-sm); cursor:pointer; }
  .post { margin-left:auto; color:var(--accent); border-color:var(--accent); font-weight:var(--weight-strong); white-space:nowrap; }
  button:not(:disabled):hover, button:not(:disabled):global([data-sheet~=hover]) { background:var(--hover); }
  .post:not(:disabled):hover, .post:not(:disabled):global([data-sheet~=hover]) { background:var(--sel); }
  button:disabled, button:global([data-sheet~=disabled]) { color:var(--disabled); border-color:var(--line); cursor:default; }
  textarea:focus-visible, button:focus-visible, textarea:global([data-sheet~=focus]), button:global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:1px; }
  small { color:var(--muted); overflow-wrap:anywhere; }
  small[role=alert] { color:var(--warn); }
  @media (pointer:coarse),(max-width:760px) { textarea { font-size:16px; } button { min-height:44px; padding-inline:7px; } }
</style>

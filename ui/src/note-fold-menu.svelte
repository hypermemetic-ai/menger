<script module>
  export const uses = [];
</script>

<script>
  import { tick } from "svelte";
  let menu, input, firstAction, commentAction, commentBox;
  let composing = $state(false), comment = $state("");
  let origin;
  let actions = $state(null), busy = $state(false);
  let title = $state(""), issue = $state("");

  export async function open(text, x, y, submit) {
    const line = text.split(/\r?\n/).find(s => s.trim())?.trim().replace(/^#{1,6}\s+/, "") || text.trim();
    const sentence = line.match(/^.*?[.!?](?:\s|$)/u)?.[0].trim() || line;
    title = Array.from(sentence).length > 90 ? Array.from(sentence).slice(0, 89).join("").trimEnd() + "…" : sentence;
    issue = "";
    origin = { x, y };
    composing = false;
    comment = "";
    actions = submit;
    busy = false;
    await tick();
    menu.showPopover();
    position();
    (input || commentAction || firstAction)?.focus({ preventScroll: true });
    input?.select();
  }
  function position() {
    const box = menu.getBoundingClientRect();
    menu.style.left = Math.max(6, Math.min(origin.x, innerWidth - box.width - 6)) + "px";
    menu.style.top = Math.max(6, Math.min(origin.y, innerHeight - box.height - 6)) + "px";
  }
  async function compose() {
    composing = true;
    issue = "";
    await tick();
    position();
    commentBox?.focus({ preventScroll: true });
  }
  $effect(() => {
    const outside = ev => {
      if (menu?.matches(":popover-open") && !menu.contains(ev.target)) menu.hidePopover();
    };
    const escape = ev => {
      if (ev.key === "Escape" && menu?.matches(":popover-open")) {
        ev.preventDefault();
        ev.stopPropagation();
        menu.hidePopover();
      }
    };
    window.addEventListener("pointerdown", outside, true);
    window.addEventListener("keydown", escape, true);
    return () => {
      window.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("keydown", escape, true);
    };
  });
  function save(ev) {
    ev.preventDefault();
    if (!title.trim()) return;
    menu.hidePopover();
    if (!actions.collapse(title.trim())) {
      issue = "The selected passage was removed.";
      menu.showPopover();
    }
  }
  async function request(prompt, send = actions.request) {
    if (busy) return;
    busy = true;
    const target = actions;
    try {
      const message = await send(prompt);
      if (actions !== target) return;
      if (message) issue = message;
      else menu.hidePopover();
    } catch (error) {
      if (actions === target) issue = error?.message || "Could not send the request.";
    } finally {
      if (actions === target) busy = false;
    }
  }
</script>

<div bind:this={menu} popover="manual" role="dialog" aria-label="Selection actions" class="fold-menu">
  {#if composing}
    <form onsubmit={(ev) => { ev.preventDefault(); if (comment.trim()) request(comment.trim(), actions.comment); }}>
      <label>Comment<textarea bind:this={commentBox} bind:value={comment} rows="3" required></textarea></label>
      <button type="submit" disabled={busy || !comment.trim()}>Post comment</button>
    </form>
  {:else}
  {#if actions?.collapse}<form onsubmit={save}>
    <label>Summary<input bind:this={input} bind:value={title} maxlength="240" autocomplete="off" required /></label>
    <button type="submit" disabled={busy || !title.trim()}>Collapse selection</button>
  </form>{/if}
  <div class="agent-actions" aria-busy={busy}>
    {#if actions?.comment}<button type="button" bind:this={commentAction} disabled={busy} onclick={compose}>Add comment</button>{/if}
    {#if actions?.request}<button type="button" bind:this={firstAction} disabled={busy} onclick={() => request("AI summary: Summarize the selected passage concisely. Reply here with the summary.")}>AI summary</button>
    <button type="button" disabled={busy} onclick={() => request("Reorganize selection: Rewrite the selected passage in a clearer order. Preserve its meaning and details. Reply here with the reorganized draft.")}>Reorganize selection</button>{/if}
  </div>
  {/if}
  {#if issue}<p role="status">{issue}</p>{/if}
</div>

<style>
  .fold-menu { position:fixed; inset:auto; margin:0; padding:12px; box-sizing:border-box; width:min(20rem, calc(100vw - 12px)); color:var(--ink); background:var(--panel); border:var(--border) solid var(--line); border-radius:var(--radius); box-shadow:0 4px 14px var(--shadow); font:13px/1.4 var(--font-text); }
  .agent-actions { display:grid; gap:2px; }
  form + .agent-actions { margin-top:10px; padding-top:6px; border-top:var(--border) solid var(--line); }
  .agent-actions button { width:100%; margin:0; padding:7px 5px; text-align:left; background:transparent; border-color:transparent; }
  .agent-actions button:hover { background:var(--sel); }
  label { display:grid; gap:4px; color:var(--muted); }
  textarea { resize: vertical; max-height: 45vh; }
  input, textarea { min-width:0; padding:6px; font:inherit; color:var(--ink); background:var(--bg); border:var(--border) solid var(--line); border-radius:var(--radius); }
  button { display:block; margin-top:10px; padding:5px 9px; color:var(--ink); background:var(--sel); border:var(--border) solid var(--line); border-radius:var(--radius); cursor:pointer; font:inherit; }
  button:focus-visible,input:focus-visible,textarea:focus-visible { outline:2px solid var(--focus); outline-offset:1px; }
  p { margin:6px 0; color:var(--err-fg); }
</style>

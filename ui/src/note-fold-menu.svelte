<script module>
  export const uses = [];
</script>

<script>
  import { tick } from "svelte";
  let menu, input, apply;
  let title = $state(""), issue = $state("");

  export async function open(text, x, y, submit) {
    const line = text.split(/\r?\n/).find(s => s.trim())?.trim().replace(/^#{1,6}\s+/, "") || text.trim();
    const sentence = line.match(/^.*?[.!?](?:\s|$)/u)?.[0].trim() || line;
    title = Array.from(sentence).length > 90 ? Array.from(sentence).slice(0, 89).join("").trimEnd() + "…" : sentence;
    issue = "";
    apply = submit;
    menu.showPopover();
    const box = menu.getBoundingClientRect();
    menu.style.left = Math.max(6, Math.min(x, innerWidth - box.width - 6)) + "px";
    menu.style.top = Math.max(6, Math.min(y, innerHeight - box.height - 6)) + "px";
    await tick();
    input.focus({preventScroll:true});
    input.select();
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
    if (!apply(title.trim())) {
      issue = "The selected passage was removed.";
      menu.showPopover();
    }
  }
</script>

<div bind:this={menu} popover="manual" role="dialog" aria-label="Collapse selected passage" class="fold-menu">
  <form onsubmit={save}>
    <label>Summary<input bind:this={input} bind:value={title} maxlength="240" autocomplete="off" required /></label>
    {#if issue}<p role="status">{issue}</p>{/if}
    <button type="submit" disabled={!title.trim()}>Collapse selection</button>
  </form>
</div>

<style>
  .fold-menu { position:fixed; inset:auto; margin:0; padding:12px; box-sizing:border-box; width:min(20rem, calc(100vw - 12px)); color:var(--ink); background:var(--panel); border:var(--border) solid var(--line); border-radius:var(--radius); box-shadow:0 4px 14px var(--shadow); font:13px/1.4 var(--font-text); }
  label { display:grid; gap:4px; color:var(--muted); }
  input { min-width:0; padding:6px; font:inherit; color:var(--ink); background:var(--bg); border:var(--border) solid var(--line); border-radius:var(--radius); }
  button { display:block; margin-top:10px; padding:5px 9px; color:var(--ink); background:var(--sel); border:var(--border) solid var(--line); border-radius:var(--radius); cursor:pointer; font:inherit; }
  button:focus-visible,input:focus-visible { outline:2px solid var(--focus); outline-offset:1px; }
  p { margin:6px 0; color:var(--err-fg); }
</style>

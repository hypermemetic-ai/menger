<!-- A task list written in markdown, drawn as tasks: how many are done, and each `- [ ]` / `- [x]` line a box
     that is ticked in place. A sibling of spec-outline, which places it for the part of a spec that holds its
     tasks; it calls nothing. `text` is the markdown; `onchange(next)` is told the whole markdown with one line
     changed (a box ticked or cleared, a task added at the end), and with none given the boxes only show.
     A task's leading number (`1.`) is drawn as its number; an indented task sits under the one before it; any
     other line is drawn as markdown where it stands. Fenced code holds no task.
     Marks: `[data-surface=spec-tasks]` (`data-done`, `data-total`), `[data-task=<line>]` (`[aria-checked]`),
     `[data-form=add]`. -->
<script module>
  export const uses = [];

  import { tasks, toggled } from "./body-blocks.svelte";
  export { tasks, toggled };

  /** `text` with a task added after its last one (at its end when it holds none), numbered when they are. */
  export function added(text, label) {
    const lines = String(text ?? "").replace(/\s+$/, "").split("\n");
    const { rows } = tasks(text);
    const last = rows.filter((r) => r.i != null).pop();
    const num = last?.num ? `${Number(last.num) + 1}. ` : "";
    const line = `- [ ] ${num}${String(label).trim()}`;
    if (last) lines.splice(last.i + 1, 0, line); else lines.push(...(lines.at(-1)?.trim() ? ["", line] : [line]));
    return lines.join("\n");
  }
</script>

<script>
  import TaskRow from "./body-blocks.svelte";
  import { markdown } from "plexus-ui/host";

  let { text = "", onchange = null } = $props();
  const read = $derived(tasks(text));
  let fresh = $state("");
  function add(ev) {
    ev.preventDefault();
    if (!fresh.trim() || !onchange) return;
    onchange(added(text, fresh));
    fresh = "";
  }
</script>

<section class="tasks" data-surface="spec-tasks" data-done={read.done} data-total={read.total}>
  {#if read.total}
  <p class="tasks-count"><b>{read.done}/{read.total}</b> done
    <span class="tasks-bar" aria-hidden="true"><span style:width={`${(100 * read.done) / read.total}%`}></span></span></p>
  {/if}
  {#each read.rows as r, k (k)}
    {#if r.md != null}
      <div class="tasks-md">{@html markdown(r.md)}</div>
    {:else}
      <TaskRow row={r} ontoggle={onchange ? () => onchange(toggled(text, r.i)) : null}/>
    {/if}
  {/each}
  {#if onchange}
  <form class="tasks-add" data-form="add" onsubmit={add}>
    <input name="task" autocomplete="off" placeholder="add a task" bind:value={fresh}/>
    <button type="submit" data-idle={fresh.trim() === "" ? "true" : "false"}>add</button>
  </form>
  {/if}
</section>

<style>
  .tasks { display: grid; gap: 4px; min-width: 0; font-family: var(--font-text); color: var(--ink); }
  .tasks p { margin: 0; }
  .tasks-count { display: flex; align-items: center; gap: 8px; color: var(--muted); margin-bottom: 4px; }
  .tasks-count b { color: var(--ink); font-weight: var(--weight-strong); font-variant-numeric: tabular-nums; }
  .tasks-bar { display: inline-block; width: 120px; height: 4px; background: var(--line); border-radius: var(--radius-pill); overflow: hidden; }
  .tasks-bar span { display: block; height: 100%; background: var(--live); }
  .tasks-md :global(p) { margin: 0; }
  .tasks-md { color: var(--muted); }
  .tasks-add { display: flex; gap: 6px; margin-top: 6px; }
  .tasks-add input { flex: 1; min-width: 0; font: inherit; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-sm); padding: 3px 8px; }
  .tasks-add input:focus, .tasks-add input:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .tasks-add button { font: inherit; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-sm); padding: 3px 10px; cursor: pointer; }
  .tasks-add button:hover, .tasks-add button:global([data-sheet~=hover]) { background: var(--hover); }
  .tasks-add button[data-idle=true] { color: var(--muted); }
</style>

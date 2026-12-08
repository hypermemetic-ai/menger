<!-- A passage's steps that need more than a click (owner, 2026-12-06: "merge the two right click menus
     into one"): the actions themselves are a group of the app's one right-click menu (ticket-menu),
     answered by editor-body's claim; choosing one opens here only what it needs — the summary's field
     (`collapse`), the comment's (`comment`), a request's progress and refusal (`send`) — or the canvas. -->
<script module>
  export const uses = ["media.put"];
  /** What the agent is asked (editor-body's items name them). */
  export const SUMMARY = "AI summary: Summarize the selected passage concisely. Reply here with the summary.";
  export const REORGANIZE = "Reorganize selection: Rewrite the selected passage in a clearer order. Preserve its meaning and details. Reply here with the reorganized draft.";
</script>

<script>
  import { bus } from "plexus-ui/host";
  import Files, {commentUploads, appendFile, fileEvents} from "./comment-files.svelte";
  const b=bus();
  const uploads=commentUploads(params=>b.call("media.put",params));
  function files(chosen) {
    const target=actions;
    if (target?.owner) uploads.add(target,chosen,target.owner,link=>{if(actions===target) comment=appendFile(comment,link);});
  }
  import { getContext, tick } from "svelte";
  import { UndoManager } from "yjs";

  // Drawing operations share the note's existing Y.Doc. Each completed stroke
  // or label is a single item; simultaneous additions from readers merge.
  const noteCanvas = getContext("menger:note-canvas");
  const drawing = $derived(noteCanvas?.drawing);
  const saveState = $derived(noteCanvas?.saveState);
  let canvasDialog, board, viewport, labelInput;
  let canvasOpen = $state(false), tool = $state("Marker");
  let items = $state.raw([]), ink = $state(""), labelAt = $state(null), label = $state("");
  let pointer = null, pan = null;
  const drawingOrigin = {};
  let history = null, canUndo = $state(false), canRedo = $state(false);

  $effect(() => {
    if (!drawing) return;
    const manager = new UndoManager(drawing, { trackedOrigins: new Set([drawingOrigin]), captureTimeout: 0 });
    history = manager;
    const changed = () => { canUndo = manager.canUndo(); canRedo = manager.canRedo(); };
    changed();
    manager.on("stack-item-added", changed);
    manager.on("stack-item-popped", changed);
    return () => { manager.destroy(); history = null; };
  });
  $effect(() => {
    if (!drawing || !canvasOpen) return;
    const contents = drawing;
    const refresh = () => { items = contents.toArray(); };
    refresh();
    contents.observe(refresh);
    return () => contents.unobserve(refresh);
  });

  /** Whether this note has a canvas to open. */
  export function hasCanvas() { return !!drawing; }

  export async function openCanvas() {
    if (!drawing || canvasOpen) return;
    menu?.hidePopover();
    canvasOpen = true;
    await tick();
    canvasDialog.showModal();
  }
  function addItem(item) {
    drawing.doc.transact(() => drawing.push([{ id: crypto.randomUUID(), ...item }]), drawingOrigin);
  }
  function finishLabel() {
    if (labelAt && label.trim()) addItem({ kind: "text", x: labelAt.x, y: labelAt.y, text: label.trim() });
    labelAt = null;
    label = "";
  }
  async function placeLabel(x, y) {
    finishLabel();
    labelAt = { x, y };
    await tick();
    labelInput?.focus();
  }
  function point(e) {
    const rect = board.getBoundingClientRect();
    return { x: Math.round(e.clientX - rect.left), y: Math.round(e.clientY - rect.top) };
  }
  function startDrawing(e) {
    if (!e.isPrimary || e.button !== 0 || pointer !== null) return;
    const { x, y } = point(e);
    if (tool === "Text") { e.preventDefault(); placeLabel(x, y); return; }
    pointer = e.pointerId;
    board.setPointerCapture(pointer);
    if (tool === "Pan") {
      pan = { x: e.clientX, y: e.clientY, left: viewport.scrollLeft, top: viewport.scrollTop };
      return;
    }
    ink = `M${x} ${y}l0.01 0`;
  }
  function moveDrawing(e) {
    if (e.pointerId !== pointer) return;
    if (pan) {
      viewport.scrollTo(pan.left + pan.x - e.clientX, pan.top + pan.y - e.clientY);
    } else {
      const samples = e.getCoalescedEvents?.() || [];
      for (const sample of samples.length ? samples : [e]) {
        const { x, y } = point(sample);
        ink += `L${x} ${y}`;
      }
    }
  }
  function finishDrawing(e) {
    if (e && e.pointerId !== pointer) return;
    if (ink) addItem({ kind: "stroke", path: ink });
    pointer = null;
    pan = null;
    ink = "";
  }
  function closeCanvas() {
    finishDrawing();
    finishLabel();
    canvasOpen = false;
  }

  let menu, input, firstAction, commentAction, commentBox;
  let composing = $state(false), comment = $state("");
  let origin;
  let actions = $state(null), busy = $state(false);
  let title = $state(""), issue = $state("");
  let mode = $state(null); // collapse | comment | send: the one step shown; null: all (no caller now)

  export async function open(text, x, y, submit, step = null, prompt = null) {
    mode = step;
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
    if (step === "comment") return compose();
    if (step === "send") return request(prompt);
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
    <form use:fileEvents={files} onsubmit={(ev) => { ev.preventDefault(); if (comment.trim() && !uploads.sending.has(actions)) request(comment.trim(), actions.comment); }}>
      <label>Comment<textarea bind:this={commentBox} bind:value={comment} rows="3" required></textarea></label>
      <Files choose={files}/>
      {#if uploads.sending.has(actions)}<small role="status">Sending {uploads.sending.get(actions)}…</small>{/if}
      {#if uploads.errors.has(actions)}<small role="alert">{uploads.errors.get(actions)}</small>{/if}
      <button type="submit" disabled={busy || uploads.sending.has(actions) || !comment.trim()}>Post comment</button>
    </form>
  {:else}
  {#if actions?.collapse}<form onsubmit={save}>
    <label>Summary<input bind:this={input} bind:value={title} maxlength="240" autocomplete="off" required /></label>
    <button type="submit" disabled={busy || !title.trim()}>Collapse selection</button>
  </form>{/if}
  {#if mode === "send"}<p role="status" data-sending>{busy ? "Asking…" : ""}</p>{/if}
  {#if !mode}<div class="agent-actions" aria-busy={busy}>
    {#if drawing}<button type="button" disabled={busy} onclick={openCanvas}>Open canvas</button>{/if}
    {#if actions?.comment}<button type="button" bind:this={commentAction} disabled={busy} onclick={compose}>Add comment</button>{/if}
    {#if actions?.request}<button type="button" bind:this={firstAction} disabled={busy} onclick={() => request(SUMMARY)}>AI summary</button>
    <button type="button" disabled={busy} onclick={() => request(REORGANIZE)}>Reorganize selection</button>{/if}
  </div>{/if}
  {/if}
  {#if issue}<p role="status">{issue}</p>{/if}
</div>


{#if canvasOpen}
  <dialog class="drawing" data-drawing-canvas aria-label="Drawing canvas" bind:this={canvasDialog} onclose={closeCanvas}>
    <header class="drawing-bar">
      <h2>Drawing canvas</h2>
      <div class="tools" role="group" aria-label="Drawing tools">
        {#each ["Marker", "Text", "Pan"] as mode}
          <button type="button" aria-pressed={tool === mode} onclick={() => (tool = mode)}>{mode}</button>
        {/each}
      </div>
      <div class="tools">
        <button type="button" data-draw-history="undo" disabled={!canUndo} onclick={() => history?.undo()}>Undo</button>
        <button type="button" data-draw-history="redo" disabled={!canRedo} onclick={() => history?.redo()}>Redo</button>
      </div>
      <button class="close-canvas" type="button" onclick={() => canvasDialog.close()}>Close</button>
    </header>
    {#if saveState?.kind === "saving" || saveState?.kind === "refused"}<div class="draw-status" role="status">{saveState.text}</div>{/if}
    <div class="viewport" bind:this={viewport}>
      <div class="paper">
        <svg bind:this={board} class="board" data-tool={tool} role="application" aria-label="Drawing surface" tabindex="0"
          onpointerdown={startDrawing} onpointermove={moveDrawing} onpointerup={finishDrawing}
          onpointercancel={finishDrawing} onlostpointercapture={finishDrawing}
          onkeydown={(e) => { if (tool === "Text" && e.key === "Enter") { e.preventDefault(); placeLabel(viewport.scrollLeft + 32, viewport.scrollTop + 32); } }}>
          {#each items as item (item.id)}
            {#if item.kind === "stroke"}<path d={item.path}/>
            {:else if item.kind === "text"}<text x={item.x} y={item.y} dominant-baseline="hanging">{item.text}</text>{/if}
          {/each}
          {#if ink}<path d={ink}/>{/if}
        </svg>
        {#if labelAt}
          <input class="canvas-label" aria-label="Canvas text" placeholder="Type a label" bind:this={labelInput} bind:value={label}
            style:left={labelAt.x + "px"} style:top={labelAt.y + "px"} onblur={finishLabel}
            onkeydown={(e) => {
              if (e.isComposing) return;
              if (e.key === "Enter") { e.preventDefault(); finishLabel(); board.focus({preventScroll:true}); }
              if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); labelAt = null; label = ""; board.focus({preventScroll:true}); }
            }}/>
        {/if}
      </div>
    </div>
  </dialog>
{/if}

<style>

  .drawing { position:fixed; inset:0; margin:auto; width:calc(100vw - 20px); height:calc(100dvh - 20px); max-width:none; max-height:none; padding:0; box-sizing:border-box; background:var(--panel); color:var(--ink); border:var(--border) solid var(--line); border-radius:var(--radius); }
  .drawing[open] { display:flex; flex-direction:column; }
  .drawing::backdrop { background:var(--shadow); }
  .drawing-bar { display:flex; align-items:center; flex-wrap:wrap; gap:8px 16px; padding:10px 14px; border-bottom:var(--border) solid var(--line); }
  .drawing-bar h2 { margin:0; font-size:1.1rem; }
  .tools { display:flex; gap:4px; }
  .drawing-bar button { margin:0; padding:6px 10px; background:var(--panel); }
  .drawing-bar button[aria-pressed=true], .drawing-bar button:global([data-sheet~=checked]) { background:var(--ink); color:var(--panel); }
  .drawing-bar button:disabled, .drawing-bar button:global([data-sheet~=disabled]) { opacity:.5; cursor:default; }
  .close-canvas { margin-inline-start:auto !important; }
  .draw-status {
    position:absolute; inset-inline-end:12px; inset-block-end:12px; z-index:1;
    max-width:calc(100% - 24px); box-sizing:border-box; overflow-wrap:anywhere;
    pointer-events:none; padding:4px 10px; border-radius:var(--radius); background:var(--panel); color:var(--muted);
  }
  .viewport { flex:1; min-height:0; overflow:auto; overscroll-behavior:contain; }
  .paper { position:relative; width:max(100%, 1600px); height:max(100%, 1100px); background:var(--panel); }
  .board { position:absolute; inset:0; width:100%; height:100%; touch-action:none; user-select:none; cursor:crosshair; }
  .board[data-tool=Text] { cursor:text; }
  .board[data-tool=Pan] { cursor:grab; }
  .board[data-tool=Pan]:active { cursor:grabbing; }
  .board path { fill:none; stroke:currentColor; stroke-width:16; stroke-linecap:round; stroke-linejoin:round; pointer-events:none; }
  .board text { fill:currentColor; font:28px var(--sans); pointer-events:none; }
  .canvas-label { position:absolute; width:16em; max-width:80vw; font:28px var(--sans); }

  .fold-menu { position:fixed; inset:auto; margin:0; padding:12px; box-sizing:border-box; width:min(20rem, calc(100vw - 12px)); color:var(--ink); background:var(--panel); border:var(--border) solid var(--line); border-radius:var(--radius); box-shadow:0 4px 14px var(--shadow); font:13px/1.4 var(--font-text); }
  .agent-actions { display:grid; gap:2px; }
  form + .agent-actions { margin-top:10px; padding-top:6px; border-top:var(--border) solid var(--line); }
  .agent-actions button { width:100%; margin:0; padding:7px 5px; text-align:left; background:transparent; border-color:transparent; }
  .agent-actions button:hover, .agent-actions button:global([data-sheet~=hover]) { background:var(--sel); }
  label { display:grid; gap:4px; color:var(--muted); }
  .fold-menu { max-height:calc(100dvh - 12px); overflow:auto; overflow-wrap:anywhere; }
  form, form label { min-width:0; max-width:100%; }
  textarea { box-sizing:border-box; width:100%; max-width:100%; resize: vertical; max-height: 45vh; }
  input, textarea { min-width:0; padding:6px; font:inherit; color:var(--ink); background:var(--bg); border:var(--border) solid var(--line); border-radius:var(--radius); }
  button { display:block; margin-top:10px; padding:5px 9px; color:var(--ink); background:var(--sel); border:var(--border) solid var(--line); border-radius:var(--radius); cursor:pointer; font:inherit; }
  button:focus-visible,input:focus-visible,textarea:focus-visible,button:global([data-sheet~=focus]),input:global([data-sheet~=focus]),textarea:global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:1px; }
  p { margin:6px 0; color:var(--err-fg); }
</style>

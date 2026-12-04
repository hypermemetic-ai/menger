<!-- Local choices may be strings or { value, label } pairs. Pass onpick for
     a controlled selection (e.g. a grant confirmed by RPC), or bind:value. -->
<script module>
  export const uses = [];
</script>

<script>
  import { tick } from "svelte";
  let { label = "Choose an option", options = [], value = $bindable(""), placeholder = "Choose…", disabled = false, onpick = null, onopen = null, field = null } = $props();
  const listId = $props.id();
  let input = $state(null);
  let list = $state(null);
  let open = $state(false);
  let query = $state("");
  let index = $state(0);
  // A component mounted by a bound mark receives arrays serialized as JSON.
  const choices = $derived.by(() => {
    let rows = options;
    if (typeof rows === "string") {
      try { rows = JSON.parse(rows); } catch { return []; }
    }
    return Array.isArray(rows) ? rows.map(row => typeof row === "string" ? { value: row, label: row } : row) : [];
  });
  const selected = $derived(choices.find(option => option.value === value));
  const matches = $derived(choices.filter(option => option.label.toLowerCase().includes(query.trim().toLowerCase())));
  const active = $derived(Math.min(index, matches.length - 1));

  function show() {
    if (disabled || open) return;
    query = "";
    index = Math.max(0, choices.findIndex(option => option.value === value));
    open = true;
    onopen?.();
  }
  function close() {
    open = false;
    query = "";
  }
  function pick(option) {
    if (!option || disabled) return;
    close();
    if (onpick) onpick(option.value);
    else value = option.value;
  }
  function anchor(menu) {
    // A top-layer list stays usable inside scrolling panels and bottom toolbars.
    menu.showPopover?.();
    function place() {
      const box = input?.getBoundingClientRect();
      if (!box) return;
      const gap = 4;
      const below = window.innerHeight - box.bottom - gap;
      const above = box.top - gap;
      const upwards = below < Math.min(menu.scrollHeight, 256) && above > below;
      menu.style.minWidth = Math.min(box.width, innerWidth - 2 * gap) + "px";
      menu.style.maxHeight = Math.max(0, Math.min(256, upwards ? above : below) - gap) + "px";
      menu.style.left = Math.max(gap, Math.min(box.left, innerWidth - menu.offsetWidth - gap)) + "px";
      menu.style.top = (upwards ? box.top - menu.offsetHeight - gap : box.bottom + gap) + "px";
    }
    const resize = new ResizeObserver(place);
    resize.observe(menu);
    if (input) resize.observe(input);
    window.addEventListener("resize", place);
    document.addEventListener("scroll", place, true);
    place();
    return { destroy() {
      resize.disconnect();
      window.removeEventListener("resize", place);
      document.removeEventListener("scroll", place, true);
    } };
  }
  function keydown(event) {
    if (event.isComposing) return;
    const key = event.key;
    if (key === "Escape" && open) {
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (key === "Enter") {
      event.preventDefault();
      event.stopPropagation();
      if (open) pick(matches[active]);
      else show();
    } else if (key === "ArrowDown" || key === "ArrowUp") {
      event.preventDefault();
      event.stopPropagation();
      if (!open) show();
      else if (matches.length) index = (active + (key === "ArrowDown" ? 1 : -1) + matches.length) % matches.length;
    } else if (key === "Tab") close();
  }
  $effect(() => {
    if (disabled) close();
  });
  $effect(() => {
    const at = active;
    if (open && at >= 0) tick().then(() => list?.children[at]?.scrollIntoView({ block: "nearest" }));
  });
</script>

<div class="picker" data-surface="search-select">
  <input data-field={field} data-selected={value} bind:this={input} role="combobox" aria-label={label} aria-expanded={open} aria-autocomplete="list"
    aria-controls={open ? listId : undefined} aria-activedescendant={open && active >= 0 ? listId + "-" + active : undefined}
    autocomplete="off" spellcheck="false" {disabled} placeholder={open ? "Search…" : placeholder}
    value={open ? query : selected?.label ?? ""} onfocus={() => input?.select()} onclick={show} onblur={close}
    onkeydown={keydown} oninput={e => { const typed = e.currentTarget.value; show(); query = typed; index = 0; }}/>
  <span class="caret" aria-hidden="true">▾</span>
  {#if open}
    <div class="menu" popover="manual" use:anchor>
      <div id={listId} bind:this={list} role="listbox" aria-label={label + " options"}>
        {#each matches as option, i (option.value)}
          <button type="button" tabindex="-1" role="option" aria-selected={option.value === value}
            id={listId + "-" + i} class:active={i === active} data-value={option.value}
            onpointerdown={e => e.preventDefault()} onclick={() => pick(option)}>{option.label}</button>
        {/each}
      </div>
      {#if !matches.length}<div class="empty" role="status">No matches</div>{/if}
    </div>
  {/if}
</div>

<style>
  .picker { position: relative; min-width: 0; }
  input { box-sizing: border-box; width: 100%; min-width: 0; padding: 5px 24px 5px 8px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); text-overflow: ellipsis; }
  input:focus-visible, input:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  input:disabled, input:global([data-sheet~=disabled]), .empty, .caret { color: var(--muted); }
  .caret { position: absolute; right: 8px; top: 50%; transform: translateY(-50%); pointer-events: none; }
  .menu { position: fixed; z-index: 45; inset: auto; margin: 0; box-sizing: border-box; width: max-content; max-width: min(24rem, calc(100vw - 8px)); overflow: auto; padding: 3px; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); box-shadow: 0 4px 12px var(--shadow); }
  button, .empty { display: block; width: 100%; padding: 5px 8px; font: inherit; text-align: left; overflow-wrap: anywhere; white-space: normal; }
  button { border: 0; color: var(--ink); background: transparent; cursor: pointer; }
  button.active, button:hover, button:global([data-sheet~=hover]) { background: var(--sel); }
  button[aria-selected=true], button:global([data-sheet~=selected]) { font-weight: var(--weight-bold); }
</style>

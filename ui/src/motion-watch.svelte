<!-- motion-watch: what a reader's own act brings in or takes away moves, on every page, with no work in the component
     that draws it. A thing that appears within .6 s of a press or a key rises into place; a thing this brought in fades
     where it stood when it goes. Not for words being written, rows a list recycles, drawings, or what says `data-still`
     (with a reason, scripts/motion-lint.mjs). Nothing runs for a reader who asks for less motion. -->
<script module>
  export const uses = [];
  /** A keyed list entry opens its space before fading in. Reversing the transition fades it
   *  in place before closing the gap. Table cells clip their contents to --flow-content. */
  export function listFlow(node) {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return { duration: 0 };
    const style = getComputedStyle(node);
    const height = node.getBoundingClientRect().height;
    const px = property => parseFloat(style.getPropertyValue(property)) || 0;
    const top = px("padding-top"), bottom = px("padding-bottom");
    const before = px("margin-top"), after = px("margin-bottom");
    const tableRow = style.display === "table-row";
    const content = tableRow ? Math.max(0, ...Array.from(node.cells, cell => cell.firstElementChild?.getBoundingClientRect().height ?? 0)) : 0;
    const time = style.getPropertyValue("--m-small").trim() || "320ms";
    const duration = parseFloat(time) * (time.endsWith("ms") ? 1 : 1000);
    function css(t) {
      const phase = Math.min(1, t / 0.55);
      const space = phase * phase * (3 - 2 * phase);
      const opacity = Math.max(0, (t - 0.55) / 0.45);
      const paint = `opacity:${opacity};translate:0 ${4 * (1 - opacity)}px;`;
      if (tableRow) return paint + `--flow-content:${content * space}px;--flow-space:${space};--flow-overflow:clip;`;
      return paint + `box-sizing:border-box;overflow:clip;max-height:${height * space}px;padding-top:${top * space}px;padding-bottom:${bottom * space}px;margin-top:${before * space}px;margin-bottom:${after * space}px;`;
    }
    return { duration, css };
  }

  /** What opens over a page moves however it was opened: the engine takes its own keys before anyone else hears them. */
  const OVER = "[role=dialog], [role=menu], [role=listbox], [data-scrim], [data-engine-keys]";
  // Cmd-K animates the dialog itself. Its rows, counts and loading state update in place as the reader types.
  const SKIP = "[data-palette] [role=dialog] > *, .cm-editor, [contenteditable], .board-window, .board-space, canvas, svg, [data-still], [data-failure], [data-tile], .md, .ticket-view";
</script>

<script>
  // SURFACE-10: `sheet`, drawn on the sheet — what it does said in a line; nothing is watched there.
  let { sheet = null } = $props();
  $effect(() => {
    if (sheet) return;
    const still = matchMedia("(prefers-reduced-motion: reduce)");
    // Where each thing stood when it came: a resize (a phone turned, a window narrowed) moves it, so what is
    // kept from before one is forgotten, and its fading copy is never drawn where it no longer is.
    let at = new WeakMap();
    const moved = () => (at = new WeakMap());
    const css = getComputedStyle(document.documentElement), ms = (n, d) => parseFloat(css.getPropertyValue(n)) || d;
    let acted = -1e9;
    const act = (e) => { if (e.type === "keydown" && e.target.closest?.(".cm-editor, [contenteditable], textarea")) return; acted = performance.now(); };
    const fit = (n) => n.nodeType === 1 && !n.closest(SKIP) && !n.matches("script, style, link, iframe, option, source, [data-frame-motion]");
    function arrive(list) {
      const top = list.filter((n) => n.isConnected && !list.some((o) => o !== n && o.contains(n))).slice(0, 14);
      top.forEach((n, i) => {
        // A mark that only wraps (display: contents) has no box: its children are what appears.
        for (const e of getComputedStyle(n).display === "contents" ? n.children : [n]) {
          if (!fit(e)) continue;
          const r = e.getBoundingClientRect();
          if (r.width < 8 || r.height < 8 || r.bottom < 0 || r.top > innerHeight) continue;
          at.set(e, { r, over: getComputedStyle(e).position === "fixed" });
          if (e.getAnimations().length) continue;
          e.animate([{ opacity: 0, translate: r.height > innerHeight * .6 ? "0 0" : "0 6px" }, { opacity: 1, translate: "0 0" }], { duration: ms("--m-panel", 480), delay: Math.min(i, 8) * 40, easing: "cubic-bezier(.22,.7,.2,1)", fill: "backwards" });
        }
      });
    }
    function leave(n) {
      const { r, over } = at.get(n) ?? {};
      if (n.matches("[data-frame-motion]") || n.querySelector("[data-frame-motion]")) return;
      if (!r || (!over && r.height > innerHeight * .8) || n.isConnected || r.left < 0 || r.right > innerWidth) return;
      const g = n.cloneNode(true);
      for (const e of [g, ...g.querySelectorAll("*")]) for (const a of [...e.attributes]) if (a.name === "id" || a.name.startsWith("data-") || a.name.startsWith("aria-") || a.name === "role") e.removeAttribute(a.name);
      g.querySelectorAll("iframe, canvas, video, audio").forEach((e) => e.remove());
      g.setAttribute("aria-hidden", "true"); g.inert = true; g.dataset.still = "ghost"; // motion-ok: the fading copy itself
      Object.assign(g.style, { position: "fixed", left: r.left + "px", top: r.top + "px", width: r.width + "px", height: r.height + "px", margin: 0, inset: "auto", pointerEvents: "none", zIndex: 59 });
      g.style.left = r.left + "px"; g.style.top = r.top + "px";
      document.body.append(g);
      g.animate([{ opacity: 1 }, { opacity: 0, translate: "0 3px" }], { duration: 260, easing: "cubic-bezier(.4,0,.7,.6)" }).finished.finally(() => g.remove());
    }
    const o = new MutationObserver((list) => {
      if (still.matches || document.querySelector(":root[data-vt]")) return;
      const ours = performance.now() - acted <= 600;
      const added = [], gone = [];
      for (const m of list) {
        if (m.type === "attributes") { if (ours && m.target.open && fit(m.target)) added.push(...[...m.target.children].slice(1)); continue; }
        if (!m.target.isConnected || m.target.closest?.(SKIP)) continue;
        for (const n of m.addedNodes) if (fit(n) && (ours || n.matches(OVER))) added.push(n);
        for (const n of m.removedNodes) if (n.nodeType === 1 && at.has(n)) gone.push(n);
      }
      if (added.length) arrive(added);
      gone.forEach(leave);
    });
    o.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["open"] });
    addEventListener("pointerdown", act, true); addEventListener("keydown", act, true); addEventListener("resize", moved);
    return () => { o.disconnect(); removeEventListener("pointerdown", act, true); removeEventListener("keydown", act, true); removeEventListener("resize", moved); };
  });
</script>

{#if sheet}<p class="motion-sample" data-still="the sheet's line">What a press brings in rises into place; what it takes away fades where it stood.</p>{/if}

<style>
  .motion-sample { margin: 0; padding: 8px 10px; color: var(--muted); font-size: 13px; }
</style>

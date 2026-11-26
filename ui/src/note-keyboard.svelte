<script module>
  export const uses = [];
</script>

<script>
  import { onMount } from "svelte";

  let spacer;
  onMount(() => {
    const owner = () => spacer.closest('[data-surface="editor-body"]');
    const viewport = window.visualViewport;
    if (!viewport) return;
    const touch = matchMedia("(pointer: coarse)");
    const measureKey = {};
    const listeners = new AbortController();
    const options = { signal: listeners.signal };
    let alive = true;
    let restingHeight = viewport.height;

    function reveal() {
      const root = owner();
      if (!root) return;
      const view = root.querySelector('[data-field="body"]')?.editorView;
      if (!view?.hasFocus || !touch.matches || viewport.scale !== 1) {
        if (!view?.hasFocus && viewport.scale === 1) restingHeight = viewport.height;
        spacer.style.height = "";
        return;
      }
      view.requestMeasure({
        key: measureKey,
        read(v) {
          if (!alive || !v.hasFocus || !v.state.selection.main.empty) return;
          const caret = v.coordsAtPos(v.state.selection.main.head);
          if (!caret) return;
          const end = viewport.offsetTop + viewport.height;
          if (end >= document.documentElement.clientHeight - 1 && restingHeight - viewport.height < 80) {
            return { inset:0, delta:0 };
          }
          let scroll = root.parentElement;
          while (scroll && !/^(auto|scroll)$/.test(getComputedStyle(scroll).overflowY)) scroll = scroll.parentElement;
          scroll ??= document.scrollingElement;
          if (!scroll) return;
          const page = scroll === document.scrollingElement;
          const box = page ? { top:0, bottom:document.documentElement.clientHeight } : scroll.getBoundingClientRect();
          const top = Math.max(box.top, viewport.offsetTop);
          const bottom = Math.min(box.bottom, end);
          if (bottom <= top) return;
          const margin = Math.min(18, Math.max(0, (bottom - top - (caret.bottom - caret.top)) / 2));
          const delta = caret.bottom > bottom - margin ? caret.bottom - bottom + margin
            : caret.top < top + margin ? caret.top - top - margin : 0;
          return { scroll, inset: Math.max(0, Math.ceil(box.bottom - end)), target: scroll.scrollTop + delta, delta };
        },
        write(result) {
          if (!alive || !result || !view.hasFocus) return;
          // At the last line the scroller may already be at its old maximum.
          // Give it room for the covered area before moving the caret.
          spacer.style.height = result.inset ? result.inset + "px" : "";
          if (Math.abs(result.delta) >= 1) result.scroll.scrollTop = result.target;
        }
      });
    }
    function editorEvent(event) {
      if (event.target.closest?.('[data-surface="editor-body"]') !== owner()) return;
      if (event.type === "focusout") spacer.style.height = "";
      else if (event.type !== "load" || event.target.tagName === "IMG") reveal();
    }
    for (const type of ["menger:note-caret", "focusin", "focusout", "load"]) {
      document.addEventListener(type, editorEvent, { ...options, capture:true });
    }
    viewport.addEventListener("resize", reveal, options);
    viewport.addEventListener("scroll", reveal, options);
    reveal();
    return () => { alive = false; listeners.abort(); };
  });
</script>
<div aria-hidden="true" bind:this={spacer}></div>

<script module>
  export const uses = [];
  // UI modules change URL on a push. A bookmark lives in this browser window
  // just long enough for the replacement of that particular editor to take it.
  const places = globalThis[Symbol.for("menger.editor-places")] ??= new Map();

  function address(host, kind, id) {
    const slots = [];
    for (let el = host; el; el = el.parentElement) {
      if (!el.hasAttribute("data-slot")) continue;
      const name = el.dataset.slot;
      let ordinal = 0;
      for (let sibling = el.previousElementSibling; sibling; sibling = sibling.previousElementSibling)
        if (sibling.dataset.slot === name) ordinal++;
      slots.push([el.dataset.layout, name, ordinal]);
    }
    return JSON.stringify([location.href, kind, id, slots]);
  }

  // Route navigation and user input cancel an outstanding handoff. Switching
  // to a second editor for the same note must never transfer keyboard focus.
  function untilInteraction(cancel, ms) {
    const events = ["pointerdown", "keydown", "wheel", "touchstart", "hashchange", "popstate"];
    for (const event of events) window.addEventListener(event, cancel, { capture: true, passive: true });
    const timeout = setTimeout(cancel, ms);
    return () => {
      clearTimeout(timeout);
      for (const event of events) window.removeEventListener(event, cancel, true);
    };
  }

  const edge = (sc) => sc === document.scrollingElement ? 0 : sc.getBoundingClientRect().top;

  export function editorPlace(v, kind, id, scrollerOf, select) {
    const key = address(v.dom, kind, id);
    const url = location.href;
    let saved, frame, recovering = false, finish = () => {};
    function capture() {
      frame = null;
      if (recovering || location.href !== url || !v.dom.isConnected || !v.dom.getClientRects().length) return;
      const sc = scrollerOf(v.dom), top = edge(sc);
      const { ranges, mainIndex, main } = v.state.selection;
      const point = v.coordsAtPos(main.head);
      saved = {
        top: sc.scrollTop, focused: v.hasFocus,
        offset: point && point.top >= top && point.top < top + sc.clientHeight ? point.top - top : null,
        ranges: ranges.map(r => [r.anchor, r.head]), mainIndex,
      };
    }
    function changed() {
      if (!frame && !recovering) frame = requestAnimationFrame(capture);
    }
    function scrolled(event) {
      if (event.target === document || event.target.contains?.(v.dom)) changed();
    }

    const previous = places.get(key);
    if (previous) {
      previous.release();
      const sc = scrollerOf(v.dom);
      const limit = n => Math.max(0, Math.min(n, v.state.doc.length));
      select(previous.ranges.map(([a,h]) => [limit(a),limit(h)]), previous.mainIndex);
      if (previous.focused && (document.activeElement === document.body || document.activeElement == null)) v.focus();
      sc.scrollTop = previous.top;
      // Presence, marks and body widgets can arrive after the text. Keep the
      // line at its prior viewport offset while that initial layout settles.
      recovering = true;
      const align = () => v.requestMeasure({
        key: previous,
        read() {
          const pane = scrollerOf(v.dom);
          const point = previous.offset != null ? v.coordsAtPos(v.state.selection.main.head) : null;
          return { pane, top: point ? pane.scrollTop + point.top - edge(pane) - previous.offset : previous.top };
        },
        write({pane,top}) { if (recovering && Math.abs(pane.scrollTop - top) > 0.5) pane.scrollTop = top; }
      });
      const sizes = new ResizeObserver(align);
      sizes.observe(v.contentDOM);
      let stopped = false;
      const stop = untilInteraction(() => finish(), 1500);
      finish = () => {
        if (stopped) return;
        stopped = true;
        sizes.disconnect(); stop();
        recovering = false;
        changed();
      };
      saved = previous;
      align();
    }
    document.addEventListener("scroll", scrolled, true);
    changed();
    return {
      changed,
      destroy() {
        finish();
        document.removeEventListener("scroll", scrolled, true);
        if (frame) cancelAnimationFrame(frame);
        if (!saved || location.href !== url) return;
        const place = { ...saved };
        const stop = untilInteraction(() => place.release(), 10000);
        place.release = () => { stop(); if (places.get(key) === place) places.delete(key); };
        places.get(key)?.release();
        places.set(key, place);
      }
    };
  }
</script>

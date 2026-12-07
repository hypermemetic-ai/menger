<!-- EDITOR-31: an image in a body opens large on a click (owner, 2026-11-15: "I would like to be able to
     click images on the documents and ticket surface (or any surface they render in) and have them zoom in
     as a modal"). One listener for the whole page: placed by app-top's bound mark beside keys-global, so it
     is on every page with the top bar, and several mounted at once (the sheet draws many tops) listen once —
     the first holds the listener, the next takes it when it goes.

     What zooms is `zoomable(img)`: an image drawn in a body — a ticket's page and its blocks
     (`[data-ticket-body]`, `.blk-in`: the editor's drawn blocks are ticket-view's), a margin comment
     (`.md`), the sheet's media tile, any surface that marks itself `data-zoomable` — and not one inside a link or a control (a link card follows its link,
     image-pick's radios pick). A click with ctrl, cmd, shift or alt held is the browser's. A page drawn in
     a sandboxed frame is the frame's own; the listener doesn't reach it.

     The modal is a native `<dialog>` opened with `showModal()`: on the top layer, the focus held inside,
     Escape closing it (bound on the bus with `only` while it is open, so the page's own Escape waits) and the focus going back where it was. The image is drawn at most at its natural size
     and fitted to the window; its alt text is the caption; "open" opens the original in a new tab. A click
     anywhere but the image or the bar closes it. `sheet` draws the modal open, as the sheet shows it, and
     listens to nothing.

     Zooming further (the owner, 2026-11-30: "make it so images can be zoomed in more by selecting a region on
     them, need decent ux for zooming out too"): a drag across the image draws a region, and letting go fills the
     window with that region, past the image's own size when it is small (its pixels then drawn square). Each
     zoom in (a region, a double click, `+` or the bar's "zoom in") keeps the view it left, so zooming out goes
     back the way it came: the bar's "zoom out", `-` and Escape step back one view (at the whole image Escape
     closes, as before), "whole image" and `0` go back to the start. Ctrl with the wheel (a trackpad's pinch) and
     two fingers on a touch screen zoom about the point under them; the wheel and the arrow keys move a zoomed
     image. The zoom is said beside the controls (`role=status`). -->
<script module>
  export const uses = [];

  const BODY = "[data-ticket-body], .blk-in, .md, [data-surface=media-draw], [data-zoomable]";
  const OWN = "a, button, label, [role=radio], [role=button], [role=option], [role=checkbox], [data-no-zoom]";

  /** Whether a click on `img` zooms it: drawn in a body, and not part of a link or a control. */
  export function zoomable(img) {
    if (!img || img.tagName !== "IMG" || !img.getAttribute("src")) return false;
    return !!img.closest(BODY) && !img.closest(OWN);
  }

  // The mounted zooms' openers, in the order they came: the first holds the page's listener.
  const mounted = [];
  let off = null;
  function listen(open) {
    const on = (ev) => {
      if (ev.button !== 0 || ev.defaultPrevented || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) return;
      const img = ev.target;
      if (!zoomable(img)) return;
      ev.preventDefault();
      open(img);
    };
    document.addEventListener("click", on);
    return () => document.removeEventListener("click", on);
  }
  function hold(open) {
    mounted.push(open);
    if (mounted.length === 1) off = listen(open);
    return () => {
      const i = mounted.indexOf(open);
      mounted.splice(i, 1);
      if (i !== 0) return;
      off?.();
      off = mounted.length ? listen(mounted[0]) : null;
    };
  }
</script>
<script>
  import { appControls } from "./app-frame.svelte";
  import Viewer from "./image-viewer.svelte";
  let { sheet = null } = $props();
  let picture = $state.raw(null);
  $effect(() => {
    if (sheet == null && appControls()) return hold(img => picture=img);
  });
</script>
<Viewer {sheet} {picture} onleave={()=>picture=null}/>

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
  import { tick } from "svelte";
  import { bus } from "plexus-ui/host";

  let { sheet = null } = $props();
  let dialog = $state(null);
  // The sheet's image: a drawing of a screenshot, made here (the page loads no image from another origin).
  const SAMPLE = { src: "data:image/svg+xml," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="640" height="400"><rect width="640" height="400" fill="#8aa"/><rect width="640" height="80" fill="#577"/></svg>'), alt: "a screenshot, opened large" };
  let shown = $state(sheet != null ? SAMPLE : null); // { src, alt }
  const onApp = !/^\/(studio|frame)(\/|$)/.test(location.pathname) && window.parent === window;

  let editing = $state(false);
  async function open(img) {
    editing = false;
    const note=img.closest('[data-surface="editor-body"][data-kind="note"]')?.dataset.ticket;
    const hash=new URL(img.currentSrc || img.src,location.href).pathname.match(/^\/media\/([a-f0-9]{64})$/)?.[1];
    reset(img.naturalWidth && img.naturalHeight ? { w: img.naturalWidth, h: img.naturalHeight } : null);
    shown = { note, hash, src: img.currentSrc || img.src, alt: (img.getAttribute("alt") ?? "").trim() };
    await tick();
    if (dialog && !dialog.open) dialog.showModal();
    if (stage) box = { w: stage.clientWidth, h: stage.clientHeight }; // the fit at once, not a frame later
    stage?.focus({ preventScroll: true }); // the image, not the first button: its keys are said in its label
  }
  function close() {
    if(dialog?.querySelector(".photo-editor[data-saving]"))return;
    if(dialog?.querySelector(".photo-editor[data-dirty]") && !window.confirm("Discard unsaved annotations?"))return;
    dialog?.close();
  }
  function closed() { shown = null; editing = false; reset(null); }
  // A click on the backdrop (the dialog itself, around its box) or on the frame around the image closes it;
  // the stage's own presses are its (`up`).
  function clicked(ev) { if (!editing && !ev.target.closest?.("img, .iz-bar, .iz-stage")) close(); }

  // ── The view: the image's point at the stage's middle (`cx`, `cy`, in the image's own pixels) and how many of
  // the screen's pixels one of the image's takes (`s`). `view` null is the whole image, fitted (never past its own
  // size); `past` the views each zoom in left, the way back out.
  const MAX = 40; // the closest: one of the image's pixels 40 of the screen's
  let nat = $state(null); // { w, h }: the image's own size, once it is known
  let box = $state({ w: 0, h: 0 }); // the stage's size
  let view = $state(null);
  let past = $state([]);
  let region = $state(null); // the region being drawn: { x, y, w, h } on the stage
  function reset(size) { nat = size; view = null; past = []; region = null; pointers.clear(); press = null; }
  const fit = () => (nat && box.w && box.h ? Math.min(box.w / nat.w, box.h / nat.h, 1) : 1);
  const whole = () => ({ cx: (nat?.w ?? 0) / 2, cy: (nat?.h ?? 0) / 2, s: fit() });
  const at = $derived(view ?? whole());
  const zoomed = $derived(!!view && at.s > fit() * 1.001);
  /** `v` held inside the image: never further out than the whole, never closer than MAX, and no more of the
   *  stage left empty than the image's size leaves. */
  function clamp(v) {
    const s = Math.min(Math.max(v.s, fit()), Math.max(MAX, fit()));
    const keep = (c, n, room) => (n * s <= room ? n / 2 : Math.min(Math.max(c, room / (2 * s)), n - room / (2 * s)));
    return { s, cx: keep(v.cx, nat.w, box.w), cy: keep(v.cy, nat.h, box.h) };
  }
  function go(v, { keep = true } = {}) {
    if (!nat) return;
    const next = clamp(v);
    if (next.s <= fit() * 1.001) { view = null; past = []; return; }
    if (view && Math.abs(next.s - view.s) < 1e-6 && Math.abs(next.cx - view.cx) < 1e-6 && Math.abs(next.cy - view.cy) < 1e-6) return; // as close as it goes
    if (keep) past = [...past, view];
    view = next;
  }
  /** The image's point under the stage's point (`x`, `y`). */
  const toImage = (x, y, v = at) => ({ x: v.cx + (x - box.w / 2) / v.s, y: v.cy + (y - box.h / 2) / v.s });
  /** Closer (`k` > 1) or further (`k` < 1), the image's point under the stage's (`x`, `y`) staying where it is. */
  function scaleAbout(k, x = box.w / 2, y = box.h / 2, keep = true) {
    const p = toImage(x, y), s = at.s * k;
    go({ s, cx: p.x - (x - box.w / 2) / s, cy: p.y - (y - box.h / 2) / s }, { keep });
  }
  function zoomIn() { scaleAbout(2); }
  /** One step back out: the view the last zoom in left, else half as close; at the whole image, nothing. */
  function zoomOut() {
    if (!zoomed) return false;
    if (past.length) { view = past[past.length - 1]; past = past.slice(0, -1); if (view) view = clamp(view); }
    else scaleAbout(0.5, box.w / 2, box.h / 2, false);
    return true;
  }
  function toWhole() { view = null; past = []; }
  function pan(dx, dy) { if (zoomed) view = clamp({ ...at, cx: at.cx + dx / at.s, cy: at.cy + dy / at.s }); }
  /** The drawn region (on the stage) filling the stage. */
  function zoomTo(r) {
    if (!nat) return;
    const a = toImage(r.x, r.y), z = toImage(r.x + r.w, r.y + r.h);
    const x0 = Math.max(0, a.x), y0 = Math.max(0, a.y), x1 = Math.min(nat.w, z.x), y1 = Math.min(nat.h, z.y);
    if (x1 - x0 < 1 || y1 - y0 < 1) return;
    go({ s: Math.min(box.w / (x1 - x0), box.h / (y1 - y0)), cx: (x0 + x1) / 2, cy: (y0 + y1) / 2 });
  }

  // ── Presses on the stage: one pointer draws a region (a press that hardly moves is a click: on the frame around
  // the image it closes the zoom); two (fingers) pinch about their middle and move with it.
  const pointers = new Map();
  let press = null; // { x, y, id, onImage } of the one pointer
  let pinch = null; // { d, mx, my } of the two
  let stage = $state(null);
  const local = (ev) => { const r = stage.getBoundingClientRect(); return { x: ev.clientX - r.left, y: ev.clientY - r.top }; };
  const between = () => { const [a, b] = [...pointers.values()]; return { d: Math.hypot(a.x - b.x, a.y - b.y) || 1, mx: (a.x + b.x) / 2, my: (a.y + b.y) / 2 }; };
  function down(ev) {
    if (editing || (ev.pointerType === "mouse" && ev.button !== 0)) return;
    const p = local(ev);
    pointers.set(ev.pointerId, p);
    stage.setPointerCapture?.(ev.pointerId);
    if (pointers.size === 2) { press = null; region = null; pinch = between(); return; }
    if (pointers.size > 2) return;
    press = { ...p, id: ev.pointerId, onImage: onPic(p.x, p.y) };
    ev.preventDefault(); // no drag of the picture, no selection
  }
  function move(ev) {
    if (!pointers.has(ev.pointerId)) return;
    const p = local(ev);
    pointers.set(ev.pointerId, p);
    if (pinch && pointers.size === 2) {
      const now = between();
      pan(pinch.mx - now.mx, pinch.my - now.my);
      scaleAbout(now.d / pinch.d, now.mx, now.my, !view);
      pinch = now;
      return;
    }
    if (!press || press.id !== ev.pointerId) return;
    const x = Math.min(Math.max(p.x, 0), box.w), y = Math.min(Math.max(p.y, 0), box.h);
    const r = { x: Math.min(press.x, x), y: Math.min(press.y, y), w: Math.abs(x - press.x), h: Math.abs(y - press.y) };
    if (region || r.w > 6 || r.h > 6) region = r;
  }
  function up(ev) {
    if (!pointers.has(ev.pointerId)) return;
    pointers.delete(ev.pointerId);
    if (pinch) { if (pointers.size < 2) pinch = null; press = null; return; }
    if (!press || press.id !== ev.pointerId) return;
    const was = press, r = region;
    press = null; region = null;
    if (ev.type === "pointercancel") return;
    if (r) { if (r.w > 6 && r.h > 6) zoomTo(r); return; }
    if (!was.onImage) close();
  }
  /** Whether the stage's point (`x`, `y`) is on the image. */
  const onPic = (x, y) => { const q = toImage(x, y); return !!nat && q.x >= 0 && q.y >= 0 && q.x <= nat.w && q.y <= nat.h; };
  function dbl(ev) {
    const p = local(ev);
    if (!editing && onPic(p.x, p.y)) scaleAbout(2, p.x, p.y);
  }
  // The wheel is the stage's (not passive, so the page behind does not scroll): with ctrl — a trackpad's pinch —
  // closer or further about the pointer, a quick turn further than a slow one; without, a zoomed image moves.
  $effect(() => {
    const el = stage;
    if (!el) return;
    const wheel = (ev) => {
      ev.preventDefault();
      const unit = ev.deltaMode === 1 ? 16 : ev.deltaMode === 2 ? box.h : 1;
      const p = local(ev);
      if (ev.ctrlKey) scaleAbout(Math.exp(-ev.deltaY * unit * 0.01), p.x, p.y, !view);
      else pan(ev.deltaX * unit, ev.deltaY * unit);
    };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => el.removeEventListener("wheel", wheel);
  });
  function loaded(ev) { const i = ev.currentTarget; if (i.naturalWidth && i.naturalHeight && (!nat || nat.w !== i.naturalWidth || nat.h !== i.naturalHeight)) reset({ w: i.naturalWidth, h: i.naturalHeight }); }
  const pct = $derived(Math.round(at.s * 100));

  $effect(() => {
    if (sheet != null || !onApp) return;
    return hold(open);
  });
  // Escape is the zoom's while it is open, and only the zoom's: the page's own Escape (a ticket's page goes
  // back to the board) waits until it is closed. A zoomed image steps back out first. The zoom's keys are bound
  // with it, and only while the image is shown (the annotation editor keeps its own).
  const b = bus();
  const escape = () => { if (editing || !zoomOut()) close(); };
  let offKeys = null, offZoom = null;
  $effect(() => {
    const isOpen = sheet == null && !!shown;
    if (isOpen && !offKeys) offKeys = b.keys({ escape: { to: escape, label: "zoom out a step, or close the image", in_inputs: true, only: true } });
    if (!isOpen && offKeys) { offKeys(); offKeys = null; }
  });
  $effect(() => {
    const keys = sheet == null && !!shown && !editing;
    const step = () => Math.max(40, Math.min(box.w, box.h) / 6);
    if (keys && !offZoom) offZoom = b.keys({
      "=": { to: () => zoomIn(), label: "zoom in", only: true },
      "+": { to: () => zoomIn(), label: "zoom in", only: true },
      "-": { to: () => zoomOut(), label: "zoom out a step", only: true },
      "0": { to: () => toWhole(), label: "the whole image", only: true },
      arrowleft: { to: () => pan(-step(), 0), label: "move the zoomed image", only: true },
      arrowright: { to: () => pan(step(), 0), label: "move the zoomed image", only: true },
      arrowup: { to: () => pan(0, -step()), label: "move the zoomed image", only: true },
      arrowdown: { to: () => pan(0, step()), label: "move the zoomed image", only: true },
    });
    if (!keys && offZoom) { offZoom(); offZoom = null; }
  });
</script>

{#if sheet != null}
  <div class="image-zoom iz-sheet" data-surface="image-zoom">
    <div class="iz-box" data-open>
      {#if shown}<figure class="iz-fig"><img class="iz-img" src={shown.src} alt={shown.alt} data-field="image"/>{#if shown.alt}<figcaption data-field="caption">{shown.alt}</figcaption>{/if}</figure>{/if}
      <div class="iz-bar"><span class="iz-hint">drag across the image to zoom in</span><button type="button" class="iz-btn" data-action="close">close <kbd>esc</kbd></button></div>
    </div>
  </div>
{:else}
  <dialog class="image-zoom" data-surface="image-zoom" data-open={shown ? "" : undefined} bind:this={dialog} oncancel={ev=>{ev.preventDefault();escape();}} onclose={closed} onclick={clicked} aria-label={shown?.alt || "image"}>
    {#if shown}
      <div class="iz-bar">
        {#if !editing}
          <div class="iz-zoom" role="group" aria-label="zoom">
            <span class="iz-level" role="status" data-field="zoom-level">{zoomed ? `${pct}%` : "drag across the image to zoom in"}</span>
            <button type="button" class="iz-btn" data-action="zoom-out" disabled={!zoomed} onclick={zoomOut} aria-keyshortcuts="- Escape" title="back to the view before (- or esc)">zoom out{#if zoomed}<kbd>esc</kbd>{/if}</button>
            <button type="button" class="iz-btn" data-action="zoom-in" disabled={!nat || at.s >= MAX} onclick={zoomIn} aria-keyshortcuts="+" title="twice as close (+)">zoom in</button>
            <button type="button" class="iz-btn" data-action="zoom-whole" disabled={!zoomed} onclick={toWhole} aria-keyshortcuts="0" title="the whole image (0)">whole image</button>
          </div>
        {/if}
        {#if shown.note && shown.hash && !editing}<button class="iz-btn" onclick={()=>editing=true}>Annotate</button>{/if}
        <a class="iz-btn" href={shown.src} target="_blank" rel="noopener noreferrer" data-action="open-original">open</a>
        <button type="button" class="iz-btn" data-action="close" onclick={close}>close{#if !zoomed || editing}<kbd>esc</kbd>{/if}</button>
      </div>
      {#if editing}
        <div class="photo-host" data-slot="photo-annotation" data-component="note-photo-editor" data-note={shown.note} data-hash={shown.hash} data-alt={shown.alt}></div>
      {:else}
      <figure class="iz-fig">
        <!-- The stage: its mixes of the tokens are set here, so the sheet paints with var(--iz-…) alone. -->
        <div class="iz-stage" data-field="stage" tabindex="0" role="img" aria-label={`${shown.alt || "the image"}: drag across it to zoom in; + and - zoom, the arrow keys move it, 0 shows it whole`} data-zoomed={zoomed ? "" : undefined} data-scale={at.s.toFixed(4)} bind:this={stage} bind:clientWidth={box.w} bind:clientHeight={box.h}
          style="--iz-veil: color-mix(in oklab, var(--bg) 55%, transparent); --iz-tint: color-mix(in oklab, var(--accent) 14%, transparent)"
          onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} ondblclick={dbl}>
          <img class="iz-img iz-pic" class:iz-px={at.s > 2} src={shown.src} alt={shown.alt} data-field="image" draggable="false" onload={loaded}
            style={nat ? `width:${nat.w}px;height:${nat.h}px;transform:translate(${box.w / 2 - at.cx * at.s}px,${box.h / 2 - at.cy * at.s}px) scale(${at.s})` : "visibility:hidden"}/>
          {#if region}<div class="iz-region" data-field="region" style={`left:${region.x}px;top:${region.y}px;width:${region.w}px;height:${region.h}px`}></div>{/if}
        </div>
        {#if shown.alt}<figcaption data-field="caption">{shown.alt}</figcaption>{/if}
      </figure>
      {/if}
    {/if}
  </dialog>
{/if}

<style>
  dialog.image-zoom { box-sizing: border-box; width: 100vw; height: 100vh; max-width: 100vw; max-height: 100vh; margin: 0; padding: 0; border: 0; background: transparent; color: var(--ink); overflow: hidden; }
  .photo-host { width:100%; flex:1; min-height:0; }
  .photo-host :global(note-photo-editor) { display:block; height:100%; }
  dialog.image-zoom:has(.photo-host) { height:100dvh; max-height:100dvh; background:var(--bg); }
  dialog.image-zoom[open] { display: flex; flex-direction: column; }
  dialog.image-zoom::backdrop { background: var(--bg); opacity: 0.94; }
  .iz-bar { display: flex; flex-wrap: wrap; justify-content: flex-end; align-items: center; gap: 8px; padding: 10px 14px; }
  .iz-zoom { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-right: auto; }
  .iz-level { min-width: 4ch; padding: 0 4px; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .iz-btn { display: inline-flex; gap: 6px; align-items: center; padding: 3px 10px; font-size: 12px; color: var(--ink); text-decoration: none; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; transition: border-color var(--motion-fast) var(--ease); }
  .iz-btn:hover:not(:disabled), .iz-btn:global([data-sheet~=hover]) { border-color: var(--muted); }
  .iz-btn:disabled { color: var(--disabled); cursor: default; }
  .iz-btn:focus-visible, .iz-btn:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .iz-btn kbd { font: 10px/15px var(--font-text); color: var(--muted); }
  .iz-fig { flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; margin: 0; padding: 0 24px 24px; }
  .iz-img { display: block; max-width: 100%; max-height: calc(100vh - 110px); width: auto; height: auto; object-fit: contain; background: var(--card); border-radius: var(--radius); box-shadow: 0 10px 40px var(--shadow); cursor: zoom-out; }
  /* The stage: the image placed by its view (a transform from its own pixels), a drag drawing the region to zoom to. */
  .iz-stage { position: relative; flex: 1; min-height: 0; align-self: stretch; overflow: hidden; touch-action: none; user-select: none; cursor: crosshair; }
  .iz-stage:focus-visible { outline: 2px solid var(--focus); outline-offset: -2px; }
  .iz-stage .iz-pic { position: absolute; left: 0; top: 0; max-width: none; max-height: none; transform-origin: 0 0; border-radius: 0; box-shadow: none; cursor: crosshair; }
  .iz-stage .iz-pic.iz-px { image-rendering: pixelated; }
  .iz-region { position: absolute; box-sizing: border-box; border: 1px solid var(--accent); background: var(--iz-tint); box-shadow: 0 0 0 100vmax var(--iz-veil); pointer-events: none; }
  .iz-fig figcaption { max-width: 70ch; padding: 2px 10px; font-size: 13px; color: var(--ink); text-align: center; background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .iz-sheet .iz-box { position: relative; display: flex; flex-direction: column-reverse; padding: 12px; background: var(--bg); }
  .iz-sheet .iz-fig { padding: 0; }
  .iz-sheet .iz-img { max-height: 320px; }
  .iz-hint { align-self: center; font-size: 11px; color: var(--muted); }
  @media (max-width: 640px) {
    .iz-fig { padding: 0 8px 8px; }
    .iz-bar { padding: 8px; gap: 6px; }
    .iz-level { flex-basis: 100%; }
  }
  @media (pointer: coarse) {
    .iz-btn { min-height: 36px; padding: 0 12px; }
  }
</style>

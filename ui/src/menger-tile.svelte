<!-- menger-tile: the loading mark. Menger's square, flat, in the theme's ink: eight squares round an empty middle, filled
     one after another, at the left where the page's title will stand. It covers its offset parent.
     `ready`: false while that part loads (a mark's "true" / "false"); or `until`, sticky bus topics, ready once each is
     said and none said `{ ready: false }`. Nothing is drawn for 200 ms, so a warm load never sees it. Ready, it is gone
     in .32 s: a page is never held for its loader. After 3 s it says it is still loading; at 15 s it goes all the same and
     stays away until that part has been ready once. Done, it says so: `ondone()`, `tile.done`, `[data-state=done]`.
     Reduced motion: the square stands still. -->
<script module>
  export const uses = [];
  const LONGEST = 15000;
  /** The eight squares, clockwise from the top left: column, row. */
  const RING = [[0, 0], [1, 0], [2, 0], [2, 1], [2, 2], [1, 2], [0, 2], [0, 1]];
</script>

<script>
  import { onDestroy, untrack } from "svelte";
  import { bus } from "plexus-ui/host";

  let { size = "page", ready = null, until = null, ondone = null } = $props();
  const b = bus();
  const topics = untrack(() => (typeof until === "string" ? until.split(/[\s,]+/).filter(Boolean) : []));
  let heard = $state({});
  for (const t of topics) b.on(t, (d) => (heard = { ...heard, [t]: d ?? {} }), { last: true });
  const isReady = $derived(ready === true || ready === "true" || (ready == null && topics.length > 0 && topics.every((t) => heard[t] && heard[t].ready !== false)));
  const fixed = $derived(size !== "page" && Number(size) > 0 ? Math.round(Number(size)) : null);
  // idle → shown → leaving → done; done is idle again when the part it covers waits again
  let phase = $state("idle"), slow = $state(false);
  let wait = 0, timers = [], lifted = false;
  const later = (f, ms) => timers.push(setTimeout(f, ms));
  function clear() { clearTimeout(wait); wait = 0; for (const t of timers) clearTimeout(t); timers = []; }
  $effect(() => { const r = isReady; untrack(() => step(r)); });
  function step(r) {
    if (r) lifted = false;
    if (phase === "idle") {
      if (r) finish();
      else if (!wait && !lifted) wait = setTimeout(show, 200);
    } else if (phase === "shown") { if (r) leave(); }
    else if (phase === "done" && !r && !lifted) { phase = "idle"; wait = setTimeout(show, 200); }
  }
  function show() {
    wait = 0;
    if (isReady || phase !== "idle") return;
    phase = "shown"; slow = false;
    later(() => (slow = true), 3000);
    later(() => { if (phase === "shown" && !isReady) { lifted = true; leave(); } }, LONGEST);
  }
  function leave() { phase = "leaving"; later(finish, 320); }
  function finish() {
    clear();
    phase = "done";
    ondone?.();
    b.emit("tile.done", {});
    if (!isReady) step(false);
  }
  onDestroy(clear);
</script>

<div class="mt" data-tile data-state={phase} data-size={fixed ?? "page"} aria-hidden="true" style:width={fixed ? `${fixed}px` : null} style:height={fixed ? `${fixed}px` : null}>
  {#if phase === "shown" || phase === "leaving"}
    <div class="cover" class:leaving={phase === "leaving"}>
      <div class="mark" style:width={fixed ? `${fixed}px` : null}>
        {#each RING as [c, r], i (i)}<i style:grid-area={`${r + 1} / ${c + 1}`} style:animation-delay={`${i * 0.18}s`}></i>{/each}
      </div>
      {#if !fixed}<p class="word">{slow ? "Still loading" : "Loading"}</p>{/if}
    </div>
  {/if}
</div>

<style>
  .mt { height: 100%; }
  .cover { position: absolute; inset: 0; box-sizing: border-box; padding: clamp(28px, 6vh, 64px) clamp(20px, 4.5vw, 64px); background: var(--bg); animation: tile-in var(--m-small) linear; }
  .mt[data-size]:not([data-size=page]) .cover { position: static; padding: 0; background: none; }
  .cover.leaving { opacity: 0; transition: opacity var(--m-small) var(--e-leave); }
  .mark { display: grid; grid-template: repeat(3, 1fr) / repeat(3, 1fr); gap: 8%; width: clamp(56px, 7vw, 92px); aspect-ratio: 1; }
  /* motion-ok: a wait, the one thing that may loop */
  .mark i { background: var(--ink); animation: tile-fill 2.16s var(--e-move) infinite both; }
  .word { margin: 18px 0 0; font-family: var(--font-text); font-size: 15px; color: var(--muted); }
  @keyframes tile-in { from { opacity: 0; } }
  @keyframes tile-fill { 0%, 100% { opacity: .12; transform: scale(.86); } 22%, 55% { opacity: 1; transform: none; } }
  @media (prefers-reduced-motion: reduce) { .mark i { animation: none; } .cover { animation: none; } }
</style>

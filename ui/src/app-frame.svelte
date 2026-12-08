<script module>
  export const uses = [];
  /** Global app controls also belong to a live page inside our own app.
   * Reading an opaque or foreign parent's location throws. */
  export function appControls() {
    if (/^\/(studio|frame)(\/|$)/.test(location.pathname)) return false;
    if (window.parent === window) return true;
    try {
      const parent = window.parent.location;
      return parent.origin === location.origin && (parent.pathname === "/app/" || parent.pathname === "/");
    } catch { return false; }
  }

  /** A press inside a note slot focuses its iframe. Its click belongs to the
   * child document. Wait for focus to settle before notifying the opener. */
  export function onFrameFocus(callback) {
    let pending;
    function blur() {
      cancelAnimationFrame(pending);
      pending = requestAnimationFrame(() => {
        if (document.hasFocus() && document.activeElement instanceof HTMLIFrameElement) callback();
      });
    }
    window.addEventListener("blur", blur);
    return () => { window.removeEventListener("blur", blur); cancelAnimationFrame(pending); };
  }

  export const framePages = {
    "#/": "page-editor",
    "#/board": "board-frame",
    "#/f/:filter": "board-frame",
    "#/ticket/:id": "page-ticket",
    "#/ticket/:h1/:id": "page-named",
    "#/ticket/:h1/:h2/:id": "page-named",
    "#/ticket/:h1/:h2/:h3/:id": "page-named",
    "#/t/:uid": "page-t",
    "#/t/:uid/:tail": "page-t",
    "#/t/:uid/:tail/edit": "page-editor",
    "#/rhx/": "board-frame",
    "#/rhx/f/:filter": "board-frame",
    "#/rhx/ticket/:id": "page-ticket",
    "#/sv/": "board-frame",
    "#/sv/f/:filter": "board-frame",
    "#/sv/ticket/:id": "page-ticket",
    "#/sv/ticket/:h1/:id": "page-named",
    "#/sv/ticket/:h1/:h2/:id": "page-named",
    "#/sv/t/:uid": "page-t",
    "#/sv/t/:uid/:tail": "page-t",
    "#/new": "page-new",
    "#/new/:parent": "page-new",
    "#/queue": "page-queue",
    "#/threads": "page-threads",
    "#/ready": "page-ready",
    "#/ready/:filter": "page-ready",
    "#/gantt": "page-gantt",
    "#/gantt/:filter": "page-gantt",
    "#/waves": "page-waves",
    "#/waves/in/:epics": "page-waves",
    "#/waves/:id": "page-waves",
    "#/waves/to/:to": "page-waves",
    "#/search": "page-search",
    "#/search/:q": "page-search",
    "#/search/:q/f/:filter": "page-search",
    "#/search/:q/include/:include": "page-search",
    "#/search/:q/include/:include/f/:filter": "page-search",
    "#/edit/:id": "page-editor",
    "#/note/:note": "page-editor",
    "#/doc/:doc": "page-editor",
    "#/permissions": "page-orgs",
    "#/orgs": "page-orgs",
    "#/users": "page-users",
    "#/releases": "page-releases",
    "#/filters": "page-filters",
    "#/filters/:filter": "page-filters",
    "#/sheet": "page-sheet",
    "#/sheet/:id": "page-sheet",
    "#/usage": "page-usage",
    "#/views": "page-views",
    "#/views/:view": "page-views",
    "#/audit": "page-audit",
    "#/audit/:member": "page-audit",
    "#/usage/:principal": "page-usage",
    "#/quota": "page-quota",
    "#/media": "page-media",
    "#/components": "page-components",
    "#/studio": "page-studio",
    "#/studio/:screen": "page-studio",
    "#/studio/c/:name": "page-studio",
    "#/studio/page/:route": "page-studio",
    "#/studio/new/:base": "page-studio"
  };

  function segments(path) {
    return path.replace(/^#*\/*/, "").split("?", 1)[0].split("/").filter(Boolean);
  }

  function decode(value) {
    // The router decodes valid byte escapes even beside a stray percent sign.
    try { return decodeURIComponent(value.replace(/%(?![a-f\d]{2})/gi, "%25")); }
    catch { return value; }
  }

  // Route patterns are ASCII. Sorting first gives the engine's byte-order tie break.
  const patterns = Object.keys(framePages).sort().map(pattern => {
    const parts = segments(pattern);
    return { parts, page: framePages[pattern], count: parts.filter(s => s.startsWith(":")).length };
  }).sort((a, b) => a.count - b.count);

  export function resolvePage(hash) {
    const path = segments(hash);
    for (const { parts, page } of patterns) {
      if (parts.length !== path.length || !parts.every((s, i) => s.startsWith(":") || s === path[i])) continue;
      const attrs = {};
      parts.forEach((s, i) => {
        if (s.startsWith(":")) attrs["data-" + s.slice(1).toLowerCase()] = decode(path[i]);
      });
      return { page, attrs };
    }
    return null;
  }
</script>

<script>
  import { onMount } from "svelte";
  // ACCESS-77: the band across a tab opened as a member — in that tab alone (its boot's note).
  import ViewAsBanner from "plexus-ui:view-as-banner";
  // ACCESS-77: the notice to a person viewed — in every tab but a view-as one (acknowledging writes).
  import ViewNotice from "plexus-ui:view-notice";
  const viewing = (() => { try { return !!sessionStorage.getItem("menger.view-as"); } catch { return false; } })();
  // SURFACE-10: `route`, a hash drawn instead of the address's and kept whatever the address does
  // (the sheet places the frame so; at #/sheet the address's page would be the sheet itself).
  let { route = null } = $props();
  const address = () => route ?? location.hash;
  let drawn = $state(resolvePage(address()));
  let topHeight = $state(0);
  let arriving = $state(false);
  let failed = $state(false);
  let contentReady = $state(false);

  // The page host may itself be an empty layout while its bound children
  // are fetched. Keep the loading status through that second walk as well.
  function watchContent(mark) {
    const observer = new MutationObserver(inspect);
    function inspect() {
      if (!mark.firstElementChild) return;
      const visible = mark.innerText.trim() || [...mark.querySelectorAll("canvas, svg, img, iframe, [data-loading]")].some(el => el.getBoundingClientRect().height > 0);
      if (visible) {
        contentReady = true;
        observer.disconnect();
      }
    }
    observer.observe(mark, { subtree: true, childList: true, characterData: true });
    inspect();
    return { destroy: () => observer.disconnect() };
  }
  const labels = { "board-frame": "board", "page-t": "ticket", "page-named": "ticket" };
  const here = $derived(labels[drawn?.page] ?? drawn?.page.slice(5));
  const routedFilter = $derived(drawn?.attrs["data-filter"]);
  const filter = $derived(here === "board" && !/^\s*·\s*order code\s*$/i.test(routedFilter) ? routedFilter : null);

  function settled() {
    arriving = false;
    if (document.documentElement.dataset.vt === "page") delete document.documentElement.dataset.vt;
  }

  onMount(() => {
    const motion = matchMedia("(prefers-reduced-motion: reduce)");
    let generation = 0, timer;
    function follow(event) {
      const request = ++generation;
      clearTimeout(timer);
      const next = resolvePage(address());
      if (!next) return;
      if (next.page === drawn?.page) { drawn = next; return; }
      const version = document.querySelector('meta[name="menger-ui-version"]').content;
      const hash = location.hash;
      function show(error = false) {
        if (generation !== request || location.hash !== hash) return;
        clearTimeout(timer);
        failed = error;
        if (error) settled();
        if (drawn?.page === next.page) return;
        // A change a link began is drawn by the browser (app-top's view transition): the frame adds nothing to it.
        const led = /^(on|back)$/.test(document.documentElement.dataset.vt ?? "");
        contentReady = false;
        arriving = !error && !motion.matches && !led;
        if (arriving) document.documentElement.dataset.vt = "page";
        else if (!led) settled();
        drawn = next;
      }
      // Import the same URL as the engine. After the deadline the new mark
      // owns the load and displays its status until the engine fills it.
      // Allow two 60 Hz frames for the engine walk and paint within the 400 ms budget.
      const deadline = (event?.timeStamp ?? performance.now()) + 400;
      timer = setTimeout(show, Math.max(0, deadline - performance.now() - 34));
      import("/app/" + version + "/components/" + next.page + ".js").then(() => show(), () => show(true));
    }
    const preference = () => { if (motion.matches) settled(); };
    motion.addEventListener("change", preference);
    if (route == null) addEventListener("hashchange", follow);
    follow();
    return () => {
      generation++;
      clearTimeout(timer);
      if (route == null) removeEventListener("hashchange", follow);
      motion.removeEventListener("change", preference);
      settled();
    };
  });
</script>

{#if viewing}<ViewAsBanner/>{:else}<ViewNotice/>{/if}
<div class="frame-top" data-slot="top" data-here={here} data-filter={filter} bind:clientHeight={topHeight}></div>
{#if drawn}
  {#key drawn.page}
    <div class="frame-page" class:arriving class:ready={contentReady || topHeight > 0} style:--page-height={"calc(100dvh - var(--foot, 0px) - " + topHeight + "px)"}>
      <div class="page-mark" use:watchContent data-slot="page" data-component={drawn.page} {...drawn.attrs}
        onanimationend={(e) => { if (e.target.parentNode === e.currentTarget) settled(); }}></div>
      {#if !contentReady && !(drawn.page === "page-editor" && topHeight > 0)}
        <p class="frame-status" role={failed ? "alert" : "status"}>{failed ? "Could not load this page." : "Loading page…"}</p>
      {/if}
    </div>
  {/key}
{/if}

<style>
  @media (max-width: 720px) { .frame-page { --page-fade: var(--m-small); } }
  .frame-top { display: flow-root; }
  .frame-top > :global(*) { display: block; }
  .page-mark > :global(*) { display: block; }
  .frame-page { position: relative; }
  .frame-status { position: absolute; inset: 0 auto auto 0; margin: 0; padding: 1rem; color: var(--muted); }
  @media (prefers-reduced-motion: no-preference) {
    .arriving.ready .page-mark > :global(*) { animation: page-in var(--page-fade, var(--m-panel)) var(--e-enter); }
    @keyframes page-in { from { opacity: .65; } to { opacity: 1; } }
  }
</style>

<!-- APP-120: one frame keeps the app’s top mounted while its page changes. APP-132 lets only the
     routed page declare the sidebar, so a preview on the component sheet cannot replace its contents. -->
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

  const labels = { "board-frame": "board", "page-t": "ticket", "page-named": "ticket" };
  function pageName(page) { return labels[page] ?? page?.slice(5); }

  /** A Svelte action for this page's sidebar declaration. A bound child can declare for its page,
   * as editor-screen does once it knows whether its note has a canvas. */
  export function pageSidebar(bus) {
    return (node, declaration) => {
      const owner = crypto.randomUUID();
      let active = true;
      function update(spec) {
        const publish = () => {
          const mark = node.closest("body > app-frame > .frame-page > [data-slot=page]");
          if (active && pageName(mark?.dataset.component) === spec.here)
            bus.emit("side.page", { ...spec, owner }, { sticky: true });
        };
        // The engine mounts a slot into a detached element, then inserts it in the same turn.
        if (node.isConnected) publish();
        else queueMicrotask(publish);
      }
      update(declaration);
      return { update, destroy() {
        active = false;
        if (bus.last("side.page")?.owner === owner) bus.emit("side.page", null, { sticky: true });
      } };
    };
  }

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
  let drawn = $state(resolvePage(location.hash));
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
  const here = $derived(pageName(drawn?.page));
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
      const next = resolvePage(location.hash);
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
    addEventListener("hashchange", follow);
    follow();
    return () => {
      generation++;
      clearTimeout(timer);
      removeEventListener("hashchange", follow);
      motion.removeEventListener("change", preference);
      settled();
    };
  });
</script>

<div class="frame-top" data-slot="top" data-frametop="true" data-here={here} data-filter={filter} bind:clientHeight={topHeight}></div>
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

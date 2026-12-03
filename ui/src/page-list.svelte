<!-- APP-119: the app's pages, in one place — moved here from app-top (STUDIO-30) so that the top bar's
     "pages" menu and the palette's `>` (jump-palette-sv) list the same pages from one subscription. The
     pages are the live version's manifest routes (its hash the newest move of `ui.history`, kept by
     `ui.watch`; this page's own version before any move) with `ui.routes.list`'s rows over them (kept by
     `route_changed`, so a route set at run time appears with no reload), merged as the engine's router
     merges them: a row whose component the live version lacks is passed over, a row gone leaves the
     manifest's. What a component imports from here:

       import { livePages, pagesOf, everyPage } from "./page-list.svelte";
       const routes = livePages(live);      // in the component's own script: { routes } — `live` is its host's

     and lists `ui.history`, `ui.routes.list` and `ui.watch` in its own `uses` (the bus holds the calls
     to the component that makes them).

     `pagesOf(routes)` — the top bar's: every page that takes no argument, aliases out (`#/alone/…`, `#/rhx/…`,
     `#/sv/…`, and a pattern whose component a listed one already shows, kept on that one as `aka`),
     the board's pages first, then the rest by name. `everyPage(routes)` — the palette's: those, each
     taking an argument where a pattern ending in one `:param` extends it (`#/gantt/:filter` beside
     `#/gantt`), and the pages that exist only with one (`#/blockers/:id`), named by their literal
     segments (`waves to`); a pattern with more than one param stays out. Each `{ name, href, to,
     needs, component, aka }`: `href` the address with no argument (null when it needs one), `to` the
     address an argument is appended to (null when it takes none), `needs` the param in words.
     As a component it is the list itself, every page a link (the sheet draws it). -->
<script module>
  import { framePages } from "./app-frame.svelte";
  export const uses = ["ui.history", "ui.routes.list", "ui.watch"];

  const BOARD_PAGES = ["board", "queue", "ready", "waves", "filters", "search", "new", "bulk"];
  const ALIAS = /^#\/(alone|rhx|sv)(\/|$)/;
  /** What the palette says besides the routes' own names: a command whose name differs from its page's. */
  const NAMED = { "waves under": "#/waves/:id", "new under": "#/new/:parent" };
  /** A param in words, where its name alone does not say it. */
  const WORDS = { q: "words", to: "an id" };

  export const pageName = (pattern) => pattern.replace(/^#\//, "").replace(/\/$/, "") || "home";
  const rank = (n) => (BOARD_PAGES.includes(n) ? BOARD_PAGES.indexOf(n) : BOARD_PAGES.length);
  const byRank = (a, b) => rank(a.name) - rank(b.name) || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);
  const listedPage = (pattern, component) => component === "app-frame" ? framePages[pattern] : component;
  const routed = (routes) => Object.entries(routes ?? {})
    .filter(([p, c]) => typeof c === "string" && p.startsWith("#/") && !ALIAS.test(p))
    .map(([p, c]) => [p, listedPage(p, c)]);

  /** What a page taking `param` needs, in words: `id` → "an id", `ids` → "ids", `filter` → "a filter". */
  export const needsOf = (param) => WORDS[param] ?? (param.endsWith("s") ? param : (/^[aeiou]/.test(param) ? "an " : "a ") + param);

  /** STUDIO-30: the pages a person can open with no argument, from the merged routes `{ pattern: component }`. */
  export function pagesOf(routes) {
    const all = routed(routes)
      .filter(([p]) => !p.split("/").some((s) => s.startsWith(":")))
      .map(([href, component]) => ({ name: pageName(href), href, component, aka: [] }))
      .sort(byRank);
    const shown = new Map();
    return all.filter((e) => {
      const first = shown.get(e.component);
      if (first) { first.aka.push({ name: e.name, href: e.href }); return false; }
      shown.set(e.component, e);
      return true;
    });
  }

  /** APP-119: every page, with an argument where one is taken — the palette's `>`. */
  export function everyPage(routes) {
    const pages = pagesOf(routes).map((p) => ({ ...p, to: null, needs: "" }));
    const at = new Map();
    for (const p of pages) for (const e of [p, ...p.aka]) at.set(e.href, p);
    const taking = (pattern, component, name) => {
      const segs = pattern.split("/");
      const params = segs.filter((s) => s.startsWith(":"));
      if (params.length !== 1 || !segs.at(-1).startsWith(":")) return;
      const stem = segs.slice(0, -1).join("/");
      const to = stem + "/";
      const needs = needsOf(segs.at(-1).slice(1));
      const same = name == null ? at.get(stem) : null;
      if (same && same.component === component) {
        if (!same.to) Object.assign(same, { to, needs });
        return;
      }
      const words = name ?? pageName(stem).replaceAll("/", " ");
      if (pages.some((p) => p.name === words)) return;
      pages.push({ name: words, href: null, to, needs, component, aka: [] });
    };
    for (const [pattern, component] of routed(routes)) taking(pattern, component, null);
    for (const [name, pattern] of Object.entries(NAMED)) if (typeof routes?.[pattern] === "string") taking(pattern, listedPage(pattern, routes[pattern]), name);
    return pages.sort(byRank);
  }

  /** The live routes, merged — call it in a component's own script, with that component's `live`. */
  export function livePages(live) {
    const steps = live({ snapshot: "ui.history", params: { limit: 1 }, changes: "ui.watch", key: "seq", on: { live: "upsert:." } });
    const rows = live({ snapshot: "ui.routes.list", params: {}, changes: "ui.watch", key: "pattern", on: { route_changed: "upsert:." } });
    const served = document.querySelector('meta[name="menger-ui-version"]')?.content ?? null;
    const version = $derived.by(() => {
      let at = null;
      for (const r of steps.rows) if (r.seq != null && r.version && (at == null || r.seq > at.seq)) at = r;
      return at?.version ?? served;
    });
    let manifest = $state(null);
    $effect(() => {
      const v = version;
      if (!v || !/^[0-9a-f]{64}$/.test(v)) return;
      let gone = false;
      fetch(`/app/${v}/manifest.json`).then((r) => (r.ok ? r.json() : null), () => null).then((m) => { if (!gone && m) manifest = m; }, () => {});
      return () => (gone = true);
    });
    const routes = $derived.by(() => {
      const out = { ...(manifest?.routes ?? {}) };
      const has = (c) => !manifest?.components || c in manifest.components;
      for (const r of rows.rows) {
        if (typeof r.pattern !== "string") continue;
        // A row whose component the live version lacks is passed over, as the router passes it;
        // a row gone (`component: null`) leaves the manifest's.
        if (typeof r.component === "string" && has(r.component)) out[r.pattern] = r.component;
      }
      return out;
    });
    return { get routes() { return routes; } };
  }
</script>

<script>
  import { live } from "plexus-ui/host";
  const list = livePages(live);
  const pages = $derived(everyPage(list.routes));
</script>

<ul class="page-list" data-surface="page-list">
  {#each pages as p (p.name)}
    <li><a class="pl-page" data-page={p.name} href={p.href ?? undefined}>{p.name}</a> <code class="pl-to">{p.href ?? `${p.to}‹${p.needs}›`}{p.href && p.to ? ` · ${p.to}‹${p.needs}›` : ""}</code></li>
  {:else}
    <li class="pl-none" data-empty>no pages yet</li>
  {/each}
</ul>

<style>
  .page-list { margin: 0; padding: 0; list-style: none; columns: 2; font-size: 13px; }
  .page-list li { padding: 1px 0; }
  .pl-page { color: var(--ink); text-decoration: none; border-radius: var(--radius-sm); }
  .pl-page:hover, .pl-page:global([data-sheet~=hover]) { color: var(--accent); }
  .pl-page:focus-visible, .pl-page:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .pl-to { font-size: 13px; color: var(--muted); }
  .pl-none { color: var(--muted); }
</style>

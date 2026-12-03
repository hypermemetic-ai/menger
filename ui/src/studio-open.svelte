<script module>
  export const uses = ["ui.slots.list", "auth.requires", "auth.whoami"];
  // Section fills have an element named for the component. Read the child that
  // actually drew, since a slot override can differ from the manifest default.
  export function mountedComponents(body, assignments) {
    const pins = new Map(assignments.map(r => [r.layout + "/" + r.slot, r]));
    const seen = new Set();
    const items = [];
    function add(name, version, props, framed = false) {
      const key = JSON.stringify([name, version, framed]);
      if (!name || seen.has(key)) return;
      seen.add(key);
      items.push({ name, version, props, framed });
    }
    for (const mark of body.querySelectorAll("[data-slot][data-layout]")) {
      if (mark.dataset.layout === "app-frame" && mark.dataset.slot === "page") continue;
      const child = mark.firstElementChild;
      if (!child || child.hasAttribute("data-failed")) continue;
      const name = child.localName;
      const binding = mark.dataset.component;
      if (binding && name !== binding) continue;
      const pin = pins.get(mark.dataset.layout + "/" + mark.dataset.slot);
      const version = binding ? mark.dataset.version : pin?.component === name ? pin.version : null;
      const props = Object.fromEntries([...mark.attributes]
        .filter(a => a.name.startsWith("data-") && !["data-slot", "data-layout", "data-component", "data-version", "data-failed", "data-css"].includes(a.name))
        .map(a => [a.name.slice(5), a.value]));
      add(name, version || "live", props);
    }
    for (const host of body.querySelectorAll('[data-tag-host][data-mode="framed"]')) {
      add(host.dataset.name, host.dataset.tagVersion, JSON.parse(host.dataset.tagProps || "{}"), true);
    }
    return items;
  }

  const key = "menger.studio.page";
  export function rememberSelection(route, items) {
    const selection = { route, items };
    window.__mengerStudioPage = selection;
    try { sessionStorage.setItem(key, JSON.stringify(selection)); } catch { /* The current tab still carries it. */ }
  }
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  import KeysGlobal from "plexus-ui:keys-global";
  let { standalone = false, sheet = null } = $props();
  const b = bus();
  const needs = live({ snapshot: "auth.requires", params: { method: "ui.author" }, key: "method", on: {} });
  const door = live({ snapshot: "auth.whoami", key: "principal", on: {} });
  const editor = $derived.by(() => {
    const roles = needs.rows.find((r) => r.method === "ui.author")?.roles ?? [];
    return (door.rows[0]?.memberships ?? []).some((m) => m.scope === "*" && roles.includes(m.role));
  });
  let marker = $state(null);
  let hash = $state(location.hash || "#/");
  const onApp = !/^\/(studio|frame)(\/|$)/.test(location.pathname) && window.parent === window;
  const studioRoute = $derived(marker?.closest("app-frame") ? "#/alone/" + hash.replace(/^#\/*/, "") : hash);
  const studio = $derived("#/studio/page/" + encodeURIComponent(studioRoute));
  $effect(() => {
    const moved = () => { hash = location.hash || "#/"; };
    addEventListener("hashchange", moved);
    return () => removeEventListener("hashchange", moved);
  });
  let opening = $state(false);
  let openError = $state("");
  async function openComponents() {
    if (sheet || marker?.closest("[data-sheet-scheme], .studio-live") || !editor || !onApp || opening || hash.startsWith("#/studio")) return;
    opening = true;
    openError = "";
    const from = location.hash || "#/";
    try {
      const assignments = await b.call("ui.slots.list", {});
      if (!assignments.ok) throw new Error(assignments.message);
      if ((location.hash || "#/") !== from) return;
      const selection = mountedComponents(document.body, assignments.events);
      rememberSelection(studioRoute, selection);
      b.navigate(studio);
    } catch (err) {
      openError = err.message || "Could not open the page components.";
    } finally {
      opening = false;
    }
  }
  b.on("page.edit", openComponents);

</script>

<span bind:this={marker} class="studio-command">
  {#if !sheet && editor && onApp && !hash.startsWith("#/studio")}
    <a class="top-edit" href={studio} data-action="page.edit" aria-keyshortcuts="Control+E" aria-label="Open page components in Studio" title={"Open all components on " + hash + " in Studio"} onclick={(event) => { event.preventDefault(); openComponents(); }}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M11.2 1.8l3 3L5.6 13.4 2 14l.6-3.6z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M9.6 3.4l3 3" stroke="currentColor" stroke-width="1.5"/></svg>Studio <kbd class="top-kbd">ctrl</kbd><kbd class="top-kbd">e</kbd>
      <span class="top-tip" role="tooltip">Open all components on this page in Studio</span>
    </a>
  {/if}
  {#if openError}<span role="alert">{openError}</span>{/if}
  {#if standalone && !sheet}<KeysGlobal/>{/if}
</span>

<style>
  .studio-command { display: contents; }
  .top-edit { position: relative; display: inline-flex; gap: 6px; align-items: center; padding: 3px 8px; font-size: 13px; color: var(--accent); text-decoration: none; background: var(--sel); border: var(--border) solid var(--accent); border-radius: var(--radius); cursor: pointer; transition: background-color var(--motion-fast) var(--ease); }
  .top-edit:hover, .top-edit:global([data-sheet~=hover]) { background: var(--card); }
  .top-edit svg { width: 13px; height: 13px; flex: none; }
  .top-edit .top-kbd { color: var(--accent); border-color: var(--accent); }
  .top-tip { position: absolute; right: 0; top: calc(100% + 6px); z-index: 30; display: none; padding: 5px 9px; font-size: 13px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); box-shadow: 0 6px 18px var(--shadow); white-space: nowrap; text-align: left; pointer-events: none; }
  .top-edit:focus-visible, .top-edit:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .top-edit:hover .top-tip, .top-edit:focus-visible .top-tip, .top-edit:global([data-sheet~=focus]) .top-tip, .top-edit:global([data-sheet~=hover]) .top-tip { display: block; }
  .top-kbd { font: 11px/17px var(--font-text); border: var(--border) solid var(--accent); border-radius: var(--radius-sm); padding: 0 3px; }
  @media (max-width: 720px) { .top-kbd { display: none; } }
</style>

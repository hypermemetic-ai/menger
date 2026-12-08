<!-- A placement pins an immutable bundle. Follow its declared local source imports
     within that version, including when an older fill is selected. -->
<script module>
  export const uses = [];
  export function placementHref(component, version) {
    return "#/components?" + new URLSearchParams({component, version});
  }
  export function sourcePath(name, profile) {
    const file = encodeURIComponent(name);
    if (profile === "svelte/1") return "src/" + file + ".svelte";
    if (profile === "rhx/1") return "src/" + file + ".rhx";
    return "components/" + file + ".js";
  }
  export async function placedSources(version, root, signal) {
    const base = "/app/" + encodeURIComponent(version) + "/";
    const read = async path => {
      const result = await fetch(base + path, {signal});
      if (!result.ok) throw Error("Could not read " + path + " (" + result.status + ").");
      return result;
    };
    const entries = (await (await read("manifest.json")).json()).components ?? {};
    if (!Object.hasOwn(entries, root)) throw Error("The placed component is missing from its version.");
    const seen = new Set(), rows = [];
    let next = [root];
    while (next.length) {
      const batch = [...new Set(next)].filter(name => !seen.has(name));
      batch.forEach(name => seen.add(name));
      const children = await Promise.all(batch.map(async name => {
        const profile = entries[name].profile, path = sourcePath(name, profile);
        rows.push({name, href:base + path, profile});
        if (profile !== "svelte/1") return [];
        const source = await (await read(path)).text();
        const imports = new Set();
        for (const script of source.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script\s*>/gi)) {
          for (const item of script[1].matchAll(/\b(?:from\s*|import\s*\(?\s*)["'](?:\.\/([\w-]+)\.svelte|plexus-ui:([\w-]+))["']/g)) {
            const sibling = item[1] || item[2];
            if (Object.hasOwn(entries, sibling)) imports.add(sibling);
          }
        }
        return [...imports];
      }));
      next = children.flat();
    }
    return rows;
  }
</script>
<script>
  let {version="", component="", expanded=false} = $props();
  let open = $state(initialOpen()), rows = $state([]), error = $state(""), retry = $state(0);
  function initialOpen() { return expanded; }
  $effect(() => {
    const root = component, pin = version;
    retry;
    if (!open || !pin || !root) return;
    const request = new AbortController();
    rows = []; error = "";
    placedSources(pin, root, request.signal).then(list => {
      if (!request.signal.aborted) rows = list;
    }).catch(e => { if (!request.signal.aborted) error = e.message; });
    return () => request.abort();
  });
</script>
<details bind:open data-component-inventory>
  <summary>Component sources</summary>
  {#if open}
    {#if error}<p role="alert">{error} <button onclick={()=>retry++}>Retry</button></p>
    {:else if !rows.length}<p role="status">Loading sources…</p>
    {:else}
      <p>Version <code>{version}</code></p>
      <ul>{#each rows as row (row.name)}<li><a href={row.href} target="_blank" rel="noopener">{row.name}</a> <small>{row.name === component ? "placed here" : "imported"}</small></li>{/each}</ul>
    {/if}
  {/if}
</details>
<style>
  details { min-width:0; } summary { cursor:pointer; font-weight:var(--weight-medium); }
  p { margin:6px 0; } code { overflow-wrap:anywhere; } ul { margin:4px 0; padding-inline-start:18px; }
  a { color:var(--accent); } small { color:var(--muted); }
</style>

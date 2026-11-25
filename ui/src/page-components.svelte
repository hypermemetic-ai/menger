<script module>
  export const uses = ["tickets.components", "ui.components", "ui.versions", "ui.history", "ui.watch"];

  function sourcePath(name, profile) {
    if (profile === "svelte/1") return "src/" + name + ".svelte";
    if (profile === "rhx/1") return "src/" + name + ".rhx";
    return "components/" + name + ".js";
  }
</script>

<script>
  import { bus, live } from "plexus-ui/host";
  let { sheet = null, id = "" } = $props();
  const b = bus();
  let query = $state("");
  let rows = $state([]);
  let pending = $state(true);
  let error = $state("");
  let retry = $state(0);
  const manifests = new Map();

  async function entriesFor(version) {
    if (!manifests.has(version)) {
      const res = await fetch("/app/" + version + "/manifest.json");
      if (!res.ok) throw new Error("Could not read component manifest (" + res.status + ").");
      manifests.set(version, (await res.json()).components ?? {});
    }
    return manifests.get(version);
  }

  let scoped = $state([]);
  let ambiguous = $state([]);
  let scopeError = $state("");
  let scopeReady = $state(false);
  $effect(() => {
    scoped = []; ambiguous = []; scopeError = ""; scopeReady = false;
    if (!id || sheet) return;
    let active = true;
    const stream = b.stream("tickets.components", { id, watch: true }, item => {
      if (!active || item.type === "progress") return;
      const e = item.content;
      scopeReady = e?.type === "components";
      scoped = (e?.components ?? []).map(r => ({ ...r, origin: "Ticket · " + r.origin, from: "ticket", path: r.scope }));
      ambiguous = e?.ambiguous ?? [];
      scopeError = e?.type === "components" ? "" : e?.message || "Ticket component lookup closed.";
    });
    return () => { active = false; stream.stop(); };
  });

  async function namedRows(name) {
    const line = await b.call("ui.history", { bundle: name, limit: 1 });
    if (!line.ok) throw new Error(line.message);
    const version = line.events.find(r => r.type === "move")?.version;
    if (!version) return [];
    return Object.entries(await entriesFor(version)).map(([component, entry]) => ({
      name: component, namedBundle: true, origin: "Bundle · " + name, version, profile: entry.profile ?? "rhx/1", suite: entry.suite
    }));
  }

  const moves = live({ snapshot: "ui.history", params: { limit: 1 }, changes: "ui.watch", key: "version",
    on: { live: "upsert:.", bundle_moved: "upsert:.", component: "upsert:." }, when: () => !sheet });
  $effect(() => {
    void moves.rows;
    if (moves.status === "pending") return;
    void retry;
    if (sheet) return;
    let generation = 0;
    async function read() {
      const request = ++generation;
      error = "";
      try {
        const [resolved, versions] = await Promise.all([b.call("ui.components", {}), b.call("ui.versions", {})]);
        if (!resolved.ok || !versions.ok) throw new Error(resolved.message || versions.message);
        const names = new Set(versions.events.filter(v => v.name).map(v => v.name));
        const bundles = await Promise.all([...names].map(namedRows));
        const liveVersion = versions.events.find(v => v.live)?.hash;
        const entries = liveVersion ? await entriesFor(liveVersion) : {};
        const items = resolved.events.filter(r => r.type === "component").map(r => ({
          ...r, suite: r.native ? entries[r.name]?.suite ?? "core" : null, origin: r.native ? "Menger · ui/src" : "Author · " + (r.by || r.author)
        }));
        if (request !== generation) return;
        rows = [...items, ...bundles.flat()].map(r => ({ ...r, path: r.from === "authored" ? r.author : sourcePath(r.name, r.profile) }))
          .sort((a, b) => a.origin.localeCompare(b.origin) || a.path.localeCompare(b.path) || a.name.localeCompare(b.name));
      } catch (e) {
        if (request === generation) error = e.message || "Could not load components.";
      } finally {
        if (request === generation) pending = false;
      }
    }
    read();
    return () => { generation++; };
  });
  const groups = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const byOrigin = new Map();
    const shadowed = new Set([...scoped.map(r => r.name), ...ambiguous]);
    const visible = id ? scopeReady ? [...scoped, ...rows.filter(r => !r.namedBundle && !shadowed.has(r.name))] : [] : rows;
    for (const row of visible) {
      if (![row.name, row.origin, row.path, row.suite, row.native ? "ui/" + row.path : "", row.profile].some(s => s?.toLowerCase().includes(q))) continue;
      if (!byOrigin.has(row.origin)) byOrigin.set(row.origin, []);
      byOrigin.get(row.origin).push(row);
    }
    return [...byOrigin];
  });
</script>

<section class="components-page">
  <div data-slot="top" data-here="components"></div>
  <main>
    <h1>Components</h1>
    <label for="component-search">Search by name or definition location</label>
    <input id="component-search" type="search" bind:value={query} placeholder="Component, file, bundle or author" />
    {#if id}<p>Usable in ticket {id}</p>{/if}
    {#if scopeError}<p role="alert">{scopeError}</p>{/if}
    {#if ambiguous.length}<p>Multiple tickets share these names here · {ambiguous.join(", ")}</p>{/if}
    {#if error}
      <p role="alert">{error} <button onclick={() => retry++}>Retry</button></p>
    {:else if pending}
      <p role="status">Loading components…</p>
    {/if}
    {#each groups as [origin, entries] (origin)}
      <section class="origin">
        <h2>{origin} <small>{entries.length}</small></h2>
        <ul>
          {#each entries as row (row.name)}
            <li>
              <div><strong>{row.name}</strong><span>{row.profile}</span>{#if row.suite}<span>{row.suite}</span>{/if}</div>
              {#if row.from === "authored" || row.from === "ticket"}
                <details><summary>{row.path}</summary><pre>{row.source}</pre></details>
              {:else}
                <a href={"/app/" + row.version + "/" + row.path}>{row.path}</a>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {:else}
      {#if !pending && !error}<p role="status">{query.trim() ? "No components match this search." : "No components are available."}</p>{/if}
    {/each}
  </main>
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  main { max-width: 56rem; margin: 0 auto; padding: 1.5rem clamp(1rem, 4vw, 3rem) 4rem; }
  h1, h2 { font-family: var(--font-display); }
  h1 { margin: 0 0 1rem; font-size: 1.65rem; }
  label { display: block; margin-bottom: .35rem; }
  input { width: 100%; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--card); padding: .65rem .85rem; }
  .origin { margin-top: 1.6rem; }
  h2 { display: flex; gap: .6rem; align-items: baseline; margin: 0; font-size: 1.1rem; }
  small, span { color: var(--muted); font-size: .8rem; font-weight: normal; }
  ul { padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: .5rem; padding: .5rem 0; border-top: var(--border) solid var(--line); overflow-wrap: anywhere; }
  span { margin-left: .6rem; }
  a, summary { color: var(--accent); cursor: pointer; }
  pre { white-space: pre-wrap; overflow-wrap: anywhere; }
  @media (max-width: 600px) { li { grid-template-columns: 1fr; gap: .15rem; } }
</style>

<script module>
  export const uses = ["ui.history", "ui.watch"];

  function selectionOf(route) {
    let page = window.__mengerStudioPage;
    if (!page) {
      try { page = JSON.parse(sessionStorage.getItem("menger.studio.page")); } catch { /* no saved page */ }
    }
    return page?.route === route ? JSON.stringify(page.items) : undefined;
  }
</script>

<script>
  import { onMount } from "svelte";
  import { live } from "plexus-ui/host";
  let { screen = "", name = null, route = null, base = null, sheet = null } = $props();
  let allowed = $state(null);
  let refusal = $state("");
  onMount(() => {
    if (sheet) return;
    // The studio route itself checks the browser session, including its cap.
    fetch("/studio/", { method: "HEAD", redirect: "error" }).then(r => {
      allowed = r.ok;
      if (!r.ok) refusal = r.status === 403 ? "Studio requires editor access." : "Studio is unavailable (" + r.status + ").";
    }).catch(() => { allowed = false; refusal = "Could not open Studio."; });
  });
  const line = live({ snapshot: "ui.history", params: { bundle: "studio", limit: 1 }, changes: "ui.watch", key: "seq",
    on: { bundle_moved: "upsert:." }, when: () => allowed && !sheet });
  const version = $derived(line.rows.filter(r => r.channel === "bundle:studio" || r.bundle === "studio")
    .reduce((last, r) => !last || r.seq > last.seq ? r : last, null)?.version);
  const screens = { gallery: "studio-gallery", pages: "studio-pages", layouts: "studio-pages", new: "studio-new" };
  const component = $derived(base ? "studio-new" : !screen ? "studio-canvas" : screens[screen]);
  const selection = $derived(route ? selectionOf(route) : undefined);
</script>

<section class="studio-page">
  {#if sheet || allowed === null}
    <p role="status">Loading Studio…</p>
  {:else if !allowed}
    <p>{refusal || "Studio requires editor access."}</p>
  {:else if !component}
    <p>Unknown Studio page. <a href="#/studio">Open the canvas</a></p>
  {:else if version}
    {#key component + version}
      <div class="workspace" data-slot="screen" data-component={component} data-version={version}
        data-name={name} data-route={route} data-base={base} data-selection={selection}></div>
    {/key}
  {:else if line.status === "pending"}
    <p role="status">Loading Studio…</p>
  {:else}
    <p>Studio is unavailable on this server. <a href="#/components">Browse components</a></p>
  {/if}
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  /* The Studio's screens are wider than a phone (its top row and its palette, canvas and inspector side by side,
     about 620 px). Held to the window, they scroll inside it: a phone's page never grows wider than its window,
     which put the bottom navigation off its edge and the comment box out of reach. */
  .studio-page { display: flex; flex-direction: column; min-width: 0; max-width: 100%; height: var(--page-height, calc(100dvh - var(--foot, 0px))); overflow: hidden; background: var(--bg); }
  .studio-page > p { margin: 2rem; }
  .workspace { flex: 1; min-height: 0; min-width: 0; overflow: auto; overscroll-behavior: contain; }
  .workspace :global(.app) { height: 100%; }
  .workspace > :global(*) { display: block; height: 100%; }
  .studio-page a { color: var(--accent); }
</style>

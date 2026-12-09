<script module>
  export const uses = [];
  export function website(value) {
    if (typeof value !== "string" || !value.trim()) return "";
    try {
      const raw = value.trim();
      const url = new URL(/^[a-z][a-z0-9+.-]*:/i.test(raw) ? raw : "https://" + raw);
      return url.protocol === "https:" && !url.username && !url.password ? url.href : "";
    } catch {
      return "";
    }
  }
</script>
<script>
  import {onMount} from "svelte";
  let {src = ""} = $props();
  let address = $state(""), opened = $state(""), revision = $state(0);
  let error = $state(""), available = $state(null);
  let input;
  $effect(() => { address = src; opened = ""; error = ""; });
  onMount(() => {
    const controller = new AbortController();
    fetch("/browser/embed/status", {signal:controller.signal, redirect:"error", cache:"no-store"})
      .then(response => { available = response.status === 204; })
      .catch(() => { if (!controller.signal.aborted) available = false; });
    return () => controller.abort();
  });
  function navigate(event) {
    event.preventDefault();
    const url = website(address);
    if (!url) { error = "Enter an HTTPS website address without credentials."; input?.focus(); return; }
    opened = url;
    address = url;
    error = "";
    revision++;
  }
  function close() { opened = ""; input?.focus(); }
</script>
<section aria-label="Iframe browser">
  <form onsubmit={navigate}>
    <input bind:this={input} bind:value={address} aria-label="Website address" placeholder="https://example.org" type="text" inputmode="url" autocapitalize="off" spellcheck="false" />
    <button type="submit" disabled={available !== true}>{opened && website(address) === opened ? "Reload" : "Open"}</button>
    {#if opened}
      <a href={opened} target="_blank" rel="noopener noreferrer" aria-label="Open entered address in a new tab">New tab ↗</a>
      <button type="button" onclick={close}>Close</button>
    {/if}
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if available === false}<p role="status">Website embedding is unavailable on this server.</p>{/if}
  {#if opened}
    {#key revision}<iframe title="Embedded website" src={"/browser/embed#" + encodeURIComponent(opened)} referrerpolicy="no-referrer"></iframe>{/key}
  {/if}
</section>
<style>
  section { display:flex; flex-direction:column; width:100%; height:100%; min-width:0; min-height:8rem; background:var(--bg); color:var(--ink); }
  form { display:flex; align-items:center; flex-wrap:wrap; gap:.35rem; padding:.4rem; border-bottom:1px solid var(--line); }
  input { flex:1 1 10rem; min-width:0; }
  input, button, a { box-sizing:border-box; min-height:2.25rem; border:1px solid var(--line); border-radius:.35rem; padding:.35rem .55rem; color:var(--ink); background:var(--card); font:inherit; }
  a { display:inline-flex; align-items:center; text-decoration:none; }
  button, a { cursor:pointer; }
  button:disabled, button:global([data-sheet~=disabled]) { opacity:.6; cursor:default; }
  :is(input,button,a):focus-visible, :is(input,button,a):global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  iframe { flex:1; width:100%; min-height:0; border:0; }
  p { margin:.5rem; }
</style>

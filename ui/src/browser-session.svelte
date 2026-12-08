<script module>
  export const uses = [];
</script>

<script>
  import {onMount} from "svelte";
  let available = $state(null), opened = $state(false);
  onMount(() => {
    const controller = new AbortController();
    fetch("/browser/status", {signal: controller.signal, redirect:"error"}).then(r => {
      available = r.status === 204;
    }).catch(() => { if (!controller.signal.aborted) available = false; });
    return () => controller.abort();
  });
</script>

<section class="browser-session" aria-label="Browser session">
  {#if opened}
    <header><span>Firefox</span><button type="button" onclick={() => opened = false}>End session</button></header>
    <iframe title="Interactive Firefox browser" src="/browser/view" referrerpolicy="no-referrer"></iframe>
  {:else}
    <div class="start">
      <button disabled={available !== true} type="button" onclick={() => opened = true}>Open browser</button>
      {#if available === false}<span role="status">Browser sessions are unavailable on this server.</span>{/if}
    </div>
  {/if}
</section>

<style>
  .browser-session { width:100%; height:100%; min-height:8rem; display:flex; flex-direction:column; background:var(--bg); color:var(--ink); }
  header { display:flex; align-items:center; justify-content:space-between; gap:1rem; padding:.3rem .6rem; border-bottom:1px solid var(--line); }
  .start { flex:1; display:grid; place-content:center; justify-items:center; gap:.5rem; color:var(--muted); }
  button { font:inherit; color:var(--ink); background:var(--card); border:1px solid var(--line); border-radius:.35rem; padding:.3rem .65rem; }
  button:focus-visible, button:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  iframe { flex:1; width:100%; min-height:0; border:0; }
</style>

<script module>
  export const uses = [];
</script>

<script>
  import {onMount, tick} from "svelte";
  let available = $state(null), opened = $state(false);
  let viewer, field, opener;
  let connected = $state(false), typing = $state(false), text = $state("");
  function receive(event) {
    if (event.origin === location.origin && event.source === viewer?.contentWindow &&
        event.data?.type === "menger-browser-connection") connected = event.data.connected === true;
  }
  async function close() {
    opened = connected = typing = false;
    text = "";
    await tick();
    opener?.focus();
  }
  async function keyboard() {
    typing = !typing;
    await tick();
    if (typing) field?.focus();
  }
  function send(kind) {
    if (!connected) return;
    viewer?.contentWindow?.postMessage({type:"menger-browser-input", kind, text:kind === "text" ? text : ""}, location.origin);
    if (kind === "text") text = "";
    field?.focus();
  }
  onMount(() => {
    const controller = new AbortController();
    fetch("/browser/status", {signal: controller.signal, redirect:"error", cache:"no-store"}).then(r => {
      available = r.status === 204;
    }).catch(() => { if (!controller.signal.aborted) available = false; });
    window.addEventListener("message", receive);
    return () => { controller.abort(); window.removeEventListener("message", receive); };
  });
</script>

<section class="browser-session" aria-label="Browser in browser">
  {#if opened}
    <header><span>Firefox</span><div class="actions">
      <button class="touch" type="button" disabled={!connected} aria-expanded={typing} onclick={keyboard}>Keyboard</button>
      <button type="button" onclick={close}>End session</button>
    </div></header>
    {#if typing && connected}
      <form onsubmit={event => { event.preventDefault(); send("text"); }}>
        <input bind:this={field} bind:value={text} maxlength="2048" aria-label="Text to send to Firefox" placeholder="Text to send to Firefox" autocomplete="off" autocapitalize="off" spellcheck="false" />
        <button disabled={!text} type="submit">Send</button><button type="button" onclick={()=>send("enter")}>Enter ↵</button>
      </form>
    {/if}
    <iframe bind:this={viewer} title="Interactive Firefox browser" src="/browser/view" referrerpolicy="no-referrer"></iframe>
  {:else}
    <div class="start">
      <button bind:this={opener} disabled={available !== true} type="button" onclick={() => opened = true}>Open browser</button>
      {#if available === false}<span role="status">Firefox sessions are unavailable on this server.</span>{/if}
    </div>
  {/if}
</section>

<style>
  .browser-session { width:100%; height:100%; min-height:8rem; display:flex; flex-direction:column; background:var(--bg); color:var(--ink); }
  header { display:flex; align-items:center; justify-content:space-between; gap:1rem; padding:.3rem .6rem; border-bottom:1px solid var(--line); }
  .actions, form { display:flex; align-items:center; gap:.35rem; }
  form { padding:.35rem .5rem; flex-wrap:wrap; }
  input { flex:1; min-width:5rem; min-height:2.25rem; background:var(--card); color:var(--ink); font:inherit; border:1px solid var(--line); }
  .touch { display:none; }
  @media (any-pointer:coarse) { .touch { display:inline-block; } }
  .start { flex:1; display:grid; place-content:center; justify-items:center; gap:.5rem; color:var(--muted); }
  button { min-height:2.25rem; cursor:pointer; font:inherit; color:var(--ink); background:var(--card); border:1px solid var(--line); border-radius:.35rem; padding:.3rem .65rem; }
  button:focus-visible, button:global([data-sheet~=focus]) { outline:2px solid var(--focus); }
  button:disabled, button:global([data-sheet~=disabled]) { cursor:default; opacity:.6; }
  iframe { flex:1; width:100%; min-height:0; border:0; }
</style>

<script module>
  export const uses = ["session.whoami", "ui.versions", "ui.watch", "ui.follow", "ui.here"];

  const storageKey = "menger.app.follow";
  const valid = (name) => /^[A-Za-z0-9._:@-]{1,256}$/.test(name);
  function preference() {
    try {
      const value = JSON.parse(sessionStorage.getItem(storageKey));
      if (value && typeof value.who === "string" && valid(value.who)) return { on: value.on === true, who: value.who };
    } catch { /* Storage is optional. */ }
    return { on: false, who: "builder" };
  }
  const choice = $state(preference());
  const session = "app-" + Array.from(crypto.getRandomValues(new Uint8Array(8)), n => n.toString(16).padStart(2, "0")).join("");
  const heard = new Set();
  let last = $state(null);

  function destination(to) {
    if (typeof to !== "string") return null;
    try {
      const url = new URL(to, location.origin + "/app/");
      if (url.origin !== location.origin || url.pathname !== "/app/" || !url.hash.startsWith("#/")) return null;
      if (to.startsWith("#/") && /^#\/(c\/|page\/|gallery(?:[/?]|$)|pages(?:[/?]|$)|layouts(?:[/?]|$))/.test(to)) return "#/studio/" + to.slice(2);
      return url.hash;
    } catch { return null; }
  }
</script>

<script>
  import Dock from "./app-dock.svelte";
  import { tick } from "svelte";
  import { bus } from "plexus-ui/host";

  let { sheet = null } = $props();
  const b = bus();
  let active = $state(false);
  let expanded = $state(false);
  let name = $state(choice.who);
  let error = $state("");
  let trigger;
  function atRoot(node) {
    // A bound component is instantiated before its host is inserted.
    let mounted = true;
    tick().then(() => {
      if (!mounted) return;
      const mark = node.closest("[data-slot]");
      active = !sheet && window.parent === window && location.pathname === "/app/" &&
        mark?.parentElement?.parentElement === document.body;
    });
    return { destroy: () => { mounted = false; } };
  }

  const identity = b.live({ snapshot: "session.whoami", key: "principal", when: () => active });
  $effect(() => {
    if (!active) return;
    window.mengerWorkPrincipal = identity.rows.find(row => row.principal)?.principal ?? "";
    window.dispatchEvent(new Event("menger.work-session"));
  });

  // The snapshot goes live again on reconnect. Each connection owns one follow session.
  const connection = b.live({ snapshot: "ui.versions", params: { live: true }, key: "version",
    when: () => active && choice.on });
  $effect(() => {
    if (!active || !choice.on || connection.status !== "live") return;
    const who = choice.who;
    let open = false, stopped = false, reported;
    function moved() {
      const route = "/app/" + (location.hash || "#/");
      if (!open || stopped || reported === route) return;
      reported = route;
      b.call("ui.here", { session, route }).then(result => {
        if (!result.ok && reported === route) reported = undefined;
      });
    }
    const stream = b.stream("ui.watch", { session, follows: [who] }, item => {
      if (stopped || item.type !== "data") return;
      const row = item.content;
      // The opening live event acknowledges registration, so ui.here can be sent immediately.
      if (row.type === "live") { open = true; moved(); return; }
      if (row.type !== "shown" || (row.by !== who && row.principal !== who)) return;
      const target = destination(row.to);
      if (!target || heard.has(row.seq)) return;
      heard.add(row.seq);
      const from = location.hash || "#/";
      last = { from, target, say: row.say || "", who };
      if (target !== from) b.navigate(target);
    });
    addEventListener("hashchange", moved);
    addEventListener("menger.address", moved);
    return () => {
      stopped = true;
      stream.stop();
      removeEventListener("hashchange", moved);
      removeEventListener("menger.address", moved);
    };
  });
  function change(on) {
    const who = on ? name.trim() : choice.who;
    if (!valid(who)) { error = "Enter the agent’s name or key principal."; return; }
    if (choice.on) b.call("ui.follow", { session, follows: on ? [who] : [] });
    Object.assign(choice, { on, who });
    try { sessionStorage.setItem(storageKey, JSON.stringify({ on, who })); } catch { /* optional */ }
    name = who;
    last = null;
    error = "";
    expanded = false;
    trigger?.focus();
  }
</script>

<span use:atRoot></span>
{#if active || sheet}
  <Dock {sheet}>
  <aside class="agent-follow" data-surface="agent-follow" class:sample={!!sheet} aria-label="Agent following"
    onkeydown={e => { if (e.key === "Escape") { expanded = false; trigger?.focus(); } }}>
    {#if expanded}
      <form onsubmit={e => { e.preventDefault(); change(true); }}>
        <label>Agent name or principal<input bind:value={name} spellcheck="false" autocomplete="off" placeholder="builder" /></label>
        {#if error}<small role="alert">{error}</small>{/if}
        {#if last}<p>{last.who} opened <code>{last.target}</code>{last.say ? " · " + last.say : ""}</p>{/if}
        <div class="actions">
          <button type="submit">Follow</button>
          {#if choice.on}<button type="button" onclick={() => change(false)}>Stop following</button>{/if}
        </div>
      </form>
    {/if}
    <button class="switch" class:on={choice.on} bind:this={trigger} disabled={!!sheet} aria-expanded={expanded} onclick={() => { expanded = !expanded; name = choice.who; error = ""; }}>
      <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><circle cx="12" cy="8" r="3.5"/><path d="M5 20v-2a7 7 0 0 1 14 0v2"/></svg>
      <span>{choice.on ? "Following " + choice.who : "Follow agent"}</span>
    </button>
    <span class="sr" role="status">{last ? last.who + " opened " + last.target + " " + last.say : ""}</span>
  </aside>
  </Dock>
{/if}

<style>
  .agent-follow { position: relative; flex: 1 1 0; min-width: 0; display: grid; font: 13px/1.4 var(--font-text); }
  button, form { background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  button { padding: 4px 9px; cursor: pointer; }
  button.on { color: var(--accent); }
  .switch { display: flex; align-items: center; justify-content: center; gap: 6px; min-width: 0; min-height: 44px; border: 0; color: var(--muted); font-weight: 600; }
  .switch span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .switch svg { flex: none; }
  .switch:focus-visible, .switch:global([data-sheet~=focus]) { outline: 2px solid var(--accent); outline-offset: -2px; }
  form { position: absolute; bottom: calc(100% + 8px); right: 0; width: min(260px, 88vw); padding: 12px; box-shadow: 0 4px 16px var(--shadow); }
  @media (max-width: 600px) { .switch { flex-direction: column; gap: 3px; min-height: 48px; padding: 2px; font-size: 12px; } }
  label { display: grid; gap: 4px; }
  input { min-width: 0; background: var(--bg); border: 1px solid var(--line); padding: 5px 7px; }
  .actions { display: flex; gap: 6px; margin-top: 8px; }
  p { overflow-wrap: anywhere; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>

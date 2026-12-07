<script module>
  export const uses = ["ui.versions", "ui.watch", "ui.follow", "ui.here"];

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
  import { appControls } from "./app-frame.svelte";
  import { untrack } from "svelte";
  import { wearSaved } from "./theme-picker.svelte";
  import { bus } from "plexus-ui/host";

  let { sheet = null } = $props();
  // The theme this browser keeps, worn on every page: this is the one component each of them places.
  if (!sheet) wearSaved();
  const b = bus();
  let active = $state(false);
  let expanded = $state(false);
  let name = $state(choice.who);
  let error = $state("");
  let trigger;
  function atRoot(node) {
    // A bound component is instantiated before its host is inserted.
    const frame = requestAnimationFrame(() => {
      const mark = node.closest("[data-slot]");
      active = !sheet && appControls() && location.pathname === "/app/" &&
        (mark?.parentElement?.parentElement === document.body ||
          // APP-120: a page app-frame draws, in the app's own window or in a note's live frame (APP-122).
          (mark?.parentElement?.parentElement?.matches(".page-mark[data-slot=page]") &&
            mark.closest("app-frame")?.parentElement === document.body));
    });
    return { destroy: () => cancelAnimationFrame(frame) };
  }
  const watch = b.live({ snapshot: "ui.versions", params: { live: true }, changes: "ui.watch", key: "seq",
    changes_params: () => ({ session, follows: [choice.who] }), on: { shown: "upsert:." }, when: () => active && choice.on });
  $effect(() => {
    const rows = watch.rows, who = choice.who;
    if (!active || !choice.on) return;
    untrack(() => {
      for (const row of rows) {
        if (!("everyone" in row) || (row.by !== who && row.principal !== who)) continue;
        const target = destination(row.to);
        if (!target || heard.has(row.seq)) continue;
        heard.add(row.seq);
        const from = location.hash || "#/";
        last = { from, target, say: row.say || "", who };
        if (target !== from) b.navigate(target);
      }
    });
  });
  $effect(() => {
    const status = watch.status;
    if (!active || !choice.on || status === "error") return;
    let timer, stopped = false;
    async function here(attempt = 0) {
      if (stopped) return;
      clearTimeout(timer);
      const result = await b.call("ui.here", { session, route: "/app/" + (location.hash || "#/") });
      if (!stopped && !result.events?.some(e => e.type === "here") && attempt < 5)
        timer = setTimeout(() => here(attempt + 1), 250 * (attempt + 1));
    }
    const moved = () => { clearTimeout(timer); timer = setTimeout(() => here(), 50); };
    moved();
    addEventListener("hashchange", moved);
    addEventListener("menger.address", moved);
    return () => { stopped = true; clearTimeout(timer); removeEventListener("hashchange", moved); removeEventListener("menger.address", moved); };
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
      {choice.on ? "Following " + choice.who : "Follow agent"}
    </button>
    <span class="sr" role="status">{last ? last.who + " opened " + last.target + " " + last.say : ""}</span>
  </aside>
{/if}

<style>
  .agent-follow { position: fixed; bottom: calc(var(--foot, 0px) + 10px); right: max(12px, env(safe-area-inset-right)); z-index: 18; display: grid; justify-items: end; gap: 5px; color: var(--ink); font: 13px/1.4 var(--font-text); }
  .agent-follow.sample { position: relative; inset: auto; }
  button, form { background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  button { padding: 4px 9px; cursor: pointer; }
  button.on { color: var(--accent); border-color: var(--accent); }
  .switch { max-width: min(22rem, 85vw); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  form { width: min(260px, 88vw); padding: 12px; box-shadow: 0 4px 16px var(--shadow); }
  label { display: grid; gap: 4px; }
  input { min-width: 0; background: var(--bg); border: 1px solid var(--line); padding: 5px 7px; }
  .actions { display: flex; gap: 6px; margin-top: 8px; }
  p { overflow-wrap: anywhere; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>

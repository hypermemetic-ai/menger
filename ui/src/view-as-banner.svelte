<!-- ACCESS-77: the band across a tab opened as a member (View as, on the users page): "Viewing as
     <name>", read-only, when it ends, and Exit. Placed by app-frame's bound mark above the top bar,
     in a view-as tab alone (its boot kept the view in this tab's sessionStorage, `menger.view-as`);
     in any other tab it draws nothing and calls nothing.

     Who it is viewing as is the service's word: `session.whoami` answers the member's identity with
     `view_as_until` on a view-as session. Exit ends the view (`session.logout`, which closes its
     socket), takes its cookie and this tab's note of it, and closes the tab (else opens the users
     page, as the admin). The view also ends by itself at `view_as_until`, and the same happens.

       sample — `{ name, until }` (JSON text): draws the band and calls nothing (the sheet). -->
<script module>
  export const uses = ["session.whoami", "session.logout"];
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";

  let { sample = null } = $props();
  const b = bus();
  const VIEW = "menger.view-as";
  const held = () => { try { return JSON.parse(sessionStorage.getItem(VIEW) ?? "null"); } catch { return null; } };
  const given = (() => { try { return sample == null ? null : JSON.parse(sample); } catch { return null; } })();

  let view = $state(given ? { name: given.name, until: given.until } : null);
  let leaving = $state(false);

  const ends = $derived(view?.until ? new Date(view.until * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : "");

  async function exit() {
    if (given || leaving) return;
    leaving = true;
    const kept = held();
    try { await b.call("session.logout", {}); } catch {}
    try {
      if (kept?.nonce) document.cookie = `menger_view_as=; Path=/ws/as/${kept.nonce}; Max-Age=0`;
      sessionStorage.removeItem(VIEW);
    } catch {}
    window.close();
    location.replace("/app/#/users");
  }

  onMount(() => {
    if (given || !held()) return;
    let timer;
    b.call("session.whoami", {}).then((r) => {
      const me = r.events?.find((e) => e.type === "identity");
      const until = me?.view_as_until ?? held()?.until;
      view = { name: me?.view_as_until ? me.name : "", until };
      if (until) timer = setTimeout(exit, Math.max(0, until * 1000 - Date.now()));
    }, () => { view = { name: "", until: held()?.until }; });
    return () => clearTimeout(timer);
  });
</script>

{#if view}
  <div class="view-as-banner" role="status" data-surface="view-as-banner">
    <span class="vab-what">{#if view.name}Viewing as <b data-field="view-as-name">{view.name}</b>{:else}Viewing as another member{/if}</span>
    <span class="vab-how">read-only{#if ends} · ends at {ends}{/if}</span>
    <button data-action="exit-view-as" disabled={leaving} onclick={exit}>{leaving ? "Exiting…" : "Exit"}</button>
  </div>
{/if}

<style>
  .view-as-banner { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; padding: 6px 16px; background: var(--st-blocked-bg); color: var(--st-blocked-fg); border-bottom: var(--border) solid var(--line); font: var(--text-size) var(--font-text); }
  .vab-what { flex: 0 1 auto; overflow-wrap: anywhere; }
  .vab-how { flex: 1; opacity: .85; }
  button { font: inherit; padding: 2px 12px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:focus-visible, button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
</style>

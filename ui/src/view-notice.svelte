<!-- ACCESS-77: the notice to a person an admin viewed the app as (View as, on the users page) —
     over the whole page, naming who viewed and when, with a link to where the view went (#/views),
     until they say they have seen it. Placed by app-frame on every page, never in a view-as tab:
     acknowledging is a write, and a view writes nothing.

     What it shows is the service's: `views.mine` (each view of the caller; one not yet acknowledged
     is a notice), and `views.watch`, which says a view as it begins — the notice is up at once on a
     page already open — and an acknowledgement made on another device, which takes it down here.
     `views.acknowledge` is kept on the server, so the notice shows once a view, on any device.

       sample — a view as JSON text ({ viewer, began, ended_at, ended }): draws the notice and calls nothing (the sheet). -->
<script module>
  export const uses = ["views.mine", "views.watch", "views.acknowledge"];
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";

  let { sample = null } = $props();
  const b = bus();
  const given = (() => { try { return sample == null ? null : JSON.parse(sample); } catch { return null; } })();

  // The views of me not yet acknowledged, oldest first.
  let waiting = $state(given ? [given] : []);
  let busy = $state(false);
  let failed = $state("");
  const view = $derived(waiting[0] ?? null);

  const when = (s) => new Date(s * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
  const minutes = (v) => Math.max(1, Math.round(((v.ended_at ?? Math.floor(Date.now() / 1000)) - v.began) / 60));

  function keep(v) {
    if (!v || v.acknowledged_at != null || waiting.some((w) => w.id === v.id)) return;
    waiting = [...waiting, v].sort((a, b) => a.began - b.began);
  }
  const drop = (id) => { waiting = waiting.filter((w) => w.id !== id); };

  async function seen() {
    if (given) { waiting = []; return; }
    if (!view || busy) return;
    busy = true;
    failed = "";
    try {
      const r = await b.call("views.acknowledge", { id: view.id });
      const e = r.events?.[0];
      if (e?.type === "acknowledged") drop(view.id);
      else failed = e?.message ?? "It could not be kept. Try again.";
    } catch (e) {
      failed = String(e?.message ?? e);
    }
    busy = false;
  }

  onMount(() => {
    if (given) return;
    b.call("views.mine", {}).then((r) => {
      for (const e of r.events ?? []) if (e.type === "view") keep(e.view);
    }, () => {});
    const live = b.stream("views.watch", {}, ({ content: e }) => {
      if (e?.type === "began") keep(e.view);
      else if (e?.type === "acknowledged") drop(e.id);
    });
    return () => live?.stop?.();
  });
</script>

{#if view}
  <div class="view-notice-scrim" class:inline={given} data-surface="view-notice">
    <div class="view-notice" role="alertdialog" aria-modal="true" aria-labelledby="view-notice-title" aria-describedby="view-notice-what">
      <h2 id="view-notice-title">An admin viewed menger as you</h2>
      <p id="view-notice-what">
        <b data-field="viewer">{view.viewer}</b> opened the app as you on {when(view.began)}
        {#if view.ended === "exited"}and left after {minutes(view)} minute{minutes(view) === 1 ? "" : "s"}{:else if view.ended}for up to {minutes(view)} minutes{:else}and may still be viewing{/if}.
        They could read what you can read, and change nothing.
      </p>
      <p class="vn-where">Every page, ticket and search they opened is on record.</p>
      {#if waiting.length > 1}<p class="vn-more">{waiting.length - 1} more {waiting.length === 2 ? "view" : "views"} of you after this one.</p>{/if}
      {#if failed}<p class="vn-failed" role="alert">{failed}</p>{/if}
      <div class="vn-actions">
        <a class="vn-trail" href="#/views" onclick={() => { if (!given) seen(); }}>See where they went</a>
        <button type="button" class="vn-ok" disabled={busy} onclick={seen}>I've seen this</button>
      </div>
    </div>
  </div>
{/if}

<style>
  /* A sample (the sheet) is drawn in the flow, not over the page. */
  .view-notice-scrim.inline { position: relative; inset: auto; z-index: auto; min-height: 0; }
  .view-notice-scrim { position: fixed; inset: 0; z-index: 1000; display: grid; place-items: center; padding: 16px; background: var(--shadow); }
  .view-notice { width: min(520px, 100%); padding: 24px; border-radius: var(--radius, 8px); background: var(--bg); color: var(--ink); border: 2px solid var(--warn, var(--accent)); box-shadow: 0 18px 48px var(--shadow); font-family: var(--font-text); }
  .view-notice h2 { margin: 0 0 12px; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); }
  .view-notice p { margin: 0 0 10px; line-height: 1.5; }
  .vn-where, .vn-more { color: var(--muted); }
  .vn-failed { color: var(--err-fg); }
  .vn-actions { display: flex; gap: 12px; justify-content: flex-end; align-items: center; flex-wrap: wrap; margin-top: 16px; }
  .vn-trail { color: var(--accent); }
  .vn-ok { padding: 8px 16px; border: 0; border-radius: var(--radius, 6px); background: var(--accent); color: var(--bg); font: inherit; font-weight: var(--weight-strong); cursor: pointer; }
  .vn-ok:disabled, .vn-ok[data-sheet~=disabled] { opacity: .6; cursor: default; }
</style>

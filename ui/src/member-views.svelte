<!-- ACCESS-77: "Views of this member", in the users page's member panel, for an admin of everything:
     every view as them (`views.of`, by the panel's opaque member id) — who viewed, when, how it ended,
     whether they have seen the notice — and a link to all their calls on the record (#/audit/:member).

       member — the users page's opaque member id.
       sample — `{ views: [view…] }` (JSON text): draws them and calls nothing (the sheet). -->
<script module>
  export const uses = ["views.of"];
</script>

<script>
  import { bus } from "plexus-ui/host";

  let { member = null, sample = null } = $props();
  const b = bus();
  const given = (() => { try { return sample == null ? null : JSON.parse(sample); } catch { return null; } })();

  let views = $state(given?.views ?? []);
  let failed = $state("");
  const when = (s) => new Date(s * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });

  $effect(() => {
    if (given || !member) return;
    b.call("views.of", { member }).then((r) => {
      const events = r.events ?? [];
      const bad = events.find((e) => e.type === "error" || e.error_kind);
      failed = bad ? (bad.message ?? "") : "";
      views = events.filter((e) => e.type === "view").map((e) => e.view).sort((a, b) => b.began - a.began);
    }, (e) => { failed = String(e?.message ?? e); });
  });
</script>

<div class="member-views" data-surface="member-views">
  <h4>Views of this member</h4>
  {#if failed}
    <p class="mv-muted" role="alert">{failed}</p>
  {:else if views.length === 0}
    <p class="mv-muted">No one has viewed the app as them.</p>
  {:else}
    <ul>
      {#each views as v (v.id)}
        <li><b>{v.viewer}</b> · {when(v.began)} · {v.ended ?? "open"}{#if v.acknowledged_at == null} · <span class="mv-unseen">not yet seen by them</span>{/if}</li>
      {/each}
    </ul>
  {/if}
  {#if member}<a class="mv-all" href={"#/audit/" + member}>All their calls</a>{/if}
</div>

<style>
  .member-views { margin-top: 10px; font-size: .92em; }
  .member-views h4 { margin: 0 0 4px; font-size: 1em; font-weight: var(--weight-strong); color: var(--ink); }
  .member-views ul { margin: 0 0 4px; padding-left: 18px; }
  .mv-muted, .mv-unseen { color: var(--muted); }
  .mv-all { color: var(--accent); }
</style>

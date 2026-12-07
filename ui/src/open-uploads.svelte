<!-- V2-77: open files under the usage bars, or by principal under the quota table. -->
<script module>
  export const uses = ["media.open_uploads", "media.cancel"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  import { amount } from "./quota-usage.svelte";
  let { principal = null, everyone = false, cancelable = false } = $props();
  const b = bus();
  let rows = $state([]);
  let message = $state("");
  let pending = $state(null);
  let revision = $state(0);

  $effect(() => {
    revision;
    const params = everyone ? { everyone: true } : principal ? { principal } : {};
    let active = true;
    b.call("media.open_uploads", params).then((r) => {
      if (!active) return;
      const events = r.events ?? [];
      rows = events.filter((e) => e.type === "open_upload");
      message = r.message || events.find((e) => e.type === "error" || e.type === "refused")?.message || "";
    });
    return () => { active = false; };
  });

  const time = (at) => at == null ? "unknown" : new Date(at * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
  async function cancel(row) {
    const file = row.name || `unnamed file ${row.upload}`;
    if (pending || !window.confirm(`Cancel ${row.principal}’s upload of ${file}?`)) return;
    pending = row.upload;
    try {
      const params = { upload: row.upload };
      if (everyone || principal) params.principal = row.principal;
      const r = await b.call("media.cancel", params);
      const event = r.events?.[0];
      if (event?.type === "canceled" || event?.type === "not_found") {
        const owner = event.principal ?? row.principal;
        rows = rows.filter((u) => u.upload !== event.upload || u.principal !== owner);
        b.emit("media.uploads_changed", {});
        revision++;
      } else {
        message = r.message || event?.message || "Could not cancel the upload.";
      }
    } finally {
      pending = null;
    }
  }
</script>

{#if rows.length || message}
  <section class="uploads" class:everyone data-surface="open-uploads">
    <h2>Open uploads</h2>
    {#if message}<p role="alert">{message}</p>{/if}
    <ul>
      {#each rows as u, i (u.upload)}
        <li>
          {#if everyone && rows[i - 1]?.principal !== u.principal}<h3>{u.principal}</h3>{/if}
          <div class="row" data-upload={u.upload} data-principal={u.principal}>
            <div>
              <strong>{u.name || "Unnamed file"}</strong>
              <span>{amount("bytes", u.received)} of {amount("bytes", u.size)} received</span>
              {#if u.ticket || u.note}<span>for {u.ticket || u.note}</span>{/if}
              <div class="times">
                <span>Started {time(u.began)}</span><span>Last activity {time(u.touched)}</span>
                <span>{u.held_until != null ? "Place frees " + time(u.held_until) : u.held == null ? "Hold time unknown" : "Place is free"}</span>
              </div>
            </div>
            {#if cancelable}<button type="button" disabled={pending != null} onclick={() => cancel(u)}>Cancel</button>{/if}
          </div>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .uploads { max-width: 980px; margin: 0 auto; padding: 0 24px 24px; color: var(--ink); font-family: var(--font-text); }
  .everyone { max-width: 1280px; }
  h2 { margin: 0 0 10px; font-size: 16px; }
  h3 { margin: 12px 0 6px; font-size: 13px; overflow-wrap: anywhere; }
  ul { list-style: none; padding: 0; margin: 0; }
  .row { display: flex; justify-content: space-between; gap: 12px; align-items: center; padding: 9px 12px; background: var(--panel); border-bottom: var(--border) solid var(--line); overflow-wrap: anywhere; }
  strong { margin-right: 6px; font-weight: var(--weight-medium); }
  span { color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; }
  .times { display: flex; flex-wrap: wrap; gap: 2px 14px; margin-top: 4px; }
  button { font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); padding: 4px 10px; cursor: pointer; }
  button:focus-visible, button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); }
  [role="alert"] { color: var(--warn); }
</style>

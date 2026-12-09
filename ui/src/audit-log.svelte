<!-- ACCESS-77: the record of every call, for an admin of everything (#/audit, #/audit/:member):
     `audit.list`, newest first, a page at a time — when, who (by name; in a view as a member, the
     admin who was acting), the door, the method, what it named (a ticket linked by ticket-links),
     and how it ended. Filtered by member (the users page's opaque id, never a principal), method,
     target (anything a call named: a ticket's id finds every call that named it) and time.
     Each row is plexus's gate record of the call (its correlation id, session digest and
     client address on the time's title). Anyone else is refused by the gate, and is told so here.

       member — a member's id to begin filtered by (the users page's "All their calls").
       sample — `{ calls: [call…] }` (JSON text): draws them and calls nothing (the sheet). -->
<script module>
  export const uses = ["audit.list"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";

  let { member = null, sample = null } = $props();
  const b = bus();
  const given = (() => { try { return sample == null ? null : JSON.parse(sample); } catch { return null; } })();

  let who = $state(member ?? "");
  let method = $state("");
  let target = $state("");
  let since = $state("");
  let until = $state("");
  let calls = $state(given?.calls ?? []);
  let next = $state(null);
  let loading = $state(false);
  let failed = $state("");

  const at = (ms) => new Date(ms).toLocaleString([], { dateStyle: "short", timeStyle: "medium" });
  const ticketish = /^[A-Z][A-Z0-9_.]*(\/[A-Z0-9_.]+)?-\d+(\.\d+)*$/;
  const place = (n) => (["id", "ticket", "parent", "under"].includes(n.name) && ticketish.test(n.value) ? ticketHref({ id: n.value }) : null);
  const ms = (local) => (local ? new Date(local).getTime() : undefined);

  function params(after) {
    const p = { limit: 100 };
    if (who.trim()) p.member = who.trim();
    if (method.trim()) p.method = method.trim();
    if (target.trim()) p.target = target.trim();
    if (since) p.since_ms = ms(since);
    if (until) p.until_ms = ms(until);
    if (after != null) p.after = after;
    return p;
  }

  async function load(more = false) {
    if (given || loading) return;
    loading = true;
    failed = "";
    try {
      const r = await b.call("audit.list", params(more ? next : null));
      const events = r.events ?? [];
      const bad = events.find((e) => e.type === "error" || e.error_kind);
      if (bad) { failed = bad.message ?? "Only an admin of everything reads the record."; loading = false; return; }
      const got = events.filter((e) => e.type === "call").map((e) => e.call);
      calls = more ? [...calls, ...got] : got;
      next = events.find((e) => e.type === "page")?.next ?? null;
    } catch (e) {
      failed = String(e?.message ?? e);
    }
    loading = false;
  }

  $effect(() => { if (!given) load(); });
</script>

<section class="audit-log" data-surface="audit-log">
  <p class="al-muted al-what" data-field="what-is-recorded">Recorded: every change (answered or refused), every refused call, and everything done while viewing as a member. Ordinary reads that were answered are not recorded. Kept for the operator's retention (90 days by default); calls made in a view are kept for good.</p>
  <form class="al-filters" onsubmit={(e) => { e.preventDefault(); load(); }}>
    <label>Member <input name="member" bind:value={who} placeholder="member id" spellcheck="false" /></label>
    <label>Method <input name="method" bind:value={method} placeholder="tickets.set_status" spellcheck="false" /></label>
    <label>Target <input name="target" bind:value={target} placeholder="a ticket's id, a filter…" spellcheck="false" /></label>
    <label>From <input name="since" type="datetime-local" bind:value={since} /></label>
    <label>Before <input name="until" type="datetime-local" bind:value={until} /></label>
    <button type="submit" disabled={loading}>Show</button>
  </form>
  {#if failed}<p class="al-failed" role="alert">{failed}</p>{/if}
  {#if calls.length === 0 && !loading && !failed}
    <p class="al-muted">No recorded call matches. Reads that were answered are not recorded, so a quiet history can still mean someone read.</p>
  {:else}
    <table class="al-calls">
      <thead><tr><th>When</th><th>Who</th><th>Call</th><th>Named</th><th>Ended</th></tr></thead>
      <tbody>
        {#each calls as c (c.id)}
          <tr class:refused={c.outcome === "refused"} class:write={c.write}>
            <td class="al-when" title={c.gate ? `correlation ${c.gate.correlation_id}${c.gate.session ? " · session " + c.gate.session : ""}${c.gate.client_ip ? " · from " + c.gate.client_ip : ""}` : ""} data-correlation={c.gate?.correlation_id}>{at(c.at_ms)}</td>
            <td>{c.name}{#if c.acting}<span class="al-acting"> — viewed by {c.acting}</span>{/if}</td>
            <td><code>{c.method}</code>{#if c.door !== "socket"} <span class="al-door">{c.door}</span>{/if}</td>
            <td>{#each c.named as n, i}{#if i}, {/if}{#if place(n)}<a href={place(n)}>{n.value}</a>{:else}<span title={n.name}>{n.value}</span>{/if}{/each}</td>
            <td class="al-outcome">{c.outcome}{#if c.error_kind} ({c.error_kind}){/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if next != null}<button type="button" class="al-more" disabled={loading} onclick={() => load(true)}>Older calls</button>{/if}
  {/if}
  {#if loading}<p class="al-muted" role="status">Loading…</p>{/if}
</section>

<style>
  .audit-log { max-width: 1180px; margin: 0 auto; padding: 8px 24px 32px; color: var(--ink); font-family: var(--font-text); }
  .al-filters { display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: end; margin-bottom: 14px; }
  .al-filters label { display: grid; gap: 2px; color: var(--muted); font-size: .85em; }
  .al-filters input { font: inherit; color: var(--ink); background: var(--bg); border: 1px solid var(--line); border-radius: var(--radius, 4px); padding: 4px 6px; }
  .al-filters button, .al-more { font: inherit; padding: 5px 14px; border: 0; border-radius: var(--radius, 4px); background: var(--accent); color: var(--bg); cursor: pointer; }
  .al-calls { width: 100%; border-collapse: collapse; font-size: .92em; }
  .al-calls th { text-align: left; color: var(--muted); font-weight: var(--weight-strong); }
  .al-calls td, .al-calls th { padding: 4px 8px; border-bottom: 1px solid var(--line); vertical-align: top; }
  .al-when { white-space: nowrap; font-variant-numeric: tabular-nums; color: var(--muted); }
  .al-acting, .al-door, .al-muted { color: var(--muted); }
  .al-calls a { color: var(--accent); }
  tr.refused .al-outcome { color: var(--warn, var(--accent)); }
  tr.write code { font-weight: var(--weight-strong); }
  .al-failed { color: var(--err-fg); }
  .al-more { margin-top: 10px; }
  @media (max-width: 720px) { .audit-log { padding: 8px 12px 24px; } .al-calls { font-size: .85em; } }
</style>

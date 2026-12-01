<!-- ACCESS-67: the requests made to what the viewer administers — the admin's part of the
     permissions page (page-orgs, #/permissions), above the grants. `members.access.list` answers
     the open requests of every organization the caller is admin of (or every one, on `*`), each
     naming its requester by the directory's member id (ACCESS-65), never a principal: `names`
     (an object, or JSON text: member id → the directory's name for it) says who that is, else
     the name the request carried. Approve grants the role on the organization
     (`members.access.approve`); where the requester already holds another role there the service
     answers `held`, said under the row with the offer to replace it (`replace: true`) or keep it.
     Decline opens a line for an optional note to the requester (`members.access.decline`).
     `ondecided(answer)` is told of each approval, so the page can read its grants again; the
     page's Refresh mounts this anew. `sample` (JSON text: the list's rows) draws given rows and
     answers its own actions, for the sheet; `sheet="loading"` the skeleton. -->
<script module>
  export const uses = ["members.access.list", "members.access.approve", "members.access.decline"];

  /** A unix time as the page writes one: `2026-11-22 14:05`, local. */
  export function when(unix) {
    if (unix == null) return "";
    const d = new Date(unix * 1000);
    const p = (n) => String(n).padStart(2, "0");
    return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
  }
</script>

<script>
  import { onMount, tick } from "svelte";
  import { bus } from "plexus-ui/host";

  let { names = null, ondecided = null, sample = null, sheet = null } = $props();
  const b = bus();

  let requests = $state([]);
  let loaded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let held = $state(null);
  let declining = $state(null);
  let note = $state("");
  let panel = $state(null);

  const known = $derived.by(() => {
    if (!names) return {};
    if (typeof names !== "string") return names;
    try { return JSON.parse(names); } catch { return {}; }
  });
  const nameOf = (r) => known[r.member] ?? r.name ?? "Unnamed member";

  /** What the service answers, or what the sheet's rows would have it answer. */
  function sampled(method, params) {
    const r = requests.find((x) => x.id === params.id);
    if (method === "decline") return { ok: true, events: [{ type: "declined", request: { ...r, state: "declined" } }] };
    if (r?.holds && !params.replace) return { ok: true, events: [{ type: "held", request: r, role: r.holds, scope: r.org + ":" }] };
    return { ok: true, events: [{ type: "approved", request: { ...r, state: "granted", granted_scope: r.org + ":" }, grant: { scope: r.org + ":", role: r.role } }] };
  }

  function answer(result, ...types) {
    const e = result.events?.find((x) => types.includes(x.type) || x.type === "error" || x.type === "refused");
    if (!result.ok || !e || !types.includes(e.type)) throw new Error(e?.message || result.message || "The server did not confirm it. Refresh to check.");
    return e;
  }

  async function read() {
    busy = true;
    error = "";
    try {
      const r = await b.call("members.access.list", {});
      if (!r.ok) throw new Error(r.message || "Request refused");
      const bad = r.events.find((e) => e.type === "error");
      if (bad) throw new Error(bad.message);
      requests = r.events.filter((e) => e.type === "request").map((e) => e.request);
    } catch (e) { error = e.message; }
    finally { busy = false; loaded = true; }
  }

  async function act(r, write) {
    if (busy) return;
    busy = true;
    error = "";
    notice = "";
    try { notice = await write(); }
    catch (e) { error = e.message; }
    finally { busy = false; }
  }

  function approve(r, replace = false) {
    const ask = { id: r.id, ...(replace ? { replace: true } : {}) };
    act(r, async () => {
      const e = answer(await (sample == null ? b.call("members.access.approve", ask) : sampled("approve", ask)), "approved", "held");
      if (e.type === "held") {
        held = { id: r.id, role: e.role, scope: e.scope };
        declining = null;
        return "";
      }
      const was = held?.id === r.id ? held.role : null;
      held = null;
      requests = requests.filter((x) => x.id !== r.id);
      ondecided?.(e);
      const on = e.grant?.scope ?? e.request?.granted_scope ?? r.org + ":";
      return was ? `Replaced ${was} with ${r.role} on ${on} for ${nameOf(r)}.` : `Granted ${r.role} on ${on} to ${nameOf(r)}.`;
    });
  }

  async function startDecline(r) {
    held = null;
    declining = r.id;
    note = "";
    error = "";
    await tick();
    panel?.querySelector(`[data-decline="${r.id}"] input`)?.focus();
  }

  function decline(event, r) {
    event.preventDefault();
    const said = note.trim();
    const ask = { id: r.id, ...(said ? { note: said } : {}) };
    act(r, async () => {
      answer(await (sample == null ? b.call("members.access.decline", ask) : sampled("decline", ask)), "declined");
      declining = null;
      requests = requests.filter((x) => x.id !== r.id);
      return `Declined ${nameOf(r)}'s request for ${r.role} on ${r.org}${said ? ", with a note" : ""}.`;
    });
  }

  onMount(() => {
    if (sheet === "loading") return;
    if (sample != null) {
      requests = JSON.parse(sample);
      loaded = true;
      return;
    }
    read();
  });
</script>

<section class="access-requests" data-surface="access-requests" aria-label="Requests" aria-busy={busy} bind:this={panel}>
  <header><h2>Requests{#if requests.length}<small data-field="open">{requests.length} open</small>{/if}</h2></header>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if notice}<p role="status">{notice}</p>{/if}
  {#if sheet === "loading"}
    <div class="skel"></div><div class="skel"></div>
  {:else if !loaded}
    <p role="status">Loading requests…</p>
  {:else if !requests.length}
    <p data-empty>No open requests.</p>
  {:else}
    <table class="stack" aria-label="Open requests">
      <thead><tr><th class="w-who">Requester</th><th class="w-s">Role</th><th class="w-s">Organization</th><th>Note</th><th class="w-when">Asked</th><th class="w-act"><span class="sr-only">Actions</span></th></tr></thead>
      <tbody>
        {#each requests as r (r.id)}
          <tr class="req" data-request={r.id} data-member={r.member}>
            <td><strong data-field="name">{nameOf(r)}</strong></td>
            <td data-label="Role" data-field="role">{r.role}</td>
            <td data-label="Organization" data-field="org">{r.org}</td>
            <td class="note" class:empty={!r.note} data-field="note">{r.note || "—"}</td>
            <td class="when" data-label="Asked">{when(r.asked_at)}</td>
            <td><div class="actions">
              <button data-action="approve" disabled={busy || declining === r.id} onclick={() => approve(r)}>Approve</button>
              <button data-action="decline" disabled={busy || declining === r.id || held?.id === r.id} onclick={() => startDecline(r)}>Decline</button>
            </div></td>
          </tr>
          {#if held?.id === r.id}
            <tr class="sub" data-sub={r.id}><td colspan="6">
              <div class="inline" role="group" aria-label="Approval refused" data-held={held.role}>
                <p role="alert">{nameOf(r)} already holds {held.role} on {held.scope}; a grant there would replace it.</p>
                <p>Replacing it takes {held.role} on {held.scope} away from {nameOf(r)}.</p>
                <button data-action="replace" disabled={busy} onclick={() => approve(r, true)}>Replace {held.role} with {r.role}</button>
                <button data-action="keep" disabled={busy} onclick={() => (held = null)}>Keep {held.role}</button>
              </div>
            </td></tr>
          {:else if declining === r.id}
            <tr class="sub" data-sub={r.id}><td colspan="6">
              <form class="inline" aria-label={"Decline " + nameOf(r) + "'s request"} data-decline={r.id} onsubmit={(e) => decline(e, r)}>
                <label>Note to {nameOf(r)} (optional)<input name="note" maxlength="1024" bind:value={note}/></label>
                <button data-action="decline-confirm" disabled={busy}>Decline request</button>
                <button type="button" data-action="cancel" disabled={busy} onclick={() => (declining = null)}>Cancel</button>
              </form>
            </td></tr>
          {/if}
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<style>
  .access-requests { margin-block: 14px; padding: 14px; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--panel); color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  header { display: flex; align-items: center; gap: 12px; }
  h2 { margin: 0; font-size: 16px; }
  h2 small { font: inherit; font-size: var(--text-size); color: var(--muted); font-weight: normal; margin-left: 6px; }
  p, th { color: var(--muted); }
  [role=alert] { color: var(--warn); }
  table { width: 100%; border-collapse: collapse; text-align: left; table-layout: fixed; margin: 12px 0 0; }
  td, th { padding: 6px; border-bottom: var(--border) solid var(--line); overflow-wrap: anywhere; vertical-align: top; }
  .w-who { width: 18%; }
  .w-s { width: 11%; }
  .w-when { width: 15%; }
  .w-act { width: 170px; }
  .note { color: var(--muted); }
  .when { color: var(--muted); white-space: nowrap; }
  .actions { display: flex; flex-wrap: wrap; gap: 4px; }
  input, button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); background: var(--panel); cursor: default; }
  input:focus-visible, button:focus-visible, input:global([data-sheet~=focus]), button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .inline { display: flex; flex-wrap: wrap; align-items: end; gap: 8px; margin: 0; }
  .inline label { display: grid; gap: 4px; flex: 1 1 14rem; color: var(--muted); }
  .inline p { flex-basis: 100%; margin: 0; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .skel { height: var(--pitch); margin: 8px 0; border-radius: var(--radius-sm); background: var(--skeleton); }
  @media (max-width: 600px) {
    .access-requests { padding: 10px; }
    /* a request is six columns: on a phone each stacks as a card of lines */
    .stack thead { display: none; }
    .stack, .stack tbody, .stack tr.req, .stack tr.req td { display: block; }
    .stack tr.req { padding: 8px 0; border-bottom: var(--border) solid var(--line); }
    .stack tr.req td { padding: 2px 0; border: 0; }
    .stack tr.req td[data-label]::before { content: attr(data-label) " "; color: var(--muted); }
    .stack tr.req td.empty { display: none; }
    .stack tr.sub, .stack tr.sub td { display: block; border: 0; padding: 4px 0 8px; }
    .stack tr.sub { border-bottom: var(--border) solid var(--line); }
  }
</style>

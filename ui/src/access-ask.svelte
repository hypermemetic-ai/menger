<!-- ACCESS-67: anyone's part of the permissions page (page-orgs, #/permissions) — ask an
     organization for a role, and follow your own requests. The organizations offered are those
     `orgs.list` answers the viewer (one it holds a role in; the service answers any other as one
     there is not); the roles every one but admin, which is given, never asked for. Send is
     `members.access.request`: asked again for a role already open there, the service keeps the
     one request with the later note, so its row moves up rather than another being added.
     **Your requests** is `members.access.mine`, newest first: each one's state (open, granted,
     declined, withdrawn), the note sent, and the decision's note, who and when; a grant
     narrower than the organization says where. Withdraw takes back an open one
     (`members.access.withdraw`). A refusal is said in the service's words.
     `sample` (JSON text: `{ orgs, mine }`, the organizations' names and the rows `mine` answers)
     draws given rows and answers its own actions, for the sheet; `sheet="loading"` the skeleton. -->
<script module>
  export const uses = ["orgs.list", "members.access.request", "members.access.mine", "members.access.withdraw"];
  export const ASKABLE = ["viewer", "editor", "deployer", "chatter", "agent_user"];
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";
  import SearchSelect from "./search-select.svelte";
  import { when } from "./access-requests.svelte";

  let { sample = null, sheet = null } = $props();
  const b = bus();

  let orgs = $state([]);
  let mine = $state([]);
  let loaded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let org = $state("");
  let role = $state("");
  let note = $state("");
  let fresh = $state(null);
  let next = 1000;

  const open = $derived(mine.filter((r) => r.state === "open").length);

  /** What the service answers, or what the sheet's rows would have it answer. */
  function sampled(method, params) {
    const at = Math.floor(Date.now() / 1000);
    if (method === "withdraw") {
      const r = mine.find((x) => x.id === params.id);
      return { ok: true, events: [{ type: "withdrawn", request: { ...r, state: "withdrawn", decided_at: at } }] };
    }
    const same = mine.find((x) => x.state === "open" && x.org === params.org && x.role === params.role);
    return { ok: true, events: [{ type: "requested", request: { ...(same ?? { id: next++, state: "open" }), org: params.org, role: params.role, note: params.note ?? null, asked_at: at } }] };
  }

  function answer(result, type) {
    const e = result.events?.find((x) => x.type === type || x.type === "error" || x.type === "refused");
    if (!result.ok || e?.type !== type) throw new Error(e?.message || result.message || "The server did not confirm it. Refresh to check.");
    return e;
  }

  async function read() {
    busy = true;
    try {
      const [o, m] = await Promise.all([b.call("orgs.list", {}), b.call("members.access.mine", {})]);
      orgs = (o.events ?? []).filter((e) => e.type === "org").map((e) => e.org.name).filter(Boolean);
      if (!m.ok) throw new Error(m.message || "Request refused");
      const bad = m.events.find((e) => e.type === "error");
      if (bad) throw new Error(bad.message);
      mine = m.events.filter((e) => e.type === "request").map((e) => e.request);
    } catch (e) { error = e.message; }
    finally { busy = false; loaded = true; }
  }

  /** Puts `r` first in the list, in place of the row of the same id. */
  function upsert(r) {
    mine = [r, ...mine.filter((x) => x.id !== r.id)];
    fresh = r.id;
  }

  async function send(event) {
    event.preventDefault();
    if (busy || !org || !role) return;
    busy = true;
    error = "";
    notice = "";
    const said = note.trim();
    try {
      const again = mine.some((x) => x.state === "open" && x.org === org && x.role === role);
      const ask = { org, role, ...(said ? { note: said } : {}) };
      const e = answer(await (sample == null ? b.call("members.access.request", ask) : sampled("request", ask)), "requested");
      upsert(e.request);
      notice = again ? `Your open request for ${role} on ${org} now carries this note.` : `Asked ${org} for ${role}.`;
      org = "";
      role = "";
      note = "";
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  async function withdraw(r) {
    if (busy) return;
    busy = true;
    error = "";
    notice = "";
    try {
      const e = answer(await (sample == null ? b.call("members.access.withdraw", { id: r.id }) : sampled("withdraw", { id: r.id })), "withdrawn");
      mine = mine.map((x) => (x.id === r.id ? e.request : x));
      fresh = r.id;
      notice = `Withdrew the request for ${r.role} on ${r.org}.`;
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  const stateWords = (r) => (r.state === "granted" && r.granted_scope && r.granted_scope !== r.org + ":" ? "granted on " + r.granted_scope : r.state);

  onMount(() => {
    if (sheet === "loading") return;
    if (sample != null) {
      const given = JSON.parse(sample);
      orgs = given.orgs ?? [];
      mine = given.mine ?? [];
      loaded = true;
      return;
    }
    read();
  });
</script>

<div class="access-ask" data-surface="access-ask" aria-busy={busy}>
  <section class="box" aria-label="Ask for a role">
    <header><h2>Ask for a role</h2></header>
    {#if error}<p role="alert">{error}</p>{/if}
    {#if notice}<p role="status">{notice}</p>{/if}
    <form class="ask" aria-label="Ask an organization for a role" onsubmit={send}>
      <div class="field">Organization<SearchSelect field="ask-org" label="Organization" placeholder="Choose an organization" options={orgs} bind:value={org} disabled={busy}/></div>
      <div class="field">Role<SearchSelect field="ask-role" label="Role" placeholder="Choose a role" options={ASKABLE} bind:value={role} disabled={busy}/></div>
      <label class="grow">Note (optional)<input name="note" data-field="ask-note" maxlength="1024" placeholder="What it is for" bind:value={note}/></label>
      <button data-action="ask" disabled={busy || !org || !role}>Send request</button>
    </form>
    {#if loaded && !orgs.length}<p data-field="no-orgs">You hold a role in no organization, so there is none to ask.</p>{/if}
  </section>

  <section class="box" aria-label="Your requests" data-surface="access-mine">
    <header><h2>Your requests{#if open}<small data-field="open">{open} open</small>{/if}</h2></header>
    {#if sheet === "loading"}
      <div class="skel"></div><div class="skel"></div>
    {:else if !loaded}
      <p role="status">Loading your requests…</p>
    {:else if !mine.length}
      <p data-empty>You have asked for nothing.</p>
    {:else}
      <table class="stack" aria-label="Your requests">
        <thead><tr><th class="w-s">Organization</th><th class="w-s">Role</th><th class="w-when">Asked</th><th class="w-when">State</th><th>Note and decision</th><th class="w-act"><span class="sr-only">Actions</span></th></tr></thead>
        <tbody>
          {#each mine as r (r.id)}
            <tr class="req" class:flash={fresh === r.id} data-request={r.id} data-state={r.state}>
              <td><strong data-field="org">{r.org}</strong></td>
              <td data-label="Role" data-field="role">{r.role}</td>
              <td class="when" data-label="Asked">{when(r.asked_at)}</td>
              <td><span class="state" data-state={r.state} data-field="state">{stateWords(r)}</span></td>
              <td>
                {#if r.note}<div class="note" data-field="note">{r.note}</div>{/if}
                {#if r.state === "granted" || r.state === "declined"}
                  <div data-field="decision">{#if r.decision_note}<span data-field="decision-note">{r.decision_note}</span> {/if}<span class="when">{r.state}{#if r.decided_by_name} by {r.decided_by_name}{/if} {when(r.decided_at)}</span></div>
                {/if}
                {#if !r.note && r.state !== "granted" && r.state !== "declined"}<span class="note">—</span>{/if}
              </td>
              <td>{#if r.state === "open"}<div class="actions"><button data-action="withdraw" disabled={busy} onclick={() => withdraw(r)}>Withdraw</button></div>{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </section>
</div>

<style>
  .access-ask { color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .box { margin-block: 14px; padding: 14px; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--panel); }
  header { display: flex; align-items: center; gap: 12px; }
  h2 { margin: 0; font-size: 16px; }
  h2 small { font: inherit; font-size: var(--text-size); color: var(--muted); font-weight: normal; margin-left: 6px; }
  p, th { color: var(--muted); }
  [role=alert] { color: var(--warn); }
  .ask { display: flex; flex-wrap: wrap; align-items: end; gap: 12px; margin: 12px 0 4px; }
  .field, label { display: grid; gap: 4px; min-width: 0; max-width: 100%; }
  .ask .field { flex: 0 1 12rem; }
  .ask label.grow { flex: 1 1 16rem; }
  input, button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); background: var(--panel); cursor: default; }
  input:focus-visible, button:focus-visible, input:global([data-sheet~=focus]), button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  table { width: 100%; border-collapse: collapse; text-align: left; table-layout: fixed; margin: 12px 0 0; }
  td, th { padding: 6px; border-bottom: var(--border) solid var(--line); overflow-wrap: anywhere; vertical-align: top; }
  .w-s { width: 11%; }
  .w-when { width: 15%; }
  .w-act { width: 100px; }
  .note { color: var(--muted); }
  .when { color: var(--muted); white-space: nowrap; }
  .actions { display: flex; flex-wrap: wrap; gap: 4px; }
  .state { display: inline-block; padding: 1px 6px; border-radius: var(--radius-md); font-weight: var(--weight-medium); }
  .state[data-state=open] { background: var(--st-pending-bg); color: var(--st-pending-fg); }
  .state[data-state=granted] { background: var(--st-complete-bg); color: var(--st-complete-fg); }
  .state[data-state=declined] { background: var(--st-blocked-bg); color: var(--st-blocked-fg); }
  .state[data-state=withdrawn] { background: var(--st-canceled-bg); color: var(--st-canceled-fg); }
  .flash { animation: flash var(--motion-flash) var(--ease); }
  @keyframes flash { from { background: var(--sel); } to { background: transparent; } }
  @media (prefers-reduced-motion: reduce) { .flash { animation: none; } }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .skel { height: var(--pitch); margin: 8px 0; border-radius: var(--radius-sm); background: var(--skeleton); }
  @media (max-width: 600px) {
    .box { padding: 10px; }
    .ask .field, .ask label.grow { flex: 1 1 100%; }
    .stack thead { display: none; }
    .stack, .stack tbody, .stack tr.req, .stack tr.req td { display: block; }
    .stack tr.req { padding: 8px 0; border-bottom: var(--border) solid var(--line); }
    .stack tr.req td { padding: 2px 0; border: 0; }
    .stack tr.req td[data-label]::before { content: attr(data-label) " "; color: var(--muted); }
  }
</style>

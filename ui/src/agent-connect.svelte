<!-- ACCESS-80: connect an agent, on the permissions page (owner, 2026-12-11: "make it so agents can
     request keys"). An agent with a key of its own asks with `members pair`, which answers a pairing
     code; its person types the code here (`members.pairing`: an admin's of anything), sees who shows
     it — the name it signed in as, what it said it is, since when — and grants it with grant-editor,
     the principal sent and never shown (`grantee`). It never works out who may: the service answers.
     Placed as a sibling by page-orgs, whose `uses` carry its calls:
       run, disabled — the importer's runner and busy, handed to grant-editor;
       onsaved       — once a grant is confirmed.
     `sample` (JSON text: `{ code, found: [{ name, note, since }] }`) draws given rows without the
     editor and calls nothing, for the sheet.
     Marks: `[data-surface=agent-connect]`, `[data-field=code]`, `[data-action='members.pairing']`,
     `[data-waiting]`, `[data-none]`, `[data-refused]`. -->
<script module>
  export const uses = ["members.pairing", "members.directory", "members.set_access", "orgs.list", "tickets.nav.groups", "tickets.find"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  import GrantEditor, { checked } from "./grant-editor.svelte";

  let { run = null, disabled = false, onsaved = null, sample = null } = $props();
  const b = bus();
  const given = sample != null ? JSON.parse(sample) : null;
  const socket = (location.protocol === "http:" ? "ws://" : "wss://") + location.host + "/ws";

  let code = $state(given?.code ?? "");
  let found = $state(given?.found ?? null);
  let busy = $state(false);
  let refused = $state("");

  function since(unix) {
    const s = Math.max(0, Date.now() / 1000 - unix);
    if (s < 90) return "just now";
    if (s < 5400) return Math.round(s / 60) + " minutes ago";
    if (s < 129600) return Math.round(s / 3600) + " hours ago";
    return Math.round(s / 86400) + " days ago";
  }

  async function find() {
    refused = "";
    found = null;
    if (given) { found = given.found ?? []; return; }
    busy = true;
    try { found = checked(await b.call("members.pairing", { code })).filter((e) => e.type === "waiting"); }
    catch (e) { refused = e.message; }
    finally { busy = false; }
  }

  function done(info) { found = null; code = ""; onsaved?.(info); }
</script>

<section class="agent-connect" data-surface="agent-connect" aria-labelledby="agent-connect-title">
  <h2 id="agent-connect-title">Connect an agent</h2>
  <p class="ac-say">An agent signs in with a key of its own and asks to be connected. On its machine:</p>
  <pre class="ac-how"><code>synapse --url {socket} _login menger --key NAME --as NAME
synapse --url {socket} --as NAME menger members pair --note "what it is"</code></pre>
  <p class="ac-say">It answers a pairing code. Type the code here, check it is the agent you expect, and grant it a role.</p>
  <form class="ac-form" onsubmit={(e) => { e.preventDefault(); find(); }}>
    <label for="agent-connect-code">Pairing code</label>
    <input id="agent-connect-code" data-field="code" bind:value={code} placeholder="MMG4-2KLG" autocomplete="off" spellcheck="false"/>
    <button type="submit" data-action="members.pairing" disabled={busy || disabled || !code.trim()}>Find the agent</button>
  </form>
  {#if refused}<p role="alert" data-refused>{refused}</p>{/if}
  {#if found && !found.length}<p role="status" data-none>No agent is waiting with that code. Ask it to run <code>members pair</code> again and read the code back.</p>{/if}
  {#each found ?? [] as w (w.principal ?? w.name)}
    <div class="ac-found" data-waiting>
      <p><strong data-field="name">{w.name || "Unnamed"}</strong> asked {since(w.since)}.{#if w.note}{" "}It says: <q data-field="note">{w.note}</q>{/if}</p>
      {#if !given}
        <GrantEditor grantee={w.principal} label={"Grant access to " + (w.name || "Unnamed")} {run} {disabled} onsaved={done} oncancel={() => (found = null)}/>
      {/if}
    </div>
  {/each}
</section>

<style>
  .agent-connect { margin: 18px 0; padding: 16px 20px; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); font-family: var(--font-text); font-size: var(--text-size); }
  h2 { margin: 0 0 6px; font: var(--weight-strong) 17px var(--font-display); color: var(--ink); }
  .ac-say { margin: 0 0 8px; color: var(--muted); }
  .ac-how { margin: 0 0 8px; padding: 8px 10px; overflow-x: auto; background: var(--card); border-radius: var(--radius-sm); font: 13px var(--mono); }
  .ac-form { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .ac-form label { font-weight: var(--weight-medium); }
  input { width: 12em; padding: 4px 9px; font: inherit; font-family: var(--mono); text-transform: uppercase; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); }
  input:focus-visible, input:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button { padding: 4px 12px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:focus-visible, button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .ac-found { margin-top: 12px; padding-top: 12px; border-top: var(--border) solid var(--line); }
  .ac-found p { margin: 0 0 8px; }
  [role=alert] { margin: 8px 0 0; color: var(--warn); }
  [role=status] { margin: 8px 0 0; color: var(--muted); }
</style>

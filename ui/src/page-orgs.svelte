<script module>
  export const uses = ["members.list", "members.grant", "members.revoke"];
</script>

<script>
  import { onMount } from "svelte";
  import OrgsList from "plexus-ui:orgs-list";
  import { bus } from "plexus-ui/host";
  const b = bus();

  let rows = $state([]);
  let loaded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let scope = $state("");
  let kind = $state("principal");
  let name = $state("");
  let role = $state("viewer");

  function checked(result) {
    const refusal = result.events?.find(e => e.type === "error" || e.type === "refused");
    if (!result.ok || refusal) throw new Error(refusal?.message || result.message || "Request refused");
    return result.events || [];
  }

  async function readGrants() {
    loaded = false;
    const events = checked(await b.call("members.list", {}));
    rows = events.filter(e => e.type === "grant").map(e => e.grant);
    loaded = true;
  }

  async function refresh() {
    busy = true;
    error = "";
    try { await readGrants(); }
    catch (e) { error = e.message; }
    finally { busy = false; }
  }

  async function change(send, expected) {
    if (busy) return;
    busy = true;
    error = "";
    notice = "";
    try {
      const events = checked(await send());
      const ack = events.find(e => e.type === expected);
      if (!ack) throw new Error("The server did not confirm the change. Refresh to check.");
      notice = expected === "grant" ? "Grant saved." : ack.existed ? "Grant revoked." : "Grant was already absent.";
      await readGrants();
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  function grant(event) {
    event.preventDefault();
    const subject = kind === "everyone" ? { everyone: true } : { [kind]: name.trim() };
    change(() => b.call("members.grant", { ...subject, scope: scope.trim(), role }), "grant");
  }

  function revoke(row) {
    const p = row.principal;
    const subject = p === "everyone" ? { everyone: true }
      : p.startsWith("team:") ? { team: p.slice(5) } : { principal: p };
    change(() => b.call("members.revoke", { ...subject, scope: row.scope }), "revoked");
  }

  onMount(() => { refresh(); });
</script>

<section class="page page-orgs">
  <div data-slot="top" data-here="orgs"></div>
  <header class="page-title"><h1>organizations</h1></header>
  <OrgsList/>
  <section aria-label="Permissions" data-surface="permissions">
  <header><h2>Permissions</h2><button disabled={busy} onclick={refresh}>Refresh</button></header>
  <p>Manage role grants on the scopes you administer.</p>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if notice}<p role="status">{notice}</p>{/if}
  {#if loaded}
    <form onsubmit={grant}>
      <label>Scope<input required placeholder="hypermemetic:LAYERS" bind:value={scope} /></label>
      <label>Grant to<select bind:value={kind}><option value="principal">Principal</option><option value="team">Team</option><option value="everyone">Everyone signed in</option></select></label>
      {#if kind !== "everyone"}
        <label>{kind === "team" ? "Team name" : "Principal ID"}<input required bind:value={name} /></label>
      {/if}
      <label>Role<select bind:value={role}>{#each ["viewer","editor","admin","deployer","chatter"] as r}<option value={r}>{r}</option>{/each}</select></label>
      <button disabled={busy || !scope.trim() || (kind !== "everyone" && !name.trim())}>Save grant</button>
    </form>
    {#if rows.length}
      <div class="table"><table><thead><tr><th>Scope</th><th>Principal or team</th><th>Role</th><th></th></tr></thead>
        <tbody>{#each rows as row}
          <tr><td>{row.scope}</td><td>{row.principal}</td><td>{row.role}</td>
          <td>{#if row.granted_by === "--admin"}Operator grant{:else}<button disabled={busy} onclick={() => revoke(row)}>Revoke</button>{/if}</td></tr>
        {/each}</tbody>
      </table></div>
    {:else}<p>No grants to display.</p>{/if}
  {:else if busy}<p role="status">Loading grants…</p>{/if}
</section>
  <div data-slot="palette"></div>
</section>

<style>
  [data-surface="permissions"] { max-width: 1180px; margin: 0 auto; padding: 0 24px 40px; }
  header, form { display: flex; align-items: end; gap: 12px; flex-wrap: wrap; }
  [data-surface="permissions"] header { align-items: center; }
  h2 { font: var(--weight-strong) 18px var(--font-display); margin: 0; }
  p, th { color: var(--muted); }
  label { display: grid; gap: 4px; }
  form { margin: 16px 0; }
  input, select, button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { cursor: pointer; }
  .table { overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; text-align: left; }
  td, th { padding: 6px; border-bottom: var(--border) solid var(--line); overflow-wrap: anywhere; }
  [role=alert] { color: var(--warn); }
  .page-orgs { min-height: 100vh; min-height: 100dvh; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-title { max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
</style>


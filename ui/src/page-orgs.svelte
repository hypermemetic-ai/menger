<script module>
  export const uses = ["members.directory", "members.set_access", "members.public_key"];
</script>

<script>
  import OrgsList from "plexus-ui:orgs-list";
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";
  const b = bus();

  let rows = $state([]);
  let loaded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let scope = $state("");
  let kind = $state("member");
  let selected = $state("");
  let revealed = $state({});
  const members = $derived([...new Map(rows.map(row => [row.member, row])).values()]);
  const label = row => row.names.join(" / ") || "Unnamed member";
  // The suffix belongs to the opaque directory ID. It distinguishes namesakes.
  const description = row => label(row) + " · " + row.member.slice(0, 8);
  let name = $state("");
  let role = $state("viewer");

  function checked(result) {
    const refusal = result.events?.find(e => e.type === "error" || e.type === "refused");
    if (!result.ok || refusal) throw new Error(refusal?.message || result.message || "Request refused");
    return result.events || [];
  }

  async function readGrants() {
    loaded = false;
    revealed = {};
    const events = checked(await b.call("members.directory", {}));
    rows = events.filter(e => e.type === "entry");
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
      notice = expected === "saved" ? "Grant saved." : ack.existed ? "Grant revoked." : "Grant was already absent.";
      await readGrants();
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  function grant(event) {
    event.preventDefault();
    const subject = kind === "member" ? { member: selected } : {
      new: kind === "everyone" ? "everyone" : kind === "team" ? "team:" + name.trim() : name.trim()
    };
    change(() => b.call("members.set_access", { subject, scope: scope.trim(), role }), "saved");
  }

  function revoke(row) {
    change(() => b.call("members.set_access", { subject: { member: row.member }, scope: row.scope }), "removed");
  }

  async function reveal(row) {
    if (revealed[row.member]) {
      delete revealed[row.member];
      return;
    }
    busy = true;
    error = "";
    try {
      const events = checked(await b.call("members.public_key", { member: row.member }));
      const key = events.find(e => e.type === "public_key");
      if (!key) throw new Error("No public key returned.");
      revealed[row.member] = key.principal;
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  const onPermissions = () => location.hash.split("?")[0] === "#/permissions";
  let permissions = $state(onPermissions());
  onMount(() => {
    function followRoute() {
      permissions = onPermissions();
      if (permissions) refresh();
    }
    if (permissions) refresh();
    window.addEventListener("hashchange", followRoute);
    return () => window.removeEventListener("hashchange", followRoute);
  });
</script>

{#if permissions}
<main class="page-orgs" data-surface="permissions">
  <nav><a href="#/orgs">Organizations</a></nav>
  <header><h1>Permissions</h1><button disabled={busy} onclick={refresh}>Refresh</button></header>
  <p>Manage role grants on the scopes you administer.</p>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if notice}<p role="status">{notice}</p>{/if}
  {#if loaded}
    <form onsubmit={grant}>
      <label>Scope<input required placeholder="hypermemetic:LAYERS" bind:value={scope} /></label>
      <label>Grant to<select bind:value={kind}><option value="member">Known member</option><option value="principal">New principal ID</option><option value="team">Team</option><option value="everyone">Everyone signed in</option></select></label>
      {#if kind === "member"}
        <label>Member<select aria-label="Member" bind:value={selected}><option value="">Choose a member</option>{#each members as row}<option value={row.member}>{description(row)}</option>{/each}</select></label>
      {:else if kind !== "everyone"}
        <label>{kind === "team" ? "Team name" : "Principal ID"}<input required bind:value={name} /></label>
      {/if}
      <label>Role<select bind:value={role}>{#each ["viewer","editor","admin","deployer","chatter"] as r}<option value={r}>{r}</option>{/each}</select></label>
      <button disabled={busy || !scope.trim() || (kind === "member" ? !selected : kind !== "everyone" && !name.trim())}>Save grant</button>
    </form>
    {#if rows.length}
      <div class="table"><table><thead><tr><th>Scope</th><th>Principal or team</th><th>Role</th><th></th></tr></thead>
        <tbody>{#each rows as row}
          <tr><td>{row.scope}</td><td>{description(row)}
            {#if row.has_key}
              <button disabled={busy} onclick={() => reveal(row)}>{revealed[row.member] ? "Hide public key" : "Show public key"}</button>
              {#if revealed[row.member]}<code>{revealed[row.member]}</code>{/if}
            {/if}</td><td>{row.role}</td>
          <td>{#if row.operator}Operator grant{:else}<button disabled={busy} onclick={() => revoke(row)}>Revoke</button>{/if}</td></tr>
        {/each}</tbody>
      </table></div>
    {:else}<p>No grants to display.</p>{/if}
  {:else if busy}<p role="status">Loading grants…</p>{/if}

</main>
{:else}
<section class="page page-orgs">
  <div data-slot="top" data-here="orgs"></div>
  <header class="page-title"><h1>organizations</h1><a href="#/permissions">Manage permissions</a></header>
  <OrgsList/>
  <div data-slot="palette"></div>
</section>
{/if}

<style>
  [data-surface="permissions"] { max-width: 1180px; margin: 0 auto; padding: 24px 24px 40px; }
  header, form { display: flex; align-items: end; gap: 12px; flex-wrap: wrap; }
  [data-surface="permissions"] header { align-items: center; }
  [data-surface="permissions"] h1 { font: var(--weight-strong) 18px var(--font-display); margin: 0; }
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
  nav { margin-bottom: 16px; }
  a { color: var(--accent); }
  code { display: block; overflow-wrap: anywhere; }
  .page-title { max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title a { color: var(--accent); }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
</style>

<script module>
  export const uses = ["members.directory", "members.set_access", "members.public_key", "orgs.list", "tickets.nav.groups"];
</script>

<script>
  import OrgsList from "plexus-ui:orgs-list";
  import { onMount } from "svelte";
  import TicketPicker from "./ticket-picker.svelte";
  import { bus, live } from "plexus-ui/host";
  const b = bus();

  let rows = $state([]);
  let loaded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let revealed = $state({});
  let adding = $state(null);
  let org = $state("");
  let extent = $state("organization");
  let target = $state("");
  const orgs = live({ snapshot: "orgs.list", params: {}, key: "name", when: () => adding !== null });
  const groups = live({ snapshot: "tickets.nav.groups", params: {}, key: "shortcode",
    when: () => adding !== null && !!org && org !== "*" && extent === "shortcode" });
  const shortcodes = $derived(groups.rows.filter(g => g.address?.startsWith(org + ":")));
  const addScope = $derived.by(() => {
    if (org === "*") return "*";
    if (!org || !orgs.rows.some(o => o.name === org)) return "";
    if (extent === "organization") return org + ":";
    if (!target.startsWith(org + ":")) return "";
    return extent === "subtree" ? "under " + target : target;
  });
  function selectOrg(value) {
    org = value;
    extent = "organization";
    target = "";
  }
  function selectExtent(value) {
    extent = value;
    target = "";
  }
  let addRole = $state("viewer");
  let newKind = $state("principal");
  let newName = $state("");
  const roles = ["viewer", "editor", "admin", "deployer", "chatter"];
  const members = $derived.by(() => {
    const groups = new Map();
    for (const row of rows) {
      if (!groups.has(row.member)) groups.set(row.member, { ...row, grants: [] });
      groups.get(row.member).grants.push(row);
    }
    return [...groups.values()];
  });
  const label = member => member.names[0] ?? (member.has_key ? "Unnamed key" : "Unnamed member");
  function startAdding(member) {
    adding = adding === member ? null : member;
    selectOrg("");
    addRole = "viewer";
    newName = "";
  }

  function checked(result) {
    const refusal = result.events?.find(e => e.type === "error" || e.type === "refused");
    if (!result.ok || refusal) throw new Error(refusal?.message || result.message || "Request refused");
    return result.events || [];
  }

  async function readGrants() {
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

  function save(subject, scope, role) {
    return change(() => b.call("members.set_access", { subject, scope: scope.trim(), role }), "saved");
  }

  async function addGrant(event, member) {
    event.preventDefault();
    if (busy || !addScope) return;
    const subject = member ? { member } : {
      new: newKind === "everyone" ? "everyone" : newKind === "team" ? "team:" + newName.trim() : newName.trim()
    };
    await save(subject, addScope, addRole);
    if (!error) adding = null;
  }

  function setRole(event, grant) {
    const next = event.currentTarget.value;
    event.currentTarget.value = grant.role;
    save({ member: grant.member }, grant.scope, next);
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
  {#if error}<p role="alert">{error}</p>{/if}
  {#if notice}<p role="status">{notice}</p>{/if}
  {#snippet grantForm(member)}
    <form onsubmit={e => addGrant(e, member)}>
      {#if !member}
        <label>Grant to<select bind:value={newKind}><option value="principal">Principal</option><option value="team">Team</option><option value="everyone">Everyone signed in</option></select></label>
        {#if newKind !== "everyone"}<label>{newKind === "team" ? "Team name" : "Principal ID"}<input required bind:value={newName}/></label>{/if}
      {/if}
      <fieldset>
        <legend>Scope</legend>
        <label>Organization<select aria-label="Organization" required value={org} onchange={e => selectOrg(e.currentTarget.value)}>
          <option value="" disabled>Choose an organization</option>
          {#each orgs.rows.filter(o => o.name) as o (o.name)}<option value={o.name}>{o.name}</option>{/each}
          <option value="*">All organizations (*)</option>
        </select></label>
        {#if orgs.status === "error" || orgs.status === "refused"}<p role="alert">{orgs.message}</p>{/if}
        {#if org && org !== "*"}
          <label>Applies to<select aria-label="Applies to" value={extent} onchange={e => selectExtent(e.currentTarget.value)}>
            <option value="organization">Whole organization</option>
            <option value="shortcode">Shortcode</option>
            <option value="ticket">One ticket</option>
            <option value="subtree">Ticket and descendants</option>
          </select></label>
          {#if extent === "shortcode"}
            <label>Shortcode<select aria-label="Shortcode" required bind:value={target}>
              <option value="" disabled>Choose a shortcode</option>
              {#each shortcodes as g (g.shortcode)}<option value={g.address}>{g.address.slice(org.length + 1)}</option>{/each}
            </select></label>
            {#if groups.status === "live" && !shortcodes.length}<span>No visible shortcodes</span>{/if}
            {#if groups.status === "error" || groups.status === "refused"}<p role="alert">{groups.message}</p>{/if}
          {:else if extent === "ticket" || extent === "subtree"}
            {#key [org, extent].join(":")}
              <TicketPicker name="scope-ticket" label="Find a ticket" {org} onquery={() => target = ""} onpicked={hit => target = hit.address}/>
            {/key}
          {/if}
        {/if}
        {#if addScope}<output aria-label="Grant scope">{addScope}</output>{/if}
      </fieldset>
      <label>Role<select bind:value={addRole}>{#each roles as role}<option>{role}</option>{/each}</select></label>
      <button disabled={busy || !addScope.trim() || (!member && newKind !== "everyone" && !newName.trim())}>Save grant</button>
      <button type="button" onclick={() => adding = null}>Cancel</button>
    </form>
  {/snippet}
  {#if loaded}
    {#each members as member (member.member)}
      <section class="member" data-member={member.member} aria-label={label(member)}>
        <header>
          <h2>{label(member)}</h2>
          {#if !member.names.length || members.some(m => m.member !== member.member && label(m) === label(member))}
            <small title="Directory ID">{member.member.slice(0, 8)}</small>
          {/if}
          {#if member.has_key}
            <button class="key" disabled={busy} aria-expanded={!!revealed[member.member]} onclick={() => reveal(member)}>{revealed[member.member] ? "Hide public key" : "Show public key"}</button>
          {/if}
        </header>
        {#if revealed[member.member]}<code>{revealed[member.member]}</code>{/if}
        {#if member.names.length > 1}
          <details><summary>Activity names ({member.names.length})</summary>
            <ul>{#each member.names as alias}<li>{alias}</li>{/each}</ul>
          </details>
        {/if}
        <table aria-label={"Permissions for " + label(member)}>
          <thead><tr><th>Scope</th><th>Role</th><th><span class="sr-only">Actions</span></th></tr></thead>
          <tbody>{#each member.grants as grant}
            <tr><td>{grant.scope}</td>
              {#if grant.operator}
                <td>{grant.role}</td><td>Operator grant</td>
              {:else}
                <td>
                  <select aria-label={"Role on " + grant.scope} value={grant.role} disabled={busy}
                    onchange={event => setRole(event, grant)}>
                    {#each roles as role}<option value={role}>{role}</option>{/each}
                  </select>
                </td>
                <td><button disabled={busy} onclick={() => revoke(grant)}>Revoke</button></td>
              {/if}
            </tr>
          {/each}</tbody>
        </table>
        {#if adding === member.member}
          {@render grantForm(member.member)}
        {:else}
          <button disabled={busy} onclick={() => startAdding(member.member)}>Add scope</button>
        {/if}
      </section>
    {:else}<p>No grants to display.</p>{/each}
    {#if adding === "new"}{@render grantForm(null)}
    {:else}<button disabled={busy} onclick={() => startAdding("new")}>Grant access to someone new</button>{/if}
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
  fieldset { display: flex; flex-wrap: wrap; align-items: end; gap: 10px; min-width: 0; margin: 0; padding: 8px 12px; border: var(--border) solid var(--line); border-radius: var(--radius); }
  fieldset select { max-width: 100%; }
  output { flex-basis: 100%; overflow-wrap: anywhere; color: var(--muted); }
  input, select, button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { cursor: pointer; }
  .member { margin-block: 14px; padding: 14px; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--panel); }
  .member h2 { margin: 0; font-size: 16px; overflow-wrap: anywhere; }
  .member details, .member code { margin-top: 8px; }
  .member summary { color: var(--muted); cursor: pointer; }
  .member ul { display: flex; gap: 4px 12px; flex-wrap: wrap; padding: 0; list-style: none; }
  .member li { overflow-wrap: anywhere; }
  .member table { table-layout: fixed; margin: 12px 0; }
  .member th:first-child { width: 48%; }
  .member select { max-width: 100%; }
  .member .key { margin-left: auto; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  @media (max-width: 600px) {
    [data-surface="permissions"] { padding: 12px; }
    .member { padding: 10px; }
    .member th:first-child { width: 36%; }
  }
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

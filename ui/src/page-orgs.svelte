<script module>
  export const uses = ["members.directory", "members.set_access", "members.public_key", "members.pairing", "orgs.list", "tickets.nav.groups", "tickets.find"];
</script>

<script>
  import OrgsList from "plexus-ui:orgs-list";
  import { onMount, tick } from "svelte";
  import { memberLabel, signIn } from "./member-words.svelte";
  import SearchSelect from "./search-select.svelte";
  import GrantEditor, { ROLES, checked, setAccess as setAccessOf } from "./grant-editor.svelte";
  import AccessRequests from "./access-requests.svelte";
  import AccessAsk from "./access-ask.svelte";
  import AgentConnect from "./agent-connect.svelte";
  import { bus } from "plexus-ui/host";
  const b = bus();

  let rows = $state([]);
  let loaded = $state(false);
  // ACCESS-67: whether the viewer administers anything — the directory answers an admin alone; a
  // refusal by the gate means a person who sees no grants, only how to ask for a role.
  let admin = $state(null);
  let reloads = $state(0);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let revealed = $state({});
  let formMember = $state(null);
  let editing = $state(null);
  // ACCESS-74: the editor is grant-editor's; this page says which grant it opens on, and where.
  let focusScope = $state(false);
  let grantName = $state("");
  const roles = ROLES;
  const members = $derived.by(() => {
    const groups = new Map();
    for (const row of rows) {
      if (!groups.has(row.member)) groups.set(row.member, { ...row, names:row.names ?? [], grants: [] });
      if(row.type!=="registered")groups.get(row.member).grants.push(row);
    }
    return [...groups.values()];
  });
  // ACCESS-69's words for a member and how they sign in, shared with the users page (ACCESS-71: member-words).
  const label = memberLabel;
  function startAdding(member) {
    error = "";
    notice = "";
    editing = null;
    focusScope = false;
    grantName = "";
    formMember = member;
  }

  function startEditing(grant, focus = false) {
    startAdding(grant.member);
    editing = grant;
    focusScope = focus;
  }

  function editScope(grant) {
    startEditing(grant, true);
  }

  function closeForm() {
    formMember = null;
    editing = null;
  }

  async function readGrants() {
    revealed = {};
    const result = await b.call("members.directory", {});
    if (!result.ok && !result.events?.length && /^needs members\.directory\b/.test(result.message ?? "")) {
      admin = false;
      rows = [];
      loaded = true;
      return;
    }
    const events = checked(result);
    admin = true;
    rows = events.filter(e => e.type === "entry" || e.type === "registered");
    loaded = true;
  }

  async function refresh() {
    busy = true;
    error = "";
    try { await readGrants(); }
    catch (e) { error = e.message; }
    finally { busy = false; }
  }

  const setAccess = (subject, scope, role) => setAccessOf(b, subject, scope, role);

  async function change(write) {
    if (busy) return false;
    busy = true;
    error = "";
    notice = "";
    try { notice = await write(); }
    catch (e) { error = e.message; }
    try { await readGrants(); }
    catch (e) { error = [error, "Refresh permissions to check the current grants.", e.message].filter(Boolean).join(" "); }
    finally { busy = false; }
    return !error;
  }

  function save(subject, scope, role) {
    return change(async () => {
      await setAccess(subject, scope, role);
      return "Grant saved.";
    });
  }

  /** grant-editor's word that a write went: the form closes; a scope moved off a grant that is still there is said. */
  function saved({ moved, stored, original }, member) {
    closeForm();
    if (moved && rows.some(g => g.member === member && g.scope === original.scope)) {
      notice = "Saved the grant on " + stored + ". A grant remains on " + original.scope + ".";
    }
  }

  function revoke(row) {
    change(async () => {
      const ack = await setAccess({ member: row.member }, row.scope);
      return ack.existed ? "Grant revoked." : "Grant was already absent.";
    });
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
  // ACCESS-71: the address may name a member (`?member=<id>`, the users page's row): the page opens
  // at their card, marked; or a person waiting (`?grant=<principal>`): the form to grant them opens.
  const asked = name => new URLSearchParams(location.hash.split("?")[1] ?? "").get(name);
  let marked = $state(asked("member"));
  let panel = $state(null);
  async function openAsked() {
    marked = asked("member");
    const principal = asked("grant");
    await refresh();
    if (principal) {
      startAdding("new");
      grantName = principal;
    }
    await tick();
    if (marked) panel?.querySelector(`[data-member="${CSS.escape(marked)}"]`)?.scrollIntoView({ block: "start" });
  }
  onMount(() => {
    function followRoute() {
      permissions = onPermissions();
      if (permissions) openAsked();
    }
    if (permissions) openAsked();
    window.addEventListener("hashchange", followRoute);
    return () => window.removeEventListener("hashchange", followRoute);
  });
</script>

{#if permissions}
<main class="page-orgs" data-surface="permissions" bind:this={panel}>
  <nav><a href="#/orgs">Organizations</a><a href="#/users">Users</a></nav>
  <header><h1>Permissions</h1><button disabled={busy} onclick={() => { reloads++; refresh(); }}>Refresh</button></header>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if notice}<p role="status">{notice}</p>{/if}
  {#snippet grantForm(member)}
    {#key (editing ? editing.scope : "") + "|" + grantName}
      <GrantEditor member={member} grant={editing} focus={focusScope} name={grantName} run={change} disabled={busy}
        onsaved={info => saved(info, member)} oncancel={closeForm}/>
    {/key}
  {/snippet}
  {#if loaded && admin === false}
    {#key reloads}<AccessAsk/>{/key}
  {:else if loaded}
    {#key reloads}<AccessRequests names={Object.fromEntries(members.map(m => [m.member, label(m)]))} ondecided={() => readGrants().catch(e => { error = e.message; })}/>{/key}
    {#each members as member (member.member)}
      <section class="member" data-member={member.member} aria-label={label(member)} data-marked={marked === member.member ? "" : null} aria-current={marked === member.member ? "true" : null}>
        <header>
          <h2>{label(member)}</h2>
          {#if !member.names.length || members.some(m => m.member !== member.member && label(m) === label(member))}
            <small title="Directory ID">{member.member.slice(0, 8)}</small>
          {/if}
          {#if member.has_key}
            <button class="key" disabled={busy} aria-expanded={!!revealed[member.member]} onclick={() => reveal(member)}>{revealed[member.member] ? "Hide public key" : "Show public key"}</button>
          {/if}
        </header>
        {#if signIn(member)}
          {@const who = signIn(member)}
          <dl class="who" data-surface="member-sign-in" aria-label={"How " + label(member) + " signs in"}>
            {#if who.username}<div><dt>Username</dt><dd data-field="username">{who.username}</dd></div>{/if}
            {#if who.email}<div><dt>Email</dt><dd data-field="email">{who.email}</dd></div>{/if}
            {#if who.how}<div><dt>Signs in with</dt><dd data-field="sign-in">{who.how}</dd></div>{/if}
          </dl>
        {/if}
        {#if revealed[member.member]}<code>{revealed[member.member]}</code>{/if}
        {#if member.names.length > 1}
          <details><summary>Activity names ({member.names.length})</summary>
            <ul>{#each member.names as alias}<li>{alias}</li>{/each}</ul>
          </details>
        {/if}
        <table aria-label={"Permissions for " + label(member)}>
          <thead><tr><th>Scope</th><th>Role</th><th><span class="sr-only">Actions</span></th></tr></thead>
          <tbody>{#each member.grants as grant}
            {@const isEditing = !grant.operator && editing?.member === grant.member && editing.scope === grant.scope}
            <tr><td>
              {#if grant.operator}{grant.scope}
              {:else}
                <button type="button" class="scope" aria-label={"Edit scope " + grant.scope} aria-expanded={isEditing}
                  disabled={busy} onclick={() => isEditing ? closeForm() : editScope(grant)}>{grant.scope}</button>
              {/if}
            </td>
              {#if grant.operator}
                <td>{grant.role}</td><td>Operator grant</td>
              {:else}
                <td>
                  <SearchSelect label={"Role on " + grant.scope} value={grant.role} options={roles} disabled={busy || isEditing}
                    onpick={role => save({ member: grant.member }, grant.scope, role)}/>
                </td>
                <td><div class="actions"><button disabled={busy || isEditing} onclick={() => startEditing(grant)}>Edit</button>
                  <button disabled={busy || isEditing} onclick={() => revoke(grant)}>Revoke</button></div></td>
              {/if}
            </tr>
            {#if isEditing}
              <tr><td colspan="3">{@render grantForm(member.member)}</td></tr>
            {/if}
          {/each}</tbody>
        </table>
        {#if formMember === member.member && !editing}
          {@render grantForm(member.member)}
        {:else}
          <button disabled={busy} onclick={() => startAdding(member.member)}>Add scope</button>
        {/if}
      </section>
    {:else}<p>No grants to display.</p>{/each}
    {#if formMember === "new"}{@render grantForm(null)}
    {:else}<button disabled={busy} onclick={() => startAdding("new")}>Grant access to someone new</button>{/if}
    <AgentConnect run={change} disabled={busy}/>
    {#key reloads}<AccessAsk/>{/key}
  {:else if busy}<p role="status">Loading grants…</p>{/if}

</main>
{:else}
<section class="page page-orgs">
  <header class="page-title"><h1>organizations</h1><a href="#/permissions">Manage permissions</a></header>
  <OrgsList/>
  <div data-slot="palette"></div>
</section>
{/if}

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  [data-surface="permissions"] { max-width: 1180px; margin: 0 auto; padding: 24px 24px 40px; }
  header { display: flex; align-items: end; gap: 12px; flex-wrap: wrap; }
  [data-surface="permissions"] header { align-items: center; }
  [data-surface="permissions"] h1 { font: var(--weight-strong) 18px var(--font-display); margin: 0; }
  p, th { color: var(--muted); }
  button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { cursor: pointer; }
  .member { margin-block: 14px; padding: 14px; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--panel); }
  .member h2 { margin: 0; font-size: 16px; overflow-wrap: anywhere; }
  .member details, .member code { margin-top: 8px; }
  .who { display: flex; flex-wrap: wrap; gap: 4px 20px; margin: 8px 0 0; }
  .who div { display: flex; gap: 6px; min-width: 0; }
  .who dt { color: var(--muted); }
  .who dd { margin: 0; overflow-wrap: anywhere; }
  .member summary { color: var(--muted); cursor: pointer; }
  .member ul { display: flex; gap: 4px 12px; flex-wrap: wrap; padding: 0; list-style: none; }
  .member li { overflow-wrap: anywhere; }
  .member table { table-layout: fixed; margin: 12px 0; }
  .member th:first-child { width: 48%; }
  .scope { max-width: 100%; text-align: left; overflow-wrap: anywhere; color: var(--accent); text-decoration: underline; text-underline-offset: 2px; }
  .actions { display: flex; flex-wrap: wrap; gap: 4px; }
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
  .page-orgs { min-height: 100vh; min-height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  nav { display: flex; gap: 14px; margin-bottom: 16px; }
  .member[data-marked] { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); scroll-margin-top: 16px; }
  a { color: var(--accent); }
  code { display: block; overflow-wrap: anywhere; }
  .page-title { max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title a { color: var(--accent); }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
</style>

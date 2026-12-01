<script module>
  export const uses = ["members.directory", "members.set_access", "members.public_key", "orgs.list", "tickets.nav.groups", "tickets.find"];
</script>

<script>
  import OrgsList from "plexus-ui:orgs-list";
  import { onMount, tick } from "svelte";
  import { organizationChoices } from "./orgs-list.svelte";
  import { memberLabel, signIn } from "./member-words.svelte";
  import SearchSelect from "./search-select.svelte";
  import TicketPicker from "./ticket-picker.svelte";
  import AccessRequests from "./access-requests.svelte";
  import AccessAsk from "./access-ask.svelte";
  import { bus, live } from "plexus-ui/host";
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
  let grantEditor = $state(null);
  let ticketId = $state("");
  let org = $state("");
  let extent = $state("organization");
  let target = $state("");
  const orgs = live({ snapshot: "orgs.list", params: {}, key: "name", when: () => formMember !== null });
  const groups = live({ snapshot: "tickets.nav.groups", params: {}, key: "shortcode",
    when: () => formMember !== null && !!org && org !== "*" && extent === "shortcode" });
  const shortcodes = $derived(groups.rows.filter(g => g.address?.startsWith(org + ":")));
  const shortcodeChoices = $derived.by(() => {
    const choices = shortcodes.map(g => ({ value: org + ":" + g.shortcode, label: g.address.slice(org.length + 1) }));
    // A grant can name a shortcode before it has any tickets to list.
    if (target && editing?.scope === target && !choices.some(c => c.value === target)) {
      choices.push({ value: target, label: target.slice(org.length + 1) });
    }
    return choices;
  });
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
    ticketId = "";
  }
  function selectExtent(value) {
    extent = value;
    target = "";
    ticketId = "";
  }
  let addRole = $state("viewer");
  let newKind = $state("principal");
  let newName = $state("");
  const roles = ["viewer", "editor", "admin", "deployer", "chatter", "agent_user"];
  const members = $derived.by(() => {
    const groups = new Map();
    for (const row of rows) {
      if (!groups.has(row.member)) groups.set(row.member, { ...row, grants: [] });
      groups.get(row.member).grants.push(row);
    }
    return [...groups.values()];
  });
  // ACCESS-69's words for a member and how they sign in, shared with the users page (ACCESS-71: member-words).
  const label = memberLabel;
  function startAdding(member) {
    error = "";
    notice = "";
    editing = null;
    formMember = member;
    selectOrg("");
    addRole = "viewer";
    newName = "";
  }

  async function startEditing(grant) {
    startAdding(grant.member);
    editing = grant;
    addRole = grant.role;
    if (grant.scope === "*") { selectOrg("*"); return; }
    if (grant.scope.includes(":")) {
      const [name, code] = grant.scope.split(":");
      selectOrg(name);
      if (code) { selectExtent("shortcode"); target = grant.scope; }
      return;
    }
    // The directory stores a ticket scope by ID. Look up just its address.
    const subtree = grant.scope.startsWith("under ");
    const id = subtree ? grant.scope.slice(6) : grant.scope;
    busy = true;
    try {
      const events = checked(await b.call("tickets.find", { query: id, order: "recent", fields: ["id", "address"], limit: 1 }));
      const hit = events.flatMap(e => e.items ?? [e]).map(e => e.summary).find(t => t?.id === id);
      if (!hit?.address) throw new Error("Choose a new scope to replace " + grant.scope + ".");
      selectOrg(hit.address.split(":")[0]);
      selectExtent(subtree ? "subtree" : "ticket");
      target = hit.address;
      ticketId = id;
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  async function editScope(grant) {
    await startEditing(grant);
    await tick();
    const field = !org || extent === "organization" ? "scope-org" : extent === "shortcode" ? "scope-code" : "scope-ticket";
    grantEditor?.querySelector(`[data-field="${field}"]`)?.focus();
  }

  function closeForm() {
    formMember = null;
    editing = null;
  }

  function checked(result) {
    const refusal = result.events?.find(e => e.type === "error" || e.type === "refused");
    if (!result.ok || refusal) throw new Error(refusal?.message || result.message || "Request refused");
    return result.events || [];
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

  async function setAccess(subject, scope, role) {
    const expected = role ? "saved" : "removed";
    const events = checked(await b.call("members.set_access", { subject, scope, ...(role ? { role } : {}) }));
    const ack = events.find(e => e.type === expected);
    if (!ack) throw new Error("The server did not confirm the change. Refresh to check.");
    return ack;
  }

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

  async function submitGrant(event, member) {
    event.preventDefault();
    if (busy || !addScope) return;
    const subject = member ? { member } : {
      new: newKind === "everyone" ? "everyone" : newKind === "team" ? "team:" + newName.trim() : newName.trim()
    };
    const original = editing;
    const destination = addScope;
    const stored = ticketId ? (extent === "subtree" ? "under " : "") + ticketId : destination;
    const role = addRole;
    if (!original) {
      if (await save(subject, destination, role)) closeForm();
      return;
    }
    const moved = stored !== original.scope;
    const ok = await change(async () => {
      await readGrants();
      const grants = rows.filter(g => g.member === member);
      if (!grants.some(g => !g.operator && g.scope === original.scope && g.role === original.role)) {
        closeForm();
        throw new Error("The original grant changed. Open its current row to edit it.");
      }
      if (moved && grants.some(g => g.scope === stored)) {
        throw new Error("This member already has a grant on " + stored + ". Edit that row or choose another scope.");
      }
      await setAccess(subject, destination, role);
      if (moved) {
        try { await setAccess(subject, original.scope); }
        catch (e) {
          closeForm();
          throw new Error("Saved the grant on " + stored + ". Removal of the grant on " + original.scope + " was not confirmed. " + e.message);
        }
      }
      return "Grant updated.";
    });
    if (ok) {
      closeForm();
      if (moved && rows.some(g => g.member === member && g.scope === original.scope)) {
        notice = "Saved the grant on " + stored + ". A grant remains on " + original.scope + ".";
      }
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
      newKind = "principal";
      newName = principal;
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
    <form bind:this={grantEditor} aria-label={editing ? "Edit permission on " + editing.scope : "Add permission"} onsubmit={e => submitGrant(e, member)}>
      {#if !member}
        <div class="field">Grant to<SearchSelect label="Grant to" options={[{value: "principal", label: "Principal"}, {value: "team", label: "Team"}, {value: "everyone", label: "Everyone signed in"}]} bind:value={newKind}/></div>
        {#if newKind !== "everyone"}<label>{newKind === "team" ? "Team name" : "Principal ID"}<input required bind:value={newName}/></label>{/if}
      {/if}
      <fieldset disabled={busy}>
        <legend>Scope</legend>
        <div class="field">Organization<SearchSelect field="scope-org" label="Organization" placeholder="Choose an organization" value={org} onpick={selectOrg}
          options={organizationChoices(orgs.rows, { value: "*", label: "All organizations (*)" })}/></div>
        {#if orgs.status === "error" || orgs.status === "refused"}<p role="alert">{orgs.message}</p>{/if}
        {#if org && org !== "*"}
          <div class="field">Applies to<SearchSelect label="Applies to" value={extent} onpick={selectExtent} options={[
            { value: "organization", label: "Whole organization" }, { value: "shortcode", label: "Shortcode" },
            { value: "ticket", label: "One ticket" }, { value: "subtree", label: "Ticket and descendants" }]}/></div>
          {#if extent === "shortcode"}
            <div class="field">Shortcode<SearchSelect field="scope-code" label="Shortcode" placeholder="Choose a shortcode" bind:value={target}
              options={shortcodeChoices}/></div>
            {#if groups.status === "live" && !shortcodes.length}<span>No visible shortcodes</span>{/if}
            {#if groups.status === "error" || groups.status === "refused"}<p role="alert">{groups.message}</p>{/if}
          {:else if extent === "ticket" || extent === "subtree"}
            {#key [org, extent].join(":")}
              <TicketPicker name="scope-ticket" label="Find a ticket" {org} onquery={() => { target = ""; ticketId = ""; }} onpicked={hit => { target = hit.address; ticketId = hit.id; }}/>
            {/key}
          {/if}
        {/if}
        {#if addScope}<output aria-label="Grant scope">{addScope}</output>{/if}
      </fieldset>
      <div class="field">Role<SearchSelect label="Role" disabled={busy} options={roles} bind:value={addRole}/></div>
      <button disabled={busy || !addScope.trim() || (!member && newKind !== "everyone" && !newName.trim())}>{editing ? "Save changes" : "Save grant"}</button>
      <button type="button" disabled={busy} onclick={closeForm}>Cancel</button>
    </form>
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
    {#key reloads}<AccessAsk/>{/key}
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

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  [data-surface="permissions"] { max-width: 1180px; margin: 0 auto; padding: 24px 24px 40px; }
  header, form { display: flex; align-items: end; gap: 12px; flex-wrap: wrap; }
  [data-surface="permissions"] header { align-items: center; }
  [data-surface="permissions"] h1 { font: var(--weight-strong) 18px var(--font-display); margin: 0; }
  p, th { color: var(--muted); }
  label, .field { display: grid; gap: 4px; }
  form { margin: 16px 0; }
  fieldset { display: flex; flex-wrap: wrap; align-items: end; gap: 10px; min-width: 0; margin: 0; padding: 8px 12px; border: var(--border) solid var(--line); border-radius: var(--radius); }
  .field { min-width: 0; max-width: 100%; }
  output { flex-basis: 100%; overflow-wrap: anywhere; color: var(--muted); }
  input, button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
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
  .page-orgs { min-height: 100vh; min-height: 100dvh; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  nav { display: flex; gap: 14px; margin-bottom: 16px; }
  .member[data-marked] { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); scroll-margin-top: 16px; }
  a { color: var(--accent); }
  code { display: block; overflow-wrap: anywhere; }
  .page-title { max-width: 1180px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title a { color: var(--accent); }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
</style>

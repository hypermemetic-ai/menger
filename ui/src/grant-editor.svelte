<!-- ACCESS-74: the grant editor, one for the permissions page (page-orgs, #/permissions) and the
     users page (users-list, #/users) — moved whole out of page-orgs, where it was ACCESS-21's and
     ACCESS-69's form. Who (when new: a principal, a team or everyone signed in), the organization,
     how much of it (the whole of it, a shortcode, one ticket, a ticket and its descendants), the
     target, the role; a ticket scope the directory keeps by ID is read back into its address with
     `tickets.find`. It makes the `members.set_access` call itself and gives back the service's
     answer or its refusal, in the service's words; it never works out who may do what.

     Placed as a sibling (`import GrantEditor from "./grant-editor.svelte"`), its importer's `uses`
     carrying its calls:
       member   — the directory's member id, else null: a new grantee;
       grantee  — a new principal the editor sends and never shows (the users page's Waiting);
       name     — the principal the "Grant to" field opens with (page-orgs's `?grant=`);
       grant    — `{ member, scope, role }` being changed, else null: a new grant;
       focus    — put the focus on the scope's field once the grant is read back;
       label    — the form's name, else "Edit permission on <scope>" or "Add permission";
       run      — `run(write)`: the importer's runner (its busy, its words, its read of the
                  directory afterwards), answering whether it went; else the editor runs it and
                  says the outcome itself;
       disabled — the importer's busy;
       onsaved  — `onsaved({ moved, stored, original })` once a write is confirmed;
       oncancel — Cancel, or the grant gone from under it.
     `sample` (JSON text: `{ orgs, groups, member, grant }`) draws given rows and calls nothing, for
     the sheet; `sheet="loading"` the skeleton. -->
<script module>
  export const uses = ["members.directory", "members.set_access", "orgs.list", "tickets.nav.groups", "tickets.find"];
  export const ROLES = ["viewer", "editor", "admin", "deployer", "chatter", "agent_user"];

  /** A call's events, or the service's refusal thrown in its words. */
  export function checked(result) {
    const refusal = result.events?.find(e => e.type === "error" || e.type === "refused");
    if (!result.ok || refusal) throw new Error(refusal?.message || result.message || "Request refused");
    return result.events || [];
  }

  /** `members.set_access` — `role` sets the grant, none removes it — its `saved` or `removed` answer, else thrown. */
  export async function setAccess(b, subject, scope, role) {
    const expected = role ? "saved" : "removed";
    const events = checked(await b.call("members.set_access", { subject, scope, ...(role ? { role } : {}) }));
    const ack = events.find(e => e.type === expected);
    if (!ack) throw new Error("The server did not confirm the change. Refresh to check.");
    return ack;
  }
</script>

<script>
  import { onMount, tick } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { organizationChoices } from "./orgs-list.svelte";
  import SearchSelect from "./search-select.svelte";
  import TicketPicker from "./ticket-picker.svelte";

  let { member = null, grantee = null, name = "", grant = null, focus = false, label = null, run = null,
    disabled = false, onsaved = null, oncancel = null, sample = null, sheet = null } = $props();
  const b = bus();
  const given = sample != null ? JSON.parse(sample) : null;
  const who = $derived(member ?? given?.member ?? null);
  const original = $derived(grant ?? given?.grant ?? null);

  let form = $state(null);
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");
  let ticketId = $state("");
  let org = $state("");
  let extent = $state("organization");
  let target = $state("");
  let addRole = $state("viewer");
  let newKind = $state("principal");
  let newName = $state(name ?? "");
  const held = $derived(disabled || busy);

  const orgs = live({ snapshot: "orgs.list", params: {}, key: "name", when: () => given == null && sheet !== "loading" });
  const groups = live({ snapshot: "tickets.nav.groups", params: {}, key: "shortcode",
    when: () => given == null && !!org && org !== "*" && extent === "shortcode" });
  const orgRows = $derived(given ? (given.orgs ?? []).map(n => ({ name: n })) : orgs.rows);
  const groupRows = $derived(given ? given.groups ?? [] : groups.rows);
  const shortcodes = $derived(groupRows.filter(g => g.address?.startsWith(org + ":")));
  const shortcodeChoices = $derived.by(() => {
    const choices = shortcodes.map(g => ({ value: org + ":" + g.shortcode, label: g.address.slice(org.length + 1) }));
    // A grant can name a shortcode before it has any tickets to list.
    if (target && original?.scope === target && !choices.some(c => c.value === target)) {
      choices.push({ value: target, label: target.slice(org.length + 1) });
    }
    return choices;
  });
  const addScope = $derived.by(() => {
    if (org === "*") return "*";
    if (!org || !orgRows.some(o => o.name === org)) return "";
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

  /** The grant being changed, read back into the fields: its organization, extent and target. */
  async function readBack(g) {
    addRole = g.role;
    if (g.scope === "*") { selectOrg("*"); return; }
    if (g.scope.includes(":")) {
      const [orgName, code] = g.scope.split(":");
      selectOrg(orgName);
      if (code) { selectExtent("shortcode"); target = g.scope; }
      return;
    }
    // The directory stores a ticket scope by ID. Look up just its address.
    const subtree = g.scope.startsWith("under ");
    const id = subtree ? g.scope.slice(6) : g.scope;
    if (given) return;
    busy = true;
    try {
      const events = checked(await b.call("tickets.find", { query: id, order: "recent", fields: ["id", "address"], limit: 1 }));
      const hit = events.flatMap(e => e.items ?? [e]).map(e => e.summary).find(t => t?.id === id);
      if (!hit?.address) throw new Error("Choose a new scope to replace " + g.scope + ".");
      selectOrg(hit.address.split(":")[0]);
      selectExtent(subtree ? "subtree" : "ticket");
      target = hit.address;
      ticketId = id;
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  /** The write, run by the importer when it gives `run`, else here with its outcome said here. */
  async function go(write) {
    if (run) return run(write);
    if (busy) return false;
    busy = true;
    error = "";
    notice = "";
    try { notice = await write(); }
    catch (e) { error = e.message; }
    finally { busy = false; }
    return !error;
  }

  /** The member's grants as the directory answers them now. */
  async function grantsNow() {
    if (given) return given.grants ?? (original ? [original] : []);
    return checked(await b.call("members.directory", {})).filter(e => e.type === "entry" && e.member === who);
  }

  const write = (subject, scope, role) => given ? Promise.resolve({ type: role ? "saved" : "removed" }) : setAccess(b, subject, scope, role);

  async function submit(event) {
    event.preventDefault();
    if (held || !addScope) return;
    const subject = who ? { member: who } : grantee ? { new: grantee } : {
      new: newKind === "everyone" ? "everyone" : newKind === "team" ? "team:" + newName.trim() : newName.trim()
    };
    const before = original;
    const destination = addScope;
    const stored = ticketId ? (extent === "subtree" ? "under " : "") + ticketId : destination;
    const role = addRole;
    if (!before) {
      const ok = await go(async () => {
        await write(subject, destination, role);
        return "Grant saved.";
      });
      if (ok) onsaved?.({ moved: false, stored, original: null });
      return;
    }
    const moved = stored !== before.scope;
    const ok = await go(async () => {
      const grants = await grantsNow();
      if (!grants.some(g => !g.operator && g.scope === before.scope && g.role === before.role)) {
        oncancel?.();
        throw new Error("The original grant changed. Open its current row to edit it.");
      }
      if (moved && grants.some(g => g.scope === stored)) {
        throw new Error("This member already has a grant on " + stored + ". Edit that row or choose another scope.");
      }
      await write(subject, destination, role);
      if (moved) {
        try { await write(subject, before.scope); }
        catch (e) {
          oncancel?.();
          throw new Error("Saved the grant on " + stored + ". Removal of the grant on " + before.scope + " was not confirmed. " + e.message);
        }
      }
      return "Grant updated.";
    });
    if (ok) onsaved?.({ moved, stored, original: before });
  }

  onMount(async () => {
    if (sheet === "loading" || !original) return;
    await readBack(original);
    if (!focus) return;
    await tick();
    const field = !org || extent === "organization" ? "scope-org" : extent === "shortcode" ? "scope-code" : "scope-ticket";
    form?.querySelector(`[data-field="${field}"]`)?.focus();
  });
</script>

{#if sheet === "loading"}
  <div class="grant-editor" data-surface="grant-editor"><div class="skel"></div><div class="skel"></div></div>
{:else}
<form class="grant-editor" data-surface="grant-editor" bind:this={form} onsubmit={submit}
  aria-label={label ?? (original ? "Edit permission on " + original.scope : "Add permission")}>
  {#if !who && !grantee}
    <div class="field">Grant to<SearchSelect label="Grant to" options={[{value: "principal", label: "Principal"}, {value: "team", label: "Team"}, {value: "everyone", label: "Everyone signed in"}]} bind:value={newKind}/></div>
    {#if newKind !== "everyone"}<label>{newKind === "team" ? "Team name" : "Principal ID"}<input required bind:value={newName}/></label>{/if}
  {/if}
  <fieldset disabled={held}>
    <legend>Scope</legend>
    <div class="field">Organization<SearchSelect field="scope-org" label="Organization" placeholder="Choose an organization" value={org} onpick={selectOrg}
      options={organizationChoices(orgRows, { value: "*", label: "All organizations (*)" })}/></div>
    {#if orgs.status === "error" || orgs.status === "refused"}<p role="alert">{orgs.message}</p>{/if}
    {#if org && org !== "*"}
      <div class="field">Applies to<SearchSelect label="Applies to" value={extent} onpick={selectExtent} options={[
        { value: "organization", label: "Whole organization" }, { value: "shortcode", label: "Shortcode" },
        { value: "ticket", label: "One ticket" }, { value: "subtree", label: "Ticket and descendants" }]}/></div>
      {#if extent === "shortcode"}
        <div class="field">Shortcode<SearchSelect field="scope-code" label="Shortcode" placeholder="Choose a shortcode" bind:value={target}
          options={shortcodeChoices}/></div>
        {#if (given || groups.status === "live") && !shortcodes.length}<span>No visible shortcodes</span>{/if}
        {#if groups.status === "error" || groups.status === "refused"}<p role="alert">{groups.message}</p>{/if}
      {:else if extent === "ticket" || extent === "subtree"}
        {#key [org, extent].join(":")}
          <TicketPicker name="scope-ticket" label="Find a ticket" {org} onquery={() => { target = ""; ticketId = ""; }} onpicked={hit => { target = hit.address; ticketId = hit.id; }}/>
        {/key}
      {/if}
    {/if}
    {#if addScope}<output aria-label="Grant scope">{addScope}</output>{/if}
  </fieldset>
  <div class="field">Role<SearchSelect label="Role" disabled={held} options={ROLES} bind:value={addRole}/></div>
  <button data-action="save-grant" disabled={held || !addScope.trim() || (!who && !grantee && newKind !== "everyone" && !newName.trim())}>{original ? "Save changes" : "Save grant"}</button>
  <button type="button" data-action="cancel-grant" disabled={held} onclick={() => oncancel?.()}>Cancel</button>
  {#if error}<p class="said" role="alert">{error}</p>{/if}
  {#if notice}<p class="said" role="status">{notice}</p>{/if}
</form>
{/if}

<style>
  .grant-editor { display: flex; align-items: end; gap: 12px; flex-wrap: wrap; margin: 16px 0; min-width: 0; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  label, .field { display: grid; gap: 4px; }
  fieldset { display: flex; flex-wrap: wrap; align-items: end; gap: 10px; min-width: 0; margin: 0; padding: 8px 12px; border: var(--border) solid var(--line); border-radius: var(--radius); }
  .field { min-width: 0; max-width: 100%; }
  output { flex-basis: 100%; overflow-wrap: anywhere; color: var(--muted); }
  input, button { font: inherit; padding: 5px 8px; background: var(--panel); color: var(--ink); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  button { cursor: pointer; }
  button:focus-visible, input:focus-visible, button:global([data-sheet~=focus]), input:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  p, span { color: var(--muted); }
  .said { flex-basis: 100%; margin: 0; }
  [role=alert] { color: var(--warn); }
  .skel { height: var(--pitch); margin: 6px 0; border-radius: var(--radius-sm); background: var(--skeleton); }
</style>

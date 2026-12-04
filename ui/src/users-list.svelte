<!-- ACCESS-71: everyone who reaches menger, who they are and what they hold — the users page's
     list (page-users, #/users). `members.directory` answers an admin one entry a grant; they are
     grouped by `member` into one row a member: people first, then keys, then teams and everyone
     signed in, each group by name, with a count of each. A row says who the member is (name, a
     username that says something new, email, how they sign in: member-words, page-orgs's words,
     shared), what they hold (each role and the scopes it is held on, the operator's marked), and
     opens the member on the permissions page (`#/permissions?member=<id>`). A key's row shows its
     public key on asking (`members.public_key`), as the permissions page does. The find field
     narrows by name, username, email, sign-in or role. Waiting: `members.requests`, the people
     who signed in and hold nothing yet — answered to an admin of `*` alone; anyone else is not
     told of it, and the list is not drawn. ACCESS-73: each with the note they left the admins
     (`note`, `noted_at`), under the row and beside the way to grant them access. A reader who administers nothing is told so in the
     service's words, and sees nobody.
     ACCESS-74: what a member holds is changed in their row. Each grant is its scope and its role
     as a select that writes on change; Remove beside it asks once, in the row; "Add access" opens
     grant-editor under the row; under Waiting, "Grant access" opens it with the person as a new
     subject (`{ new: <principal> }`, sent and never drawn nor put in the address). Every write is
     `members.set_access`; while one is out the row's controls are held, and the row is drawn
     again only from the directory read afresh, never from what was asked. A refusal is said in
     the row in the service's words. The operator's grant is shown, marked, and offers nothing.
     Who may do what is the service's to say: every grant the directory answers is offered.
     `sample` (JSON text: the directory's entries, or `{ entries, waiting, orgs, groups }`) draws
     given rows and keeps its writes to itself, for the sheet and a note's slot; `sheet="loading"`
     the skeleton, `"confirm"` a removal asked, `"adding"` the first row's Add access open,
     `"granting"` the first waiting person's. -->
<script module>
  export const uses = ["members.directory", "members.public_key", "members.requests", "members.set_access", "orgs.list", "tickets.nav.groups", "tickets.find"];
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";
  import { memberLabel, signIn, memberKind, providerWords } from "./member-words.svelte";
  import GrantEditor, { ROLES, setAccess } from "./grant-editor.svelte";

  let { sample = null, sheet = null } = $props();
  const b = bus();

  let entries = $state([]);
  let waiting = $state(null);
  let loaded = $state(false);
  let refused = $state("");
  let error = $state("");
  let query = $state("");
  let revealed = $state({});
  let busy = $state(false);
  // ACCESS-74: a row's write — held while it is out, and what the service said of it, by the
  // member's id (a waiting person's by `w:` and their principal, kept here and never drawn).
  let rowBusy = $state({});
  let said = $state({});
  let asking = $state(null);
  let adding = $state(null);
  let granting = $state(null);
  let given = $state(null);

  const GROUPS = [["person", "people"], ["key", "keys"], ["group", "teams and everyone"]];
  const byName = (a, b) => memberLabel(a).localeCompare(memberLabel(b), undefined, { sensitivity: "base" });

  const members = $derived.by(() => {
    const seen = new Map();
    for (const e of entries) {
      if (!seen.has(e.member)) seen.set(e.member, { member: e.member, names: e.names ?? [], has_key: !!e.has_key, identity: e.identity ?? null, grants: [] });
      const m = seen.get(e.member);
      if (!m.identity && e.identity) m.identity = e.identity;
      m.grants.push({ scope: e.scope, role: e.role, operator: !!e.operator });
    }
    const out = [...seen.values()].map((m) => ({ ...m, kind: memberKind(m), who: signIn(m) }));
    // Teams before everyone signed in, within their group.
    const rank = (m) => (m.kind === "everyone" ? 1 : 0);
    return out.sort((a, b) => rank(a) - rank(b) || byName(a, b));
  });
  const groupOf = (m) => (m.kind === "team" || m.kind === "everyone" ? "group" : m.kind);


  function words(m) {
    const kindWord = m.kind === "key" ? "key" : m.kind === "team" ? "team" : m.kind === "everyone" ? "everyone" : "";
    return [...m.names, m.identity?.username, m.identity?.email, m.who?.how, m.identity?.method, m.identity?.provider, kindWord,
      ...m.grants.map((g) => g.role)].filter(Boolean).join(" ").toLowerCase();
  }
  const needle = $derived(query.trim().toLowerCase());
  const shown = $derived(members.filter((m) => !needle || words(m).includes(needle)));
  const waitingShown = $derived((waiting ?? []).filter((w) => !needle || [w.name, w.provider, providerWords(w.provider), w.note, "waiting"].filter(Boolean).join(" ").toLowerCase().includes(needle)));

  const count = (k) => members.filter((m) => m.kind === k).length;
  const plural = (n, one, many) => n + " " + (n === 1 ? one : many);
  const counts = $derived([
    plural(count("person"), "person", "people"),
    plural(count("key"), "key", "keys"),
    plural(count("team"), "team", "teams"),
    ...(count("everyone") ? ["everyone signed in"] : []),
    ...(waiting ? [waiting.length + " waiting"] : []),
  ].join(" · "));

  function since(unix) {
    const s = Math.max(0, Date.now() / 1000 - unix);
    if (s < 90) return "just now";
    if (s < 5400) return Math.round(s / 60) + " minutes ago";
    if (s < 129600) return Math.round(s / 3600) + " hours ago";
    return Math.round(s / 86400) + " days ago";
  }

  function refusal(result) {
    const r = result.events?.find((e) => e.type === "error" || e.type === "refused");
    return !result.ok || r ? (r?.message || result.message || "Request refused") : "";
  }

  async function read() {
    busy = true;
    try {
      const dir = await b.call("members.directory", {});
      const no = refusal(dir);
      if (no) { refused = no; entries = []; return; }
      entries = dir.events.filter((e) => e.type === "entry");
      // Only an admin of `*` is answered who is waiting; to anyone else the list is not there.
      const req = await b.call("members.requests", {});
      waiting = refusal(req) ? null : req.events.filter((e) => e.type === "waiting");
    } catch (e) { error = e.message; }
    finally { busy = false; loaded = true; }
  }

  async function reveal(m) {
    if (revealed[m.member]) { delete revealed[m.member]; return; }
    error = "";
    if (sample != null) { revealed[m.member] = "key:" + m.member; return; }
    busy = true;
    try {
      const r = await b.call("members.public_key", { member: m.member });
      const no = refusal(r);
      if (no) throw new Error(no);
      const key = r.events.find((e) => e.type === "public_key");
      if (!key) throw new Error("No public key returned.");
      revealed[m.member] = key.principal;
    } catch (e) { error = e.message; }
    finally { busy = false; }
  }

  /** `members.set_access`, or, drawing a sample, the sample's entries changed as it would answer. */
  async function write(subject, scope, role) {
    if (sample == null) return setAccess(b, subject, scope, role);
    const i = entries.findIndex((e) => e.member === subject.member && e.scope === scope);
    if (i < 0) return { type: role ? "saved" : "removed" };
    if (role) entries[i] = { ...entries[i], role };
    else entries.splice(i, 1);
    return { type: role ? "saved" : "removed" };
  }

  /** Runs one row's write, then reads the directory again; whether it went. */
  async function change(id, act) {
    if (rowBusy[id]) return false;
    rowBusy[id] = true;
    said[id] = {};
    let ok = true;
    try { said[id] = { notice: await act() }; }
    catch (e) { said[id] = { error: e.message }; ok = false; }
    try { if (sample == null) await read(); }
    finally { rowBusy[id] = false; }
    return ok;
  }

  function pickRole(m, g, event) {
    const role = event.currentTarget.value;
    // Nothing is drawn as changed until the directory answers it.
    event.currentTarget.value = g.role;
    if (role === g.role) return;
    change(m.member, async () => {
      await write({ member: m.member }, g.scope, role);
      return "Now " + role + " on " + g.scope;
    });
  }

  async function remove(m, g) {
    await change(m.member, async () => {
      const ack = await write({ member: m.member }, g.scope);
      return ack.existed === false ? "The grant on " + g.scope + " was already gone." : "Removed " + g.role + " on " + g.scope + ".";
    });
    asking = null;
  }

  const isAsking = (m, g) => asking?.member === m.member && asking.scope === g.scope;
  const editorSample = $derived(given ? JSON.stringify({ orgs: given.orgs ?? ["hypermemetic"], groups: given.groups ?? [] }) : null);

  onMount(() => {
    if (sheet === "loading") return;
    if (sample != null) {
      given = JSON.parse(sample);
      entries = Array.isArray(given) ? given : given.entries ?? [];
      waiting = Array.isArray(given) ? null : given.waiting ?? null;
      loaded = true;
      const first = entries.find((e) => !e.operator);
      if (sheet === "confirm" && first) asking = { member: first.member, scope: first.scope };
      if (sheet === "adding" && first) adding = first.member;
      if (sheet === "granting" && waiting?.length) granting = waiting[0].principal;
      return;
    }
    read();
  });
</script>

<style>
  .u-row { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .users-list { max-width: 1180px; margin: 0 auto; padding: 8px 24px 40px; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .u-head { display: flex; align-items: baseline; gap: 12px; flex-wrap: wrap; }
  .u-counts { color: var(--muted); }
  .u-find { display: block; width: 100%; max-width: 420px; margin: 14px 0 4px; padding: 6px 9px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .u-find:focus-visible, .u-find:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  h2 { font: var(--weight-medium) var(--text-size) var(--font-text); color: var(--muted); margin: 22px 0 6px; }
  .u-list { margin: 0; padding: 0; list-style: none; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .u-row { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(0, .9fr) minmax(0, 1.6fr) 150px; gap: 4px 18px; align-items: start; padding: 10px 14px; border-top: var(--border) solid var(--line); }
  .u-row:first-child { border-top: 0; }
  .u-row:hover, .u-row:global([data-sheet~=hover]) { background: var(--hover); }
  .u-row[data-marked] { background: var(--row-sel); }
  .u-who { min-width: 0; }
  .u-name { color: var(--ink); font-weight: var(--weight-strong); text-decoration: none; overflow-wrap: anywhere; }
  a.u-name:hover, a.u-name:global([data-sheet~=hover]) { color: var(--accent); text-decoration: underline; }
  a.u-name:focus-visible, a.u-name:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .u-sub, .u-how { color: var(--muted); overflow-wrap: anywhere; }
  .u-sub span + span::before { content: " · "; }
  .u-holds { display: grid; gap: 4px; min-width: 0; margin: 0; padding: 0; list-style: none; }
  .u-g { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; min-width: 0; }
  .u-scope { min-width: 0; overflow-wrap: anywhere; }
  .u-grant { display: inline-flex; flex-wrap: wrap; gap: 0 5px; max-width: 100%; padding: 1px 8px; border-radius: var(--radius-pill); background: var(--chip-bg); color: var(--chip-fg); border: var(--border) solid var(--chip-line); overflow-wrap: anywhere; }
  .u-grant b { color: var(--ink); font-weight: var(--weight-medium); }
  .u-grant[data-operator] { border-style: dashed; }
  .u-grant small { color: var(--muted); font-size: inherit; }
  .u-side { display: flex; flex-wrap: wrap; gap: 6px; justify-content: end; white-space: nowrap; }
  .u-row button, .u-row select { font: inherit; padding: 3px 8px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; text-decoration: none; }
  .u-row select { max-width: 100%; }
  .u-row .u-quiet { color: var(--muted); background: transparent; border-color: transparent; }
  .u-row .u-danger { color: var(--warn); border-color: var(--warn); }
  .u-row button:hover, .u-row button:global([data-sheet~=hover]), .u-row select:hover, .u-row select:global([data-sheet~=hover]) { background: var(--hover); }
  .u-row button:focus-visible, .u-row button:global([data-sheet~=focus]), .u-row select:focus-visible, .u-row select:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .u-row button:disabled, .u-row button:global([data-sheet~=disabled]), .u-row select:disabled, .u-row select:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .u-confirm { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px 6px; min-width: 0; padding: 2px 8px; border-radius: var(--radius-sm); background: var(--st-blocked-bg); color: var(--st-blocked-fg); overflow-wrap: anywhere; }
  .u-said { grid-column: 1 / -1; margin: 0; color: var(--muted); overflow-wrap: anywhere; }
  .u-edit { grid-column: 1 / -1; min-width: 0; padding: 0 10px; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--card); }
  .u-row[data-open] { background: var(--row-sel); }
  .u-note { grid-column: 1 / -1; margin: 2px 0 0; color: var(--muted); }
  .u-note blockquote { margin: 3px 0 0; padding: 4px 10px; color: var(--ink); white-space: pre-wrap; overflow-wrap: anywhere; background: var(--card); border-left: 3px solid var(--accent); border-radius: var(--radius-sm); }
  .u-key { grid-column: 1 / -1; display: block; overflow-wrap: anywhere; color: var(--muted); }
  .u-badge { justify-self: start; padding: 1px 8px; border-radius: var(--radius-md); background: var(--st-pending-bg); color: var(--st-pending-fg); }
  .u-empty { color: var(--muted); margin: 18px 0; }
  [role=alert] { color: var(--warn); }
  .u-skel { height: var(--pitch); margin: 6px 0; border-radius: var(--radius-sm); background: var(--skeleton); }
  @media (max-width: 720px) {
    .users-list { padding: 8px 12px 24px; }
    .u-find { max-width: none; }
    .u-row { grid-template-columns: minmax(0, 1fr) auto; padding: 10px; }
    .u-how, .u-holds { grid-column: 1 / -1; }
    .u-side { grid-row: 1; grid-column: 2; }
    .u-how:empty { display: none; }
  }
</style>

<section class="users-list" data-surface="users-list" aria-busy={busy}>
  {#if sheet === "loading"}
    <div class="u-skel"></div><div class="u-skel"></div><div class="u-skel"></div>
  {:else if refused}
    <p role="alert" data-refused>{refused}</p>
  {:else if loaded}
    <div class="u-head"><span class="u-counts" data-field="counts">{counts}</span></div>
    <input class="u-find" type="search" data-field="find" placeholder="Find by name, email, sign-in or role" aria-label="Find a member" bind:value={query}/>
    {#if error}<p role="alert">{error}</p>{/if}
    {#each GROUPS as [g, title] (g)}
      {@const rows = shown.filter((m) => groupOf(m) === g)}
      {#if rows.length}
        <h2>{title} ({rows.length})</h2>
        <ul class="u-list" aria-label={title}>
          {#each rows as m (m.member)}
            <li class="u-row" data-member={m.member} data-kind={m.kind} aria-busy={!!rowBusy[m.member]} data-open={adding === m.member ? "" : null}>
              <div class="u-who">
                <a class="u-name" data-field="name" href={"#/permissions?member=" + m.member}>{memberLabel(m)}</a>
                {#if m.who && (m.who.username || m.who.email)}
                  <div class="u-sub">{#if m.who.username}<span data-field="username">{m.who.username}</span>{/if}{#if m.who.email}<span data-field="email">{m.who.email}</span>{/if}</div>
                {/if}
              </div>
              <div class="u-how" data-field="sign-in">{m.kind === "key" ? "A key" : m.kind === "team" ? "A team" : m.kind === "everyone" ? "Every signed-in person" : m.who?.how ?? ""}</div>
              <ul class="u-holds" data-field="holds" aria-label={"What " + memberLabel(m) + " holds"}>
                {#each m.grants as g (g.scope + (g.operator ? " operator" : ""))}
                  <li class="u-g" data-scope={g.scope} data-role={g.role} data-operator={g.operator ? "" : null}>
                    {#if g.operator}
                      <span class="u-grant" data-operator><b>{g.role}</b>{g.scope}<small>operator</small></span>
                    {:else}
                      <span class="u-scope" data-field="scope">{g.scope}</span>
                      <select aria-label={"Role on " + g.scope} data-field="role" value={g.role} disabled={!!rowBusy[m.member] || isAsking(m, g)}
                        onchange={(e) => pickRole(m, g, e)}>
                        {#each ROLES as r (r)}<option value={r}>{r}</option>{/each}
                        {#if !ROLES.includes(g.role)}<option value={g.role}>{g.role}</option>{/if}
                      </select>
                      {#if isAsking(m, g)}
                        <span class="u-confirm" role="group" data-confirm aria-label={"Remove " + g.role + " on " + g.scope + "?"}>
                          Remove {g.role} on {g.scope}?
                          <button class="u-danger" data-action="remove-confirm" disabled={!!rowBusy[m.member]} onclick={() => remove(m, g)}>Remove</button>
                          <button data-action="remove-keep" disabled={!!rowBusy[m.member]} onclick={() => (asking = null)}>Keep</button>
                        </span>
                      {:else}
                        <button class="u-quiet" data-action="remove" aria-label={"Remove " + g.role + " on " + g.scope} disabled={!!rowBusy[m.member]}
                          onclick={() => (asking = { member: m.member, scope: g.scope })}>Remove</button>
                      {/if}
                    {/if}
                  </li>
                {/each}
              </ul>
              <div class="u-side">
                {#if m.kind === "key"}
                  <button disabled={busy} aria-expanded={!!revealed[m.member]} onclick={() => reveal(m)}>{revealed[m.member] ? "Hide public key" : "Show public key"}</button>
                {/if}
                <button data-action="add-access" aria-expanded={adding === m.member} disabled={!!rowBusy[m.member]}
                  onclick={() => (adding = adding === m.member ? null : m.member)}>Add access</button>
              </div>
              {#if revealed[m.member]}<code class="u-key" data-field="public-key">{revealed[m.member]}</code>{/if}
              {#if said[m.member]?.error}<p class="u-said" role="alert" data-field="refused">{said[m.member].error}</p>{/if}
              {#if said[m.member]?.notice}<p class="u-said" role="status" data-field="said">{said[m.member].notice}</p>{/if}
              {#if adding === m.member}
                <div class="u-edit">
                  <GrantEditor member={m.member} label={"Add access for " + memberLabel(m)} run={(w) => change(m.member, w)} disabled={!!rowBusy[m.member]}
                    onsaved={() => (adding = null)} oncancel={() => (adding = null)} sample={editorSample}/>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    {/each}
    {#if waitingShown.length}
      <h2>waiting ({waitingShown.length})</h2>
      <ul class="u-list" aria-label="waiting" data-surface="users-waiting">
        {#each waitingShown as w (w.principal)}
          <li class="u-row" data-waiting data-open={granting === w.principal ? "" : null}>
            <div class="u-who"><span class="u-name" data-field="name">{w.name || "Unnamed"}</span><div class="u-sub">signed in {since(w.since)}</div></div>
            <div class="u-how">{providerWords(w.provider)}</div>
            <div class="u-holds"><span class="u-badge">holds nothing yet</span></div>
            <div class="u-side"><button data-action="grant" aria-expanded={granting === w.principal} onclick={() => (granting = granting === w.principal ? null : w.principal)}>Grant access</button></div>
            {#if w.note}
              <figure class="u-note"><figcaption>Their note, written <span data-field="noted-at">{since(w.noted_at)}</span>:</figcaption><blockquote data-field="note">{w.note}</blockquote></figure>
            {/if}
            {#if said["w:" + w.principal]?.error}<p class="u-said" role="alert" data-field="refused">{said["w:" + w.principal].error}</p>{/if}
            {#if granting === w.principal}
              <div class="u-edit">
                <GrantEditor grantee={w.principal} label={"Grant access to " + (w.name || "Unnamed")} run={(wr) => change("w:" + w.principal, wr)}
                  disabled={!!rowBusy["w:" + w.principal]} onsaved={() => (granting = null)} oncancel={() => (granting = null)} sample={editorSample}/>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if !shown.length && !waitingShown.length}
      <p class="u-empty" data-empty>{needle ? "Nobody matches “" + query.trim() + "”." : "Nobody holds a grant you administer."}</p>
    {/if}
  {:else}
    <p class="u-empty" role="status">Loading members…</p>
  {/if}
</section>

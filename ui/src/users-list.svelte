<!-- ACCESS-71: everyone who reaches menger, who they are and what they hold — the users page's
     list (page-users, #/users). `members.directory` answers an admin one entry a grant; they are
     grouped by `member` into one row a member: people first, then keys, then teams and everyone
     signed in, each by name. ACCESS-73: the people waiting (`members.requests`, answered to an
     admin of `*` alone; anyone else is not told of it) with the note they left the admins.
     ACCESS-74: what a member holds is changed with `members.set_access`; while a write is out the
     member's controls are held, the member is drawn again only from the directory read afresh,
     and a refusal is said in the service's words. The operator's grant is shown, marked, and offers
     nothing. A reader who administers nothing is told so in the service's words.
     ACCESS-75 (the owner, 2026-12-06: "the users page needs a lot of work"; option A, "Requests
     first, then a roster", picked): drawn again.
     - The counts head the page ("8 members · 2 waiting"); the people waiting come FIRST, a band
       (`[data-surface=users-waiting]`), each with how they sign in, since when, their note and
       Grant access (`[data-action=grant]`), which opens the panel on grant-editor for them (their
       principal sent and never drawn nor put in the address).
     - Then tabs (Everyone, People, Keys, Teams, each with its count) and the find field, which
       narrows by name, username, email, sign-in or role; then the members as a table on a desktop
       — Member (name, username, email), Signs in with, Holds (role chips, the operator's marked) —
       and as cards under 720 px. A row holds no control but its name: a click opens the member.
     - The member opens in a panel (`[data-surface=users-panel]`): on the right on a desktop, a
       sheet from the bottom on a phone, over a scrim; Close, Escape or the scrim closes it. In it:
       who they are, the permissions page on them (`#/permissions?member=<id>`), a key's public key
       on asking (`members.public_key`), each grant as its role select that writes on change with
       Remove beside it, asked once in place, and Add access (grant-editor).
     - "Last here" (the option drew it) is not drawn: the directory does not answer it.
     `sample` (JSON text: the directory's entries, or `{ entries, waiting, orgs, groups }`) draws
     given rows and keeps its writes to itself, for the sheet and a note's slot; there the panel is
     drawn in the flow under the list, not over the page. `sheet="loading"` the skeleton,
     `"confirm"` the first member opened with a removal asked, `"adding"` the first member opened
     with Add access open, `"granting"` the first waiting person's panel. -->
<script module>
  export const uses = ["members.directory", "members.public_key", "members.requests", "members.set_access", "orgs.list", "tickets.nav.groups", "tickets.find", "quota.schema", "media.schema", "members.mine"];
</script>

<script>
  import { onMount } from "svelte";
  import { listFlow } from "./motion-watch.svelte";
  import { bus } from "plexus-ui/host";
  import { memberLabel, signIn, memberKind, providerWords } from "./member-words.svelte";
  import GrantEditor, { ROLES, setAccess } from "./grant-editor.svelte";
  import { quotaAccess } from "./quota-usage.svelte";
  import QuotaUsage from "plexus-ui:quota-usage";
  import QuotaHistory from "plexus-ui:quota-history";
  // ACCESS-77: View as — its own component (its own `uses`), for an admin of `*` (who reads `requests`).
  import ViewAs from "plexus-ui:view-as";
  // ACCESS-77: the views of a member, and their calls on the record — an admin of everything's.
  import MemberViews from "plexus-ui:member-views";

  let { sample = null, sheet = null } = $props();
  const b = bus();
  // ACCESS-77: whether the reader is an admin of `*` (members.mine), who alone is shown a member's usage.
  const usage = sample == null && sheet == null ? quotaAccess() : { admin: false };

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
  // ACCESS-75: the member (their id) or waiting person (`w:` and their principal) the panel is open on; the tab.
  let open = $state(null);
  let tab = $state("all");

  const calendar = new Intl.DateTimeFormat(undefined, { year:"numeric", month:"short", day:"numeric", timeZone:"UTC" });
  function joinedDate(raw) {
    const instant = Date.parse(raw);
    return Number.isFinite(instant) ? calendar.format(instant) : "";
  }

  const byName = (a, b) => memberLabel(a).localeCompare(memberLabel(b), undefined, { sensitivity: "base" });

  const members = $derived.by(() => {
    const seen = new Map();
    for (const e of entries) {
      if (!seen.has(e.member)) seen.set(e.member, { member: e.member, names: e.names ?? [], has_key: !!e.has_key, identity: e.identity ?? null, joinedAt:e.joined_at, grants: [], own: null });
      const m = seen.get(e.member);
      if (!m.identity && e.identity) m.identity = e.identity;
      if (!m.names.length && e.names?.length) m.names = e.names;
      // ACCESS-77: their own organization is theirs, not a grant given: the panel says it apart.
      if (e.personal) m.own = e.scope.replace(/:$/, "");
      else if(e.type!=="registered")m.grants.push({ scope: e.scope, role: e.role, operator: !!e.operator });
    }
    const out = [...seen.values()].map((m) => ({ ...m, kind: memberKind(m), who: signIn(m) }));
    // Teams before everyone signed in, within their group.
    const rank = (m) => (m.kind === "everyone" ? 1 : 0);
    return out.sort((a, b) => rank(a) - rank(b) || byName(a, b));
  });
  const groupOf = (m) => (m.kind === "team" || m.kind === "everyone" ? "group" : m.kind);


  // Let the browser size the real cells, then move the visible columns to those proportions.
  function smoothColumns(table) {
    const group = table.querySelector("colgroup");
    const cols = [...group.children];
    const headers = [...table.tHead.rows[0].cells];
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    let targets = [], animations = [], frame = 0, lastWidth = -1;
    const cancel = () => { animations.forEach(animation => animation.cancel()); animations = []; };
    function measure() {
      frame = 0;
      if (getComputedStyle(table).display !== "table" || !table.clientWidth) {
        cancel();
        targets = [];
        return;
      }
      const width = table.getBoundingClientRect().width;
      const proportions = () => headers.map(cell => 100 * cell.getBoundingClientRect().width / width);
      const from = proportions();
      table.style.tableLayout = "auto";
      group.style.display = "none";
      const to = proportions();
      group.style.removeProperty("display");
      table.style.removeProperty("table-layout");
      if (to.every((w, i) => Math.abs(w - targets[i]) < 0.05)) return;
      cancel();
      targets = to;
      cols.forEach((col, i) => {
        col.style.width = to[i] + "%";
        if (!reduced.matches && Math.abs(from[i] - to[i]) >= 0.05) {
          animations.push(col.animate([{width: from[i]+"%"}, {width: to[i]+"%"}],
            { duration: 440, easing: "cubic-bezier(.4,0,.2,1)" }));
        }
      });
    }
    function schedule() { if (!frame) frame = requestAnimationFrame(measure); }
    const content = new MutationObserver(schedule);
    content.observe(table.tBodies[0], { childList: true, subtree: true, characterData: true });
    const resize = new ResizeObserver(([entry]) => {
      if (entry.contentRect.width !== lastWidth) { lastWidth = entry.contentRect.width; schedule(); }
    });
    resize.observe(table.parentElement);
    document.fonts.addEventListener("loadingdone", schedule);
    reduced.addEventListener("change", cancel);
    schedule();
    return { destroy() {
      cancelAnimationFrame(frame); cancel(); resize.disconnect(); content.disconnect();
      document.fonts.removeEventListener("loadingdone", schedule);
      reduced.removeEventListener("change", cancel);
    }};
  }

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
  const counts = $derived([plural(members.length, "member", "members"), ...(waiting ? [waiting.length + " waiting"] : [])].join(" · "));
  const TABS = [["all", "Everyone"], ["person", "People"], ["key", "Keys"], ["group", "Teams"]];
  const inTab = (m, k) => k === "all" || groupOf(m) === k;
  const listed = $derived(shown.filter((m) => inTab(m, tab)));
  const sub = (m) => [m.identity?.username, m.identity?.email].filter(Boolean);
  const howOf = (m) => m.kind === "key" ? "A key" : m.kind === "team" ? "A team" : m.kind === "everyone" ? "Every signed-in person" : m.who?.how ?? "";

  // The panel: drawn over the page, but in the flow where a sample is drawn (the sheet, a note's slot).
  const inline = $derived(sample != null || sheet != null);
  const openMember = $derived(open && !open.startsWith("w:") ? members.find((m) => m.member === open) ?? null : null);
  const openWaiting = $derived(open?.startsWith("w:") ? (waiting ?? []).find((w) => "w:" + w.principal === open) ?? null : null);
  function show(id) { open = id; asking = null; adding = null; granting = id.startsWith("w:") ? id.slice(2) : null; }
  function close() { open = null; asking = null; adding = null; granting = null; }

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
      entries = dir.events.filter((e) => e.type === "entry" || e.type === "registered");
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
      if (sheet === "confirm" && first) { open = first.member; asking = { member: first.member, scope: first.scope }; }
      if (sheet === "adding" && first) { open = first.member; adding = first.member; }
      if (sheet === "granting" && waiting?.length) show("w:" + waiting[0].principal);
      return;
    }
    read();
  });
</script>


<svelte:window onkeydown={(e) => { if (e.key === "Escape" && open && !inline) { e.preventDefault(); close(); } }}/>

<style>
  .u-row { transition: color var(--m-small), background-color var(--m-small), border-color var(--m-small), opacity var(--m-small); }
  .users-list { max-width: 1180px; margin: 0 auto; padding: 8px 24px 40px; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .u-head { display: flex; align-items: baseline; gap: 12px; flex-wrap: wrap; margin-bottom: 14px; }
  .u-counts { color: var(--muted); }
  button, select { font: inherit; padding: 4px 10px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]), select:hover { background: var(--hover); }
  button:focus-visible, button:global([data-sheet~=focus]), select:focus-visible, select:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]), select:disabled, select:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .u-pri { background: var(--accent); border-color: var(--accent); color: var(--bg); }
  .u-pri:hover, .u-pri:global([data-sheet~=hover]) { background: var(--accent); text-decoration: underline; }
  .u-quiet { color: var(--muted); background: transparent; border-color: transparent; }
  .u-danger { color: var(--warn); border-color: var(--warn); }

  /* The people waiting: first, a band. */
  .u-wait { margin: 0 0 24px; padding: 10px 16px; border: var(--border) solid var(--line); border-left: 3px solid var(--st-pending-fg); border-radius: var(--radius); background: var(--panel); }
  .u-wait h2 { margin: 4px 0 2px; font: var(--weight-strong) 12px var(--font-text); letter-spacing: .04em; text-transform: uppercase; color: var(--st-pending-fg); }
  .u-wait ul { margin: 0; padding: 0; list-style: none; }
  .u-ask { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 4px 16px; align-items: center; padding: 10px 0; border-top: var(--border) solid var(--line); }
  .u-ask:first-child { border-top: 0; }
  .u-ask[data-open] .u-name { color: var(--accent); }
  .u-ask .u-acts { grid-row: 1 / span 2; grid-column: 2; }
  .u-ask .u-note, .u-ask .u-none, .u-ask .u-said { grid-column: 1; }
  .u-none { color: var(--muted); }
  .u-note { margin: 0; color: var(--muted); }
  .u-note blockquote { margin: 3px 0 0; padding: 2px 10px; color: var(--ink); font-style: italic; white-space: pre-wrap; overflow-wrap: anywhere; border-left: 3px solid var(--line); }

  /* The members: tabs and find, then a table (cards on a phone). */
  .u-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; margin-bottom: 4px; border-bottom: var(--border) solid var(--line); }
  .u-tabs { display: flex; gap: 2px; }
  .u-tabs button { border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: none; padding: 8px 10px; color: var(--muted); }
  .u-tabs button[aria-selected=true], .u-tabs button:global([data-sheet~=selected]) { color: var(--ink); border-color: var(--accent); font-weight: var(--weight-strong); }
  .u-tabs i { font-style: normal; color: var(--muted); font-weight: normal; margin-left: 5px; }
  .u-find { flex: 1; min-width: 180px; max-width: 340px; margin: 6px 0 6px auto; padding: 6px 9px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .u-find:focus-visible, .u-find:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .u-table { table-layout: fixed; width: 100%; border-collapse: collapse; font: inherit; color: inherit; }
  .u-table th { text-align: left; padding: 8px; color: var(--muted); font-weight: var(--weight-medium); font-size: 12px; }
  .u-cell { max-height: var(--flow-content, none); overflow: var(--flow-overflow, visible); }
  .u-table td { padding: calc(10px * var(--flow-space, 1)) 8px; border-top: var(--border) solid var(--line); vertical-align: top; }
  .u-row { cursor: pointer; }
  .u-row:hover td, .u-row:global([data-sheet~=hover]) td { background: var(--hover); }
  .u-row[data-marked] td { background: var(--row-sel); }
  .u-who { min-width: 0; }
  .u-name { display: inline; padding: 0; border: 0; background: none; color: var(--ink); font-weight: var(--weight-strong); text-align: left; overflow-wrap: anywhere; }
  .u-name:hover { background: none; color: var(--accent); }
  .u-sub, .u-how { color: var(--muted); overflow-wrap: anywhere; }
  .u-sub span + span::before { content: " · "; }
  .u-holds { display: flex; flex-wrap: wrap; gap: 4px; min-width: 0; margin: 0; padding: 0; list-style: none; }
  .u-grant { display: inline-flex; flex-wrap: wrap; gap: 0 5px; max-width: 100%; padding: 1px 9px; border-radius: var(--radius-pill); background: var(--chip-bg); color: var(--chip-fg); border: var(--border) solid var(--chip-line); font-size: 12px; overflow-wrap: anywhere; }
  .u-grant b { color: var(--ink); font-weight: var(--weight-strong); }
  .u-g[data-role=admin] .u-grant { border-color: var(--accent); }
  .u-g[data-operator] .u-grant { border-style: dashed; }
  .u-grant small { color: var(--muted); font-size: inherit; }
  .u-empty { color: var(--muted); margin: 18px 0; }
  [role=alert] { color: var(--warn); }
  .u-skel { height: var(--pitch); margin: 6px 0; border-radius: var(--radius-sm); background: var(--skeleton); }

  /* The panel: the member, or a waiting person, opened. */
  .u-scrim { position: fixed; inset: 0; z-index: 40; background: var(--shadow); }
  .u-panel { box-sizing: border-box; position: fixed; top: 0; right: 0; bottom: 0; z-index: 41; width: 440px; max-width: 100%; overflow: auto; padding: 18px 20px 28px; background: var(--panel); border-left: var(--border) solid var(--line); box-shadow: -10px 0 30px var(--shadow); }
  .u-panel.inline { position: static; width: auto; max-width: 560px; margin-top: 18px; border: var(--border) solid var(--line); border-radius: var(--radius); box-shadow: none; }
  .u-panel header { display: flex; align-items: start; gap: 12px; }
  .u-panel h3 { flex: 1; margin: 0; font: var(--weight-strong) 18px var(--font-display); overflow-wrap: anywhere; }
  .u-panel h4 { margin: 20px 0 6px; font: var(--weight-medium) 12px var(--font-text); color: var(--muted); text-transform: uppercase; letter-spacing: .04em; }
  .u-panel .u-sub { margin: 4px 0 0; }
  .u-panel .u-links { display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: center; margin-top: 10px; }
  .u-panel a { color: var(--accent); }
  .u-panel .u-holds { display: grid; gap: 0; }
  .u-panel .u-g { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; padding: 8px 0; border-top: var(--border) solid var(--line); }
  .u-panel .u-scope { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .u-confirm { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px 6px; min-width: 0; padding: 2px 8px; border-radius: var(--radius-sm); background: var(--st-blocked-bg); color: var(--st-blocked-fg); overflow-wrap: anywhere; }
  .u-key { display: block; margin-top: 8px; overflow-wrap: anywhere; color: var(--muted); }
  .u-said { margin: 10px 0 0; color: var(--muted); overflow-wrap: anywhere; }
  .u-edit { margin-top: 14px; min-width: 0; padding: 0 10px; border: var(--border) solid var(--line); border-radius: var(--radius); background: var(--card); }
  .u-add { margin-top: 14px; }
  .u-usage { margin-top: 6px; }
  .u-usage :global(.quota-usage), .u-usage :global(.quota-history) { padding: 0; }

  @media (max-width: 720px) {
    .users-list { padding: 8px 12px 24px; }
    .u-find { order: -1; min-width: 100%; max-width: none; margin: 0 0 4px; }
    .u-bar { border-bottom: 0; }
    .u-tabs { width: 100%; overflow-x: auto; border-bottom: var(--border) solid var(--line); }
    .u-ask { grid-template-columns: minmax(0, 1fr); }
    .u-ask .u-acts { grid-row: auto; grid-column: 1; }
    .u-table thead, .u-table colgroup { display: none; }
    .u-table, .u-table tbody, .u-row, .u-row td { display: block; }
    .u-row { padding: 10px 0; border-top: var(--border) solid var(--line); }
    .u-row:first-child { border-top: 0; }
    .u-row td { padding: 2px 4px; border: 0; }
    .u-panel:not(.inline) { top: auto; left: 0; width: 100%; max-height: 82%; border-left: 0; border-top: var(--border) solid var(--line); border-radius: 16px 16px 0 0; box-shadow: 0 -10px 30px var(--shadow); }
  }
</style>

{#snippet grantLine(m, g)}
  <!-- motion-ok: the grant keeps its place until its own outro closes the gap -->
  <li transition:listFlow data-still="list-flow" class="u-g" data-scope={g.scope} data-role={g.role} data-operator={g.operator ? "" : null}>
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
{/snippet}

<section class="users-list" data-surface="users-list" aria-busy={busy}>
  {#if sheet === "loading"}
    <div class="u-skel"></div><div class="u-skel"></div><div class="u-skel"></div>
  {:else if refused}
    <p role="alert" data-refused>{refused}</p>
  {:else if loaded}
    <div class="u-head"><span class="u-counts" data-field="counts">{counts}</span></div>
    {#if waitingShown.length}
      <!-- motion-ok: the waiting band and its entries own their in-flow transitions -->
      <section transition:listFlow data-still="list-flow" class="u-wait" data-surface="users-waiting" aria-label="waiting">
        <h2>{waitingShown.length} waiting for access</h2>
        <ul>
          {#each waitingShown as w (w.principal)}
            <li transition:listFlow class="u-ask" data-waiting data-open={open === "w:" + w.principal ? "" : null}>
              <div class="u-who"><span class="u-name" data-field="name">{w.name || "Unnamed"}</span> <span class="u-sub">· {providerWords(w.provider)} · signed in {since(w.since)}</span></div>
              {#if w.note}
                <figure class="u-note"><figcaption class="u-sub">Their note, written <span data-field="noted-at">{since(w.noted_at)}</span>:</figcaption><blockquote data-field="note">{w.note}</blockquote></figure>
              {:else}
                <span class="u-none">Left no note.</span>
              {/if}
              <div class="u-acts"><button class="u-pri" data-action="grant" aria-expanded={open === "w:" + w.principal} onclick={() => (open === "w:" + w.principal ? close() : show("w:" + w.principal))}>Grant access</button></div>
              {#if said["w:" + w.principal]?.error}<p class="u-said" role="alert" data-field="refused">{said["w:" + w.principal].error}</p>{/if}
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    <div class="u-bar">
      <div class="u-tabs" role="tablist" aria-label="Members">
        {#each TABS as [k, l] (k)}<button role="tab" data-tab={k} aria-selected={tab === k} onclick={() => (tab = k)}>{l}<i>{members.filter((m) => inTab(m, k)).length}</i></button>{/each}
      </div>
      <input class="u-find" type="search" data-field="find" placeholder="Find by name, email, sign-in or role" aria-label="Find a member" bind:value={query}/>
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
    {#if listed.length}
      <!-- motion-ok: listFlow handles the directory and its keyed rows in both directions -->
      <div transition:listFlow data-still="list-flow">
        <table class="u-table" use:smoothColumns>
          <colgroup><col/><col/><col/></colgroup>
          <thead><tr><th>Member</th><th>Signs in with</th><th>Holds</th></tr></thead>
          <tbody>
            {#each listed as m (m.member)}
              <tr transition:listFlow class="u-row" data-member={m.member} data-kind={m.kind} data-marked={open === m.member ? "" : null} aria-busy={!!rowBusy[m.member]} onclick={() => show(m.member)}>
                <td class="u-who"><div class="u-cell">
                  <button class="u-name" data-field="name" aria-haspopup="dialog" onclick={(e) => { e.stopPropagation(); show(m.member); }}>{memberLabel(m)}</button>
                  {#if m.joinedAt && joinedDate(m.joinedAt)}<div class="u-sub" data-field="joined">Joined <time datetime={m.joinedAt} title={m.joinedAt}>{joinedDate(m.joinedAt)}</time></div>{/if}
                  {#if sub(m).length}
                    <div class="u-sub">{#if m.identity?.username}<span data-field="username">{m.identity.username}</span>{/if}{#if m.identity?.email}<span data-field="email">{m.identity.email}</span>{/if}</div>
                  {/if}
                </div></td>
                <td class="u-how" data-field="sign-in"><div class="u-cell">{howOf(m)}</div></td>
                <td><div class="u-cell">
                  <ul class="u-holds" data-field="holds" aria-label={"What " + memberLabel(m) + " holds"}>
                    {#if !m.grants.length}<li>No direct grants</li>{/if}
                    {#each m.grants as g (g.scope + (g.operator ? " operator" : ""))}
                      <li class="u-g" data-scope={g.scope} data-role={g.role} data-operator={g.operator ? "" : null}><span class="u-grant" data-operator={g.operator ? "" : null}><b>{g.role}</b>{g.scope}{#if g.operator}<small>operator</small>{/if}</span></li>
                    {/each}
                  </ul>
                </div></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if !waitingShown.length || needle}
      <!-- motion-ok: the empty state shares the list transition -->
      <p transition:listFlow data-still="list-flow" class="u-empty" data-empty>{needle ? "Nobody matches “" + query.trim() + "”." : "Nobody holds a grant you administer."}</p>
    {/if}

    {#if openMember || openWaiting}
      {#if !inline}<div class="u-scrim" data-action="close-scrim" onclick={close} aria-hidden="true"></div>{/if}
      {#if openMember}
        {@const m = openMember}
        <div class="u-panel" class:inline data-surface="users-panel" data-panel-member={m.member} data-kind={m.kind} role="dialog" aria-label={memberLabel(m)}>
          <header><h3 data-field="panel-name">{memberLabel(m)}</h3><button class="u-quiet" data-action="close" onclick={close}>Close</button></header>
          <p class="u-sub">{#each [...sub(m), howOf(m)].filter(Boolean) as part}<span>{part}</span>{/each}</p>
          <div class="u-links">
            <a data-action="permissions" href={"#/permissions?member=" + m.member}>Open on the permissions page</a>
            {#if m.kind === "key"}
              <button disabled={busy} aria-expanded={!!revealed[m.member]} onclick={() => reveal(m)}>{revealed[m.member] ? "Hide public key" : "Show public key"}</button>
            {/if}
            {#if waiting !== null && (m.kind === "person" || m.kind === "key")}{#if sample == null}<ViewAs member={m.member} name={memberLabel(m)}/>{:else}<ViewAs member={m.member} name={memberLabel(m)} sample="1"/>{/if}{/if}
          </div>
          {#if revealed[m.member]}<code class="u-key" data-field="public-key">{revealed[m.member]}</code>{/if}
          <!-- ACCESS-77: their own organization (made at registration, sign-in or first grant; not access
               given), and, for an admin of `*` alone, their usage in place — quota-usage and quota-history
               asked by member id, so no principal enters the page — with the usage page a link away.
               A sample draws no usage: it reaches no service. -->
          {#if m.own}<p class="u-sub" data-field="own-org">Own organization: <b>{m.own}</b></p>{/if}
          {#if sample == null && usage.admin && (m.kind === "person" || m.kind === "key")}
            <section class="u-usage" data-surface="users-usage" aria-label={"Usage of " + memberLabel(m)}>
              <h4>Usage</h4>
              <QuotaUsage member={m.member}/>
              <QuotaHistory member={m.member}/>
              <a data-action="usage-page" href="#/usage">Open the usage page</a>
            </section>
          {/if}
          {#if waiting !== null && (m.kind === "person" || m.kind === "key")}{#if sample == null}<MemberViews member={m.member}/>{:else}<MemberViews member={m.member} sample={'{"views":[]}'}/>{/if}{/if}
          <h4>Holds</h4>
          <ul class="u-holds" data-field="panel-holds" aria-label={"Change what " + memberLabel(m) + " holds"}>
            {#each m.grants as g (g.scope + (g.operator ? " operator" : ""))}{@render grantLine(m, g)}{/each}
          </ul>
          {#if said[m.member]?.error}<p class="u-said" role="alert" data-field="refused">{said[m.member].error}</p>{/if}
          {#if said[m.member]?.notice}<p class="u-said" role="status" data-field="said">{said[m.member].notice}</p>{/if}
          {#if adding === m.member}
            <div class="u-edit">
              <GrantEditor member={m.member} label={"Add access for " + memberLabel(m)} run={(w) => change(m.member, w)} disabled={!!rowBusy[m.member]}
                onsaved={() => (adding = null)} oncancel={() => (adding = null)} sample={editorSample}/>
            </div>
          {:else}
            <button class="u-add" data-action="add-access" aria-expanded="false" disabled={!!rowBusy[m.member]} onclick={() => (adding = m.member)}>Add access</button>
          {/if}
        </div>
      {:else}
        {@const w = openWaiting}
        <div class="u-panel" class:inline data-surface="users-panel" data-panel-waiting role="dialog" aria-label={"Grant access to " + (w.name || "Unnamed")}>
          <header><h3>Grant {w.name || "Unnamed"} access</h3><button class="u-quiet" data-action="close" onclick={close}>Close</button></header>
          <p class="u-sub"><span>{providerWords(w.provider)}</span><span>signed in {since(w.since)}</span></p>
          {#if w.note}<figure class="u-note"><blockquote>{w.note}</blockquote></figure>{/if}
          {#if said["w:" + w.principal]?.error}<p class="u-said" role="alert" data-field="refused">{said["w:" + w.principal].error}</p>{/if}
          <div class="u-edit">
            <GrantEditor grantee={w.principal} label={"Grant access to " + (w.name || "Unnamed")} run={(wr) => change("w:" + w.principal, wr)}
              disabled={!!rowBusy["w:" + w.principal]} onsaved={close} oncancel={close} sample={editorSample}/>
          </div>
        </div>
      {/if}
    {/if}
  {:else}
    <p class="u-empty" role="status">Loading members…</p>
  {/if}
</section>

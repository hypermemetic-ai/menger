<!-- ACCESS-73: what someone who signed in and holds nothing sees — that they are waiting for an
     admin, the note they left the admins if any, and a field to write or change it
     (`members.note`: at most 1 KiB, the next replacing the one before; any signed-in caller's,
     refused in words to someone who holds a role of their own). `members.mine` says who they
     are and what they hold: a grant of their own, a team's, or admin on `*` and it draws
     nothing; grants to everyone signed in alone leave them waiting, as the service decides, and
     so does (ACCESS-77) the editor on their own organization, made at sign-up.
     Its own note comes back on `mine` as `note { note, at }`. The admins read it on the users
     page, beside the way to grant access (users-list's Waiting). Placed by its bound mark in
     app-top, so it is under the bar of every page the person lands on; it says `access.waiting
     { waiting }` (sticky), and page-editor — `#/`, where they land — draws no notes surface under it.
     DOCS-14: its words say what the wait is for — a role in an organization someone else runs — and
     that the person's own is theirs already (ACCESS-79: they are its admin).
     `sample` (JSON text: `{ note, at }`, or `{}` for none) draws it waiting, for the sheet. -->
<script module>
  export const uses = ["members.mine", "members.note"];

  /** The longest note, in bytes: the service's (`vocab::REQUEST_NOTE_MAX`). */
  export const NOTE_MAX = 1024;

  /** Whether `mine`'s events leave the caller waiting: no grant of their own, nor a team's, nor admin. */
  export function waitingFrom(events) {
    const me = events.find((e) => e.type === "me");
    if (!me || me.admin_everywhere) return false;
    if (events.some((e) => e.type === "team")) return false;
    // ACCESS-77: their own organization (granted_by personal-org) is not access given: they still wait.
    return !events.some((e) => e.type === "grant" && e.grant?.principal !== "everyone" && e.grant?.granted_by !== "personal-org");
  }
</script>

<script>
  import { onMount } from "svelte";
  import { bus } from "plexus-ui/host";

  let { sample = null } = $props();
  const b = bus();

  let waiting = $state(false);
  let name = $state("");
  let kept = $state(null);
  let text = $state("");
  let busy = $state(false);
  let refused = $state("");
  let sent = $state(false);

  const bytes = $derived(new TextEncoder().encode(text.trim()).length);
  const over = $derived(bytes > NOTE_MAX);

  function ago(unix) {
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

  async function send() {
    refused = "";
    sent = false;
    if (sample != null) { kept = { note: text.trim(), at: Date.now() / 1000 }; sent = true; return; }
    busy = true;
    try {
      const r = await b.call("members.note", { note: text });
      const no = refusal(r);
      if (no) { refused = no; return; }
      const n = r.events.find((e) => e.type === "note");
      if (n) { kept = { note: n.note, at: n.at }; text = ""; sent = true; }
    } catch (e) { refused = e.message; }
    finally { busy = false; }
  }

  onMount(async () => {
    if (sample != null) {
      const given = JSON.parse(sample);
      waiting = true;
      kept = given.note ? given : null;
      return;
    }
    try {
      const r = await b.call("members.mine", {});
      if (refusal(r)) return;
      waiting = waitingFrom(r.events);
      b.emit("access.waiting", { waiting }, { sticky: true });
      name = r.events.find((e) => e.type === "me")?.name ?? "";
      const n = r.events.find((e) => e.type === "note");
      kept = n ? { note: n.note, at: n.at } : null;
    } catch { /* not signed in: nothing to say */ }
  });
</script>

{#if waiting}
  <section class="waiting-note" data-surface="waiting-note" aria-labelledby="waiting-note-title" aria-busy={busy}>
    <h2 id="waiting-note-title">You are waiting for access</h2>
    <p class="wn-say">You are signed in{name ? " as " + name : ""}. Your own organization is ready: you are its admin, and you and your agents can work in it now. What you wait for is a role in an organization someone else runs. An admin has to grant it. Tell them what you need, and they will see it beside your name where they grant it.</p>
    {#if kept}
      <figure class="wn-kept" data-field="kept-note">
        <figcaption>Your note to the admins, written <span data-field="noted-at">{ago(kept.at)}</span>:</figcaption>
        <blockquote data-field="note">{kept.note}</blockquote>
      </figure>
    {/if}
    <form class="wn-form" onsubmit={(e) => { e.preventDefault(); send(); }}>
      <label for="waiting-note-text">{kept ? "Change your note" : "Your note to the admins"}</label>
      <textarea id="waiting-note-text" data-field="note-text" rows="3" bind:value={text} oninput={() => { sent = false; refused = ""; }}
        placeholder="What you are asking for: a team, a project, a role" aria-describedby="waiting-note-count"></textarea>
      <div class="wn-row">
        <span id="waiting-note-count" class="wn-count" data-over={over ? "" : undefined}>{bytes} of {NOTE_MAX} bytes</span>
        <button type="submit" data-action="members.note" disabled={busy || !text.trim()}>{kept ? "Replace note" : "Send note"}</button>
      </div>
      {#if refused}<p role="alert" data-refused>{refused}</p>{/if}
      {#if sent}<p role="status" data-sent>Sent. The admins see it beside your name.</p>{/if}
    </form>
  </section>
{/if}

<style>
  .waiting-note { max-width: 720px; margin: 18px auto; padding: 16px 20px; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); font-family: var(--font-text); font-size: var(--text-size); }
  h2 { margin: 0 0 6px; font: var(--weight-strong) 17px var(--font-display); color: var(--ink); }
  .wn-say { margin: 0 0 12px; color: var(--muted); }
  .wn-kept { margin: 0 0 12px; }
  .wn-kept figcaption { color: var(--muted); }
  .wn-kept blockquote { margin: 4px 0 0; padding: 6px 10px; white-space: pre-wrap; overflow-wrap: anywhere; background: var(--card); border-left: 3px solid var(--accent); border-radius: var(--radius-sm); }
  .wn-form { display: flex; flex-direction: column; gap: 6px; }
  .wn-form label { font-weight: var(--weight-medium); }
  textarea { width: 100%; padding: 6px 9px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); resize: vertical; }
  textarea:focus-visible, textarea:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .wn-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .wn-count { color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; }
  .wn-count[data-over] { color: var(--warn); }
  button { padding: 4px 12px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:focus-visible, button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  [role=alert] { margin: 0; color: var(--warn); }
  [role=status] { margin: 0; color: var(--muted); }
  @media (max-width: 720px) { .waiting-note { margin: 10px; padding: 12px; } }
</style>

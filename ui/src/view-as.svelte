<!-- ACCESS-77: View as — the users page's button that opens the app as a member, read-only, in a
     tab of its own. Placed by its bound mark in the member panel (users-list), shown there only to an
     admin of `*` and only for a person or a key; the service refuses anyone else (`session.view_as`
     is `everywhere`, an admin of `*` alone).

     It asks `session.view_as` for the member by the panel's opaque id — the principal never reaches
     the page — and gets the view's session (held to viewer@*, half an hour). It keeps the session in
     the `menger_view_as` cookie scoped to a socket path of the new tab's own, `/ws/as/<nonce>`, and
     opens `/app/?view-as=<nonce>&until=<end>`: that tab's boot (ui/index.html) dials that path, so the
     tab alone presents the cookie and every other tab stays the admin. The tab is opened at the
     press, before the call answers, so no popup blocker takes it; a refusal closes it and is said here.

       member — the directory's member id;
       name   — the member's heading, for the button's label;
       sample — draws the button and calls nothing (the sheet). -->
<script module>
  export const uses = ["session.view_as"];
</script>

<script>
  import { bus } from "plexus-ui/host";

  let { member = "", name = "", sample = null } = $props();
  const b = bus();
  let busy = $state(false);
  let said = $state("");

  const hex = (bytes) => [...bytes].map((x) => x.toString(16).padStart(2, "0")).join("");

  async function open() {
    if (sample != null || busy || !member) return;
    said = "";
    busy = true;
    const tab = window.open("about:blank", "_blank");
    try {
      const r = await b.call("session.view_as", { member });
      const view = r.events?.find((e) => e.type === "view_as");
      if (!r.ok || !view) throw new Error(r.events?.find((e) => e.type === "error")?.message || r.message || "View as was refused.");
      const nonce = hex(crypto.getRandomValues(new Uint8Array(16)));
      const ttl = Math.max(1, view.expires_at - Math.floor(Date.now() / 1000));
      const secure = location.protocol === "https:" ? "; Secure" : "";
      document.cookie = `menger_view_as=${view.token}; Path=/ws/as/${nonce}; Max-Age=${ttl}; SameSite=Strict${secure}`;
      const url = `/app/?view-as=${nonce}&until=${view.expires_at}#/`;
      if (tab) {
        tab.opener = null;
        tab.location.replace(url);
      } else {
        said = "The browser kept the tab from opening: allow pop-ups here, then press View as again.";
      }
    } catch (e) {
      tab?.close();
      said = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<span class="view-as">
  <button data-action="view-as" disabled={busy} title={"Open the app as " + (name || "this member") + ", read-only, in a new tab"} onclick={open}>{busy ? "Opening…" : "View as"}</button>
  {#if said}<span class="va-said" role="alert" data-field="view-as-refused">{said}</span>{/if}
</span>

<style>
  .view-as { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; }
  button { font: inherit; padding: 4px 10px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  button:hover, button:global([data-sheet~=hover]) { background: var(--hover); }
  button:focus-visible, button:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  button:disabled, button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .va-said { color: var(--muted); overflow-wrap: anywhere; }
</style>

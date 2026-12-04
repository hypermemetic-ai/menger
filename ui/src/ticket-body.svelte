<!-- SURFACE-3: a ticket's body, live on the page's `get` spec, so an amend
     redraws it in place. SURFACE-16: the rendering is ticket-view's, a sibling
     inlined here — no section for it, its markdown through the host's render
     (the engine's sanitizer: no script, no style, no handler). EDITOR-10: a
     lone file or URL in it drawn as its kind by media-draw, as the editor
     draws it. UI-20: drawn, it says `ticket.drawn { id }` for the page's
     loading tile. -->
<script module>
  export const uses = ["tickets.get", "tickets.watch"];
</script>

<script>
  import { setContext, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import TicketView from "./ticket-view.svelte";
  // EDITOR-20: the bodies drawn below give their ticket ids as pills (ticket-pills).
  import PillTable, { PILLS, drawPills } from "./ticket-pills.svelte";
  import { drawMedia } from "./media-draw.svelte";

  // A placed message supplies its whole body. Keep the same renderer, media
  // pass and frame bridge, with no ticket lookup, owner context or pill table.
  let { id = null, body = null } = $props();
  const message = $derived(body != null);
  setContext(PILLS, node => message ? null : drawPills(node));
  setContext("menger:inline-pages", () => message);
  // COMPS-16: what ticket-view's drawn tags sit in — this ticket (a tweet-writer saves itself back into it).
  setContext("menger:body-of", () => message ? null : ({ kind: "ticket", id }));
  const ticket = live({ snapshot: "tickets.get", params: () => ({ id }), changes: "tickets.watch", key: "id",
                        when: () => !message && !!id,
                        on: { amended: "upsert:ticket", status_changed: "upsert:ticket", kind_changed: "upsert:ticket", updated: "upsert:ticket",
                              labels_changed: "upsert:ticket", severity_changed: "upsert:ticket", frozen_changed: "upsert:ticket", hidden_changed: "upsert:ticket",
                              blockers_changed: "upsert:ticket", unlocks_changed: "upsert:ticket", unlocks_removed: "upsert:ticket", parent_changed: "upsert:ticket",
                              commits_linked: "upsert:ticket", commits_unlinked: "upsert:ticket", revision_restored: "upsert:ticket", deleted: "upsert:." } });
  const t = $derived(ticket.rows.find((r) => r.title != null));
  const b = bus();
  // UI-20: drawn for this id (answered, not resyncing to it), it says `ticket.drawn { id }` — sticky
  // (FRAME-53), so the page's loading tile hears it whenever it mounted.
  let drawnFor = null;
  $effect(() => {
    const s = ticket.status;
    if (!message && t && s !== "pending" && s !== "resyncing" && drawnFor !== id) { drawnFor = id; untrack(() => b.emit("ticket.drawn", { id }, { sticky: true })); }
  });
  // NOTES-9: a ticket's page no longer names itself the editor's last (EDITOR-4 did): `#/` opens the
  // note last opened and never a ticket, so the note a person was writing is still what it opens on.
</script>

<section class:ticket-body={!message} data-surface={message ? "message-body" : "ticket-body"} use:drawMedia={{ bus: b, text: body ?? t?.body }}>
  {#if !message}<PillTable/>{/if}
  {#key message}
    {#if message || t}<TicketView body={body ?? t?.body}/>{/if}
  {/key}
</section>

<style>
  .ticket-body { padding-top: 14px; border-top: var(--border) solid var(--line); }
</style>

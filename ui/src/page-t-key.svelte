<!-- V2-50 (main's TICKETS-36): the page page-t draws for a ticket it found by
     its uid — page-ticket by the key `get` answered (`key`), unless that key
     is also a name of another ticket: the original of two namesakes is keyed
     `CLX-2`, which as a name fits both (`get --id CLX-2` answers `ambiguous`),
     so its page would be the collision page. Then the page is drawn by the
     ticket's full address (`address`), which names it alone. A namesake
     made later is heard on the next open. SHELL.176-7: the key is read with
     page-ticket's own spec, so the engine shares the one read between this
     check and the page (it keys a collection by the whole spec): the ticket
     comes once for both, and the page draws from it at once.
     SV-4: real Svelte (svelte/1), page-t-key.rhx's port (ui/retired-rhx/). -->
<script module>
  export const uses = ["tickets.get", "tickets.watch"];
  // page-ticket's read of a ticket, as it writes it (and as jump-palette-sv does): the spec is the key the
  // engine shares a read by, so a change there is a change here. `a_ticket_opened_by_its_uid_link_reads_its_key_once`.
  const TICKET_ON = { amended: "upsert:ticket", status_changed: "upsert:ticket", kind_changed: "upsert:ticket", updated: "upsert:ticket",
                      labels_changed: "upsert:ticket", severity_changed: "upsert:ticket", frozen_changed: "upsert:ticket", hidden_changed: "upsert:ticket",
                      blockers_changed: "upsert:ticket", unlocks_changed: "upsert:ticket", unlocks_removed: "upsert:ticket", parent_changed: "upsert:ticket",
                      commits_linked: "upsert:ticket", commits_unlinked: "upsert:ticket", revision_restored: "upsert:ticket", deleted: "upsert:." };
</script>

<script>
  import { live } from "plexus-ui/host";
  import PageTicket from "plexus-ui:page-ticket";

  let { key, address = null } = $props();
  const named = live({ snapshot: "tickets.get", params: () => ({ id: key }), changes: "tickets.watch", key: "id", on: TICKET_ON });
  const ambiguous = $derived(named.rows.some((r) => Array.isArray(r.choices) || Array.isArray(r.candidates)));
  const shown = $derived(ambiguous && address != null ? address : key);
  // The page is given the ticket, never made again for another: while a new key is read the one on screen
  // stays, then the page takes the new id as a prop (its nav, its top and what is open in them stay).
  let last = $state(null);
  $effect(() => { if (named.status !== "pending") last = shown; });
  const now = $derived(named.status === "pending" ? last : shown);
</script>

<div class="page-t-key" data-surface="ticket-by-key" data-key={key}>
  {#if now == null}
    <div class="wait" data-loading aria-busy="true"></div>
  {:else}
    <PageTicket id={now}/>
  {/if}
</div>

<style>
  .wait { min-height: 100vh; min-height: var(--page-height, calc(100dvh - var(--foot, 0px))); background: var(--bg); }
</style>

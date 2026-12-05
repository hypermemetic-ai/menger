<script module>
  export const uses = ["tickets.get", "tickets.watch", "tickets.may", "tickets.amend", "tickets.inputs.list", "tickets.inputs.answer", "tickets.inputs.clear"];
</script>

<script>
  import { untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import BodyRenderer from "./body-renderer.svelte";
  import { toggled } from "./body-blocks.svelte";

  let { id } = $props();
  const ticket = live({ snapshot: "tickets.get", params: () => ({ id }), changes: "tickets.watch", key: "id",
                        on: { amended: "upsert:ticket", status_changed: "upsert:ticket", kind_changed: "upsert:ticket", updated: "upsert:ticket",
                              labels_changed: "upsert:ticket", severity_changed: "upsert:ticket", frozen_changed: "upsert:ticket", hidden_changed: "upsert:ticket",
                              blockers_changed: "upsert:ticket", unlocks_changed: "upsert:ticket", unlocks_removed: "upsert:ticket", parent_changed: "upsert:ticket",
                              commits_linked: "upsert:ticket", commits_unlinked: "upsert:ticket", revision_restored: "upsert:ticket", deleted: "upsert:." } });
  const t = $derived(ticket.rows.find((r) => r.title != null));
  const b = bus();
  const edits = "body.ticket."+crypto.randomUUID();
  const responses = edits+".answers";
  let admitted = $state(null);
  const access = $derived(admitted?.id === id ? admitted.access : "checking");
  const owner = $derived({kind:"ticket",id,access,channel:edits,readReason:access === "checking" ?
    "Checking editing access…" : "Editing access is required to save this ticket."});
  const inputs = live({snapshot:"tickets.inputs.list", params:() => ({ticket:id}), changes:"tickets.watch",
    key:"id", on:{input_changed:"upsert:input"}, when:() => /<m-(?:input|decision)[\s>]/i.test(t?.body ?? "")});
  const records = $derived(Object.fromEntries(inputs.rows.filter(i => i.id && i.state !== "removed").map(i => [i.id,i])));
  const answers = $derived({kind:"ticket",id,access,channel:responses,records,readReason:owner.readReason});
  $effect(() => {
    const target = id;
    let active = true;
    b.call("tickets.may",{id:target,role:"editor"}).then(r => {
      if (active) admitted = {id:target,access:r.events?.some(e => e.type === "may" && e.held) ? "write" : "read"};
    });
    return () => { active = false; };
  });
  function failure(r) {
    const refused = r.events?.find(e => e.type === "error" || e.type === "refused");
    return refused?.message ?? refused?.reason ?? (r.ok ? "" : r.message || "Write refused.");
  }
  $effect(() => b.on(responses, async e => {
    let error = "This input is unavailable.";
    if (access === "write" && e.id === id && ["answer","clear"].includes(e.action) && ["open","answered"].includes(records[e.input]?.state)) {
      const params = {ticket:id,input:e.input};
      if (e.action === "answer") params.value = e.value;
      error = failure(e.action === "answer" ? await b.call("tickets.inputs.answer",params) : await b.call("tickets.inputs.clear",params));
    }
    b.emit(responses+".saved",{request:e.request,error});
  }));
  let saving = false, editError = $state(null);
  $effect(() => b.on(edits, async e => {
    let error = "This ticket has changed. Read the task again.";
    if (!saving && access === "write" && e.id === id && e.original === t?.body) {
      saving = true;
      try {
        const read = await b.call("tickets.get",{id});
        const src = read.events?.find(x => x.ticket)?.ticket.body;
        if (access === "write" && e.id === id && src === e.original && src.slice(e.from).split("\n",1)[0] === e.line) {
          const next = toggled(e.line,0);
          if (next !== e.line) error = failure(await b.call("tickets.amend",{id,body:src.slice(0,e.from)+next+src.slice(e.from+e.line.length)}));
        }
      } finally { saving = false; }
    }
    editError = error ? {id:e.id, original:e.original, error} : null;
    b.emit(edits+".saved",{request:e.request,error});
  }));
  // UI-20: drawn for this id (answered, not resyncing to it), it says `ticket.drawn { id }` — sticky
  // (FRAME-53), so the page's loading tile hears it whenever it mounted.
  let drawnFor = null;
  $effect(() => {
    const s = ticket.status;
    if (t && s !== "pending" && s !== "resyncing" && drawnFor !== id) { drawnFor = id; untrack(() => b.emit("ticket.drawn", { id }, { sticky: true })); }
  });
  // NOTES-9: a ticket's page no longer names itself the editor's last (EDITOR-4 did): `#/` opens the
  // note last opened and never a ticket, so the note a person was writing is still what it opens on.
</script>

<section class="ticket-body" data-surface="ticket-body">
  {#if t?.body}<BodyRenderer body={t.body} {owner} {answers} pills={{kind:"tickets"}} attachments={{kind:"authenticated"}}/>
  {:else if t}<article data-surface="ticket-view"><p data-field="body" data-empty>No body yet.</p></article>{/if}
  {#if editError?.id === id && editError.original !== t?.body}<p role="alert">{editError.error}</p>{/if}
</section>

<style>
  .ticket-body { padding-top: 14px; border-top: var(--border) solid var(--line); }
</style>

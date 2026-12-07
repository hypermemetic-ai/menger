<!-- V2-20: a ticket's questions, answered in place — `tickets.inputs.list`
     live by `tickets.watch`'s `input_changed`. A decision is its options, a
     click answers; a multi its boxes and `save`; a text its box and `save`
     (`ctrl+enter`); each with a why. An answered one says what and who, and
     can be cleared or closed; a closed one reopened; a withdrawn or removed
     one says so and takes nothing. Under them, `ask` files a new question,
     and the queue: the ticket's entry (`tickets.queued { id }`), or a form
     that puts it in front of the owner, with the urgency and why.
     Keys (through the bus's `keys`): `a` the first open question, `q` the
     queue's form. A refusal is the service's words, `data-refused`.
     `sample` draws given inputs, for the sheet: every kind in every state. -->
<script module>
  export const suite = "questions";
  export const uses = ["tickets.inputs.list", "tickets.inputs.ask", "tickets.inputs.answer", "tickets.inputs.clear", "tickets.inputs.close",
                       "tickets.inputs.reopen", "tickets.queued", "tickets.queue", "tickets.unqueue", "tickets.watch"];
  const URGENCIES = ["whenever", "today", "now", "blocking"];
</script>

<script>
  import QuestionCard from "./question-card.svelte";
  import SearchSelect from "./search-select.svelte";
  import { bus, live } from "plexus-ui/host";
  import { tick as settled } from "svelte";

  let { id, sheet = null, sample = null } = $props();
  const b = bus();
  const inputs = live({ snapshot: "tickets.inputs.list", params: () => ({ ticket: id }), changes: "tickets.watch", key: "id", on: { input_changed: "upsert:input" } });
  // One watch for the section (the page is held to a count of them): the
  // entry is read once, and again when an input moves — closing the last it
  // names takes it out — or a write here moves it; `limit` is what changes,
  // and names nothing with `id`.
  let reads = $state(1);
  const moved = $derived(inputs.rows.reduce((n, i) => n + (i.history?.length ?? 0) + 1, 0));
  const queued = live({ snapshot: "tickets.queued", params: () => ({ id, limit: 1 + (reads + moved) % 999 }), key: "id",
                        on: { queue_row: "upsert:.", page: "upsert:.", queue_end: "upsert:." } });
  // A prop crosses a mark as text: the sheet's inputs are JSON.
  const drawn = $derived(sample == null ? null : JSON.parse(sample));
  const list = $derived((drawn ?? inputs.rows).filter((i) => i.id != null && i.state !== "removed"));
  const open = $derived(list.filter((i) => i.state === "open"));
  const entry = $derived(queued.rows.find((r) => r.id === id)?.entry ?? null);
  // What is being written, by input id: its ticks or text, and why.
  let ticks = $state({});
  let texts = $state({});
  let whys = $state({});
  let asked = $state("");
  let urgency = $state("today");
  let reason = $state("");
  let names = $state({});
  let refused = $state("");
  let landed = $state("");
  let root;

  // FRAME-37: the answer always resolves — `ok`, `events`, `message`.
  function heard(a, then) {
    if (a.ok) {
      refused = "";
      then?.(a);
    } else {
      refused = String(a.message ?? "refused").replace(/^Invalid params: /, "");
      landed = "";
    }
    return a;
  }
  const answer = (i, value) => {
    const rationale = (whys[i.id] ?? "").trim();
    return b.call("tickets.inputs.answer", { ticket: id, input: i.id, value, ...(rationale ? { rationale } : {}) }).then((a) => heard(a, () => {
      landed = `answered ${i.id}`;
      whys[i.id] = "";
    }));
  };
  const tick = (i, value) => {
    const had = ticks[i.id] ?? i.answer?.value?.options ?? [];
    ticks[i.id] = had.includes(value) ? had.filter((v) => v !== value) : [...had, value];
  };
  const ticked = (i, value) => (ticks[i.id] ?? i.answer?.value?.options ?? []).includes(value);
  const reply = (i) => answer(i, { type: "text", text: texts[i.id] ?? "" }).then((a) => a.ok && (texts[i.id] = ""));
  // EDITOR-13: ctrl+enter in a reply sends it — the engine's chord, heard in the reply box it was pressed in.
  const replyKey = (ev) => { const i = list.find((x) => x.id === ev?.target?.data?.["reply-to"]); if (i) reply(i); };
  const clear = (i) => b.call("tickets.inputs.clear", { ticket: id, input: i.id }).then((a) => heard(a));
  const close = (i) => b.call("tickets.inputs.close", { ticket: id, input: i.id }).then((a) => heard(a));
  const reopen = (i) => b.call("tickets.inputs.reopen", { ticket: id, input: i.id }).then((a) => heard(a));
  function ask(ev) {
    ev?.preventDefault?.();
    b.call("tickets.inputs.ask", { ticket: id, question: asked }).then((a) => heard(a, () => {
      landed = `asked ${a.events.find((e) => e.type === "input_changed")?.input?.id ?? ""}`;
      asked = "";
    }));
  }
  function queue(ev) {
    ev?.preventDefault?.();
    const input = Object.keys(names).filter((k) => names[k]);
    b.call("tickets.queue", { id, urgency, reason, ...(input.length ? { input } : {}) }).then((a) => heard(a, () => {
      landed = "queued";
      reason = "";
      reads += 1;
    }));
  }
  const unqueue = () => b.call("tickets.unqueue", { id }).then((a) => heard(a, () => (reads += 1)));
  const focus = (sel) => root?.querySelector(sel)?.focus();
  b.keys({
    a: { to: () => focus(".tq-item[data-state=open] button, .tq-item[data-state=open] input, .tq-item[data-state=open] textarea"), label: "the first open question" },
    q: { to: () => focus("[data-form='tickets.queue'] input[name=reason]"), label: "queue this ticket" },
    "ctrl+enter": { to: replyKey, label: "send the reply" },
  });
  function reveal(node, id) {
    const requested = new URLSearchParams(location.hash.split("?")[1]).get("input");
    if (requested === id) settled().then(() => { if (node.isConnected) node.focus(); });
  }
</script>

<section class="ticket-questions" data-surface="ticket-questions" bind:this={root} data-asking={open.length}>
  <h2 class="sec">Questions <span class="n">{list.length}</span></h2>
  {#if sheet === "loading" || (!drawn && inputs.status === "pending")}<div data-loading aria-busy="true"><i class="bone"></i></div>{/if}
  {#each list as i (i.id)}
    <QuestionCard {i} {reveal} {answer} {clear} {close} {reopen} {ticked} {tick} {reply}
      options={ticks[i.id] ?? i.answer?.value?.options ?? []} bind:text={texts[i.id]} bind:why={whys[i.id]}/>
  {/each}
  {#if !drawn && inputs.status === "live" && list.length === 0}<p class="empty" data-empty>nothing asked</p>{/if}
  <form class="add" data-form="tickets.inputs.ask" onsubmit={ask}>
    <input class="in" name="question" autocomplete="off" spellcheck="false" placeholder="ask the owner" bind:value={asked}/>
    <button class="btn" data-action="tickets.inputs.ask" data-idle={asked.trim() === "" ? "true" : "false"}>ask</button>
  </form>
  {#if entry}
    <p class="tq-queued" data-field="queued" data-urgency={entry.urgency}>
      <span class="tq-urgency">{entry.urgency}</span> {entry.reason}
      <button class="link" data-action="tickets.unqueue" onclick={unqueue}>take out</button>
    </p>
  {:else}
    <form class="add" data-form="tickets.queue" onsubmit={queue}>
      <SearchSelect label="urgency" options={URGENCIES} bind:value={urgency}/>
      <input class="in" name="reason" autocomplete="off" spellcheck="false" placeholder="why the owner should look" bind:value={reason}/>
      {#if open.length}
        <span class="tq-names">
          {#each open as i (i.id)}<label class="tq-tick"><input type="checkbox" name="input" data-input-name={i.id} bind:checked={names[i.id]}/> {i.id}</label>{/each}
        </span>
      {/if}
      <button class="btn" data-action="tickets.queue" data-idle={reason.trim() === "" ? "true" : "false"}>queue</button>
    </form>
  {/if}
  {#if refused}<p class="refused" data-refused role="alert">{refused}</p>{/if}
  {#if landed}<p class="landed">{landed}</p>{/if}
</section>

<style>
  .ticket-questions { color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .ticket-questions .sec { display: flex; gap: 7px; align-items: baseline; margin: 22px 0 6px; font-size: 13px; font-weight: var(--weight-medium); color: var(--muted); text-transform: uppercase; letter-spacing: .06em; }
  .ticket-questions .n { color: var(--ink); font-variant-numeric: tabular-nums; text-transform: none; letter-spacing: 0; }
  .ticket-questions .tq-tick { display: inline-flex; gap: 4px; align-items: center; }
  .ticket-questions .link { padding: 0; font: inherit; color: var(--accent); background: none; border: 0; cursor: pointer; }
  .ticket-questions .in { padding: 2px 6px; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .ticket-questions .in:focus-visible, .ticket-questions .in:global([data-sheet~=focus]) { outline: var(--border) solid var(--accent); outline-offset: 1px; }
  .ticket-questions .btn { padding: 2px 10px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  .ticket-questions .btn[data-idle=true] { opacity: .5; }
  .ticket-questions .add { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; margin-top: 10px; }
  .ticket-questions .add input[name=question], .ticket-questions .add input[name=reason] { flex: 1; min-width: 140px; }
  .ticket-questions .tq-names { display: inline-flex; flex-wrap: wrap; gap: 6px; font-size: 13px; color: var(--muted); }
  .ticket-questions .tq-queued { margin: 10px 0 0; }
  .ticket-questions .tq-urgency { padding: 0 6px; font-size: 13px; line-height: 16px; text-transform: uppercase; letter-spacing: .06em; color: var(--accent); border: var(--border) solid var(--accent); border-radius: var(--radius-sm); }
  .ticket-questions .tq-queued[data-urgency=blocking] .tq-urgency, .ticket-questions .tq-queued[data-urgency=now] .tq-urgency { color: var(--warn); border-color: var(--warn); }
  .ticket-questions .refused { margin: 6px 0 0; color: var(--warn); }
  .ticket-questions .landed, .ticket-questions .empty { margin: 6px 0 0; color: var(--muted); }
  .ticket-questions .bone { display: block; height: 10px; margin: 8px 0; background: var(--skeleton); border-radius: var(--radius-sm); }
</style>

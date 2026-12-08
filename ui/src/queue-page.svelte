<!-- V2-20: the owner's queue, at #/queue — `tickets.queued`, most urgent
     first, then the oldest, as the service orders it; live by `tickets.watch`
     (`queued` upserts or moves a row, `snoozed` marks it, `unqueued` and
     `deleted` take it out; the head's count and the clock move with them).
     APP-121: open questions from other tickets and waiting notes follow the queue.
     APP-123: a question is under its ticket or note, one row each, saying how
     many are open, queued or not. A press on a row opens it in place to one
     question at a time: its words, its answer (`tickets.inputs.answer`; a
     note's thread is replied to and resolved), the next and the one before.
     At 820 px or less a closed row holds no button: its actions are one line
     of 44 px controls in the opened row.
     Each urgency is a band; a row says the ticket, why, how many
     questions it asks, how long it has waited, and until when it sleeps.
     Keys (through the bus's `keys`): `j` `k` move, `enter` opens, `s` snoozes
     an hour, `d` takes it out, `c` asks for changes (the row's form: its
     words go back to whoever queued it), `o` opens the row's questions, `n`
     and `p` step through them, `g b` the board. Past a page, `more` asks a
     longer one, to the service's 1,000; the head says how many there are.
     `sample` draws given rows, for the sheet: every urgency and a snooze. -->
<script module>
  export const suite = "questions";
  export const uses = ["tickets.queued", "tickets.watch", "tickets.snooze", "tickets.unqueue", "tickets.request_changes", "tickets.inputs.list", "tickets.list", "tickets.inputs.answer", "notes.reply", "notes.resolve"];
  export const BANDS = ["blocking", "now", "today", "whenever"];
  const STEP = 200, MOST = 1000;
  const ago = (from, now) => {
    const s = Math.max(0, now - from);
    if (s < 60) return "now";
    if (s < 3600) return `${Math.floor(s / 60)}m`;
    if (s < 86400) return `${Math.floor(s / 3600)}h`;
    return `${Math.floor(s / 86400)}d`;
  };
</script>

<script>
  import { tick, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";

  let { sheet = null, sample = null, threads = "[]", noteissue = "" } = $props();
  const b = bus();
  const base = location.hash.startsWith("#/sv/") ? "#/sv/" : "#/";
  // EDITOR-4: the board itself is #/board (#/ is the editor); under #/sv/ the alias stays.
  const board = base === "#/" ? "#/board" : base;
  let limit = $state(STEP);
  const queue = live({ snapshot: "tickets.queued", params: () => ({ limit }), changes: "tickets.watch", key: "id",
                       on: { queue_row: "upsert:.", queued: "upsert:.", snoozed: "upsert:.", unqueued: "remove:id", deleted: "remove:ids", page: "upsert:.", queue_end: "upsert:." } });
  // Keep open inputs even while queued. The title projection supplies the
  // eligible ticket ids across the whole queue, including unloaded pages.
  const inputParams={state:"open",limit:1000};
  const titleParams={filter:"asking and not queued",fields:["id","uid","title"],limit:10000};
  const inputs=live({snapshot:"tickets.inputs.list",params:inputParams,key:"id",on:{input:"upsert:input",page:"upsert:."},when:()=>sample==null});
  const titles=live({snapshot:"tickets.list",params:titleParams,key:"id",on:{summary:"upsert:summary",page:"upsert:."},when:()=>sample==null});
  let ticketQuestions=$state.raw([]), readIssue=$state(""), known=$state(false);
  // Answered here, until the watch says so too.
  let gone=$state.raw(new Set());
  $effect(()=>{
    if ([inputs.status,titles.status].some(s=>s==="error" || s==="refused")) {
      ticketQuestions=[];readIssue=inputs.message || titles.message || "Could not read questions.";return;
    }
    if (inputs.status!=="live" || titles.status!=="live") return;
    const firstInputs=inputs.rows, firstTitles=titles.rows;
    let current=true, timer, ready=false, reading=false, retry=false, events=[];
    const questions=new Map(), names=new Map(), eligible=new Set();
    const key=q=>JSON.stringify([q.ticket,q.id]);
    function put(q) {
      if(q.state==="open") questions.set(key(q),q);
      else questions.delete(key(q));
    }
    function show() {
      // Every open question: a queued ticket's are drawn with its entry,
      // the others under their ticket's name.
      ticketQuestions=[...questions.values()].map(q=>({key:key(q),ticket:q.ticket,input:q,time:q.asked_unix*1000,
        name:eligible.has(q.ticket) ? names.get(q.ticket)??null : null}));
      const held=untrack(()=>gone);
      if(held.size) { const still=[...held].filter(k=>questions.has(k)); if(still.length!==held.size) gone=new Set(still); }
      known=true;
    }
    async function pages(call,field) {
      const all=[];
      let after;
      do {
        const result=await call(after);
        const error=result.events.find(e=>e.type==="error" || e.type==="refused");
        if (!result.ok || error) throw Error(error?.message || result.message);
        all.push(...result.events.flatMap(e=>e.items??[e]).map(e=>e[field]).filter(Boolean));
        after=result.events.find(e=>e.type==="page")?.next;
      } while(current && after);
      return all;
    }
    async function read() {
      if(reading) {retry=true;return;}
      ready=false;reading=true;events=[];
      try {
        const [all,selected]=await Promise.all([
          pages(after=>b.call("tickets.inputs.list",{...inputParams,after}),"input"),
          pages(after=>b.call("tickets.list",{...titleParams,after}),"summary")
        ]);
        if(!current) return;
        questions.clear();names.clear();eligible.clear();
        for(const q of all) if(q.ticket) put(q);
        for(const t of selected) if(t.id) {eligible.add(t.id);names.set(t.id,t);}
        ready=true; readIssue="";
      } catch(e) {if(current) readIssue=e.message;}
      finally {
        reading=false;
        if (current && retry) {retry=false;read();}
        else if(current && ready) flush();
      }
    }
    async function flush() {
      if(!ready || !current) return;
      const batch=events;events=[];
      for(const e of batch) {
        if(e.input) put(e.input);
        if(e.ticket?.title!=null) names.set(e.ticket.id,{id:e.ticket.id,uid:e.ticket.uid,title:e.ticket.title});
        for(const t of e.tickets??[]) if(t.title!=null) names.set(t.id,{id:t.id,uid:t.uid,title:t.title});
        if(e.type==="entered") eligible.add(e.id);
        if(e.type==="left" || e.type==="queued") eligible.delete(e.id);
        if(e.type==="deleted") for(const id of e.ids) eligible.delete(id);
      }
      const missing=[...eligible].filter(id=>!names.has(id));
      if(missing.length) {
        // A previously closed input reopened without an amendment, or a
        // ticket already queued at mount left the queue: fetch only links
        // we have never seen, once for the batch.
        const filter=missing.map(id=>"ticket "+id).join(" or ");
        const params={...titleParams,filter:filter.length<=4096 ? filter : titleParams.filter};
        try {
          const found=await pages(after=>b.call("tickets.list",{...params,after}),"summary");
          if(!current) return;
          for(const t of found) if(!names.has(t.id)) names.set(t.id,t);
        } catch(e) {if(current) readIssue=e.message;}
      }
      if(current) show();
    }
    const sub=b.stream("tickets.watch",{filter:titleParams.filter},({content:e})=>{
      if(!e) return;
      if(e.type==="watch_closed" || e.type==="refused") { current=false;ticketQuestions=[];readIssue=e.message;return; }
      if(["recount","lagged","reshortcoded","restored","undeleted"].includes(e.type)) {read();return;}
      if (!["input_changed","amended","updated","updated_many","queued","created","deleted","entered","left","unqueued"].includes(e.type)) return;
      events.push(e);clearTimeout(timer);timer=setTimeout(flush,60);
    });
    // A remount can reacquire a five-second-old live snapshot. Publish
    // its first page immediately, then read under the subscribed watch.
    for(const q of firstInputs) if(q.ticket) put(q);
    for(const t of firstTitles) if(t.id) { names.set(t.id,t);eligible.add(t.id); }
    untrack(()=>{ if(!ticketQuestions.length) show(); read(); });
    return ()=>{current=false;clearTimeout(timer);sub.stop();};
  });
  // A prop crosses a mark as text: the sheet's rows are JSON.
  const drawn = $derived(sample == null ? null : JSON.parse(sample));
  const rows = $derived((drawn ?? queue.rows.filter((r) => r.id != null)).slice().sort((x, y) =>
    BANDS.indexOf(x.entry.urgency) - BANDS.indexOf(y.entry.urgency) || x.entry.queued_unix - y.entry.queued_unix));
  const end = $derived(queue.rows.find((r) => r.count != null));
  const more = $derived(queue.rows.find((r) => r.id == null && "remaining" in r)?.remaining ?? 0);
  // The server's clock: the answer's, and every write heard since.
  const now = $derived(rows.reduce((at, r) => Math.max(at, r.entry.asked_unix ?? r.entry.queued_unix), end?.now_unix ?? 0));
  const total = $derived(rows.length + more);
  const asleep = $derived(rows.filter((r) => (r.entry.snoozed_until_unix ?? 0) > now).length);
  const loading = $derived(sheet === "loading" || (!drawn && queue.status === "pending"));
  let at = $state(0);
  let listBox;
  const oldest = (a, b) => a.time - b.time || a.key.localeCompare(b.key);
  // A ticket's open questions, oldest first.
  const asked = $derived.by(() => {
    const by = new Map();
    for (const q of ticketQuestions) {
      if (gone.has(q.key)) continue;
      if (!by.has(q.ticket)) by.set(q.ticket, []);
      by.get(q.ticket).push(q);
    }
    for (const list of by.values()) list.sort(oldest);
    return by;
  });
  const item = (q, t) => ({ key: q.key, ticket: q.ticket, input: q.input, question: q.input.question ?? q.input.id, kind: q.input.kind, time: q.time,
                            href: ticketHref(t, base) + "?input=" + encodeURIComponent(q.input.id) });
  // What a queued row asks: its ticket's open questions.
  const asks = (r) => (drawn ? [] : (asked.get(r.id) ?? []).map((q) => item(q, r.ticket ?? r)));
  // The tickets and notes that ask and are not queued above: one row each, the one that has waited longest first.
  const groups = $derived.by(() => {
    const queued = new Set(rows.map((r) => r.id));
    const all = [];
    for (const [ticket, list] of asked) {
      const t = list[0].name;
      if (queued.has(ticket) || !t) continue;
      all.push({ key: "t:" + ticket, id: ticket, title: t.title, href: ticketHref(t, base), time: list[0].time, items: list.map((q) => item(q, t)) });
    }
    const notes = new Map();
    for (const t of JSON.parse(threads)) {
      const key = t.group || "n:" + (t.note ?? t.href);
      if (!notes.has(key)) notes.set(key, { key, id: null, title: t.place, href: t.route ?? t.href.split("?")[0], time: t.time, items: [] });
      notes.get(key).items.push(t);
    }
    for (const g of notes.values()) { g.items.sort(oldest); g.time = g.items[0].time; all.push(g); }
    return all.sort(oldest);
  });
  const open = $derived(groups.reduce((n, g) => n + g.items.length, 0));
  const length = $derived(rows.length + groups.length);
  const selected = $derived(length ? Math.min(at, length - 1) : -1);
  const here = $derived(rows[selected]);
  const group = $derived(here ? null : groups[selected - rows.length]);
  // The row that is open, and which of its questions is shown.
  let opened = $state(null);
  let step = $state(0);
  const shown = (items) => items[Math.min(step, items.length - 1)];
  const href = $derived(here ? ticketHref(here.ticket ?? here, base) : group ? (opened === group.key ? shown(group.items) : group.items[0]).href : undefined);
  let clock = $state(Date.now());
  $effect(() => { const timer = setInterval(() => clock = Date.now(), 60000); return () => clearInterval(timer); });
  let refused = $state("");

  const said = (a) => { refused = a.ok ? "" : String(a.message ?? "refused").replace(/^Invalid params: /, ""); };
  const snooze = (id) => b.call("tickets.snooze", { id, minutes: 60 }).then(said);
  const done = (id) => b.call("tickets.unqueue", { id }).then(said);
  // The row whose change request is open, and its words.
  let asking = $state(null);
  let words = $state("");
  let form;
  function changes(id) {
    asking = id;
    words = "";
    tick().then(() => form?.querySelector("textarea")?.focus());
  }
  function sendChanges(ev) {
    ev?.preventDefault?.();
    b.call("tickets.request_changes", { id: asking, body: words }).then((a) => {
      said(a);
      if (a.ok) asking = null;
    });
  }
  // EDITOR-13: the open request's keys are the engine's, bound while it is open.
  $effect(() => {
    if (asking == null) return;
    return b.keys({
      "ctrl+enter": { to: () => sendChanges(), label: "send the change request", in_inputs: true, only: true },
      escape: { to: () => (asking = null), label: "close the change request", in_inputs: true, only: true },
    });
  });
  function select(offset) {
    at = Math.max(0, Math.min(Math.max(selected, 0) + offset, length - 1));
    tick().then(() => listBox?.querySelector("[data-selected=true]")?.scrollIntoView({block: "nearest"}));
  }
  b.keys({
    j: { to: () => select(1), label: "next in the queue" },
    k: { to: () => select(-1), label: "previous in the queue" },
    enter: { to: () => href && b.navigate(href), label: "open it" },
    s: { to: () => here && snooze(here.id), label: "snooze it an hour" },
    d: { to: () => here && done(here.id), label: "take it out of the queue" },
    c: { to: () => here && changes(here.id), label: "request changes" },
    o: { to: () => openHere(), label: "open its questions, or close them" },
    n: { to: () => walk(1), label: "the next question" },
    p: { to: () => walk(-1), label: "the question before" },
    "g b": { to: () => b.navigate(board), label: "the board" },
  });
  const questions = (e) => (e.inputs?.length ? e.inputs.length : e.input ? 1 : 0);
  // How many a queued row says: its open questions once they are read, what its entry names until then.
  const count = (r, items) => (known && !drawn ? items.length : questions(r.entry));
  // A row with no question has something to open only where its actions are inside it.
  const narrow = () => matchMedia("(max-width: 820px)").matches;
  function toggle(key, index, n = 1) {
    if (index != null) at = index;
    if (!n && !narrow()) return;
    opened = opened === key ? null : key;
    step = 0;
  }
  // A press anywhere on a row that is not a link or a control opens it.
  function press(ev, key, index, n) {
    if (ev.target.closest("a, button, input, textarea, label, form, [data-panel]")) return;
    toggle(key, index, n);
  }
  const openHere = () => {
    if (selected < 0) return;
    toggle(here ? "t:" + here.id : group.key, selected, here ? asks(here).length : 1);
  };
  const walk = (offset) => {
    const items = here ? asks(here) : group?.items ?? [];
    if (opened == null || !items.length) return;
    step = Math.max(0, Math.min(Math.min(step, items.length - 1) + offset, items.length - 1));
  };
  // What is being written, by question.
  let texts = $state({});
  let ticks = $state({});
  const answered = (q, a) => {
    said(a);
    if (!a.ok) return;
    texts[q.key] = "";
    if (q.input) gone = new Set([...gone, q.key]);
  };
  const answer = (q, value) => b.call("tickets.inputs.answer", { ticket: q.ticket, input: q.input.id, value }).then((a) => answered(q, a));
  const ticked = (q, value) => {
    const had = ticks[q.key] ?? [];
    ticks[q.key] = had.includes(value) ? had.filter((v) => v !== value) : [...had, value];
  };
  // A note's thread: the reply stays in it, and resolving it is what takes it out of the queue.
  const reply = (q) => b.call("notes.reply", { id: q.note, thread: q.thread, body: texts[q.key] ?? "" }).then((a) => answered(q, a));
  const resolve = (q) => b.call("notes.resolve", { id: q.note, thread: q.thread }).then(said);
  const send = (q) => (q.input ? answer(q, { type: "text", text: texts[q.key] ?? "" }) : reply(q));
  // EDITOR-13: ctrl+enter in a reply box sends it — the engine's chord, heard in the box it was pressed in (`data-reply`).
  const replyKey = (ev) => { const key = ev?.target?.data?.reply; const q = key == null ? null : [...rows.flatMap((r) => asks(r)), ...groups.flatMap((g) => g.items)].find((x) => String(x.key) === String(key)); if (q) send(q); };
  $effect(() => { const send_ = { to: replyKey, label: "send the reply", in_inputs: true }; return b.keys({ "ctrl+enter": send_, "meta+enter": send_ }); });
</script>

{#snippet panel(items)}
  {@const q = shown(items)}
  {@const i = items.indexOf(q)}
  <div class="q-panel" data-panel data-question={q.key} data-kind={q.kind}>
    <div class="q-step">
      <span data-field="step">{i + 1} of {items.length}</span>
      <span class="q-meta">{q.kind} · {ago(q.time / 1000, clock / 1000)}</span>
      {#if items.length > 1}
        <button class="q-nav" data-action="before" aria-label="the question before" disabled={i === 0} onclick={() => (step = i - 1)}>‹</button>
        <button class="q-nav" data-action="next" aria-label="the next question" disabled={i === items.length - 1} onclick={() => (step = i + 1)}>›</button>
      {/if}
    </div>
    <p class="q-ask" data-field="question">{q.question}</p>
    {#if q.kind === "choice"}
      <div class="q-opts" role="group" aria-label={q.question}>
        {#each q.input.options ?? [] as o (o.value)}
          <button class="q-opt" data-option={o.value} data-recommended={o.recommended ? "true" : "false"} onclick={() => answer(q, { type: "choice", option: o.value })}>{o.label}</button>
        {/each}
      </div>
    {:else if q.kind === "multi"}
      <div class="q-opts">
        {#each q.input.options ?? [] as o (o.value)}
          <label class="q-tick"><input type="checkbox" data-option={o.value} checked={(ticks[q.key] ?? []).includes(o.value)} onchange={() => ticked(q, o.value)}/> {o.label}</label>
        {/each}
        <button class="q-act q-send" data-action="tickets.inputs.answer" onclick={() => answer(q, { type: "multi", options: ticks[q.key] ?? [] })}>answer</button>
      </div>
    {:else if !q.input && !q.thread}
      <a class="q-act" href={q.href}>Open comment</a>
    {:else}
      <div class="q-reply">
        <textarea class="q-in" name="reply" rows="2" spellcheck="false" placeholder="your reply" aria-label="your reply" bind:value={texts[q.key]} data-reply={q.key}></textarea>
        {#if q.input}
          <button class="q-act q-send" data-action="tickets.inputs.answer" data-idle={(texts[q.key] ?? "").trim() === "" ? "true" : "false"} onclick={() => send(q)}>answer</button>
        {:else}
          <button class="q-act q-send" data-action="notes.reply" data-idle={(texts[q.key] ?? "").trim() === "" ? "true" : "false"} onclick={() => send(q)}>reply</button>
          <button class="q-act q-send" data-action="notes.resolve" onclick={() => resolve(q)}>resolve</button>
        {/if}
      </div>
    {/if}
    {#if q.input?.recommendation}<p class="q-rec" data-field="recommendation">{q.input.recommendation}</p>{/if}
    <a class="q-there" href={q.href}>{q.input ? "on its ticket" : "in its note"}</a>
  </div>
{/snippet}

<section class="queue-page" data-surface="queue-page" data-state={queue.status}>
  <header class="q-head">
    <h1 class="q-title">queue</h1>
    <span class="q-count" data-field="count">{open ? total+" queued · "+open+" open "+(open===1 ? "question" : "questions") : total}</span>
    {#if asleep}<span class="q-sleep" data-field="snoozed">{asleep} snoozed</span>{/if}
    <span class="q-keys" data-keys><kbd>j</kbd><kbd>k</kbd> move <kbd>enter</kbd> open <kbd>o</kbd> questions <kbd>s</kbd> snooze <kbd>d</kbd> done <kbd>c</kbd> changes</span>
  </header>
  {#if refused || readIssue || noteissue}<p class="q-refused" data-refused role="alert">{refused || readIssue || noteissue}</p>{/if}
  <div class="q-rows" data-field="rows" bind:this={listBox}>
    {#if loading}
      <div data-loading aria-busy="true"><i class="bone"></i><i class="bone"></i><i class="bone"></i></div>
    {:else if rows.length === 0}
      <p class="q-empty" data-empty>{open ? "No queued tickets" : "nothing waits on you"}</p>
    {:else}
      {#each rows as r, i (r.id)}
        {@const items = asks(r)}
        {@const n = count(r, items)}
        {@const key = "t:" + r.id}
        {#if i === 0 || rows[i - 1].entry.urgency !== r.entry.urgency}
          <h2 class="q-band" data-band={r.entry.urgency}>{r.entry.urgency}</h2>
        {/if}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="q-row" data-id={r.id} data-menu-ticket={r.id} data-now={now} data-urgency={r.entry.urgency} data-selected={i === selected ? "true" : "false"}
             data-snoozed={(r.entry.snoozed_until_unix ?? 0) > now ? "true" : "false"} data-open={opened === key ? "true" : "false"} data-asks={n}
             onclick={(ev) => press(ev, key, i, items.length)}>
          <i class="q-mark" aria-hidden="true"></i>
          <a class="q-id" href={ticketHref(r.ticket ?? r, base)}>{r.id}</a>
          <span class="q-what">
            <span class="q-name" data-field="title">{r.ticket.title}</span>
            <span class="q-why" data-field="reason">{r.entry.reason}</span>
          </span>
          <button class="q-toggle" data-action="open" data-field="asks" data-n={n} aria-expanded={opened === key ? "true" : "false"}
                  aria-label={n ? n + " open " + (n === 1 ? "question" : "questions") : "its actions"} onclick={() => toggle(key, i, items.length)}>{#if n}<b>{n}</b> {n === 1 ? "question" : "questions"}{/if}<i class="q-chev" aria-hidden="true">›</i></button>
          <span class="q-age" data-field="age">{ago(r.entry.queued_unix, now)}</span>
          <span class="q-acts" data-field="actions">
            <button class="q-act" data-action="tickets.snooze" onclick={() => snooze(r.id)}>snooze</button>
            <button class="q-act" data-action="tickets.unqueue" onclick={() => done(r.id)}>done</button>
            <button class="q-act" data-action="tickets.request_changes" onclick={() => changes(r.id)}>changes</button>
          </span>
          {#if opened === key && items.length}{@render panel(items)}{/if}
        </div>
        {#if asking === r.id}
          <form class="q-changes" data-form="tickets.request_changes" bind:this={form} onsubmit={sendChanges}>
            <textarea class="q-in" name="body" rows="2" spellcheck="false" placeholder="what to change" aria-label="what to change" bind:value={words}></textarea>
            <button class="q-act" data-idle={words.trim() === "" ? "true" : "false"}>send</button>
          </form>
        {/if}
      {/each}
      {#if more > 0 && limit < MOST}
        <button class="q-more" data-action="more" onclick={() => (limit = Math.min(limit + STEP, MOST))}>{more} more</button>
      {/if}
    {/if}
    {#if groups.length}
      <h2 class="q-band" data-open-questions>{groups.some(g=>g.items.some(q=>q.kind.endsWith("comment"))) ? "Open questions and comments" : "Open questions"}</h2>
      {#each groups as g, i (g.key)}
        {@const n = g.items.length}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="q-row q-group" data-group={g.key} data-menu-ticket={g.id} data-selected={rows.length + i === selected ? "true" : "false"}
             data-open={opened === g.key ? "true" : "false"} data-asks={n} onclick={(ev) => press(ev, g.key, rows.length + i)}>
          <i class="q-mark" aria-hidden="true"></i>
          <a class="q-id" href={g.href}>{g.id ?? "note"}</a>
          <span class="q-what">
            <span class="q-name" data-field="title">{g.title}</span>
            <span class="q-why" data-field="first">{g.items[0].question}</span>
          </span>
          <button class="q-toggle" data-action="open" data-field="asks" data-n={n} aria-expanded={opened === g.key ? "true" : "false"}
                  aria-label={n + " open " + (n === 1 ? "question" : "questions")} onclick={() => toggle(g.key, rows.length + i)}><b>{n}</b> {n === 1 ? "question" : "questions"}<i class="q-chev" aria-hidden="true">›</i></button>
          <span class="q-age" data-field="age">{ago(g.time / 1000, clock / 1000)}</span>
          {#if opened === g.key}{@render panel(g.items)}{/if}
        </div>
      {/each}
    {/if}
  </div>
</section>

<style>
  .queue-page { display: flex; flex-direction: column; min-height: 0; flex: 1; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .queue-page .q-head { flex: none; display: flex; gap: 10px; align-items: baseline; padding: 8px 14px; background: var(--panel); border-bottom: var(--border) solid var(--line); }
  .queue-page .q-title { margin: 0; font-family: var(--font-display); font-size: 16px; font-weight: var(--weight-strong); }
  .queue-page .q-count { font-variant-numeric: tabular-nums; color: var(--muted); }
  .queue-page .q-sleep { color: var(--muted); font-size: 13px; }
  .queue-page .q-keys { margin-left: auto; display: flex; gap: 5px; align-items: center; font-size: 13px; color: var(--muted); }
  .queue-page kbd { display: inline-block; min-width: 16px; padding: 0 4px; font: 10px/15px var(--font-text); text-align: center; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-bottom-width: 2px; border-radius: var(--radius-sm); }
  .queue-page .q-refused { margin: 0; padding: 6px 14px; color: var(--warn); }
  .queue-page .q-rows { flex: 1; min-height: 0; overflow: auto; }
  .queue-page .q-band { position: sticky; top: 0; z-index: 1; margin: 0; padding: 6px 14px 4px; font-size: 13px; font-weight: var(--weight-medium); color: var(--muted); text-transform: uppercase; letter-spacing: .06em; background: var(--bg); border-bottom: var(--border) solid var(--line); }
  .queue-page .q-band[data-band=blocking], .queue-page .q-band[data-band=now] { color: var(--warn); }
  .queue-page .q-changes { display: flex; gap: 6px; align-items: flex-start; padding: 6px 14px 6px 126px; border-bottom: var(--border) solid var(--line); background: var(--panel); }
  .queue-page .q-in { flex: 1; min-width: 0; padding: 2px 6px; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); resize: vertical; }
  .queue-page .q-act[data-idle=true] { opacity: .5; }
  /* A row: the mark, the id, what it is, how many it asks, how long, its actions; opened, its question under them. */
  .queue-page .q-row { display: grid; grid-template-columns: 4px 112px minmax(0, 1fr) auto 32px auto; column-gap: 10px; align-items: center; min-height: var(--pitch); padding: 3px 14px 3px 0; border-bottom: var(--border) solid var(--line); transition: background-color var(--motion-fast) var(--ease); }
  .queue-page .q-row:hover, .queue-page .q-row:global([data-sheet~=hover]) { background: var(--hover); }
  .queue-page .q-row[data-selected=true], .queue-page .q-row:global([data-sheet~=selected]) { background: var(--sel); }
  .queue-page .q-row[data-open=true] { background: var(--panel); }
  .queue-page .q-row:not([data-asks="0"]) { cursor: pointer; }
  .queue-page .q-row[data-snoozed=true] .q-what { opacity: .55; }
  .queue-page .q-mark { grid-column: 1; grid-row: 1 / span 3; align-self: stretch; background: var(--line); }
  .queue-page .q-row[data-urgency=blocking] .q-mark, .queue-page .q-row[data-urgency=now] .q-mark { background: var(--warn); }
  .queue-page .q-row[data-urgency=today] .q-mark { background: var(--accent); }
  .queue-page .q-id { grid-column: 2; grid-row: 1; color: var(--ink); text-decoration: none; font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .queue-page .q-id:focus-visible, .queue-page .q-id:global([data-sheet~=focus]) { outline: var(--border) solid var(--accent); outline-offset: 2px; }
  .queue-page .q-what { grid-column: 3; grid-row: 1; display: grid; min-width: 0; }
  .queue-page .q-name, .queue-page .q-why { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .queue-page .q-why { color: var(--muted); font-size: 13px; }
  .queue-page .q-toggle { grid-column: 4; grid-row: 1; display: inline-flex; gap: 4px; align-items: center; padding: 0 6px; font: inherit; font-size: 13px; line-height: 20px; font-variant-numeric: tabular-nums; white-space: nowrap; color: var(--muted); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  .queue-page .q-toggle[data-n="0"] { display: none; }
  .queue-page .q-toggle b { color: var(--ink); font-weight: var(--weight-medium); }
  .queue-page .q-toggle[aria-expanded=true] { color: var(--ink); border-color: var(--accent); }
  .queue-page .q-toggle:focus-visible { outline: var(--border) solid var(--accent); outline-offset: 2px; }
  .queue-page .q-chev { display: inline-block; font-style: normal; transition: transform var(--motion-fast) var(--ease); }
  .queue-page .q-toggle[aria-expanded=true] .q-chev { transform: rotate(90deg); }
  .queue-page .q-age { grid-column: 5; grid-row: 1; color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .queue-page .q-acts { grid-column: 6; grid-row: 1; display: flex; gap: 6px; }
  .queue-page .q-act, .queue-page .q-more { padding: 0 6px; font: inherit; font-size: 13px; color: var(--ink); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  .queue-page .q-more { display: block; margin: 8px 14px; }
  .queue-page .q-empty { padding: 14px; color: var(--muted); }
  .queue-page .bone { display: block; height: 10px; margin: 12px 14px; background: var(--skeleton); border-radius: var(--radius-sm); }
  /* The opened row's question: one at a time. */
  .queue-page .q-panel { grid-column: 2 / -1; grid-row: 2; display: grid; gap: 8px; min-width: 0; margin: 6px 0 5px; padding: 10px 12px; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: auto; overflow-wrap: anywhere; }
  .queue-page .q-step { display: flex; gap: 8px; align-items: center; min-height: 24px; font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .queue-page .q-step [data-field=step] { color: var(--ink); font-weight: var(--weight-medium); }
  .queue-page .q-meta { color: var(--muted); font-size: 13px; }
  .queue-page .q-nav { min-width: 28px; height: 24px; padding: 0; font: inherit; font-size: 16px; line-height: 1; color: var(--ink); background: none; border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  .queue-page .q-nav:first-of-type { margin-left: auto; }
  .queue-page .q-nav:disabled, .queue-page .q-nav:global([data-sheet~=disabled]) { opacity: .35; cursor: default; }
  .queue-page .q-ask { margin: 0; font-weight: var(--weight-medium); white-space: pre-wrap; }
  .queue-page .q-opts { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .queue-page .q-opt { padding: 2px 10px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  .queue-page .q-opt[data-recommended=true] { border-color: var(--accent); }
  .queue-page .q-opt:hover { background: var(--hover); }
  .queue-page .q-tick { display: inline-flex; gap: 4px; align-items: center; }
  .queue-page .q-reply { display: flex; gap: 6px; align-items: flex-start; }
  .queue-page .q-send { padding: 2px 10px; background: var(--card); }
  .queue-page .q-rec { margin: 0; font-size: 13px; color: var(--muted); }
  .queue-page .q-there { justify-self: start; font-size: 13px; color: var(--accent); text-decoration: none; }
  .queue-page .q-opt:focus-visible, .queue-page .q-nav:focus-visible, .queue-page .q-act:focus-visible, .queue-page .q-in:focus-visible { outline: var(--border) solid var(--accent); outline-offset: 1px; }
  /* A phone: the id and how long on one line, the title and why under it across the row;
     no button on a closed row, and an opened one's actions are one line of 44 px controls. */
  @media (max-width: 820px) {
    .queue-page .q-keys { display: none; }
    .queue-page .q-row { grid-template-columns: 4px auto minmax(0, 1fr) auto; column-gap: 8px; padding: 8px 12px 8px 0; cursor: pointer; }
    .queue-page .q-mark { grid-row: 1 / span 4; margin: -8px 0; }
    .queue-page .q-id { font-size: 13px; color: var(--muted); }
    .queue-page .q-age { grid-column: 3; }
    .queue-page .q-age::before { content: "· "; }
    .queue-page .q-toggle, .queue-page .q-toggle[data-n="0"] { display: inline-flex; }
    .queue-page .q-toggle[data-n="0"] { border-color: transparent; }
    .queue-page .q-what { grid-column: 2 / -1; grid-row: 2; margin-top: 2px; }
    .queue-page .q-name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; white-space: normal; overflow-wrap: anywhere; }
    .queue-page .q-panel { grid-row: 3; margin: 8px 0 0; }
    .queue-page .q-acts { grid-column: 2 / -1; grid-row: 4; display: none; gap: 8px; margin-top: 8px; }
    .queue-page .q-row[data-open=true] .q-acts { display: flex; }
    .queue-page .q-acts .q-act { flex: 1; min-height: 44px; background: var(--card); }
    .queue-page .q-nav { min-width: 44px; height: 44px; }
    .queue-page .q-opt, .queue-page .q-send { min-height: 44px; min-width: 44px; }
    .queue-page .q-tick { min-height: 44px; }
    .queue-page .q-panel .q-in { font-size: 16px; min-height: 44px; }
    .queue-page .q-changes { padding-left: 14px; }
  }
</style>

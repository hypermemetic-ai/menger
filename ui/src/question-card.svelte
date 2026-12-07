<!-- The ticket Questions panel and a question in a conversation share this card. -->
<script module>
  export const uses = [];
  const said = (v) => (v?.type === "choice" ? v.option : v?.type === "multi" ? (v.options.join(", ") || "none") : v?.text ?? "");
  const noop = () => {};
</script>

<script>
  import { bus } from "plexus-ui/host";
  import ConfirmContent, { positionOf } from "./confirm-content.svelte";

  // The panel supplies handlers directly. A body receives the same input model
  // through its placement's versioned mark, and sends edits to that instance.
  let { i:panelInput, declaration = null, provider = null, reveal = noop, answer, clear, close, reopen, ticked, tick, reply, options,
    text = $bindable(), why = $bindable(), message = false, disabled = false, reason = "", onreplyfocus, onreplyblur } = $props();
  const b = bus();
  const record = $derived.by(() => {
    if (declaration?.duplicate || !Object.hasOwn(provider?.records ?? {},declaration?.id)) return null;
    const row = provider.records[declaration.id];
    if (provider.kind === "canvas" && (declaration.kind === "multi") !== (row.answer?.value?.type === "multi")) return null;
    return provider.kind !== "ticket" || declaration.declared ? row : null;
  });
  const unbound = $derived(declaration?.duplicate || (provider?.kind === "ticket" && !record));
  const i = $derived(panelInput ?? {...declaration, state:"open", ...record});
  const inBody = $derived(!!declaration);
  const inline = $derived(inBody || message);
  let draft = $state(), checks = $state(), pending = $state(""), error = $state("");
  let clearing = $state.raw(null), focused = $state(false);
  const locked = $derived(disabled || (inBody && (provider?.access !== "write" || unbound || !!pending)));
  const explanation = $derived(!inBody ? reason : !provider ? "Answers aren’t saved in this view." :
    unbound ? "This question has no unique saved input here." : provider.access === "read" ? provider.readReason : provider.access !== "write" ? "Checking editing access…" : error);
  const chosen = $derived(inBody ? checks ?? i.answer?.value?.options ?? [] : options);
  const getText = () => inBody ? draft ?? i.answer?.value?.text ?? "" : text ?? "";
  function setText(value) { if (inBody) draft = value; else text = value; }
  function submit(action, value) {
    if (locked) return;
    if (action === "answer" && value?.type === "text" && !value.text.trim()) {
      error = "Write an answer before saving."; return;
    }
    error = "";
    pending = crypto.randomUUID();
    b.emit(provider.channel, {action, id:provider.id, message:provider.message, input:i.id, value, request:pending});
  }
  function save(value) { if (inBody) submit("answer", value); else answer(i,value); }
  function saveText() { if (inBody) save({type:"text", text:getText()}); else reply(i); }
  function toggle(value) {
    if (!inBody) { tick(i,value); return; }
    checks = chosen.includes(value) ? chosen.filter(x => x !== value) : [...chosen,value];
  }
  $effect(() => {
    if (!provider?.channel) return;
    return b.on(provider.channel+".saved", e => {
      if (!pending || e.request !== pending) return;
      error = e.error || "";
      if (!error) { draft = undefined; checks = undefined; }
      pending = "";
    });
  });
  $effect(() => {
    if (!focused || !inBody) return;
    const send = {to:saveText, label:"Save the answer", only:true, in_inputs:true};
    return b.keys({"ctrl+enter":send, "meta+enter":send});
  });
</script>

<article class="tq-item" data-input={provider?.kind === "ticket" ? undefined : i.id} data-body-input={inBody ? i.id : undefined} tabindex="-1" use:reveal={i.id} class:message={inline} class:body-question={inBody} data-kind={i.kind} data-state={i.state}>
  <p class="tq-q" data-field="question">{i.question ?? i.id}</p>
  {#if i.state === "open" || i.state === "answered"}
    {#if i.kind === "choice"}
      <div class="tq-options" role="group" aria-label={i.question ?? i.id}>
        {#each i.options as o (o.value)}
          <button type="button" class="tq-opt" title={o.recommended ? "Recommended" : undefined} data-option={o.value} data-recommended={o.recommended ? "true" : "false"}
                  aria-pressed={i.answer?.value?.option === o.value ? "true" : "false"} disabled={locked} onclick={() => save({ type: "choice", option: o.value })}>{o.label}</button>
        {/each}
      </div>
    {:else if i.kind === "multi"}
      <div class="tq-options">
        {#each i.options as o (o.value)}
          <label class="tq-tick" title={o.recommended ? "Recommended" : undefined}><input type="checkbox" data-option={o.value} disabled={locked} checked={inBody ? chosen.includes(o.value) : ticked(i, o.value)} onchange={() => toggle(o.value)}/> {o.label}</label>
        {/each}
        <button class="btn" data-action={inline ? "answer" : "tickets.inputs.answer"} disabled={locked} onclick={() => save({ type: "multi", options: i.options.map(o => o.value).filter(v => chosen.includes(v)) })}>save</button>
      </div>
    {:else}
      <div class="tq-reply">
        <textarea class="in" name="reply" rows="2" spellcheck="false" placeholder="your reply" disabled={locked} aria-label={i.question ?? i.id} bind:value={getText, setText} onfocus={e => { focused=true; onreplyfocus?.(e); }} onblur={e => { focused=false; onreplyblur?.(e); }} data-reply-to={i.id}></textarea>
        <button class="btn" data-action={inline ? "answer" : "tickets.inputs.answer"} disabled={locked} onclick={saveText}>save</button>
      </div>
    {/if}
    {#if !inline && i.kind !== "text"}<input class="in tq-why" name="why" autocomplete="off" placeholder="why (optional)" bind:value={why}/>{/if}
    {#if i.recommendation && i.state === "open"}<p class="tq-rec" data-field="recommendation">{i.recommendation}</p>{/if}
  {/if}
  {#if i.answer}
    <p class="tq-said" data-field="answer">{said(i.answer.value)}{#if i.answer.rationale}<span class="tq-whysaid"> — {i.answer.rationale}</span>{/if}{#if i.answer.name}<span class="tq-who"> · {i.answer.name}</span>{/if}{#if inline && i.answer.at}<time datetime={new Date(i.answer.at).toISOString()}> · {new Date(i.answer.at).toLocaleString()}</time>{/if}</p>
  {/if}
  {#if i.state === "withdrawn"}<p class="tq-said" data-field="withdrawn">withdrawn: its ticket is canceled</p>{/if}
  <div class="tq-tools">
    <span class="tq-state" data-field="state">{i.state}</span>
    {#if i.state === "answered"}<button class="link" data-action={inline ? "clear" : "tickets.inputs.clear"} disabled={locked} onclick={e => inBody ? clearing=positionOf(e.currentTarget) : clear(i,e)}>clear</button>{/if}
    {#if close && (i.state === "open" || i.state === "answered")}<button class="link" data-action="tickets.inputs.close" onclick={() => close(i)}>close</button>{/if}
    {#if reopen && i.state === "closed"}<button class="link" data-action="tickets.inputs.reopen" onclick={() => reopen(i)}>reopen</button>{/if}
  </div>
  {#if explanation}<p class="tq-rec" role="status">{explanation}</p>{/if}
</article>
{#if clearing && i.answer}
  <ConfirmContent at={clearing} words="Clear the saved answer to this question?" cancel={()=>clearing=null}
    accept={()=>{clearing=null; submit("clear",null);}}/>
{/if}

<style>
  .tq-item { padding: 10px 0; border-top: var(--border) solid var(--line); }
  .tq-item[data-state=open] .tq-q { font-weight: var(--weight-medium); }
  .tq-item[data-state=closed], .tq-item[data-state=withdrawn] { color: var(--muted); }
  .tq-item .tq-q { margin: 0 0 6px; overflow-wrap: anywhere; }
  .tq-item { min-width: 0; overflow-wrap: anywhere; }
  .tq-item .tq-options { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .tq-item .tq-opt { padding: 2px 10px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; transition: background-color var(--motion-fast) var(--ease); }
  .tq-item .tq-opt[data-recommended=true] { border-color: var(--accent); }
  .tq-item .tq-opt[aria-pressed=true], .tq-item .tq-opt:global([data-sheet~=selected]), .tq-item .tq-opt:global([data-sheet~=checked]) { background: var(--sel); border-color: var(--accent); }
  .tq-item .tq-opt:hover, .tq-item .tq-opt:global([data-sheet~=hover]) { background: var(--hover); }
  .tq-item .tq-opt:focus-visible, .tq-item .tq-opt:global([data-sheet~=focus]) { outline: var(--border) solid var(--accent); outline-offset: 1px; }
  .tq-item .tq-tick { display: inline-flex; gap: 4px; align-items: center; }
  .tq-item .tq-reply { display: flex; gap: 6px; align-items: flex-start; }
  .tq-item .tq-reply textarea { flex: 1; min-width: 0; resize: vertical; }
  .tq-item .tq-why { display: block; width: 100%; margin-top: 6px; box-sizing: border-box; }
  .tq-item .tq-rec, .tq-item .tq-said { margin: 6px 0 0; font-size: 13px; color: var(--muted); }
  .tq-item .tq-said { color: var(--ink); }
  .tq-item .tq-whysaid, .tq-item .tq-who { color: var(--muted); }
  .tq-item .tq-tools { display: flex; gap: 10px; margin-top: 6px; font-size: 13px; color: var(--muted); }
  .tq-item .link { padding: 0; font: inherit; color: var(--accent); background: none; border: 0; cursor: pointer; }
  .tq-item .in { padding: 2px 6px; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .tq-item .in:focus-visible, .tq-item .in:global([data-sheet~=focus]) { outline: var(--border) solid var(--accent); outline-offset: 1px; }
  .tq-item .btn { padding: 2px 10px; font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-sm); cursor: pointer; }
  .tq-item .btn[data-idle=true] { opacity: .5; }
  .message :is(button, textarea, .tq-tick) { min-width:44px; min-height:44px; box-sizing:border-box; }
  .message .tq-tools { align-items:center; }
  .message :disabled, .message :global([data-sheet~=disabled]) { cursor:default; opacity:.65; }
  .message time { color:var(--muted); }
  .tq-item.body-question { border: 0; }
  .body-question .tq-opt { background: transparent; border: 0; text-decoration: underline; text-underline-offset: 3px; }
  .body-question .tq-opt[aria-pressed=true] { font-weight: var(--weight-strong); color: var(--accent); }
</style>

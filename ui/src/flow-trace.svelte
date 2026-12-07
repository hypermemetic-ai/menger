<!-- LAYERS-35: flow-trace — one intention carried out two ways, hop by hop, with the code each hop runs. The
     owner, 2026-12-01: "minimal prose an[d] something more like rendered traces from human intention to the ui
     to the backend to the action being taken to the response, and the same flow but from the agent receiving
     the same intention and executing its manner of performing that action". svelte/1, menger's bundle, drawn by
     its tag in a body; it writes nothing.

       <flow-trace intention="Follow this ticket" files="media:<64 hex>" recorded="plexus-ui-2@cc568d5 · Effect UI">
       <flow-step lane="person" at="person">clicks the box named Follow ticket</flow-step>
       <flow-step lane="person" at="component" ms="1.6" code="components/effect-ui.js#L36" same="toggled">Inspector takes ToggledFollow

       {"_tag":"ToggledFollow","checked":true}</flow-step>
       <flow-step lane="agent" at="agent" wire="agent → server">asks for the page</flow-step>
       </flow-trace>

     — its open line and its close line each alone (block form, tag-source), each `flow-step` child a hop.
     **The tag**: `intention` (the one line of prose: what was wanted), `files` (a project kept as one file,
     code-ide-kept's: where `code` is read from), `recorded` (what ran, and when: said small), `proposed` (any
     value: the trace is what is expected of code not built yet, and says so), `person` and `agent` (the lanes'
     names; "A person", "An agent"), `height` (the code's, a CSS length; 300px).
     **A step**: `lane` (`person` or `agent`), `at` (where it happens: person, agent, server, page, surface,
     component, kit, backend — any word, drawn as its chip), `label` (the hop in a few words, its row: one
     line, cut where it runs out; without it the row says the step's own words), `ms` (since its lane began),
     `wire` (the connection a frame crossed, as words), `code` (`path#L<a>` or `path#L<a>-L<b>` in the kept project),
     `same` (a word two steps share when they are one hop reached two ways: each is marked, and choosing one
     shows the other). Its text: the first paragraph says what happens; what follows a blank line is what was
     carried (JSON is laid out; anything else is drawn as written).
     One step is chosen: its words, what it carried, and its file at its lines (code-ide-view, painted by
     language, the lines marked) — under the lanes, or on a narrow page (720px and under) under the step
     itself, where pressing the chosen step again closes it. Up and Down move along a lane; Left and Right
     cross to the other at the hop they share, or the nearest.
     Marks: `[data-surface=flow-trace]` (`data-origin=recorded|proposed`, `data-steps`), `[data-lane=person|agent]`,
     `[data-step=<n>]` (0-based, in the body's order; `aria-current`, `data-same`, `data-twin`),
     `[data-detail]` (the chosen step's words, data and code), `[data-field=intention|recorded|title|carried|path|none]`,
     code-ide-view's own. -->
<script module>
  export const suite = "ide";
  import { keptHash, project } from "./code-ide-kept.svelte";
  export const uses = ["media.get"];

  const LANES = ["person", "agent"];
  /** `path#L5-L10` → `{ path, mark: [5, 10] }`; a path alone has no mark; null when there is none. */
  export function codeOf(text) {
    const t = String(text ?? "").trim();
    if (!t) return null;
    const at = t.indexOf("#");
    const m = at < 0 ? null : /^L(\d+)(?:-L?(\d+))?$/i.exec(t.slice(at + 1));
    const a = m ? Number(m[1]) : 0, z = m?.[2] ? Number(m[2]) : a;
    return { path: (at < 0 ? t : t.slice(0, at)).replace(/^\/+/, ""), mark: a > 0 ? [Math.min(a, z), Math.max(a, z)] : null };
  }
  /** The tag's children as steps: `[{ n, lane, at, label, ms, wire, same, code, title, carried }]`, in the body's order. */
  export function stepsOf(children) {
    const kids = typeof children === "string" ? (() => { try { return JSON.parse(children); } catch { return []; } })() : (children ?? []);
    const out = [];
    for (const c of kids) {
      if (c?.tag !== "flow-step") continue;
      const a = Object.fromEntries(c.attrs ?? []);
      const text = String(c.text ?? "").replace(/^\n+|\s+$/g, "");
      const cut = text.search(/\n\s*\n/);
      const carried = cut < 0 ? "" : text.slice(cut).trim();
      let laid = carried;
      try { if (carried) laid = JSON.stringify(JSON.parse(carried), null, 2); } catch { /* as written */ }
      out.push({ n: out.length, lane: LANES.includes(a.lane) ? a.lane : "person", at: String(a.at ?? "").trim() || "step",
        ms: a.ms != null && a.ms !== "" && Number.isFinite(Number(a.ms)) ? Number(a.ms) : null, wire: String(a.wire ?? "").trim(),
        same: String(a.same ?? "").trim(), code: codeOf(a.code), label: String(a.label ?? "").replace(/\s+/g, " ").trim(),
        title: (cut < 0 ? text : text.slice(0, cut)).replace(/\s+/g, " ").trim(), carried: laid });
    }
    return out;
  }
  const took = (ms) => (ms == null ? "" : ms < 10 ? `${ms.toFixed(1)} ms` : `${Math.round(ms)} ms`);
</script>

<script>
  import { untrack } from "svelte";
  import { bus } from "plexus-ui/host";
  import View from "./code-ide-view.svelte";

  let { children = null, intention = "", files = "", recorded = "", proposed = "", person = "", agent = "", height = "" } = $props();
  const b = bus();
  const steps = $derived(stepsOf(children));
  const lanes = $derived(LANES.map((lane) => ({ lane, name: (lane === "person" ? person : agent) || (lane === "person" ? "A person" : "An agent"),
    steps: steps.filter((s) => s.lane === lane) })).filter((l) => l.steps.length));
  const kept = $derived(keptHash(files));
  const isProposed = $derived(proposed !== "" && proposed != null && proposed !== "false");

  let chosen = $state(0);
  const step = $derived(chosen < 0 ? null : (steps[Math.min(chosen, steps.length - 1)] ?? null));
  // A narrow page draws the chosen step's words and code under the step itself: below both lanes it would be a screen away.
  let narrow = $state(false);
  $effect(() => {
    const m = matchMedia("(max-width: 720px)");
    const read = () => { narrow = m.matches; };
    read();
    m.addEventListener("change", read);
    return () => m.removeEventListener("change", read);
  });
  const twins = $derived(new Set(step?.same ? steps.filter((s) => s.same === step.same && s.n !== step.n).map((s) => s.n) : []));
  const shared = $derived(new Set(steps.filter((s) => s.same && steps.some((o) => o.same === s.same && o.lane !== s.lane)).map((s) => s.n)));

  // The chosen step's file, read from the kept project (once a page, code-ide-kept's). The view stays mounted from
  // the first file on: what it shows changes, and a step with no code, or no file, hides it — a view
  // destroyed because its own props moved reads them stale (Svelte's derived_inert).
  let shown = $state.raw(null);   // { key, path, text, mark }: what the view shows
  let said = $state("");          // why the chosen step's file is not shown, when it is not
  let jump = $state.raw(null);
  $effect(() => {
    const code = step?.code, hash = kept;
    if (!code) return;
    if (!hash) { said = "no kept project is named (files)"; return; }
    let live = true;
    if (untrack(() => shown?.path) !== code.path) said = "reading the kept project…";
    project(b, hash).then((p) => {
      if (!live) return;
      if (p.error) { said = p.error.message || "the kept project could not be read"; return; }
      const a = p.read(code.path);
      if (a.type !== "file") { said = a.type === "binary" ? "a binary file: not drawn" : "not in the kept project"; return; }
      said = "";
      shown = { key: `${hash}:${code.path}`, path: code.path, text: a.text, mark: code.mark };
      if (code.mark) jump = { mark: code.mark, n: (jump?.n ?? 0) + 1 };
    });
    return () => { live = false; };
  });

  function choose(n, focus = false) {
    chosen = narrow && !focus && step?.n === n ? -1 : n;
    if (focus) root?.querySelector(`[data-step="${n}"]`)?.focus();
  }
  let root = $state(null);
  function key(e) {
    if (!step || e.altKey || e.ctrlKey || e.metaKey) return;
    const lane = steps.filter((s) => s.lane === step.lane), i = lane.findIndex((s) => s.n === step.n);
    let to = null;
    if (e.key === "ArrowDown") to = lane[i + 1];
    else if (e.key === "ArrowUp") to = lane[i - 1];
    else if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
      const other = steps.filter((s) => s.lane !== step.lane);
      to = other.find((s) => step.same && s.same === step.same) ?? other[Math.min(i, other.length - 1)];
    } else return;
    e.preventDefault();
    if (to) choose(to.n, true);
  }
</script>

{#snippet detail(s)}
  <div class="detail" class:bare={!s.code} data-detail>
    <div class="said">
      <p class="title" data-field="title"><span class="at" data-at={s.at}>{s.at}</span><span>{s.title}{#if s.wire}<span class="wire">{s.wire}</span>{/if}</span></p>
      {#if s.same && shared.has(s.n)}<p class="both">Both ways reach this hop: the same code runs from here.</p>{/if}
      {#if s.carried}<pre data-field="carried">{s.carried}</pre>{/if}
    </div>
    <div class="code" hidden={!s.code}>
      {#if s.code}<p class="path" data-field="path">{s.code.path}{#if s.code.mark}<span>{s.code.mark[0] === s.code.mark[1] ? `line ${s.code.mark[0]}` : `lines ${s.code.mark[0]}–${s.code.mark[1]}`}</span>{/if}</p>{/if}
      <div class="lines" style={`height: ${height || "300px"}`}>
        {#if said}<p class="none" data-field="none">{said}</p>{/if}
        {#if shown}<div class="held" hidden={!!said}><View text={shown.text} key={shown.key} path={shown.path} mark={shown.mark} keep={[shown.key]} {jump} /></div>{/if}
      </div>
    </div>
  </div>
{/snippet}

<section class="ft" data-surface="flow-trace" data-origin={isProposed ? "proposed" : "recorded"} data-steps={steps.length} bind:this={root}>
  <header>
    <h3 data-field="intention">{intention || "…"}</h3>
    <p class="meta" data-field="recorded">{#if isProposed}<span class="tag">expected · not built</span>{/if}{recorded}</p>
  </header>
  {#if !steps.length}
    <p class="none" data-field="none">No steps: a <code>flow-step</code> a hop, between the tag's open and close lines.</p>
  {:else}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="lanes" class:one={lanes.length === 1} role="group" aria-label="the hops, a lane a way of doing it" onkeydown={key}>
      {#each lanes as l (l.lane)}
        <div class="lane" data-lane={l.lane}>
          <p class="who">{l.name}<span>{l.steps.length} hop{l.steps.length === 1 ? "" : "s"}{l.steps.at(-1).ms != null ? ` · ${took(l.steps.at(-1).ms)}` : ""}</span></p>
          <ol>
            {#each l.steps as s, i (s.n)}
              <li>
                <button type="button" class="step" class:shared={shared.has(s.n)} data-step={s.n} data-same={s.same || undefined}
                  data-twin={twins.has(s.n) ? "true" : undefined} aria-current={step?.n === s.n ? "step" : undefined}
                  aria-expanded={narrow ? step?.n === s.n : undefined} title={s.label ? s.title : undefined}
                  tabindex={(step?.n ?? steps[0].n) === s.n ? 0 : -1} onclick={() => choose(s.n)}>
                  <span class="no">{i + 1}</span>
                  <span class="at" data-at={s.at}>{s.at}</span>
                  <span class="what">{s.label || s.title}</span>
                  <span class="ms">{#if shared.has(s.n)}<span class="twin" aria-label="both ways reach this hop">⇄</span>{/if}{took(s.ms)}</span>
                </button>
                {#if narrow && step?.n === s.n}{@render detail(s)}{/if}
              </li>
            {/each}
          </ol>
        </div>
      {/each}
    </div>
    {#if !narrow && step}{@render detail(step)}{/if}
  {/if}
</section>

<style>
  .ft { margin: 14px 0; color: var(--ink); font-family: var(--font-text); font-size: 13px; line-height: 1.45; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); overflow: hidden; }
  header { display: flex; flex-wrap: wrap; gap: 4px 14px; align-items: baseline; justify-content: space-between; padding: 10px 14px; border-bottom: var(--border) solid var(--line); }
  h3 { margin: 0; font-size: 15px; font-weight: var(--weight-strong); }
  .meta { margin: 0; color: var(--muted); font-size: 13px; }
  .tag { margin-right: 8px; padding: 1px 7px; color: var(--warn); border: var(--border) solid var(--warn); border-radius: var(--radius-pill); }
  .lanes { display: grid; grid-template-columns: 1fr 1fr; background: var(--bg); }
  .lanes.one { grid-template-columns: 1fr; }
  .lane { min-width: 0; padding: 8px 8px 10px; }
  .lane + .lane { border-left: var(--border) solid var(--line); }
  .who { display: flex; gap: 8px; align-items: baseline; justify-content: space-between; margin: 0 6px 6px; font-weight: var(--weight-strong); }
  .who span { color: var(--muted); font-size: 13px; font-weight: 400; white-space: nowrap; }
  ol { margin: 0; padding: 0; list-style: none; }
  .step { display: grid; grid-template-columns: 1.4em 6em minmax(0, 1fr) auto; gap: 8px; align-items: baseline; width: 100%; padding: 3px 6px; font: inherit; color: inherit; text-align: left; background: none; border: 0; border-left: 3px solid transparent; border-radius: var(--radius-sm); cursor: pointer; }
  .step:hover, .step:global([data-sheet~=hover]) { background: var(--hover); }
  .step:focus-visible, .step:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .step.shared { border-left-color: var(--line); }
  .step[data-twin] { background: var(--hover); border-left-color: var(--accent); }
  .step[aria-current] { background: var(--sel); border-left-color: var(--accent); }
  .no { color: var(--muted); font-size: 13px; text-align: right; }
  .at { display: inline-block; flex: none; padding: 0 6px; overflow: hidden; color: var(--muted); font-size: 13px; text-align: center; text-overflow: ellipsis; white-space: nowrap; border: var(--border) solid var(--line); border-radius: var(--radius-pill); }
  .at[data-at=person], .at[data-at=agent] { color: var(--accent); border-color: var(--accent); }
  .at[data-at=backend], .at[data-at=server] { color: var(--ink); }
  .what { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ms { color: var(--muted); font-size: 13px; white-space: nowrap; }
  .twin { margin-right: 6px; color: var(--accent); }
  .detail { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr); background: var(--panel); border-top: var(--border) solid var(--line); }
  .detail.bare { grid-template-columns: 1fr; }
  .said { min-width: 0; padding: 10px 14px; }
  .title { display: flex; gap: 8px; align-items: baseline; margin: 0 0 6px; font-weight: var(--weight-strong); }
  .wire { margin-left: 8px; color: var(--muted); font-size: 13px; font-weight: 400; white-space: nowrap; }
  .both { margin: 0 0 6px; color: var(--accent); font-size: 13px; }
  pre { max-height: 300px; margin: 0; padding: 8px 10px; overflow: auto; font-size: 13px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
  .code { display: flex; flex-direction: column; min-width: 0; border-left: var(--border) solid var(--line); }
  .path { display: flex; gap: 10px; align-items: baseline; margin: 0; padding: 6px 12px; font-size: 13px; background: var(--bg); border-bottom: var(--border) solid var(--line); }
  .path span { color: var(--muted); }
  .lines { min-height: 0; }
  .held { height: 100%; }
  .code[hidden], .held[hidden] { display: none; }
  .none { margin: 0; padding: 12px 14px; color: var(--muted); }
  @media (max-width: 720px) {
    .lanes, .detail { grid-template-columns: 1fr; }
    .lane + .lane { border-top: var(--border) solid var(--line); border-left: 0; }
    .detail { margin: 2px 0 8px; border: var(--border) solid var(--line); border-radius: var(--radius-sm); }
    .code { border-top: var(--border) solid var(--line); border-left: 0; }
    .step { grid-template-columns: 1.4em 5.8em minmax(0, 1fr) auto; padding: 6px; }
    .at { padding: 0 4px; }
  }
</style>

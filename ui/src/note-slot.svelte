<!-- NOTES-4: a note's slot (svelte/1) — what is built from the note, on its
     right (the owner, 2026-11-15: "every note associated with a plexus-ui slot
     on it's right"), placed by editor-screen beside the note. The component
     that fills it is drawn by a bound mark pinned to its version
     (`data-slot="fill" data-component data-version`, plexus-ui's CONTRACT.md
     "A bound mark"), given the note's id (`data-note` → its prop `note`) and
     the slot's props as JSON text (`data-props` → its prop `props`: a mark's
     props are strings, so the component reads `JSON.parse(props)`); new
     props reach the mounted component in place (`update(props)`). NOTES-10:
     a mark a fill — a new fill or version is mounted in a mark of its own
     under the one drawn, hidden, and takes its place once the engine has put
     its component there; the one before then goes with its mark, so the slot
     is never empty between two fills and holds nothing of the one before (a
     component written live is many fills in a row). Above it,
     the component's name, which fill it is, who built it and when; while an
     agent builds the next one (`notes.building`), its steps — heard, written,
     compiled, drawn — and its line, the component that is there still drawn
     and usable; a failed build's refusal under it. Under it every fill,
     newest first: a click draws that version on this page alone (‹ › step
     through them), nothing kept moves. NOTES-11 (the owner: "I like this
     history but I don't like that it eats up the whole slot"): the list is
     four rows tall, scrolling inside itself under its head, and the
     component's card takes the rest of the slot's height. A slot whose props
     say `"menger.slotLayout": "full"` (the owner, 2026-11-30: "I also want the
     slot side to hide the history. Ideally the canvas takes up the full right
     hand side") is its component and nothing else: no head, no list of fills,
     no padding, the card the whole column; any other value is the slot as it
     was, so a component that offers the details back patches the prop. Live by `notes.slot` and
     `notes.watch` (`slot_changed`, `building_changed`, `props_changed`, each
     carrying the slot whole). KAYOKEN-16 (the owner, 2026-12-01, of a component that restyled the slot around
     it: "I thought components and slots were rendered in frame with permission boundaries!", "close the gap"):
     the component is never mounted in this page. Each fill is drawn by plexus-ui's `bus.frame` — a sandboxed
     iframe of an opaque origin that connects nowhere, the height of its card (`fill`), its calls made by this
     page as the viewer and held to the component's own `uses` — handed the same two props, which reach it in
     place when the slot's props are patched, and hearing the page say a mark was clicked
     (`note.mark.clicked`, the one topic that crosses, one way); a fill has arrived once its frame says it is drawn.
     APP-125 (the owner, 2026-12-04, of the slot at 390 px: "the size of the slot here show be the full screen by
     default on mobile. the slot should be considered a micro application living inside the note"): placed with
     `whole` (editor-screen's, at 760 px or less), a filled slot is its component and nothing else, edge to edge:
     no head, no build steps, no list, no padding. Over its top right corner a capsule of two presses, which takes
     no room from it: the version drawn (`v23`, a dot while the next one builds, red when it did not compile),
     which brings the head, the steps and the list back until pressed again, and `note`, which says
     `note.side { note, side: "note" }` on the bus for the page to show the note's text.
     APP-142: every filled slot now opens edge to edge, including notes that already set menger.slotLayout.
     The version opens history on this page. Only a phone needs the second press to reach the text. -->
<script module>
  export const uses = ["notes.slot", "notes.watch"];
  /** KAYOKEN-16: what the note's page says that a framed component hears too (`bus.on`): a mark clicked in the note's words. */
  const TOPICS = ["note.mark.clicked"];
  /** The steps a build shows, in order; `drawn` is the fill. */
  export const STEPS = ["heard", "written", "compiled", "drawn"];
  /** Each step's state for a build: reached, failed (the one after the last reached), or to come. */
  export function stepsOf(b) {
    const last = b?.step ? STEPS.indexOf(b.step) : -1;
    return STEPS.map((name, i) => ({ name, state: i <= last ? "reached" : b?.failed && i === last + 1 ? "failed" : "next" }));
  }
</script>

<script>
  import ComponentInventory from "./component-inventory.svelte";
  import { tick, untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";

  // NOTES-24: `given` is the slot whole, as JSON text, from a page that may call nothing (a shared note's visitor,
  // shared-thing): then nothing is asked or followed, and the slot is its component alone, with no versions to open
  // and no list of fills. Whether it is given is fixed at mount; its value follows the mark's attribute.
  let { note, whole = "", given = null } = $props();
  const b = bus();
  const handed = given != null;
  const slotOf = handed ? { rows: [], status: "ready" } : live({ snapshot: "notes.slot", params: () => ({ id: note }), changes: "notes.watch", changes_params: () => ({ id: note }), key: "id",
                        on: { slot_changed: "upsert:slot", building_changed: "upsert:slot", props_changed: "upsert:slot" } });
  const slot = $derived(handed ? JSON.parse(given) : (slotOf.rows.find((r) => r.id === note && Array.isArray(r.fills)) ?? null));
  const fills = $derived(slot?.fills ?? []);
  const building = $derived(slot?.building ?? null);
  // An earlier fill picked on this page alone; a new fill takes the page to it.
  let picked = $state(null);
  let newest = $state(null);
  $effect(() => { const n = slot?.fill?.n ?? null; if (n !== newest) { newest = n; picked = null; } });
  const shown = $derived(picked != null ? (fills.find((f) => f.n === picked) ?? slot?.fill ?? null) : (slot?.fill ?? null));
  const props = $derived(JSON.stringify(slot?.props ?? {}));
  // NOTES-10: `drawn` is the fill this page shows; another one wanted is `coming`, mounted
  // under it until `arrived`. A version the engine cannot mount never arrives: `drawn` stays.
  const layerOf = (f) => (f ? { key: `${f.component}@${f.version}`, component: f.component, version: f.version } : null);
  let drawn = $state(null);
  let coming = $state(null);
  $effect(() => {
    const want = layerOf(shown);
    untrack(() => {
      if (!want) { drawn = null; coming = null; }
      else if (!drawn) { drawn = want; coming = null; }
      else if (want.key === drawn.key) coming = null;
      else if (want.key !== coming?.key) coming = want;
    });
  });
  const layers = $derived([drawn, coming].filter(Boolean));
  const arrived = (key) => { if (coming?.key === key) { drawn = coming; coming = null; } };
  /** KAYOKEN-16: a fill drawn in a frame, never in this page; `arrived(key)` once it says it is drawn, its
   *  props handed over in place after that. A frame that could not draw says why where it would have been. */
  // A sandboxed frame loads nothing of this page's: its theme carries the page's typefaces with the tokens, and follows them.
  const faces = () => [...document.styleSheets].flatMap((x) => { try { return [...x.cssRules]; } catch { return []; } }).filter((x) => x instanceof CSSFontFaceRule).map((x) => x.cssText).join("");
  const tokens = () => {
    const cs = getComputedStyle(document.documentElement);
    return `:root{color-scheme:${cs.colorScheme || "normal"};${[...cs].filter((n) => n.startsWith("--")).map((n) => `${n}:${cs.getPropertyValue(n).trim()}`).join(";")}}`;
  };
  const CODE = `code,pre,samp{font-family:var(--mono);font-variant-ligatures:contextual common-ligatures;letter-spacing:0}`;
  function framed(node, l) {
    // The document inside the frame scrolls. Only the whole-screen slot gives it the scrollbar's width.
    // The frame's fill layout makes every body child flex, including its startup script.
    const themed = () => tokens() + faces() + CODE + "body>script{display:none}" + (l.hideScrollbar ? ":root{scrollbar-width:none}" : "");
    const turned = new MutationObserver(() => f?.update({ theme: themed() }));
    turned.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "style"] });
    const scheme = matchMedia("(prefers-color-scheme: dark)"), scheming = () => f?.update({ theme: themed() });
    scheme.addEventListener("change", scheming);
    const given = (l) => ({ note, props: l.props });
    let f = null;
    try {
      f = b.frame(node, { component: { version: l.version, name: l.component }, props: given(l), theme: themed(), text: true, fill: true, fullscreen: true, topics: TOPICS, title: l.component,
        onstate: (state, message) => {
          node.dataset.frame = state;
          if (state === "drawn") arrived(l.key);
          else if (state === "failed") node.dataset.failed = message ?? "";
        } });
      // A sandboxed frame has no origin of its own, so Firefox matches "fullscreen" to nobody: every origin, for this frame alone.
      for (const i of node.querySelectorAll("iframe")) i.setAttribute("allow", "fullscreen *");
    } catch (e) {
      node.dataset.frame = "failed";
      node.dataset.failed = String(e?.message ?? e);
    }
    return {
      update(next) {
        const layoutChanged = next.hideScrollbar !== l.hideScrollbar;
        // Nothing the frame holds changed (the page crossed 760 px, a capsule came): it is told nothing. plexus-ui
        // 0.4.8's `bus.frame` update with the same props keeps a new spec its frames do not, and every props change
        // after it is then lost.
        if (!layoutChanged && next.props === l.props) { l = next; return; }
        l = next;
        f?.update({ props: given(l), ...(layoutChanged ? { theme: themed() } : {}) });
      },
      destroy() { turned.disconnect(); scheme.removeEventListener("change", scheming); f?.destroy(); }
    };
  }
  const order = $derived(fills.map((f) => f.n).sort((x, y) => x - y));
  const step = (by) => { const at = order.indexOf(shown?.n); const to = order[at + by]; if (to != null) pick(to); };
  const pick = (n) => { picked = n === slot?.fill?.n ? null : n; };
  const hm = (ms) => new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  const next = $derived((fills[0]?.n ?? 0) + 1);
  /** NOTES-11: the fill drawn kept in sight in the list's own scroll (‹ › step past its four rows); the column never moves. */
  function inView(node, n) {
    const show = () => {
      const row = node.querySelector("[data-current]");
      if (!row) return;
      const top = row.offsetTop, bottom = top + row.offsetHeight;
      if (top < node.scrollTop) node.scrollTop = top;
      else if (bottom > node.scrollTop + node.clientHeight) node.scrollTop = bottom - node.clientHeight;
    };
    show();
    return { update: () => tick().then(show) };
  }
  // editor-screen keys this component by note. Each visit starts with the history closed.
  const phone = $derived(!!whole && whole !== "false");
  let details = $state(false);
  const bare = $derived(!!shown && !details);
  const which = $derived(shown ? `v${shown.n} of ${fills.length}, built ${hm(shown.at)} by ${shown.by}` : "");
  let copied = $state(false);
  async function copy() {
    try { await navigator.clipboard.writeText(`note ${note}`); copied = true; } catch { copied = false; }
  }
</script>

<section class="note-slot" data-field="slot" data-note={note} data-text-only={slot?.props?.["menger.noteLayout"] === "text" ? "" : undefined} data-app={shown ? "" : undefined} data-whole={bare ? "" : undefined} data-state={building?.failed ? "failed" : building ? "building" : shown ? "filled" : slotOf.status === "pending" ? "pending" : "empty"} aria-label="the note's slot">
  <!-- Handed (a visitor), there are no versions to open: on a phone the capsule keeps its `note` alone. -->
  {#if shown && (!handed || phone)}
    <div class="capsule" data-field="capsule" role="group" aria-label="this slot">
      {#if !handed}<button type="button" class="cap" data-action="versions" aria-pressed={details} title={which}
              aria-label={`${shown.component}, ${which}${building ? (building.failed ? `; v${next} did not compile` : `; building v${next}`) : ""}: ${details ? "hide" : "show"} its versions`}
              onclick={() => (details = !details)}>{#if building}<i class="dot" data-failed={building.failed ? "" : undefined} aria-hidden="true"></i>{/if}v{shown.n}{picked != null ? ` of ${fills.length}` : ""}</button>{/if}
      {#if phone}<button type="button" class="cap" data-action="to-note" aria-label="the note's text" onclick={() => b.emit("note.side", { note, side: "note" })}>note</button>{/if}
    </div>
  {/if}
  <header class="head">
    <b class="label">slot</b>
    {#if shown}
      <span class="name" data-field="component">{shown.component}</span>
      <span class="meta" data-field="which">v{shown.n} of {fills.length} · built {hm(shown.at)} by {shown.by}</span>
      {#if picked != null}<span class="pill" data-field="mine">this page only</span>{/if}
    {:else if slotOf.status !== "pending" && !handed}
      <span class="meta">empty</span>
    {/if}
    {#if building}
      <span class="pill" data-field="building" data-failed={building.failed ? "" : undefined}>{building.failed ? `v${next} did not compile` : `building v${next}`}</span>
    {/if}
    {#if fills.length > 1}
      <span class="nav">
        <button type="button" class="btn" data-action="earlier" aria-label="the fill before" disabled={order.indexOf(shown?.n) <= 0} onclick={() => step(-1)}>‹</button>
        <button type="button" class="btn" data-action="later" aria-label="the fill after" disabled={order.indexOf(shown?.n) >= order.length - 1} onclick={() => step(1)}>›</button>
      </span>
    {/if}
  </header>

  {#if building}
    <ol class="steps" data-field="steps" aria-label="the build">
      {#each stepsOf(building) as s (s.name)}
        <li data-step={s.name} data-state={s.state}><i aria-hidden="true"></i>{s.state === "failed" ? (s.name === "compiled" ? "did not compile" : `not ${s.name}`) : s.name}</li>
      {/each}
      {#if building.say && !building.failed}<li class="say" data-field="say">{building.say}</li>{/if}
    </ol>
  {/if}

  <!-- Handed, the frame's theme never changes with the width: plexus-ui 0.4.8's frame, given a theme change alone,
       hears no props change after it (`bus.frame`'s update), and a visitor's slot follows its props. -->
  {#if shown}
    <div class="card" data-field="component-card">
      <div class="stack" data-field="fill-stack">
        {#each layers as l (l.key)}
          <div class="fill" class:coming={l.key === coming?.key} data-field="fill" data-fill-component={l.component} data-fill-version={l.version} use:framed={{ ...l, props, hideScrollbar: phone && bare && !handed }}></div>
        {/each}
      </div>
      {#if building?.failed}
        <div class="refusal" data-field="refusal" role="alert">
          <p class="why">{building.say ?? "the build failed"}</p>
          <p class="stays">v{shown.n} stays in the slot. {building.by} has the error.</p>
        </div>
      {/if}
    </div>
  {:else if slotOf.status !== "pending" && !handed}
    <!-- APP-149: the empty slot's words are the author's (an agent, the note's id to hand it); handed, a visitor is
         told none of them (editor-screen draws no slot for a visitor with nothing in it). -->
    <div class="empty" data-empty>
      {#if building?.failed}<p class="refusal-line" data-field="refusal" role="alert">{building.say ?? "the build failed"}</p>{/if}
      <p class="lead">Nothing is built here yet.</p>
      <p class="muted">An agent that listens to this note builds a component into this slot, and builds it again as the note changes.</p>
      <p class="chips"><span class="chip" data-field="note-id">note {note}</span><button type="button" class="chip" data-action="copy" onclick={copy}>{copied ? "copied" : "copy for an agent"}</button></p>
    </div>
  {/if}

  {#if (fills.length || building) && !handed}
    <div class="list" data-field="fills">
      {#if shown}<ComponentInventory component={shown.component} version={shown.version}/>{/if}
      <p class="list-head"><b>built here</b> {shown?.component ?? building?.component} · {fills.length} {fills.length === 1 ? "version" : "versions"}{fills.length > 1 ? " · pick one to draw it" : ""}</p>
      <div class="rows" data-field="fill-rows" use:inView={shown?.n}>
        {#if building}
          <div class="row building" data-row="building" data-failed={building.failed ? "" : undefined}>
            <span class="t">{hm(building.started)}</span><span class="v">v{next}</span><span class="s">{building.failed ? "did not compile" : (building.say ?? building.component)}</span><span class="by">{building.failed ? "failed" : `${building.step ?? "starting"}…`}</span>
          </div>
        {/if}
        {#each fills as f (f.n)}
          <button type="button" class="row" data-fill={f.n} aria-pressed={f.n === shown?.n} data-current={f.n === shown?.n ? "" : undefined} onclick={() => pick(f.n)}>
            <span class="t">{hm(f.at)}</span><span class="v">v{f.n}</span><span class="s">{f.say ?? f.component}</span><span class="by">{f.by}</span>
          </button>
        {/each}
      </div>
    </div>
  {/if}
</section>

<style>
  /* NOTES-11: the slot is the column's height at least; the component's card takes what the head, the build
     and the list of fills leave, and the list is four rows tall, scrolling inside itself under its head. */
  .note-slot { display: flex; flex-direction: column; flex: 1; gap: 10px; min-height: 100%; box-sizing: border-box; padding: 16px 20px 24px; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  /* The capsule floats over the fill and takes no row in the column. */
  .note-slot[data-whole] { gap: 0; padding: 0; }
  .note-slot[data-whole] > :is(.head, .steps, .list) { display: none; }
  .note-slot[data-whole] > .card { border: 0; border-radius: 0; }
  .note-slot[data-whole] :is(.card, .stack, .fill) { min-height: 0; }
  .note-slot[data-whole] .refusal { display: none; }
  .capsule { position: sticky; top: 0; z-index: 2; flex: none; display: flex; justify-content: flex-end; height: 0; margin-bottom: -10px; pointer-events: none; }
  .note-slot[data-whole] > .capsule { margin-bottom: 0; }
  .cap { position: relative; display: inline-flex; gap: 5px; align-items: center; justify-content: center; box-sizing: border-box; min-width: 46px; height: 32px; margin-top: calc(8px + env(safe-area-inset-top, 0px)); padding: 0 11px; font-family: var(--mono); font-size: 13px; line-height: 1; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); cursor: pointer; pointer-events: auto; -webkit-tap-highlight-color: transparent; }
  .cap::after { content: ""; position: absolute; inset: -7px 0; } /* 46 px to press */
  .cap:first-child:not(:only-child) { border-right: 0; border-radius: 16px 0 0 16px; }
  .cap:last-child { margin-right: 10px; border-radius: 0 16px 16px 0; }
  .cap:only-child { border-radius: 16px; }
  .cap:hover, .cap:global([data-sheet~=hover]) { background: var(--hover); }
  .cap:focus-visible, .cap:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; z-index: 1; }
  .cap[aria-pressed=true], .cap:global([data-sheet~=checked]) { color: var(--bg); background: var(--ink); border-color: var(--ink); }
  .dot { display: inline-block; width: 7px; height: 7px; background: var(--live); border-radius: 50%; }
  .dot[data-failed] { background: var(--err-fg); }
  .head { display: flex; flex-wrap: wrap; gap: 8px; align-items: baseline; min-height: 44px; /* NOTES-11: as tall with ‹ › as without, so a second fill moves nothing */ font-family: var(--mono); font-size: 13px; color: var(--muted); }
  .label { font-family: var(--font-text); font-weight: var(--weight-strong); color: var(--ink); }
  .name { color: var(--ink); }
  .pill { padding: 0 6px; font-size: 13px; line-height: 17px; color: var(--ink); border: var(--border) dashed var(--line); border-radius: var(--radius-sm); }
  .pill[data-failed] { color: var(--err-fg); border-style: solid; border-color: var(--err-fg); }
  .nav { display: inline-flex; gap: 6px; margin-left: auto; }
  .btn { min-width: 44px; min-height: 44px; padding: 0 8px; line-height: 18px; font: inherit; color: var(--ink); background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .btn:hover, .btn:global([data-sheet~=hover]) { background: var(--hover); }
  .btn:focus-visible, .btn:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .btn:disabled, .btn:global([data-sheet~=disabled]) { color: var(--disabled); cursor: not-allowed; }
  .steps { display: flex; flex-wrap: wrap; gap: 6px 14px; align-items: center; margin: 0; padding: 0; list-style: none; font-family: var(--mono); font-size: 13px; color: var(--muted); }
  .steps li { display: inline-flex; gap: 6px; align-items: center; }
  .steps i { display: inline-block; width: 7px; height: 7px; border: var(--border) solid var(--muted); border-radius: 50%; }
  .steps li[data-state=reached] { color: var(--ink); }
  .steps li[data-state=reached] i { background: var(--ink); border-color: var(--ink); }
  .steps li[data-state=failed] { color: var(--err-fg); }
  .steps li[data-state=failed] i { background: var(--err-fg); border-color: var(--err-fg); }
  .steps .say { color: var(--ink); font-family: var(--font-text); font-size: 13px; }
  .card { display: flex; flex: 1 1 0; flex-direction: column; min-height: 320px; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); overflow: hidden; }
  .stack { position: relative; flex: 1; display: flex; min-height: 320px; min-width: 0; overflow: auto; } /* NOTES-11: a component taller than the card scrolls in it */
  .fill { flex: 1; min-height: 320px; min-width: 0; display: flex; }
  .fill.coming { position: absolute; inset: 0; visibility: hidden; pointer-events: none; }
  .fill > :global(iframe) { flex: 1; min-width: 0; opacity: 1; transition: opacity var(--m-panel) var(--e-enter); }
  /* Not drawn yet, it is not seen; one that never says so is shown all the same after 4 s. */
  .fill:not(:global([data-frame=drawn])):not(:global([data-frame=failed])) > :global(iframe) { opacity: 0; animation: frame-late 1ms 4s forwards; }
  @keyframes frame-late { to { opacity: 1; } }
  .fill[data-frame=failed]::after { content: attr(data-failed); padding: 10px 12px; font-family: var(--mono); font-size: 13px; color: var(--err-fg); white-space: pre-wrap; overflow-wrap: anywhere; }
  .refusal { padding: 10px 12px; font-family: var(--mono); font-size: 13px; border-top: var(--border) solid var(--err-fg); }
  .why, .refusal-line { margin: 0 0 4px; color: var(--err-fg); white-space: pre-wrap; overflow-wrap: anywhere; font-family: var(--mono); font-size: 13px; }
  .stays { margin: 0; color: var(--muted); }
  .empty { display: flex; flex: 1; flex-direction: column; align-items: center; justify-content: center; min-height: 320px; padding: 24px; text-align: center; background: var(--panel); border: var(--border) dashed var(--line); border-radius: var(--radius-lg); }
  .lead { margin: 0 0 6px; font-size: 15px; }
  .muted { max-width: 34ch; margin: 0 0 14px; font-family: var(--mono); font-size: 13px; color: var(--muted); }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; justify-content: center; margin: 0; }
  .chip { padding: 2px 9px; font-family: var(--mono); font-size: 13px; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  button.chip { cursor: pointer; }
  button.chip:hover, button.chip:global([data-sheet~=hover]) { background: var(--hover); }
  button.chip:focus-visible, button.chip:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .list { --row-h: 44px; display: flex; flex: none; flex-direction: column; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); overflow: hidden; }
  .list-head { margin: 0; padding: 8px 12px; font-family: var(--mono); font-size: 13px; color: var(--muted); border-bottom: var(--border) solid var(--line); }
  .list-head b { font-family: var(--font-text); color: var(--ink); }
  .rows { position: relative; height: calc(4 * var(--row-h)); overflow-y: auto; overscroll-behavior: contain; }
  .row { box-sizing: border-box; height: var(--row-h); display: grid; grid-template-columns: 48px 32px minmax(0, 1fr) auto; gap: 12px; align-items: center; width: 100%; padding: 0 12px; font: inherit; font-size: 13px; text-align: left; color: var(--ink); background: none; border: 0; border-top: var(--border) solid var(--line); cursor: pointer; }
  .rows > .row:first-child { border-top: 0; }
  .row:hover, .row:global([data-sheet~=hover]) { background: var(--hover); }
  .row:focus-visible, .row:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .row[data-current], .row:global([data-sheet~=selected]) { background: var(--row-sel); }
  .row.building { cursor: default; }
  .row.building:hover { background: none; }
  .t, .v, .by { font-family: var(--mono); font-size: 13px; color: var(--muted); }
  .v { color: var(--ink); }
  .s { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row[data-failed] .v, .row[data-failed] .by { color: var(--err-fg); }
  .note-slot[data-app]:not([data-whole]) { padding-top: 0; }
  .note-slot[data-app] > .capsule { margin-right: -20px; }
  .note-slot[data-whole] > .capsule { margin-right: 0; }
  .note-slot[data-app] > .head { margin-top: calc(50px + env(safe-area-inset-top, 0px)); }
  @media (max-width: 760px) {
    .note-slot[data-app]:not([data-whole]) > .capsule { margin-right: -12px; }
    .note-slot { padding: 12px; }
    .note-slot[data-whole] { padding: 0; }
    .nav { margin-left: 0; }
    .row { grid-template-columns: 44px 26px minmax(0, 1fr) auto; gap: 8px; }
  }
</style>

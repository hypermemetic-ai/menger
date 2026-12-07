<!-- STUDIO-37: a component's drafts, side by side, tried in place, asked for —
     `<ui-variants of="app-top" tag="SHELL.176-10" ticket="SHELL.176-10" input="topbar-say" widths="1440 390">`
     written in a ticket's body, drawn natively by its tag (tag-components' `drawTags`: the attributes its
     props; the sanitizer keeps `ticket` as itself and every other plain attribute as `data-prop-<name>`, and
     `drawTags` hands the ticket the body belongs to as `ticket`, over the attribute).
     - `of`: the component's name. `tag`: a draft is a kept version, not live, whose tags hold both `variant`
       and this tag. The ui service keeps a tag lower case, one word of 1 to 32 letters, digits, `-`, `_` or
       `.` (plexus-ui's `service/src/vocab.rs`, `tag`), so `SHELL.176-10` is kept and asked as `shell.176-10`;
       a tag outside that is said and nothing is asked.
     - `ticket` and `input`: the ticket and the id of a text input its body declares
       (`<m-input id="topbar-say" kind="text">`), which a choice or an ask answers
       (`tickets.inputs.answer`): *choose this* `use <label> (<first 12 of the hash>)`, an ask for a change
       `<label>: <words>`, an ask for another `another: <words>` — so an agent's `await_reply` on it hears
       it. With either missing those controls are not drawn.
     - `widths`: px, space- or comma-separated (at most 6, each 200 to 2560; none: 1440 and 390).
       `props`: JSON text, the drawn component's props.
     The rows are `ui.versions` (the live one, `live: true`; the drafts, `tag`), kept by `ui.watch`: a
     `tagged` naming a version newly holding both tags reads the drafts again (a version tagged while the
     page is open appears), one losing either goes; a `live` move reads both again. The live version's
     component first, labelled "live", then the drafts oldest to newest, each under its label (else its
     short hash), when it was kept and its other tags and commit (what it changes), the words above it,
     never inside it. Each is drawn in a frame of its own at every width (`bus.frame { component: { version,
     name }, props, theme: true, width }`, plexus-ui's CONTRACT.md "Frames"): that version's own engine
     and code, its keys its own document's, its calls the viewer's through the bridge, held to its own
     `uses`; a watch is never heard in a frame, so it shows what it read when drawn. A width wider than its
     pane is scaled down to fit (as m-mockup's), the widths of one version side by side in the proportion
     of their widths while one scale holds them all at half size or more, else each on a line of its own. Under each draft: *try in the app* —
     `ui.preview { version }`, the admin's on `*` (`auth.requires`, `auth.whoami`): /app/ is that version
     for the caller's sessions alone; then a link to /app/ and *stop* (`ui.preview {}`); for anyone else
     it is disabled, saying whose it is — *choose this*, and a field with *ask for a change*. Below them
     all, a field with *ask for another*. Each answer's outcome (or the service's refusal) is said under
     the control that sent it. Marks: `[data-surface=ui-variants]`, a version `[data-variant=<hash>]`
     (`[data-live]`, `[data-field=label|kept|about]`), a frame's pane `[data-width]` (`[data-state]`,
     `[data-scale]`), `[data-action=try|stop|choose|ask|another]`, `[data-said]`, `[data-refused]`,
     `[data-empty]`. -->
<script module>
  export const uses = ["ui.versions", "ui.watch", "ui.history", "ui.preview", "tickets.inputs.answer", "auth.requires", "auth.whoami"];

  /** The widths asked — `"1440 390"`, `"390,1440"` — as px, at most 6, each 200 to 2560; none: 1440 and 390. */
  export function widthsOf(text) {
    const out = [];
    for (const part of String(text ?? "").split(/[\s,]+/)) {
      const n = Math.round(Number(part));
      if (part && Number.isFinite(n) && n > 0) out.push(Math.min(2560, Math.max(200, n)));
      if (out.length === 6) break;
    }
    return out.length ? out : [1440, 390];
  }
  /** A tag as the ui service keeps it (lower case), or null when it is not one. */
  export function tagOf(text) {
    const t = String(text ?? "").trim();
    return /^[A-Za-z0-9._-]{1,32}$/.test(t) ? t.toLowerCase() : null;
  }
  /** Whether a version row is a draft for `tag`: tagged `variant` and `tag`. */
  export const isDraft = (tags, tag) => Array.isArray(tags) && tags.includes("variant") && tags.includes(tag);
  /** A version's name: its label, else its short hash. */
  export const nameOf = (v) => (v?.label ? v.label : String(v?.hash ?? "").slice(0, 8));
  /** The answer each control sends. */
  export const chosen = (v) => `use ${nameOf(v)} (${String(v.hash).slice(0, 12)})`;
  export const askedFor = (v, words) => `${nameOf(v)}: ${words}`;
  export const another = (words) => `another: ${words}`;
</script>

<script>
  import { untrack } from "svelte";
  import { bus, live } from "plexus-ui/host";

  let { of = "", tag = "", ticket = "", input = "", widths = "", props = "" } = $props();
  const b = bus();

  const want = $derived(tagOf(tag));
  const sizes = $derived(widthsOf(widths));
  const drawnProps = $derived.by(() => {
    if (!props) return {};
    try { const p = JSON.parse(props); return p && typeof p === "object" && !Array.isArray(p) ? p : {}; } catch { return {}; }
  });
  const badProps = $derived.by(() => { if (!props) return false; try { JSON.parse(props); return false; } catch { return true; } });
  const named = $derived(/^[A-Za-z][A-Za-z0-9_-]{0,127}$/.test(String(of ?? "")));
  const answers = $derived(!!(String(ticket ?? "").trim() && String(input ?? "").trim()));

  // FRAME-37: `bus.call` answers `{ ok, events, message }`.
  async function heard(asked) {
    try {
      const a = await asked;
      if (a && typeof a.ok === "boolean") return { ok: a.ok, events: Array.from(a.events ?? a ?? []), message: a.message ?? "" };
      const events = Array.isArray(a) ? a : [];
      const bad = events.find((e) => e?.type === "refused" || e?.type === "error");
      return { ok: !bad, events, message: bad?.message ?? "" };
    } catch (e) {
      return { ok: false, events: [], message: String(e?.message ?? e) };
    }
  }
  const versionsOf = (a) => a.events.filter((e) => e?.type === "version");

  // The rows: the live version and the drafts (newest first as the service answers; drawn oldest first).
  let liveRow = $state(null);
  let drafts = $state(null);
  let readError = $state("");
  async function readLive() {
    const a = await heard(b.call("ui.versions", { live: true }));
    if (a.ok) liveRow = versionsOf(a)[0] ?? null;
    else readError = a.message;
  }
  async function readDrafts() {
    const t = want;
    if (!t) { drafts = []; return; }
    const a = await heard(b.call("ui.versions", { tag: t }));
    if (t !== want) return;
    if (a.ok) drafts = versionsOf(a).filter((v) => isDraft(v.tags, t));
    else { readError = a.message; drafts = drafts ?? []; }
  }
  $effect(() => { void want; untrack(() => { readLive(); readDrafts(); }); });

  // ui.watch: every move of the live pointer (`live`, a row by its seq) reads both again; a `tagged`
  // (the latest per version) folds a tag in, or reads the drafts again for a version newly a draft.
  const moves = live({ snapshot: "ui.history", params: { limit: 1 }, changes: "ui.watch", key: "seq", on: { live: "upsert:." } });
  let movesSeen = null;
  $effect(() => {
    const rows = moves.rows;
    untrack(() => {
      const seqs = rows.map((r) => r.seq).filter((x) => x != null);
      if (movesSeen == null) { movesSeen = new Set(seqs); return; }
      const fresh = seqs.filter((s) => !movesSeen.has(s));
      for (const s of fresh) movesSeen.add(s);
      if (fresh.length) { readLive(); readDrafts(); }
    });
  });
  const tags = live({ snapshot: "ui.history", params: { limit: 1 }, changes: "ui.watch", key: "version", on: { tagged: "upsert:." } });
  const tagSeen = new Map();
  $effect(() => {
    const rows = tags.rows;
    untrack(() => {
      const t = want;
      if (!t || drafts == null) return;
      let again = false;
      let list = drafts;
      for (const r of rows) {
        if (typeof r?.version !== "string" || !Array.isArray(r.tags)) continue;
        const said = `${r.label ?? ""}|${r.tags.join(",")}`;
        if (tagSeen.get(r.version) === said) continue;
        tagSeen.set(r.version, said);
        const held = list.some((v) => v.hash === r.version);
        if (isDraft(r.tags, t)) {
          if (held) list = list.map((v) => (v.hash === r.version ? { ...v, label: r.label ?? null, tags: r.tags } : v));
          else again = true;
        } else if (held) list = list.filter((v) => v.hash !== r.version);
        // A label names one version: moved here, it leaves any other.
        if (r.label) list = list.map((v) => (v.hash !== r.version && v.label === r.label ? { ...v, label: null } : v));
      }
      if (list !== drafts) drafts = list;
      if (again) readDrafts();
    });
  });

  // Drawn: the live one first, then the drafts oldest to newest (a draft that went live is the live one).
  const shownDrafts = $derived((drafts ?? []).filter((v) => !v.live && v.hash !== liveRow?.hash).slice().sort((x, y) => (x.pushed_at ?? 0) - (y.pushed_at ?? 0)));

  // Who may try one in place: the roles `auth.requires` names for ui.preview, held on `*`.
  const door = live({ snapshot: "auth.whoami", params: {}, key: "principal", on: {} });
  const needs = live({ snapshot: "auth.requires", params: { method: "ui.preview" }, key: "method", on: {} });
  const roles = $derived(needs.rows[0]?.roles ?? []);
  const admin = $derived((door.rows[0]?.memberships ?? []).some((m) => m.scope === "*" && roles.includes(m.role)));
  const whose = $derived(`${roles.length ? roles.join(" or ") : "admin"} on *`);

  // What each control answered, by its key (`<hash>:try`, `<hash>:choose`, `<hash>:ask`, `another`).
  let said = $state({});
  let words = $state({});
  let previewing = $state(null);
  const put = (k, v) => (said = { ...said, [k]: v });
  async function tryIt(v) {
    put(`${v.hash}:try`, { busy: true });
    const a = await heard(b.call("ui.preview", { version: v.hash }));
    if (a.ok) { previewing = v.hash; put(`${v.hash}:try`, { ok: true }); }
    else put(`${v.hash}:try`, { refused: a.message || "refused" });
  }
  async function stop(v) {
    const a = await heard(b.call("ui.preview", {}));
    if (a.ok) { previewing = null; put(`${v.hash}:try`, { stopped: true }); }
    else put(`${v.hash}:try`, { refused: a.message || "refused" });
  }
  async function answer(k, text) {
    put(k, { busy: true });
    const a = await heard(b.call("tickets.inputs.answer", { ticket: String(ticket).trim(), input: String(input).trim(), value: { type: "text", text } }));
    put(k, a.ok ? { ok: true, text } : { refused: String(a.message || "refused").replace(/^Invalid params: /, "") });
    return a.ok;
  }
  const choose = (v) => answer(`${v.hash}:choose`, chosen(v));
  async function ask(v) {
    const w = (words[v.hash] ?? "").trim();
    if (!w) return;
    if (await answer(`${v.hash}:ask`, askedFor(v, w))) words = { ...words, [v.hash]: "" };
  }
  async function askAnother() {
    const w = (words.another ?? "").trim();
    if (!w) return;
    if (await answer("another", another(w))) words = { ...words, another: "" };
  }

  const when = (t) => (t ? new Date(t * 1000).toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" }) : "");
  const about = (v) => {
    const other = (v.tags ?? []).filter((x) => x !== "variant" && x !== want);
    return [other.length ? other.join(", ") : "", v.commit ? `commit ${v.commit}` : ""].filter(Boolean).join(" · ");
  };

  // A frame per version and width: the framework's, destroyed with its pane (and with this component).
  function framed(node, spec) {
    let f = null;
    let at = "";
    const draw = (s) => {
      const key = JSON.stringify([s.version, s.name, s.width, s.props]);
      if (key === at) return;
      at = key;
      s.onstate("loading", null);
      try {
        if (!f) f = b.frame(node, { component: { version: s.version, name: s.name }, props: s.props, theme: true, width: s.width, title: `${s.name} at ${s.width}`,
                                     onsize: (h) => s.onsize(h), onstate: (st, m) => s.onstate(st, m) });
        else f.update({ component: { version: s.version, name: s.name }, props: s.props, width: s.width });
      } catch (e) {
        s.onstate("failed", String(e?.message ?? e));
      }
    };
    draw(spec);
    return { update: draw, destroy() { f?.destroy(); f = null; } };
  }

  // Each pane's drawn state, by `<hash>@<width>`: `{ h, state, message }`; and each pane's own width.
  let panes = $state({});
  let paneW = $state({});
  let col = $state(0);
  // Side by side when one scale holds them all at half size or more; else each width on its own line.
  const stacked = $derived(col > 0 && (col < 640 || (col - 12 * (sizes.length - 1)) / sizes.reduce((n, w) => n + w, 0) < 0.5));
  const setPane = (k, patch) => (panes = { ...panes, [k]: { ...(panes[k] ?? {}), ...patch } });
  const scaleOf = (k, w) => { const pw = paneW[k] ?? 0; return pw > 0 ? Math.min(1, pw / w) : 1; };
</script>

<section class="ui-variants" data-surface="ui-variants" data-of={of} data-tag-asked={want ?? ""} bind:clientWidth={col}>
  <header class="head">
    <b class="title">drafts of <code>{of || "?"}</code></b>
    <span class="muted">tagged <code>variant</code> and <code>{want ?? tag}</code> · at {sizes.join(", ")} px</span>
  </header>
  {#if !named}<p class="note" data-refused>no component named: <code>of</code> is the component's name (e.g. app-top)</p>{/if}
  {#if !want}<p class="note" data-refused>`{tag}` is not a tag: one word of 1 to 32 letters, digits, `-`, `_` or `.`</p>{/if}
  {#if badProps}<p class="note" data-refused><code>props</code> is not JSON; the component is drawn with none</p>{/if}
  {#if readError}<p class="note" data-refused>{readError}</p>{/if}

  {#snippet frames(v)}
    <div class="row" class:stacked>
      {#each sizes as w (w)}
        {@const k = `${v.hash}@${w}`}
        {@const s = scaleOf(k, w)}
        {@const p = panes[k] ?? {}}
        <div class="pane" data-width={w} data-state={p.state ?? "loading"} data-scale={s.toFixed(3)} style:flex={stacked ? null : `${w} 1 0`} bind:clientWidth={paneW[k]}>
          <span class="px">{s < 1 ? `${w} px · ${Math.round(s * 100)}%` : `${w} px`}</span>
          <div class="box" style:width={`${Math.round(w * s)}px`} style:height={`${Math.max(24, Math.round((p.h ?? 60) * s))}px`}>
            {#if named}
              <div class="stage" style:width={`${w}px`} style:transform={s < 1 ? `scale(${s})` : null}
                   use:framed={{ version: v.hash, name: of, width: w, props: drawnProps, onsize: (h) => setPane(k, { h }), onstate: (st, m) => setPane(k, { state: st, message: m }) }}></div>
            {/if}
          </div>
          {#if p.state === "failed"}<p class="note" data-refused>not drawn: {p.message ?? "the frame said nothing"}</p>{/if}
        </div>
      {/each}
    </div>
  {/snippet}

  {#if liveRow}
    <article class="variant" data-variant={liveRow.hash} data-live="true">
      <div class="label-line">
        <b class="name" data-field="label">live</b>
        <span class="muted" data-field="kept">{nameOf(liveRow)} · kept {when(liveRow.pushed_at)}</span>
        {#if about(liveRow)}<span class="muted" data-field="about">{about(liveRow)}</span>{/if}
      </div>
      {@render frames(liveRow)}
    </article>
  {:else if !readError}
    <p class="note" data-loading>reading the live version…</p>
  {/if}

  {#if drafts != null && shownDrafts.length === 0 && want}
    <p class="empty" data-empty>no drafts tagged variant and {want} yet</p>
  {/if}

  {#each shownDrafts as v (v.hash)}
    {@const t = said[`${v.hash}:try`] ?? {}}
    {@const c = said[`${v.hash}:choose`] ?? {}}
    {@const q = said[`${v.hash}:ask`] ?? {}}
    <article class="variant" data-variant={v.hash} data-live="false">
      <div class="label-line">
        <b class="name" data-field="label">{nameOf(v)}</b>
        <span class="muted" data-field="kept">kept {when(v.pushed_at)}</span>
        {#if about(v)}<span class="muted" data-field="about">{about(v)}</span>{/if}
      </div>
      {@render frames(v)}
      <div class="acts">
        <div class="btns">
          <div class="ctl">
            <button type="button" class="btn" data-action="try" disabled={!admin || t.busy} title={admin ? "this draft as /app/ for your sessions alone" : `the ${whose}'s`} onclick={() => tryIt(v)}>try in the app</button>
            {#if !admin && door.status === "live" && needs.status === "live"}<span class="muted" data-field="whose">the {whose}'s</span>{/if}
            {#if previewing === v.hash}
              <span class="said" data-said="try"><a href="/app/" target="_blank" rel="noopener" data-field="preview">/app/</a> is this draft for your sessions</span>
              <button type="button" class="btn" data-action="stop" onclick={() => stop(v)}>stop</button>
            {:else if t.stopped}<span class="muted" data-said="stopped">stopped: /app/ is the live one again</span>{/if}
            {#if t.refused}<span class="refused" data-refused>{t.refused}</span>{/if}
          </div>
          {#if answers}
            <div class="ctl">
              <button type="button" class="btn primary" data-action="choose" disabled={c.busy} onclick={() => choose(v)}>choose this</button>
              {#if c.ok}<span class="said" data-said="choose">answered: {c.text}</span>{/if}
              {#if c.refused}<span class="refused" data-refused>{c.refused}</span>{/if}
            </div>
          {/if}
        </div>
        {#if answers}
          <form class="ctl ask" onsubmit={(e) => { e.preventDefault(); ask(v); }}>
            <input class="in" name="change" autocomplete="off" placeholder="what to change in {nameOf(v)}" aria-label="ask for a change to {nameOf(v)}" bind:value={words[v.hash]} />
            <button class="btn" data-action="ask" disabled={q.busy || !(words[v.hash] ?? "").trim()}>ask for a change</button>
          </form>
          {#if q.ok}<p class="said" data-said="ask">answered: {q.text}</p>{/if}
          {#if q.refused}<p class="refused" data-refused>{q.refused}</p>{/if}
        {/if}
      </div>
    </article>
  {/each}

  {#if answers && want}
    {@const n = said.another ?? {}}
    <div class="another">
      <form class="ctl ask" onsubmit={(e) => { e.preventDefault(); askAnother(); }}>
        <input class="in" name="another" autocomplete="off" placeholder="what another draft should try" aria-label="ask for another" bind:value={words.another} />
        <button class="btn" data-action="another" disabled={n.busy || !(words.another ?? "").trim()}>ask for another</button>
      </form>
      {#if n.ok}<p class="said" data-said="another">answered: {n.text}</p>{/if}
      {#if n.refused}<p class="refused" data-refused>{n.refused}</p>{/if}
    </div>
  {/if}
</section>

<style>
  .ui-variants { display: block; min-width: 0; max-width: 100%; margin: 8px 0; color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .head { display: flex; flex-wrap: wrap; gap: 4px 10px; align-items: baseline; margin: 0 0 8px; }
  .title { font-weight: var(--weight-strong); }
  .muted { color: var(--muted); font-size: 13px; overflow-wrap: anywhere; }
  code { font-family: var(--mono); font-size: 13px; }
  .note { margin: 4px 0; font-size: 13px; color: var(--muted); overflow-wrap: anywhere; }
  .empty { margin: 10px 0; padding: 10px 12px; color: var(--muted); background: var(--panel); border: var(--border) dashed var(--line); border-radius: var(--radius); }
  .variant { min-width: 0; margin: 0 0 14px; padding: 10px 0 0; border-top: var(--border) solid var(--line); }
  .variant[data-live=true] { border-top-color: var(--live); }
  .label-line { display: flex; flex-wrap: wrap; gap: 2px 10px; align-items: baseline; margin: 0 0 6px; }
  .name { overflow-wrap: anywhere; }
  .variant[data-live=true] .name { color: var(--live); }
  .row { display: flex; gap: 12px; align-items: flex-start; min-width: 0; }
  .row.stacked { flex-direction: column; align-items: stretch; }
  .pane { min-width: 0; }
  .px { display: block; margin: 0 0 3px; font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .box { position: relative; max-width: 100%; overflow: hidden; background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .stage { position: relative; transform-origin: 0 0; }
  .stage :global(iframe) { display: block; max-width: none; }
  .acts { display: flex; flex-direction: column; gap: 6px; margin: 8px 0 0; }
  .btns { display: flex; flex-wrap: wrap; gap: 6px 16px; align-items: center; min-width: 0; }
  .ctl { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; min-width: 0; }
  .ask .in { flex: 1 1 160px; min-width: 0; }
  .another { margin: 4px 0 0; padding: 10px 0 0; border-top: var(--border) solid var(--line); }
  .in { padding: 3px 8px; font: inherit; font-size: 13px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .in:focus-visible, .in:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .btn { padding: 3px 10px; font: inherit; font-size: 13px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; transition: border-color var(--motion-fast) var(--ease), background-color var(--motion-fast) var(--ease); }
  .btn:hover:not(:disabled), .btn:global([data-sheet~=hover]):not(:disabled) { border-color: var(--muted); background: var(--hover); }
  .btn:focus-visible, .btn:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .btn:disabled, .btn:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .btn.primary { color: var(--bg); background: var(--accent); border-color: var(--accent); }
  .btn.primary:disabled, .btn.primary:global([data-sheet~=disabled]) { opacity: .6; }
  .said { margin: 0; font-size: 13px; color: var(--live); overflow-wrap: anywhere; }
  .said a { color: var(--accent); text-decoration: underline; }
  .refused { margin: 0; font-size: 13px; color: var(--warn); overflow-wrap: anywhere; }
  [data-loading] { color: var(--muted); }
  @media (prefers-reduced-motion: reduce) { .btn { transition: none; } }
</style>

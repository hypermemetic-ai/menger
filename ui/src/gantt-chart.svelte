<!-- APP-118: a Gantt chart of tickets — every ticket a filter admits, one row
     each on one time axis, each row the ticket's statuses over time (APP-1 ›
     timeline). The owner, 2026-12-01: "a gant chart that can render timelines
     (state changes of tickets over time) and lay them out among the other
     tickets. It should take in a filter and then render all tickets on the
     chart". `filter` is a prop (`page-gantt` passes the route's; in a note's
     slot it is `props`' `filter`); none is the board's default.
     Rows: `tickets.list { filter, summary: true }`, a page of 200 at a time,
     the next asked as the scroll nears the end; drawn only as they are
     scrolled to (a 28 px pitch, as board-rows-sv). Timelines:
     `tickets.history { id }` for the rows in view, six at a time, each kept —
     the transitions whose `field` is `status`; `history_end.began_unix` is
     where the log began, and a ticket made before it starts hatched (not
     known) up to there. Live: `tickets.watch { filter }` — a `transition`
     extends its row, `status_changed` moves the status at the left, `entered`
     reads the ticket (`tickets.get`) and puts its row in, `left` and
     `deleted` take it out, `recount` and `lagged` read the chart again. A
     stream dropped is opened again after 3 s, the chart read again with it;
     the clock that runs the open segments to now moves once a minute (no
     `live(` here: both timers are this component's own). Marks:
     `[data-surface=gantt-chart][data-state=pending|live|refused|offline]`,
     `[data-field=count]`, rows `.g-row[data-row=ID]`, their segments
     `[data-seg][data-status][data-running]`, `[data-seg=unknown]`,
     `[data-field=refused]`, `[data-field=none]`, the zoom
     `[data-zoom=days|weeks|months][aria-pressed]`, the card `[data-card]`. -->
<script module>
  export const uses = ["tickets.list", "tickets.history", "tickets.watch", "tickets.get"];

  /** The board's default (board-frame's RECENT): what `#/gantt` draws. */
  export const RECENT = "changed within 24h · order changed";
  export const DAY = 86400;
  /** Pixels a day at each zoom. */
  export const ZOOMS = { days: 36, weeks: 12, months: 3 };
  const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  const WD = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

  /** A ticket's row as segments, oldest first: `{ status, from, to, by, message, running, before, unknown }`.
   *  `list` its status transitions (oldest first), `began` where the log began, `created` when it was made,
   *  `status` the status it holds now (for a ticket the log never saw move), `now` the clock. */
  export function segments(list, began, created, status, now) {
    const ts = [...(list ?? [])].sort((a, z) => a.at_unix - z.at_unix || a.id - z.id);
    const out = [];
    if (!ts.length || ts[0].from != null) {
      const before = created != null && began != null && created < began;
      if (before) out.push({ unknown: true, from: created, to: began, status: null });
      const from = before ? began : (created ?? began ?? now);
      const to = ts.length ? ts[0].at_unix : now;
      out.push({ status: ts.length ? ts[0].from : status, from, to, by: null, message: null, running: !ts.length, before });
    }
    ts.forEach((t, i) => out.push({ status: t.to, from: t.at_unix, to: i + 1 < ts.length ? ts[i + 1].at_unix : now, by: t.name ?? null,
      message: t.message ?? null, running: i + 1 === ts.length, before: false }));
    return out;
  }

  /** How long `s` seconds is, short: `3d 4h`, `5h 12m`, `9m`. */
  export function lasted(s) {
    s = Math.max(0, Math.round(s));
    const d = Math.floor(s / DAY), h = Math.floor((s % DAY) / 3600), m = Math.floor((s % 3600) / 60);
    return d ? `${d}d ${h}h` : h ? `${h}h ${m}m` : `${m}m`;
  }

  /** A moment, in the reader's own time: `Nov 3, 14:20`. */
  export function stamp(t) {
    const d = new Date(t * 1000);
    return `${MON[d.getMonth()]} ${d.getDate()}, ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  }

  /** The axis's first moment at a zoom: `t`'s day (local), its week's Monday, or its month's first. */
  export function floorTo(t, zoom) {
    const d = new Date(t * 1000);
    d.setHours(0, 0, 0, 0);
    if (zoom === "weeks") d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
    if (zoom === "months") d.setDate(1);
    return d.getTime() / 1000;
  }

  /** The axis's names from `t0` to `t1`: a day, a week (its Monday) or a month each. */
  export function ticksOf(t0, t1, zoom) {
    const out = [];
    const d = new Date(floorTo(t0, zoom) * 1000);
    for (let n = 0; d.getTime() / 1000 < t1 && n < 2000; n++) {
      const t = d.getTime() / 1000;
      if (zoom === "days") {
        out.push({ t, label: `${WD[d.getDay()]} ${d.getDate()}`, sub: d.getDate() === 1 || n === 0 ? MON[d.getMonth()] : "", weekend: d.getDay() % 6 === 0 });
        d.setDate(d.getDate() + 1);
      } else if (zoom === "weeks") {
        out.push({ t, label: `${MON[d.getMonth()]} ${d.getDate()}`, sub: n === 0 || d.getDate() <= 7 ? String(d.getFullYear()) : "", weekend: false });
        d.setDate(d.getDate() + 7);
      } else {
        out.push({ t, label: MON[d.getMonth()], sub: d.getMonth() === 0 || n === 0 ? String(d.getFullYear()) : "", weekend: false });
        d.setMonth(d.getMonth() + 1);
      }
    }
    return out;
  }

  /** The zoom a span of `days` opens at. */
  export function zoomFor(days) {
    return days <= 45 ? "days" : days <= 200 ? "weeks" : "months";
  }
</script>

<script>
  import { tick, untrack } from "svelte";
  import { bus } from "plexus-ui/host";
  import { ticketHref, inOrg, activeOrg } from "./ticket-links.svelte";

  let { filter: given = null, props: slot = null, sheet = null } = $props();
  const b = bus();
  const organization = activeOrg(b);
  const PITCH = 28;
  const PAGE = 200;
  const ASKING = 6;
  const FIELDS = ["id", "uid", "title", "kind", "status", "epic", "seq", "created_unix"];
  const clock = () => Math.floor(new Date().getTime() / 1000);

  // The filter: the prop, else a note slot's props' `filter`, else the board's default.
  const fromSlot = $derived.by(() => {
    try { return JSON.parse(slot ?? "null")?.filter ?? null; } catch { return null; }
  });
  const asked = $derived(String(given ?? fromSlot ?? "").trim() || RECENT);
  const filter = $derived(inOrg(asked, organization.name));
  const recent = $derived(/·\s*order changed\s*($|·)/i.test(filter));

  let rows = $state([]);
  let next = $state(null);
  let remaining = $state(0);
  let state = $state("pending");
  let refused = $state(null);
  let hist = $state({});
  let now = $state(clock());
  let chosen = $state(null);
  let gen = 0;
  const inflight = new Set();
  let asking = $state(0);
  let paging = false;

  const total = $derived(rows.length + remaining);

  /** One page of the filter's rows, after `after` (null: the first, the chart read again). */
  async function page(after) {
    const g = after == null ? ++gen : gen;
    if (after != null && paging) return;
    paging = true;
    const r = await b.call("tickets.list", { filter, summary: true, fields: FIELDS, limit: PAGE, after });
    paging = false;
    if (g !== gen) return;
    const err = r.ok ? r.events.find((e) => e.type === "error") : null;
    if (!r.ok || err) {
      refused = String(err?.message ?? r.message ?? "refused").replace(/^Invalid params: /, "").replace(/^filter: /, "");
      rows = [];
      next = null;
      remaining = 0;
      state = "refused";
      return;
    }
    const items = r.events.filter((e) => e.type === "rows").flatMap((e) => e.items).map((i) => i.summary ?? i.ticket).filter(Boolean);
    const pg = r.events.find((e) => e.type === "page");
    if (after == null) {
      rows = items;
      hist = {};
      inflight.clear();
    } else {
      const have = new Set(rows.map((x) => x.id));
      rows = [...rows, ...items.filter((x) => !have.has(x.id))];
    }
    next = pg?.next ?? null;
    remaining = pg?.remaining ?? 0;
    refused = null;
    state = "live";
  }

  /** The history of `id`, kept. */
  async function history(id, g) {
    inflight.add(id);
    asking++;
    const r = await b.call("tickets.history", { id });
    inflight.delete(id);
    asking--;
    if (g !== gen) return;
    const list = (r.events ?? []).filter((e) => e.type === "transition" && e.transition.ticket === id && e.transition.field === "status").map((e) => e.transition);
    const end = (r.events ?? []).find((e) => e.type === "history_end");
    hist[id] = { list, began: end?.began_unix ?? null };
  }

  /** Where a row goes among the rows: newest first under the Recent order, else by (epic, seq). */
  function place(row) {
    if (recent) return 0;
    const i = rows.findIndex((x) => x.epic > row.epic || (x.epic === row.epic && x.seq > row.seq));
    return i < 0 ? rows.length : i;
  }

  /** A ticket that entered the filter: read, then put in its place (or counted, when its place is past the rows read). */
  async function arrived(id) {
    if (rows.some((x) => x.id === id)) return;
    const g = gen;
    const r = await b.call("tickets.get", { id });
    if (g !== gen || rows.some((x) => x.id === id)) return;
    const t = (r.events ?? []).find((e) => e.type === "ticket")?.ticket;
    if (!t) return;
    const row = Object.fromEntries(FIELDS.map((k) => [k, t[k] ?? null]));
    const at = place(row);
    if (at === rows.length && next != null) { remaining++; return; }
    rows = [...rows.slice(0, at), row, ...rows.slice(at)];
  }

  function patch(t) {
    const i = rows.findIndex((x) => x.id === t?.id);
    if (i < 0) return;
    rows[i] = { ...rows[i], title: t.title ?? rows[i].title, kind: t.kind ?? rows[i].kind, status: t.status ?? rows[i].status };
  }

  /** One event of the watch. */
  function heard(e) {
    switch (e?.type) {
      case "transition": {
        const t = e.transition;
        if (t?.field !== "status") return;
        const h = hist[t.ticket];
        if (h && !h.list.some((x) => x.id === t.id)) hist[t.ticket] = { ...h, list: [...h.list, t] };
        const i = rows.findIndex((x) => x.id === t.ticket);
        if (i >= 0) rows[i] = { ...rows[i], status: t.to };
        now = Math.max(now, t.at_unix);
        return;
      }
      case "status_changed": case "amended": case "kind_changed": return patch(e.ticket);
      case "entered": return void arrived(e.id);
      case "left": rows = rows.filter((x) => x.id !== e.id); return;
      case "deleted": rows = rows.filter((x) => !(e.ids ?? []).includes(x.id)); return;
      case "recount": case "lagged": return void page(null);
    }
  }

  // The watch and the first page, again for each filter; a dropped stream is opened again.
  $effect(() => {
    const f = filter;
    if (sheet === "loading") return;
    let s = null, again = null, stopped = false;
    const open = () => {
      s = b.stream("tickets.watch", { filter: f }, (item) => {
        if (item.type === "data") return heard(item.content);
        if (stopped || item.type !== "dropped" && item.type !== "failed") return;
        state = "offline";
        again = setTimeout(() => { open(); page(null); }, 3000);
      });
    };
    untrack(() => {
      state = "pending";
      scrolledFor = null;
      open();
      page(null);
    });
    return () => { stopped = true; clearTimeout(again); s?.stop(); };
  });

  // The clock the open segments run to.
  $effect(() => {
    const id = setInterval(() => { now = clock(); }, 60_000);
    return () => clearInterval(id);
  });

  // The view: which rows are scrolled to, and the axis.
  let scroller = $state(null);
  let top = $state(0);
  let viewH = $state(600);
  let viewW = $state(900);
  let labelW = $state(340);
  const firstRow = $derived(Math.max(0, Math.floor(top / PITCH) - 4));
  const shown = $derived(rows.slice(firstRow, firstRow + Math.ceil(viewH / PITCH) + 8));

  const t0 = $derived(rows.length ? Math.min(...rows.map((r) => r.created_unix ?? now)) : now - 14 * DAY);
  const zoom = $derived(chosen ?? zoomFor((now - t0) / DAY));
  const ppd = $derived(ZOOMS[zoom]);
  const start = $derived(floorTo(t0, zoom));
  const end = $derived(now + (zoom === "days" ? 1 : zoom === "weeks" ? 4 : 12) * DAY);
  const x = (t) => ((t - start) / DAY) * ppd;
  const W = $derived(Math.max(Math.ceil(x(end)), viewW - labelW));
  const ticks = $derived(ticksOf(start, end, zoom));
  const segs = $derived(Object.fromEntries(shown.filter((r) => hist[r.id]).map((r) => [r.id, segments(hist[r.id].list, hist[r.id].began, r.created_unix, r.status, now)])));

  // The rows in view ask their histories, a few at a time; the next page is asked near the end.
  $effect(() => {
    const want = shown.filter((r) => !hist[r.id] && !inflight.has(r.id)).map((r) => r.id);
    const room = ASKING - asking;
    const g = gen;
    untrack(() => { for (const id of want.slice(0, Math.max(0, room))) history(id, g); });
    if (next != null && firstRow + shown.length + 40 > rows.length) untrack(() => page(next));
  });

  // A new filter's chart opens at today; a zoom keeps the moment at the middle where it was.
  let scrolledFor = null;
  $effect(() => {
    if (state !== "live" || !scroller || scrolledFor === filter) return;
    scrolledFor = filter;
    tick().then(() => { if (scroller) scroller.scrollLeft = scroller.scrollWidth; });
  });
  const middle = () => start + ((scroller.scrollLeft + (viewW - labelW) / 2) / ppd) * DAY;
  async function zoomTo(z) {
    const at = scroller ? middle() : now;
    chosen = z;
    await tick();
    if (scroller) scroller.scrollLeft = Math.max(0, x(at) - (viewW - labelW) / 2);
  }
  function today() {
    if (scroller) scroller.scrollLeft = Math.max(0, x(now) - (viewW - labelW) * 0.8);
  }

  // The card: a segment's story, on the pointer or the focus.
  let card = $state(null);
  function show(ev, r, s) {
    const at = ev.currentTarget.getBoundingClientRect();
    card = { r, s, left: Math.max(8, Math.min(at.left, innerWidth - 300)), top: at.bottom + 6 > innerHeight - 160 ? at.top - 6 : at.bottom + 6, above: at.bottom + 6 > innerHeight - 160 };
  }
  const hide = () => { card = null; };
  const said = (s) => s.unknown ? "not known" : s.status;
  const nameOf = (s) => s.unknown ? "not known before the log began" : `${s.status} from ${stamp(s.from)} to ${s.running ? "now" : stamp(s.to)}`;
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && hide()}/>

<section class="gantt" data-surface="gantt-chart" data-state={sheet === "loading" ? "pending" : state} data-zoom-now={zoom}>
  <header class="g-head">
    <span class="g-count"><b data-field="count">{state === "live" ? total : "…"}</b> tickets</span>
    {#if state === "live" && rows.length}<span class="g-span">{stamp(t0).split(",")[0]} – today</span>{/if}
    {#if state === "offline"}<span class="g-off" data-field="offline">offline — reconnecting</span>{/if}
    <button type="button" class="g-btn" data-action="today" onclick={today}>today</button>
    <span class="g-zoom" role="group" aria-label="zoom">
      {#each Object.keys(ZOOMS) as z (z)}
        <button type="button" class="g-btn" data-zoom={z} aria-pressed={zoom === z} onclick={() => zoomTo(z)}>{z}</button>
      {/each}
    </span>
  </header>
  {#if state === "refused"}
    <p class="g-refused" data-field="refused" role="alert">{refused}</p>
  {/if}
  <div class="g-scroll" bind:this={scroller} bind:clientHeight={viewH} bind:clientWidth={viewW} onscroll={(e) => { top = e.currentTarget.scrollTop; hide(); }}>
    <div class="g-axis" style:width={labelW + W + "px"}>
      <div class="g-corner" bind:clientWidth={labelW}><span class="g-wide">ticket · now</span><span class="g-narrow">id</span></div>
      <div class="g-ticks" style:width={W + "px"}>
        {#each ticks as k (k.t)}
          <span class="g-tick" data-weekend={k.weekend ? "" : undefined} style:left={x(k.t) + "px"}>{k.label}{#if k.sub}<small>{k.sub}</small>{/if}</span>
        {/each}
        <span class="g-today-tag" style:left={x(now) + "px"}>today</span>
      </div>
    </div>
    <div class="g-space" style:height={(sheet === "loading" ? 6 : state === "refused" ? 0 : total) * PITCH + "px"} style:width={labelW + W + "px"}>
      {#each ticks as k (k.t)}<span class="g-line" style:left={labelW + x(k.t) + "px"}></span>{/each}
      <span class="g-today" style:left={labelW + x(now) + "px"}></span>
      {#if sheet === "loading" || state === "pending"}
        <div class="g-window" data-loading>
          {#each [0, 1, 2, 3, 4, 5] as i (i)}<div class="g-row g-skel"><span class="g-label"><i></i></span><span class="g-track"><i style:left={40 + i * 30 + "px"}></i></span></div>{/each}
        </div>
      {:else if state !== "refused"}
        <div class="g-window" style:top={firstRow * PITCH + "px"}>
          {#each shown as r (r.id)}
            <div class="g-row" data-row={r.id}>
              <a class="g-label" data-id={r.id} href={ticketHref(r)} title={r.id + " " + r.title}>
                <span class="g-id">{r.id}</span>
                <span class="g-title">{r.title}</span>
                <span class="g-chip" data-status={r.status}>{r.status}</span>
              </a>
              <div class="g-track" style:width={W + "px"}>
                {#each segs[r.id] ?? [] as s, i (i)}
                  {@const w = Math.max(3, x(s.to) - x(s.from))}
                  <button type="button" class="g-seg" data-seg={s.unknown ? "unknown" : "status"} data-status={s.status ?? undefined}
                          data-running={s.running ? "" : undefined} style:left={x(s.from) + "px"} style:width={w + "px"}
                          aria-label={r.id + " " + nameOf(s)}
                          onpointerenter={(e) => show(e, r, s)} onpointerleave={hide} onfocus={(e) => show(e, r, s)} onblur={hide}>{w > 64 ? said(s) : ""}</button>
                {:else}
                  <span class="g-wait" style:left={x(r.created_unix ?? now) + "px"} style:width={Math.max(3, x(now) - x(r.created_unix ?? now)) + "px"}></span>
                {/each}
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
    {#if state === "live" && !rows.length}
      <p class="g-none" data-field="none">No ticket matches <code>{asked}</code>.</p>
    {/if}
  </div>
  {#if card}
    <div class="g-card" data-card role="tooltip" data-above={card.above ? "" : undefined} style:left={card.left + "px"} style:top={card.top + "px"}>
      <div class="g-card-head"><span class="g-id">{card.r.id}</span><span class="g-chip" data-status={card.s.status ?? undefined}>{said(card.s)}</span></div>
      {#if card.s.unknown}
        <p class="g-when">Made {stamp(card.s.from)}, before the log of transitions began ({stamp(card.s.to)}): what it held until then is not known.</p>
      {:else}
        <p class="g-when" data-field="when">{stamp(card.s.from)} → {card.s.running ? "now" : stamp(card.s.to)}</p>
        <p class="g-len" data-field="lasted">{lasted(card.s.to - card.s.from)}{card.s.running ? " so far" : ""}</p>
        {#if card.s.by}<p class="g-who" data-field="by">set by {card.s.by}</p>{:else if card.s.before}<p class="g-who">held since before the log began</p>{/if}
        {#if card.s.message}<p class="g-msg" data-field="message">{card.s.message}</p>{/if}
      {/if}
    </div>
  {/if}
</section>

<style>
  .gantt { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; height: 100%; color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .g-head { flex: none; display: flex; flex-wrap: wrap; gap: 10px; align-items: center; padding: 7px 14px; color: var(--muted); background: var(--panel); border-bottom: var(--border) solid var(--line); }
  .g-count b { color: var(--ink); font-weight: var(--weight-bold); font-variant-numeric: tabular-nums; }
  .g-off { color: var(--warn); font-size: 13px; }
  .g-btn { font: inherit; font-size: 13px; color: var(--muted); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); padding: 2px 10px; cursor: pointer; transition: background-color var(--motion-fast) var(--ease); }
  .g-btn[data-action=today] { margin-left: auto; }
  .g-btn:hover, .g-btn:global([data-sheet~=hover]) { background: var(--hover); color: var(--ink); }
  .g-btn:focus-visible, .g-btn:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .g-zoom { display: inline-flex; }
  .g-zoom .g-btn { border-radius: 0; margin-left: calc(-1 * var(--border)); }
  .g-zoom .g-btn:first-child { border-radius: var(--radius) 0 0 var(--radius); margin-left: 0; }
  .g-zoom .g-btn:last-child { border-radius: 0 var(--radius) var(--radius) 0; }
  .g-btn[aria-pressed=true], .g-btn:global([data-sheet~=checked]) { background: var(--sel); color: var(--accent); }
  .g-refused { flex: none; margin: 0; padding: 8px 14px; color: var(--warn); border-bottom: var(--border) solid var(--line); background: var(--panel); }
  .g-scroll { flex: 1; min-height: 0; overflow: auto; position: relative; }
  .g-axis { position: sticky; top: 0; z-index: 3; display: flex; height: 34px; background: var(--panel); border-bottom: var(--border) solid var(--line); }
  .g-corner { position: sticky; left: 0; z-index: 4; flex: none; width: 340px; display: flex; align-items: center; padding: 0 14px; color: var(--muted); font-size: 13px; background: var(--panel); border-right: var(--border) solid var(--line); }
  .g-narrow { display: none; }
  .g-ticks { position: relative; flex: none; }
  .g-tick { position: absolute; top: 0; bottom: 0; padding: 3px 0 0 4px; font-size: 13px; color: var(--muted); white-space: nowrap; border-left: var(--border) solid var(--line); }
  .g-tick small { display: block; font-size: 13px; }
  .g-tick[data-weekend] { color: var(--disabled); }
  .g-today-tag { position: absolute; bottom: 2px; transform: translateX(-50%); padding: 0 4px; font-size: 13px; color: var(--bg); background: var(--accent); border-radius: var(--radius-sm); }
  .g-space { position: relative; }
  .g-line { position: absolute; top: 0; bottom: 0; border-left: var(--border) dashed var(--line); pointer-events: none; }
  .g-today { position: absolute; top: 0; bottom: 0; z-index: 1; border-left: 2px solid var(--accent); pointer-events: none; }
  .g-window { position: absolute; left: 0; right: 0; top: 0; }
  .g-row { display: flex; height: var(--pitch); border-bottom: var(--border) solid var(--line); }
  .g-label { position: sticky; left: 0; z-index: 2; flex: none; width: 340px; display: grid; grid-template-columns: 76px minmax(0, 1fr) auto; gap: 8px; align-items: center; padding: 0 12px 0 14px; color: var(--ink); text-decoration: none; white-space: nowrap; background: var(--bg); border-right: var(--border) solid var(--line); transition: background-color var(--motion-fast) var(--ease); }
  .g-label:hover, .g-label:global([data-sheet~=hover]) { background: var(--hover); }
  .g-label:focus-visible, .g-label:global([data-sheet~=focus]) { outline: none; box-shadow: inset 0 0 0 2px var(--focus); }
  .g-id { color: var(--accent); font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; }
  .g-title { overflow: hidden; text-overflow: ellipsis; font-family: var(--font-display); }
  .g-track { position: relative; flex: none; }
  .g-chip { display: inline-block; padding: 0 7px; font-size: 13px; line-height: 18px; border-radius: var(--radius-md); background: var(--chip-bg); color: var(--chip-fg); white-space: nowrap; }
  .g-seg { position: absolute; top: 5px; height: 18px; margin: 0; padding: 0 5px; overflow: hidden; font: inherit; font-size: 13px; line-height: 18px; text-align: left; white-space: nowrap; border: 0; border-right: var(--border) solid var(--bg); border-radius: var(--radius-sm); cursor: default; background: var(--chip-bg); color: var(--chip-fg); }
  .g-seg:hover, .g-seg:global([data-sheet~=hover]) { box-shadow: inset 0 0 0 1px currentColor; }
  .g-seg:focus-visible, .g-seg:global([data-sheet~=focus]) { z-index: 1; outline: 2px solid var(--focus); outline-offset: 1px; }
  .g-seg[data-running] { box-shadow: inset -3px 0 0 currentColor; }
  .g-seg[data-seg=unknown] { color: var(--muted); background: repeating-linear-gradient(135deg, var(--chip-line) 0 3px, var(--bg) 3px 6px); }
  .g-wait { position: absolute; top: 11px; height: 6px; border-radius: var(--radius-sm); background: var(--skeleton); }
  [data-status=Draft] { background: var(--st-draft-bg); color: var(--st-draft-fg); }
  [data-status=Pending] { background: var(--st-pending-bg); color: var(--st-pending-fg); }
  [data-status=Ready] { background: var(--st-ready-bg); color: var(--st-ready-fg); }
  [data-status=Coding] { background: var(--st-coding-bg); color: var(--st-coding-fg); }
  [data-status="In Review"] { background: var(--st-in-review-bg); color: var(--st-in-review-fg); }
  [data-status=Complete] { background: var(--st-complete-bg); color: var(--st-complete-fg); }
  [data-status=Blocked] { background: var(--st-blocked-bg); color: var(--st-blocked-fg); }
  [data-status=Superseded] { background: var(--st-superseded-bg); color: var(--st-superseded-fg); }
  [data-status=Canceled] { background: var(--st-canceled-bg); color: var(--st-canceled-fg); }
  [data-status=Epic] { background: var(--st-epic-bg); color: var(--st-epic-fg); }
  [data-status=Doc] { background: var(--st-doc-bg); color: var(--st-doc-fg); }
  .g-skel .g-label i, .g-skel .g-track i { display: block; height: 8px; border-radius: var(--radius-sm); background: var(--skeleton); animation: g-pulse var(--motion-pulse) var(--ease) infinite alternate; }
  .g-skel .g-label i { width: 60%; }
  .g-skel .g-track i { position: absolute; top: 10px; width: 160px; }
  @keyframes g-pulse { to { opacity: .5; } }
  .g-none { position: sticky; left: 0; margin: 0; padding: 14px; color: var(--muted); }
  .g-none code { color: var(--ink); }
  @keyframes card-in { from { opacity: 0; translate: 0 6px; } }
  .g-card { animation: card-in var(--m-small) var(--e-enter); }
  .g-card { position: fixed; z-index: 10; width: 284px; padding: 10px 12px; font-size: 13px; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius-lg); box-shadow: 0 6px 20px var(--shadow); pointer-events: none; }
  .g-card[data-above] { transform: translateY(-100%); }
  .g-card p { margin: 6px 0 0; }
  .g-card-head { display: flex; gap: 8px; align-items: center; }
  .g-when { font-variant-numeric: tabular-nums; }
  .g-len, .g-who { color: var(--muted); }
  .g-msg { padding-left: 8px; font-family: var(--font-display); border-left: 2px solid var(--line); overflow-wrap: anywhere; }
  @media (max-width: 600px) {
    .g-corner, .g-label { width: 92px; padding: 0 8px; }
    .g-label { grid-template-columns: 1fr; }
    .g-title, .g-label .g-chip, .g-wide { display: none; }
    .g-narrow { display: inline; }
    .g-card { left: 8px !important; right: 8px; top: auto !important; bottom: 8px; width: auto; transform: none; }
  }
  @media (prefers-reduced-motion: reduce) {
    .g-btn, .g-label { transition: none; }
    .g-skel .g-label i, .g-skel .g-track i { animation: none; }
  }
</style>

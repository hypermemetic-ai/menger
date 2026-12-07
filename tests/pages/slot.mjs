// NOTES-4: a note's page — the note on the left, its slot on the right
// (note-slot, placed by editor-screen) — on a throwaway whose ui.author
// compiles svelte/1 (`--ui-svelte-compiler`). A real component, graph-nodes,
// is authored into the bundle `notes` over synapse (`ui author`, its params a
// file), and the slot filled with it (`notes fill`): it is drawn beside a
// note being typed in within two seconds, the caret and the scroll where they
// were; an earlier fill picked is drawn on that page alone; the component
// keeps a new fill under the one drawn until it has drawn, and nothing of the
// one before in the slot (NOTES-10); the component
// keeps its lines in the slot's props (`notes.props`), which reach a second
// page's mounted component in place and a reload; a build said shows its
// steps with the component still usable, a failure its refusal under it; at
// 390 px (APP-125) a filled note opens on its slot, the component the whole
// page from its top to the app's bar, the text one press away and the slot one
// press back, the side left kept for the tab, the versions behind the capsule;
// a note with no fill opens on its text with its two tabs, and a fill that
// arrives moves nobody; nothing scrolls sideways; a
// ticket on the surface has no slot. KAYOKEN-16: the component is drawn in a
// sandboxed frame — it finds nothing of the page, connects nowhere, and a
// call its `uses` does not name is refused by the page, outside its reach;
// the frame is the height of its card and follows the window; a component it
// places by a mark pinned to another version is drawn inside it and works.
// NOTES-17: the divider between the note
// and its slot (`[data-field=divider]`, `.page[data-dragging]`) leaves the
// page as it was until moved, is dragged by real pointer moves, the slot's
// component laid out at the new width; the share is kept in the browser
// (`menger.editor.split`) across a reload and on another note, a
// double-click puts back 42 and 58, each side stops at 280 px, and in one
// column there is no divider. Run alone by
// `node tests/pages_browser.mjs --group slot`.
//
// Marks: `[data-field=slot][data-state=empty|filled|building|failed]`,
// `[data-field=fill][data-fill-component][data-fill-version][data-frame]`
// (KAYOKEN-16: the fill's frame — the component is in its iframe, never in the
// page; `.coming` while it is drawn under the one shown, NOTES-10),
// `[data-field=fill-stack]`,
// `[data-field=steps] [data-step=…][data-state=reached|failed|next]`,
// `[data-field=refusal]`, `[data-field=fills] [data-fill=N]`,
// `[data-field=which]`; editor-screen's `.page[data-two][data-tab]`,
// `[data-col=note|slot]`, `[role=tab][data-tab=note|slot]`; the component's
// own `[data-graph][data-self]`, `[data-node=NAME]`, `[data-line=I]`,
// `[data-field=count]`.
import { spawnSync } from "node:child_process";
import { browserSession } from "../../scripts/throwaway-login.mjs";

/** graph-nodes: nodes on a ring; click one then another to connect them, a line to take it away.
 *  Its lines are the slot's props (`notes.props`), so every page and a reload draw them. */
/** KAYOKEN-16: what a slot's component reaches, tried from inside it and said as `data-out`. */
export const PROBE = `<script module>
  export const uses = ["notes.get"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { note = "" } = $props();
  const b = bus();
  let out = $state(null);
  const tried = (f) => { try { return f() == null ? "null" : "reached"; } catch { return "threw"; } };
  async function run() {
    const r = {};
    r.slot = tried(() => document.querySelector(".note-slot"));
    r.parent = tried(() => window.parent.document.body);
    r.storage = tried(() => (localStorage.setItem("probe", "1"), 1));
    r.cookie = tried(() => (document.cookie = "probe=1", 1));
    try { await fetch("/app/"); r.fetch = "reached"; } catch { r.fetch = "refused"; }
    const got = await b.call("notes.get", { id: note });
    r.held = got?.events?.some((e) => e.type === "note") ? "answered" : "refused";
    // A call its uses does not name, asked of the page past the frame's own engine.
    r.forged = await new Promise((done) => {
      const channel = location.hash.slice(1), id = "x" + Math.random().toString(36).slice(2);
      const on = (e) => {
        const d = e.data;
        if (e.source !== window.parent || d?.type !== "plexus:item" || d.id !== id) return;
        removeEventListener("message", on);
        done(d.item.type + ":" + (d.item.message ?? ""));
      };
      addEventListener("message", on);
      window.parent.postMessage({ type: "plexus:stream", channel, id, method: "notes.delete", params: { id: note } }, "*");
      setTimeout(() => done("silent"), 3000);
    });
    out = r;
  }
  run();
</script>

<pre data-probe data-out={out ? JSON.stringify(out) : undefined}>{out ? JSON.stringify(out, null, 1) : "probing"}</pre>
`;

/** KAYOKEN-16: a component that places graph-nodes of version `inner` by a pinned mark, handing it its own props. */
export const WRAP = (inner) => `<script module>
  export const uses = [];
</script>

<script>
  let { note = "", props = "{}" } = $props();
</script>

<div data-wrap>
  <div data-slot="inner" data-component="graph-nodes" data-version="${inner}" data-note={note} data-props={props}></div>
</div>
`;

export const GRAPH = (look) => `<script module>
  export const uses = ["notes.props"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { note = "", props = "{}" } = $props();
  const b = bus();
  const self = Math.random().toString(36).slice(2, 10);
  const p = $derived.by(() => { try { return JSON.parse(props || "{}"); } catch { return {}; } });
  const names = ["tickets", "ui", "media", "notes", "quota", "logs"];
  const lines = $derived(Array.isArray(p.lines) ? p.lines : []);
  const at = (name) => { const i = names.indexOf(name); const a = (i / names.length) * 2 * Math.PI - Math.PI / 2; return [260 + 170 * Math.cos(a), 190 + 140 * Math.sin(a)]; };
  let first = $state(null);
  async function pick(name) {
    if (first == null) { first = name; return; }
    const from = first;
    first = null;
    if (from !== name) await b.call("notes.props", { id: note, patch: { lines: [...lines, [from, name]] } });
  }
  const drop = (i) => b.call("notes.props", { id: note, patch: { lines: lines.filter((_, j) => j !== i) } });
</script>

<div class="graph" data-graph data-self={self} data-look="${look}">
  <svg viewBox="0 0 520 380" role="img" aria-label="the services">
    {#each lines as l, i (i)}
      {@const a = at(l[0])}{@const z = at(l[1])}
      <line data-line={i} x1={a[0]} y1={a[1]} x2={z[0]} y2={z[1]} onclick={() => drop(i)}></line>
    {/each}
    {#each names as n (n)}
      {@const c = at(n)}
      <g data-node={n} data-picked={first === n ? "" : undefined} onclick={() => pick(n)}>
        <circle cx={c[0]} cy={c[1]} r="12"></circle>
        <text x={c[0]} y={c[1] - 22}>{n}</text>
      </g>
    {/each}
  </svg>
  <p class="foot"><span data-field="count">{names.length} nodes · {lines.length} lines</span> <span>click a node, then another, to connect them · click a line to remove it</span></p>
</div>

<style>
  .graph { display: flex; flex-direction: column; width: 100%; height: 100%; color: var(--ink); }
  svg { flex: 1; width: 100%; min-height: 280px; }
  circle { fill: var(--ink); cursor: pointer; }
  g[data-picked] circle { fill: var(--accent); }
  text { fill: var(--muted); font: 13px var(--mono); text-anchor: middle; }
  line { stroke: var(--muted); stroke-width: 2; cursor: pointer; }
  line:hover { stroke: var(--warn); }
  .foot { display: flex; flex-wrap: wrap; gap: 12px; margin: 0; padding: 8px 12px; font: 11px var(--mono); color: var(--muted); border-top: var(--border) solid var(--line); }
</style>
`;

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, marked, sameDocument, sy, server, session, path, fs, summaries } = ctx;

  /** `ui author` into the bundle `notes`, its params a file (`-p`, synapse's global option): the version. */
  function author(name, source) {
    const params = path.join(path.dirname(session), `slot-author-${name}-${Date.now()}.json`);
    fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name, profile: "svelte/1", source }] }));
    const r = spawnSync("synapse", ["--no-hold", "--token-file", session, "-j", "-p", `@${params}`, "-P", String(server.ws), "menger", "ui", "author"],
      { env: { ...process.env, XDG_CACHE_HOME: path.join(server.work, "cache") }, encoding: "utf8" });
    const authored = (r.stdout ?? "").split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return null; } }).find((i) => i?.content?.type === "authored");
    assert(authored, `ui author ${name}: ${r.stdout} ${r.stderr}`);
    return authored.content.version;
  }
  const note = (title, body) => sy("notes", "create", "--title", title, "--body", body).find((e) => e.type === "created").note.id;
  const fill = (id, version, say) => {
    const r = sy("notes", "fill", "--id", id, "--component", "graph-nodes", "--version", version, "--say", say);
    assert(r[0]?.type === "filled", `notes fill: ${JSON.stringify(r)}`);
    return r[0].slot;
  };
  const versionsOf = (page) => page.locator("[data-field=capsule] [data-action=versions]");
  const slotOf = (page) => page.locator("[data-field=slot]");
  const mark = (page) => page.locator("[data-field=fill][data-fill-component=graph-nodes]:not(.coming)");
  /** KAYOKEN-16: the component is in the fill's frame. */
  const inside = (page) => page.frameLocator("[data-field=fill]:not(.coming) iframe");
  const graph = (page) => inside(page).locator("[data-graph]");
  const lines = async (page) => Number(((await inside(page).locator("[data-field=count]").textContent({ timeout: 1000 }).catch(() => "")) ?? "").match(/(\d+) lines/)?.[1] ?? -1);
  const editorUp = async (page) => eventually("the note's editor", async () => (await page.locator("[data-surface=editor-body] .cm-content").count()) === 1, 15_000);

  await test("a_text_only_note_hides_its_slot_at_both_widths", async () => {
    const id = note("Page map", 'A page\n\n```yaml\n"#/foo/bar/baz": Baz\n```');
    const { page, context } = await openPage(`#/note/${id}`);
    try {
      const column = page.locator("[data-col=note]");
      const slot = page.locator("[data-col=slot]");
      await slot.waitFor({ state: "visible" });
      sy("notes", "props", "--id", id, "--patch", JSON.stringify({ "menger.noteLayout": "text" }));
      for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: 900 });
        await slot.waitFor({ state: "hidden" });
        await page.locator("[data-surface=code-paint][data-state=painted] .tok-propertyName").first().waitFor();
        const spansPage = await column.evaluate(el => Math.abs(el.clientWidth - el.parentElement.clientWidth) <= 1);
        assert(spansPage, `the note fills the page at ${width}px`);
        assert(!await page.getByRole("separator", { name: /note and its slot/ }).isVisible(), "divider hidden");
        assert(!await page.getByRole("tablist", { name: /note and its slot/ }).isVisible(), "tabs hidden");
      }
      sy("notes", "props", "--id", id, "--patch", JSON.stringify({ "menger.noteLayout": null }));
      await page.getByRole("tab", { name: "slot" }).click();
      await slot.waitFor({ state: "visible" });
    } finally {
      await context.close();
    }
  });

  const v1 = author("graph-nodes", GRAPH("v1"));
  const v2 = author("graph-nodes", GRAPH("v2"));
  assert(v1 !== v2, "two versions");

  await test("a_note_and_its_slot_side_by_side_filled_while_typing", async () => {
    const id = note("The service map", "Draw every service as a node on a graph.\n\n" + "A line of the note.\n\n".repeat(60));
    const { page, context } = await openPage(`#/note/${id}`);
    await editorUp(page);
    await eventually("the slot is empty", async () => (await slotOf(page).getAttribute("data-state")) === "empty", 10_000);
    // The note on the left, its slot on the right, each scrolling alone.
    const cols = await page.evaluate(() => ["note", "slot"].map((c) => { const e = document.querySelector(`[data-col=${c}]`); const r = e.getBoundingClientRect(); return { x: r.x, w: r.width, scroll: getComputedStyle(e).overflowY }; }));
    assert(cols[0].x < cols[1].x && cols[0].w > 300 && cols[1].w > 500, `the note left, the slot right: ${JSON.stringify(cols)}`);
    assert(cols.every((c) => c.scroll === "auto"), `each scrolls alone: ${JSON.stringify(cols)}`);
    // Closed, the drawer stands left of the page (APP-120: the page begins at the sidebar's edge, which covers it).
    assert((await page.locator("[data-surface=editor-screen] .list").evaluate((e) => e.getBoundingClientRect().right <= e.closest("[data-surface=editor-screen]").getBoundingClientRect().left + 1)), "the list of notes is a drawer, closed");

    // Typing, scrolled down, the caret in the text.
    const noteCol = page.locator("[data-col=note]");
    await page.evaluate(() => { const v = document.querySelector("[data-surface=editor-body] [data-field=body]").editorView; v.focus(); v.dispatch({ selection: { anchor: v.state.doc.line(31).to } }); });
    await page.keyboard.type("typing here ");
    await noteCol.evaluate((e) => (e.scrollTop = 400));
    await sleep(300);
    const before = await page.evaluate(() => ({ scroll: document.querySelector("[data-col=note]").scrollTop, caret: document.querySelector("[data-surface=editor-body] [data-field=body]")?.editorView?.state.selection.main.head, focus: document.activeElement?.closest(".cm-content") != null }));
    const origin = await marked(page);
    const t0 = Date.now();
    fill(id, v1, "nodes on a ring");
    await eventually("the component is drawn beside the note", async () => (await graph(page).count()) === 1, 2_000);
    const took = Date.now() - t0;
    const after = await page.evaluate(() => ({ scroll: document.querySelector("[data-col=note]").scrollTop, caret: document.querySelector("[data-surface=editor-body] [data-field=body]")?.editorView?.state.selection.main.head, focus: document.activeElement?.closest(".cm-content") != null }));
    assert(took <= 2_000, `drawn within two seconds: ${took} ms`);
    assert(typeof before.caret === "number" && before.scroll > 0 && after.scroll === before.scroll && after.caret === before.caret && after.focus && before.focus, `the caret and the scroll stay: ${JSON.stringify({ before, after })}`);
    await page.keyboard.type("and on");
    await eventually("the typing went on where it was", async () => (sy("notes", "get", "--id", id).find((e) => e.type === "note")?.note.body ?? "").includes("typing here and on"), 5_000);
    await sameDocument(page, origin, "the fill");
    assert((await mark(page).getAttribute("data-fill-version")) === v1, "pinned to its version");
    assert(await versionsOf(page).textContent() === "v1" && /v1 of 1/.test(await versionsOf(page).getAttribute("title")), "the capsule identifies the live fill");
    await context.close();
  });

  await test("an_earlier_fill_is_drawn_for_this_page_alone", async () => {
    const id = note("Two versions", "Lines between them.");
    fill(id, v1, "nodes on a ring");
    fill(id, v2, "the lines between them");
    const a = await openPage(`#/note/${id}`);
    const b = await openPage(`#/note/${id}`);
    for (const p of [a.page, b.page]) await eventually("v2 drawn", async () => (await mark(p).getAttribute("data-fill-version").catch(() => null)) === v2, 10_000);
    await versionsOf(a.page).click();
    await a.page.locator("[data-field=fills] [data-fill='1']").click();
    await eventually("v1 drawn on the first page", async () => (await mark(a.page).getAttribute("data-fill-version")) === v1 && (await inside(a.page).locator("[data-graph][data-look=v1]").count()) === 1, 5_000);
    await sleep(500);
    assert((await mark(b.page).getAttribute("data-fill-version")) === v2, "the other page still draws the newest");
    const kept = sy("notes", "slot", "--id", id).find((e) => e.type === "slot").slot;
    assert(kept.fill.n === 2 && kept.fill.version === v2, `notes.slot is unchanged: ${JSON.stringify(kept.fill)}`);
    // › steps back to the newest.
    await a.page.locator("[data-action=later]").click();
    await eventually("› to v2", async () => (await mark(a.page).getAttribute("data-fill-version")) === v2, 5_000);
    await a.context.close();
    await b.context.close();
  });

  // NOTES-10: a component written live is many fills in a row on a page that stays open.
  await test("a_new_fill_takes_the_place_of_the_one_drawn_with_no_gap_and_nothing_left", async () => {
    const id = note("Fills in a row", "One after another.");
    fill(id, v1, "nodes on a ring");
    const { page, context } = await openPage(`#/note/${id}`);
    await eventually("v1 drawn", async () => (await inside(page).locator("[data-graph][data-look=v1]").count()) === 1, 10_000);
    const width = await page.locator("[data-field=fill-stack]").evaluate((e) => e.getBoundingClientRect().width);
    // Every change under the stack, and whether a component was drawn in the mark shown at that moment.
    await page.evaluate(() => {
      const stack = document.querySelector("[data-field=fill-stack]");
      const look = () => window.__seen.push([...stack.querySelectorAll("[data-field=fill]:not(.coming)")].filter((m) => m.dataset.frame === "drawn" && m.querySelector("iframe")).length);
      window.__seen = [];
      new MutationObserver(look).observe(stack, { childList: true, subtree: true, attributes: true, attributeFilter: ["class"] });
    });
    const versions = [v2, v1, v2, v1, v2];
    for (const [i, v] of versions.entries()) {
      fill(id, v, `fill ${i + 2}`);
      await eventually(`fill ${i + 2} drawn`, async () => (await mark(page).getAttribute("data-fill-version").catch(() => null)) === v && (await page.locator("[data-field=fill].coming").count()) === 0, 5_000);
    }
    const held = await page.locator("[data-field=fill-stack]").evaluate((e) => ({
      marks: e.children.length,
      inMark: [...e.querySelectorAll("[data-field=fill]")].map((m) => m.children.length),
      width: Math.round(e.querySelector("[data-field=fill] > *").getBoundingClientRect().width),
    }));
    held.look = await graph(page).getAttribute("data-look");
    assert(held.marks === 1 && held.inMark.length === 1 && held.inMark[0] === 1, `one mark, one component in it: ${JSON.stringify(held)}`);
    assert(held.width >= width - 1 && held.look === "v2", `the newest, at the slot's whole width (${width}): ${JSON.stringify(held)}`);
    const seen = await page.evaluate(() => window.__seen);
    assert(seen.length >= versions.length && seen.every((n) => n === 1), `a component drawn at every moment: ${JSON.stringify(seen)}`);
    assert(await versionsOf(page).textContent() === "v6", "the capsule follows each fill");
    await versionsOf(page).click();
    assert(/v6 of 6/.test(await page.locator("[data-field=which]").textContent()), "the sixth fill, said above it");
    // A fill picked on this page is swapped the same way.
    await page.locator("[data-field=fills] [data-fill='1']").click();
    await eventually("v1 picked and drawn alone", async () => (await mark(page).getAttribute("data-fill-version")) === v1 && (await page.locator("[data-field=fill-stack] > *").count()) === 1 && (await page.locator("[data-field=fill-stack] [data-field=fill] > *").count()) === 1, 5_000);
    await context.close();
  });

  await test("props_patched_on_one_page_reach_the_component_on_another_in_place", async () => {
    const id = note("Props", "Connect them.");
    fill(id, v2, "click two nodes to connect");
    const a = await openPage(`#/note/${id}`);
    const b = await openPage(`#/note/${id}`);
    for (const p of [a.page, b.page]) await eventually("the graph", async () => (await graph(p).count()) === 1, 10_000);
    const self = await graph(b.page).getAttribute("data-self");
    assert((await lines(b.page)) === 0, "no lines yet");
    await inside(a.page).locator("[data-node=tickets]").click();
    await inside(a.page).locator("[data-node=ui]").click();
    await eventually("the line on the second page", async () => (await lines(b.page)) === 1, 5_000);
    assert((await graph(b.page).getAttribute("data-self")) === self && (await graph(b.page).count()) === 1, "the same component, not mounted again");
    await b.page.reload();
    await eventually("a reload starts from the props as they were left", async () => (await lines(b.page)) === 1, 15_000);
    await a.context.close();
    await b.context.close();
  });

  await test("the_slot_shows_the_building_and_a_refusal_under_the_component", async () => {
    const id = note("Building", "And let me drag a node.");
    fill(id, v2, "click two nodes to connect");
    const { page, context } = await openPage(`#/note/${id}`);
    await eventually("the graph", async () => (await graph(page).count()) === 1, 10_000);
    sy("notes", "building", "--id", id, "--component", "graph-nodes", "--step", "written", "--say", "drag a node");
    await versionsOf(page).locator(".dot:not([data-failed])").waitFor();
    assert(!(await page.locator("[data-field=steps]").isVisible()), "the build leaves history closed");
    await versionsOf(page).click();
    await page.locator("[data-field=steps]").waitFor();
    await eventually("the steps, written reached", async () => (await page.locator("[data-field=steps] [data-step=written]").getAttribute("data-state").catch(() => null)) === "reached", 5_000);
    assert((await page.locator("[data-field=steps] [data-step=compiled]").getAttribute("data-state")) === "next", "compiled is still to come");
    // The component that was there still works.
    await inside(page).locator("[data-node=notes]").click();
    await inside(page).locator("[data-node=quota]").click();
    await eventually("still usable while building", async () => (await lines(page)) === 1, 5_000);
    await versionsOf(page).click();
    const why = "graph-nodes.svelte:9:54 · `drag` is not defined";
    sy("notes", "building", "--id", id, "--component", "graph-nodes", "--step", "written", "--failed", "true", "--say", why);
    await versionsOf(page).locator(".dot[data-failed]").waitFor();
    assert(!(await page.locator("[data-field=refusal]").isVisible()), "the capsule reports failure over the fill");
    await versionsOf(page).click();
    await page.locator("[data-field=refusal]").waitFor();
    await eventually("the refusal under the component", async () => ((await page.locator("[data-field=refusal]").textContent().catch(() => "")) ?? "").includes("`drag` is not defined"), 5_000);
    assert((await page.locator("[data-field=steps] [data-step=compiled]").getAttribute("data-state")) === "failed", "the step that failed");
    assert((await graph(page).count()) === 1, "the component stays drawn");
    fill(id, v1, "back to the ring");
    await eventually("a fill ends the build", async () => (await page.locator("[data-field=steps]").count()) === 0 && (await mark(page).getAttribute("data-fill-version")) === v1, 5_000);
    await context.close();
  });

  // NOTES-11: the owner, of a slot filled fifteen times: "I like this history but I don't like that it eats up the whole slot".
  await test("fifteen_fills_keep_the_list_four_rows_tall_and_the_card_its_height", async () => {
    const id = note("Fifteen", "Fill after fill.");
    fill(id, v1, "fill 1");
    const { page, context } = await openPage(`#/note/${id}`);
    await eventually("v1 drawn", async () => (await graph(page).count()) === 1, 10_000);
    const card = page.locator("[data-field=component-card]");
    const rows = page.locator("[data-field=fill-rows]");
    const measure = () => page.evaluate(() => {
      const r = (s) => document.querySelector(s).getBoundingClientRect();
      const list = r("[data-field=fill-rows]"), head = r("[data-field=fills] .list-head"), col = document.querySelector("[data-col=slot]");
      const inList = [...document.querySelectorAll("[data-field=fill-rows] .row")].filter((x) => { const b = x.getBoundingClientRect(); return b.height > 0 && b.top >= list.top - 0.5 && b.bottom <= list.bottom + 0.5; });
      return { card: r("[data-field=component-card]").height, shown: inList.map((x) => x.dataset.fill), head: head.top, colH: col.clientHeight, colScroll: col.scrollHeight, colTop: col.getBoundingClientRect().top, colBottom: col.getBoundingClientRect().bottom, listBottom: list.bottom };
    });
    await versionsOf(page).click();
    const one = await measure();
    assert(one.colScroll <= one.colH + 1, `one fill: the slot is the column's height, nothing past it: ${JSON.stringify(one)}`);
    assert(one.card > 320, `the card takes the free height: ${one.card}`);
    for (let i = 2; i <= 15; i++) fill(id, i % 2 ? v1 : v2, `fill ${i}`);
    await eventually("fifteen fills listed, the fifteenth drawn", async () => (await page.locator("[data-field=fills] [data-fill]").count()) === 15 && /v15 of 15/.test(await page.locator("[data-field=which]").textContent()) && (await page.locator("[data-field=fill].coming").count()) === 0, 10_000);
    await sleep(300);
    const many = await measure();
    assert(Math.abs(many.card - one.card) < 1, `the card as tall as after the first fill: ${one.card} → ${many.card}`);
    assert(many.shown.length === 4 && many.shown.join(",") === "15,14,13,12", `four rows shown, the newest first: ${many.shown}`);
    assert(many.colScroll <= many.colH + 1 && many.listBottom <= many.colBottom, `the slot does not grow past its column: ${JSON.stringify(many)}`);
    // The first fill (the fifteenth row) reached by scrolling the list; its head stays where it is.
    assert(!many.shown.includes("1"), "v1 is out of sight at first");
    await rows.evaluate((e) => (e.scrollTop = e.scrollHeight));
    await sleep(100);
    const scrolled = await measure();
    assert(scrolled.shown.includes("1") && scrolled.shown.length === 4, `scrolled, v1 in sight: ${scrolled.shown}`);
    assert(Math.abs(scrolled.head - many.head) < 1 && Math.abs(scrolled.card - one.card) < 1, `the head and the card where they were: ${JSON.stringify(scrolled)}`);
    await page.locator("[data-field=fills] [data-fill='1']").click();
    await eventually("v1 picked from the scrolled list", async () => (await mark(page).getAttribute("data-fill-version")) === v1 && /v1 of 15/.test(await page.locator("[data-field=which]").textContent()), 5_000);
    await card.waitFor();
    await context.close();
  });

  // KAYOKEN-16 (the owner, 2026-12-01: "I thought components and slots were rendered in frame with permission
  // boundaries!", "close the gap"): what a slot's component reaches, asked from inside it.
  const fillWith = (id, component, version) => {
    const r = sy("notes", "fill", "--id", id, "--component", component, "--version", version);
    assert(r[0]?.type === "filled", `notes fill ${component}: ${JSON.stringify(r)}`);
  };
  await test("a_slots_component_is_framed_and_reaches_nothing_of_the_page", async () => {
    const id = note("Reach", "The words of the note, which the component is not handed.");
    fillWith(id, "reach-probe", author("reach-probe", PROBE));
    const { page, context } = await openPage(`#/note/${id}`);
    const probe = inside(page).locator("[data-probe][data-out]");
    await eventually("the probe has run", async () => (await probe.count()) === 1, 15_000);
    const out = JSON.parse(await probe.getAttribute("data-out"));
    assert(out.slot === "null" && out.parent === "threw" && out.storage === "threw" && out.cookie === "threw", `nothing of the page: ${JSON.stringify(out)}`);
    assert(out.fetch === "refused", `it connects nowhere, the page's own origin included: ${JSON.stringify(out)}`);
    assert(out.held === "answered", `a method its uses names is made for it: ${JSON.stringify(out)}`);
    assert(/^refused:/.test(out.forged) && /notes\.delete/.test(out.forged), `a method its uses does not name is refused by the page: ${JSON.stringify(out)}`);
    assert(sy("notes", "get", "--id", id).some((e) => e.type === "note"), "and nothing was sent: the note is there");
    // From the page's side: an iframe with no same-origin, and nothing of the component in the page's document.
    const frame = await page.locator("[data-field=fill]:not(.coming) iframe").evaluate((f) => ({ sandbox: f.getAttribute("sandbox"), src: f.getAttribute("src").replace(/#.*/, ""), doc: f.contentDocument === null, inPage: document.querySelectorAll("[data-probe]").length }));
    assert(!/allow-same-origin/.test(frame.sandbox) && /allow-scripts/.test(frame.sandbox) && frame.src === "/frame" && frame.doc && frame.inPage === 0, `a sandboxed frame of another origin: ${JSON.stringify(frame)}`);
    await context.close();
  });

  await test("the_frame_is_the_height_of_its_card_and_follows_the_window", async () => {
    const id = note("Tall", "A note beside a component.");
    fill(id, v1, "nodes on a ring");
    const { page, context } = await openPage(`#/note/${id}`);
    await eventually("the graph", async () => (await graph(page).count()) === 1, 10_000);
    assert(await graph(page).evaluate(() => [...document.querySelectorAll("body > script")].every((script) => script.getClientRects().length === 0)), "the frame's startup script occupies no space above the component");
    const sizes = () => page.evaluate(() => { const h = (s) => Math.round(document.querySelector(s).getBoundingClientRect().height); return { frame: h("[data-field=fill]:not(.coming) iframe"), stack: h("[data-field=fill-stack]"), col: h("[data-col=slot]"), inner: document.querySelector("[data-field=fill-stack]").scrollHeight - document.querySelector("[data-field=fill-stack]").clientHeight }; });
    const a = await sizes();
    assert(Math.abs(a.frame - a.stack) <= 1 && a.frame >= 320 && a.inner <= 1, `the frame is its card's height, nothing scrolling in it: ${JSON.stringify(a)}`);
    // A note already using full layout has the same card and can still ask for history.
    const self = await graph(page).getAttribute("data-self");
    sy("notes", "props", "--id", id, "--patch", JSON.stringify({ "menger.slotLayout": "full", lines: [["ui", "notes"]] }));
    await eventually("the layout patch reached the fill", async () => await lines(page) === 1);
    await eventually("the frame is the column", async () => { const x = await sizes(); return Math.abs(x.frame - x.col) <= 1; }, 5_000);
    await versionsOf(page).click();
    await slotOf(page).locator(".head").waitFor();
    await slotOf(page).locator("[data-field=fills]").waitFor();
    await versionsOf(page).click();
    await page.setViewportSize({ width: 1440, height: 620 });
    await eventually("the column's new height", async () => { const x = await sizes(); return Math.abs(x.frame - x.col) <= 1 && x.col < a.col; }, 5_000);
    assert((await graph(page).getAttribute("data-self")) === self, "the same component through both");
    const filled = await graph(page).evaluate((g) => ({ g: Math.round(g.getBoundingClientRect().height), win: window.innerHeight }));
    assert(filled.win > 300, `the frame's own window is the column's height: ${JSON.stringify(filled)}`);
    await context.close();
  });

  await test("a_component_placed_inside_a_framed_component_is_drawn_and_works", async () => {
    const id = note("Nested", "A component that places another.");
    fillWith(id, "graph-wrap", author("graph-wrap", WRAP(v1)));
    const { page, context } = await openPage(`#/note/${id}`);
    const inner = inside(page).locator("[data-wrap] [data-graph][data-look=v1]");
    await eventually("the component it places is drawn in the same frame", async () => (await inner.count()) === 1, 15_000);
    assert((await page.locator("[data-field=fill] iframe").count()) === 1, "one frame");
    // The placed component's own uses (notes.props), which the wrapper's do not name.
    await inside(page).locator("[data-node=tickets]").click();
    await inside(page).locator("[data-node=ui]").click();
    await eventually("its call is made, and the props come back through the wrapper", async () => (await lines(page)) === 1, 5_000);
    await context.close();
  });

  // NOTES-17: the divider between the note and its slot (the owner: "Between the slot note I need to be allowed to resize").
  const SPLIT = "menger.editor.split";
  const divider = (page) => page.locator("[data-field=divider]");
  const boxes = (page) => page.evaluate(() => {
    const r = (s) => { const e = document.querySelector(s); if (!e || !e.offsetParent) return null; const b = e.getBoundingClientRect(); return { x: b.x, y: b.y, w: b.width, h: b.height }; };
    return { page: r(".page[data-two]"), note: r("[data-col=note]"), slot: r("[data-col=slot]"), divider: r("[data-field=divider]"), comp: r("[data-field=fill]:not(.coming) iframe") };
  });
  const near = (a, b, by = 1) => Math.abs(a - b) <= by;
  /** A note with the graph in its slot, open at 1440 × 900, the divider drawn. */
  async function shared(title) {
    const id = note(title, "A note beside a wide component.\n\n" + "A line of the note.\n\n".repeat(30));
    fill(id, v2, "click two nodes to connect");
    const opened = await openPage(`#/note/${id}`);
    await editorUp(opened.page);
    await eventually("the graph and the divider", async () => (await graph(opened.page).count()) === 1 && (await divider(opened.page).count()) === 1, 10_000);
    return { id, ...opened };
  }
  /** Drags the divider by `dx`, by real pointer moves, its last stretch over the slot's component. */
  async function drag(page, dx, { steps = 12, hold = null } = {}) {
    const d = await divider(page).boundingBox();
    const x = d.x + d.width / 2, y = d.y + d.height / 2;
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x + dx, y, { steps });
    if (hold) await hold();
    await page.mouse.up();
  }

  await test("the_page_is_shared_42_and_58_to_the_pixel_until_the_divider_is_moved", async () => {
    const { page, context } = await shared("As before");
    const b = await boxes(page);
    assert(near(b.note.w, b.page.w * 0.42, 0.5) && near(b.slot.w, b.page.w * 0.58, 0.5) && near(b.note.x + b.note.w, b.slot.x, 0.01), `42 and 58: ${JSON.stringify(b)}`);
    // The page as it was before NOTES-17: its stylesheet's columns alone, not positioned, no divider.
    const before = await page.evaluate(() => {
      const p = document.querySelector(".page[data-two]"), d = document.querySelector("[data-field=divider]");
      const kept = [p.getAttribute("style"), d.style.display];
      p.removeAttribute("style"); p.style.position = "static"; d.style.display = "none";
      const r = (s) => { const x = document.querySelector(s).getBoundingClientRect(); return [x.x, x.y, x.width, x.height]; };
      const was = { note: r("[data-col=note]"), slot: r("[data-col=slot]"), comp: r("[data-field=fill]:not(.coming) iframe") };
      p.setAttribute("style", kept[0]); d.style.display = kept[1];
      return was;
    });
    const now = [b.note, b.slot, b.comp].map((x) => [x.x, x.y, x.w, x.h]);
    assert(JSON.stringify(now) === JSON.stringify([before.note, before.slot, before.comp]), `unchanged to the pixel: ${JSON.stringify({ now, before })}`);
    // The divider: 9 px, centred on the note's hairline, the column-resize cursor, a separator to the keyboard.
    assert(b.divider.w === 9 && near(b.divider.x + 4.5, b.note.x + b.note.w - 0.5, 0.01) && b.divider.h === b.page.h, `centred on the boundary: ${JSON.stringify(b)}`);
    const a = await divider(page).evaluate((e) => ({ cursor: getComputedStyle(e).cursor, role: e.getAttribute("role"), o: e.getAttribute("aria-orientation"), now: e.getAttribute("aria-valuenow"), tab: e.tabIndex }));
    assert(a.cursor === "col-resize" && a.role === "separator" && a.o === "vertical" && a.now === "42" && a.tab === 0, `its marks: ${JSON.stringify(a)}`);
    const line = () => divider(page).evaluate((e) => getComputedStyle(e, "::before").backgroundColor);
    const idle = await line();
    await divider(page).hover();
    await eventually("stronger under the pointer", async () => (await line()) !== idle, 2_000);
    if (process.env.PAGES_SHOTS) await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, "default.png") });
    assert((await page.evaluate((k) => localStorage.getItem(k), SPLIT)) === null, "nothing kept while nothing was moved");
    await context.close();
  });

  await test("dragging_the_divider_200_left_gives_the_slot_200_and_its_component_the_width", async () => {
    const { id, page, context } = await shared("Dragged");
    const props = JSON.stringify(sy("notes", "slot", "--id", id).find((e) => e.type === "slot").slot.props ?? null);
    await page.evaluate(() => { window.__resized = 0; addEventListener("resize", () => window.__resized++); });
    const b0 = await boxes(page);
    let mid = null;
    await drag(page, -200, { hold: async () => { mid = await page.evaluate(() => ({ dragging: document.querySelector(".page[data-two]").hasAttribute("data-dragging"), sel: String(getSelection()) })); } });
    const b1 = await boxes(page);
    assert(mid.dragging && mid.sel === "", `dragging, nothing selected: ${JSON.stringify(mid)}`);
    assert(near(b1.note.w, b0.note.w - 200) && near(b1.slot.w, b0.slot.w + 200), `the note 200 narrower, the slot 200 wider: ${JSON.stringify({ b0, b1 })}`);
    assert(near(b1.comp.w, b0.comp.w + 200) && near(b1.divider.x, b0.divider.x - 200), `the component laid out at the new width: ${JSON.stringify({ b0: b0.comp, b1: b1.comp })}`);
    assert((await page.evaluate(() => window.__resized)) > 0, "a resize the component can hear");
    // Back the other way, by more, the pointer ending over the slot's component.
    await drag(page, 400);
    const b2 = await boxes(page);
    assert(near(b2.note.w, b0.note.w + 200) && near(b2.slot.w, b0.slot.w - 200), `200 wider than at first: ${JSON.stringify(b2)}`);
    // The drag ended: the pointer moving on moves nothing; both sides still answer.
    await page.mouse.move(200, 400, { steps: 5 });
    const b3 = await boxes(page);
    assert(b3.note.w === b2.note.w && !(await page.locator(".page[data-dragging]").count()), "no drag left behind");
    const propsNow = JSON.stringify(sy("notes", "slot", "--id", id).find((e) => e.type === "slot").slot.props ?? null);
    assert(propsNow === props, `nothing written to the slot: ${props} → ${propsNow}`);
    await inside(page).locator("[data-node=tickets]").click();
    await inside(page).locator("[data-node=media]").click();
    await eventually("the component still works", async () => (await lines(page)) === 1, 5_000);
    // The keys: a press 16 px, with shift 64, home and end the stops, enter the default.
    await divider(page).focus();
    const w = async () => (await boxes(page)).note.w;
    const k0 = await w();
    await page.keyboard.press("ArrowLeft");
    assert(near(await w(), k0 - 16), "← 16 px");
    await page.keyboard.press("Shift+ArrowRight");
    assert(near(await w(), k0 + 48), "shift → 64 px");
    await page.keyboard.press("Home");
    assert(near(await w(), 280), "home: the note at its stop");
    await page.keyboard.press("End");
    assert(near((await boxes(page)).slot.w, 280), "end: the slot at its stop");
    await page.keyboard.press("Enter");
    assert(near(await w(), b0.note.w), "enter: the default");
    await context.close();
  });

  await test("the_share_is_kept_across_a_reload_and_on_another_note", async () => {
    const { id, page, context } = await shared("Kept");
    const other = note("Another", "Another note.");
    const before = sy("notes", "get", "--id", id).find((e) => e.type === "note").note;
    // APP-120: the page is the window less the sidebar, so a share 200 px narrower than the default would be
    // under the note's 280 px stop at 1200; 100 px narrower keeps it a fraction both widths draw.
    await drag(page, -100);
    const b1 = await boxes(page);
    const kept = await page.evaluate((k) => localStorage.getItem(k), SPLIT);
    assert(near(Number(kept), b1.note.w / b1.page.w, 0.001), `the note's fraction of the page, kept: ${kept}`);
    await page.reload();
    await editorUp(page);
    await eventually("the divider after a reload", async () => (await divider(page).count()) === 1, 10_000);
    const b2 = await boxes(page);
    assert(near(b2.note.w, b1.note.w) && near(b2.slot.w, b1.slot.w), `where it was left, after a reload: ${JSON.stringify({ b1, b2 })}`);
    await page.goto(page.url().replace(/#.*/, `#/note/${other}`));
    await editorUp(page);
    await eventually("another note's divider", async () => (await divider(page).count()) === 1 && (await page.locator(`[data-surface=editor-screen][data-ticket="${other}"]`).count()) === 1, 10_000);
    const b3 = await boxes(page);
    assert(near(b3.note.w, b1.note.w), `the same on another note: ${JSON.stringify(b3)}`);
    // A fraction, so it holds at another width; nothing written to the note.
    await page.setViewportSize({ width: 1200, height: 900 });
    await eventually("the same fraction at 1200", async () => { const b = await boxes(page); return near(b.note.w / b.page.w, Number(kept), 0.002); }, 3_000);
    const after = sy("notes", "get", "--id", id).find((e) => e.type === "note").note;
    assert(after.body === before.body && after.title === before.title, "nothing written to the note");
    // A value that is not a number is not used.
    await page.evaluate((k) => localStorage.setItem(k, "wide"), SPLIT);
    await page.reload();
    await editorUp(page);
    await eventually("the default, the value not a number", async () => { const b = await boxes(page); return b.divider && near(b.note.w, b.page.w * 0.42, 0.5); }, 10_000);
    await context.close();
  });

  await test("a_double_click_puts_back_42_and_58_and_a_reload_keeps_it", async () => {
    const { page, context } = await shared("Reset");
    const b0 = await boxes(page);
    await drag(page, 250);
    assert(near((await boxes(page)).note.w, b0.note.w + 250), "moved");
    await divider(page).dblclick();
    const b1 = await boxes(page);
    assert(near(b1.note.w, b1.page.w * 0.42, 0.5) && near(b1.slot.w, b1.page.w * 0.58, 0.5), `42 and 58 again: ${JSON.stringify(b1)}`);
    assert((await page.evaluate((k) => localStorage.getItem(k), SPLIT)) === null, "nothing kept");
    await page.reload();
    await editorUp(page);
    await eventually("the default after a reload", async () => { const b = await boxes(page); return b.divider && near(b.note.w, b.page.w * 0.42, 0.5); }, 10_000);
    await context.close();
  });

  await test("the_divider_stops_with_either_side_280_wide", async () => {
    const { page, context } = await shared("Stops");
    await drag(page, -2000);
    let b = await boxes(page);
    assert(near(b.note.w, 280), `the note stops at 280: ${b.note.w}`);
    if (process.env.PAGES_SHOTS) {
      await drag(page, 120);
      await page.mouse.move(700, 450);
      await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, "wide-slot.png") });
    }
    await drag(page, 3000);
    b = await boxes(page);
    assert(near(b.slot.w, 280) && near(b.note.x + b.note.w, b.slot.x, 0.01), `the slot stops at 280: ${b.slot.w}`);
    if (process.env.PAGES_SHOTS) {
      await drag(page, -120);
      await page.mouse.move(400, 450);
      await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, "wide-note.png") });
      await drag(page, 3000);
    }
    // A narrower window refits the share kept to the stops.
    await page.setViewportSize({ width: 900, height: 900 });
    await eventually("the slot still 280 at 900", async () => { const x = await boxes(page); return x.slot && near(x.slot.w, 280) && x.note.w >= 280; }, 3_000);
    await context.close();
  });

  await test("in_one_column_there_is_no_divider_and_the_share_is_not_used", async () => {
    const { page, context } = await shared("One column");
    await drag(page, -300);
    const wide = await boxes(page);
    // APP-125: in one column a filled note is its slot, the whole page; the text is the capsule's press away.
    await page.setViewportSize({ width: 700, height: 900 });
    await eventually("one column, no divider, the slot across the page", async () => { const x = await boxes(page); return (await divider(page).count()) === 0 && x.slot && near(x.slot.w, x.page.w) && x.note === null; }, 5_000);
    assert((await page.locator(".page[data-two]").getAttribute("style")) == null || !/grid-template-columns/.test(await page.locator(".page[data-two]").getAttribute("style")), "no columns set inline");
    await page.locator("[data-field=capsule] [data-action=to-note]").click();
    await eventually("the note across the page", async () => { const x = await boxes(page); return x.slot === null && x.note && near(x.note.w, x.page.w) && x.note.x === x.page.x; }, 5_000);
    await page.setViewportSize({ width: 1440, height: 900 });
    await eventually("two columns again, the share kept", async () => { const x = await boxes(page); return x.divider && x.note && near(x.note.w, wide.note.w); }, 5_000);
    await context.close();
  });

  // APP-125: the owner, of a note's slot at 390 px: "the size of the slot here show be the full screen by default
  // on mobile. the slot should be considered a micro application living inside the note".
  const SIDES = "menger.note.sides";
  const capsule = (page) => page.locator("[data-field=slot] [data-field=capsule]");
  const toSlot = (page) => page.locator("[data-surface=editor-screen] [data-action=to-slot]");
  const tabs = (page) => page.getByRole("tablist", { name: /note and its slot/ });
  const seen = async (l) => (await l.count()) > 0 && (await l.first().isVisible());
  /** PAGES_SHOTS: the phone as it stands, once what a press brought in has settled. */
  const shot = async (page, name) => { if (process.env.PAGES_SHOTS) { await sleep(700); await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `${name}.png`) }); } };
  /** A phone: the app opened at `width` by 844, then the note by its address. */
  async function phone(id, { width = 390, height = 844 } = {}) {
    const opened = await openPage("#/board");
    await opened.page.setViewportSize({ width, height });
    await opened.page.evaluate((h) => (location.hash = h), `#/note/${id}`);
    await opened.page.locator(`[data-surface=editor-screen][data-ticket="${id}"]`).waitFor({ timeout: 15_000 });
    return opened;
  }
  /** Where the page, the app's bar, the slot's column and the component's frame are, in the window. */
  const whole = (page) => page.evaluate(() => {
    const box = (e) => { if (!e || !e.getClientRects().length) return null; const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, b: r.bottom }; };
    return { view: { w: innerWidth, h: innerHeight }, page: box(document.querySelector("[data-surface=editor-screen] .page")), screen: box(document.querySelector(".page-editor")),
      bar: box(document.querySelector("[data-surface=app-top]")), slot: box(document.querySelector("[data-col=slot]")), note: box(document.querySelector("[data-col=note]")),
      frame: box(document.querySelector("[data-field=fill]:not(.coming) iframe")), capsule: box(document.querySelector("[data-field=capsule] button:last-child")),
      head: box(document.querySelector("[data-field=slot] .head")), list: box(document.querySelector("[data-field=fills]")),
      sideways: document.documentElement.scrollWidth > document.documentElement.clientWidth || document.body.scrollWidth > document.documentElement.clientWidth };
  });
  /** The slot's column is the page, and the component's frame the column: nothing over it, beside it or under it. */
  const isPage = (x) => x.slot && x.frame && x.page && x.note === null && x.head === null && x.list === null
    && near(x.slot.x, x.page.x, 0.5) && near(x.slot.w, x.page.w, 0.5) && near(x.slot.y, x.screen.y, 0.5) && near(x.slot.b, x.screen.b, 0.5)
    && near(x.frame.x, x.slot.x, 0.5) && near(x.frame.w, x.slot.w, 0.5) && near(x.frame.y, x.slot.y, 0.5) && near(x.frame.b, x.slot.b, 0.5);
  /** On a phone the page is the window's width, from its top to the app's bar. */
  // APP-126: the bar floats, 6 px of the page's ground over and under it: the page ends where that room begins.
  const isWhole = (x) => isPage(x) && x.bar && near(x.slot.x, 0, 0.5) && near(x.slot.w, x.view.w, 0.5) && near(x.slot.b, x.bar.y - 6, 1);

  const isDesk = (x) => x.note && x.slot && x.frame && x.capsule && !x.head && !x.list
    && x.note.x < x.slot.x && near(x.note.y, x.slot.y, 0.5)
    && ["x", "y", "w", "b"].every(edge => near(x.frame[edge], x.slot[edge], 0.5));

  // APP-133: headless Chromium normally hides native bars. Keep the desktop browser's classic
  // bars even at phone width, and measure inside the sandbox as well as on the editor page.
  let scrollVersion;
  async function withScrollSlot(size, width, check) {
    const component = "scroll-page";
    scrollVersion ??= author(component, `<script module>export const uses = [];</script>
      <script>let {props} = $props();</script>
      <article><div class:fits={JSON.parse(props).size === "fits"} data-scroll-page>Slot content</div></article>
      <style>
        div { height: 1200px; }
        .fits { height: 100vh; }
      </style>`);
    // The frame fills (plexus-ui's fill: its root, here the article, is the frame's height, shrunk to it):
    // what is taller than the screen is the content inside the root, as a tall component's is.
    const id = note("Scrollbar", "A note with a " + size + " component.");
    sy("notes", "props", "--id", id, "--patch", JSON.stringify({ size }));
    fillWith(id, component, scrollVersion);
    const browser = await ctx.browser.browserType().launch({ ignoreDefaultArgs: ["--hide-scrollbars"] });
    try {
      const context = await browser.newContext({ viewport: { width, height: 844 } });
      await context.addCookies((await browserSession(server.origin, "owner")).cookies);
      const page = await context.newPage();
      const gutter = await page.evaluate(() => {
        const box = document.createElement("div");
        box.style.cssText = "position:fixed;width:100px;height:100px;overflow:scroll;visibility:hidden";
        document.body.append(box);
        const width = box.offsetWidth - box.clientWidth;
        box.remove();
        return width;
      });
      assert(gutter > 0, "the desktop browser must draw classic scrollbars");
      await page.goto(server.origin + "/app/#/note/" + id);
      const content = inside(page).locator("[data-scroll-page]");
      await content.waitFor();
      await check(page, content, gutter, id);
    } finally {
      await browser.close();
    }
  }

  // Body and root may report the same overflowing content. Count only boxes that actually move.
  function scrollOwners(element) {
    const owners = [];
    for (let e = element; e; e = e.parentElement) {
      const top = e.scrollTop;
      e.scrollTop = top ? 0 : 1;
      if (e.scrollTop !== top) owners.push(e.localName);
      e.scrollTop = top;
    }
    return owners;
  }
  const frameBox = (page) => page.locator("[data-field=fill]:not(.coming) iframe");
  const edges = (content) => content.evaluate(e => ({
    right: e.getBoundingClientRect().right, gutter: innerWidth - document.documentElement.clientWidth,
  }));

  await test("at_390_a_fitting_slot_has_no_scrollbar_or_scroll_owner", () => withScrollSlot("fits", 390, async (page, content, gutter, id) => {
    assert(isWhole(await whole(page)), "the frame fills the phone");
    const owners = [...await content.evaluate(scrollOwners), ...await frameBox(page).evaluate(scrollOwners)];
    assert(owners.length === 0, "a fitting slot has no scroll owner: " + owners);
    const x = await edges(content);
    assert(x.right === 390 && x.gutter === 0, "a fitting component fills the screen: " + JSON.stringify(x));
    // The same fill grows and fits again in place. Its right edge stays put through both changes.
    for (const size of ["taller", "fits"]) {
      sy("notes", "props", "--id", id, "--patch", JSON.stringify({ size }));
      await eventually("the fill is " + size, () => content.evaluate((e, fits) => (e.clientHeight === innerHeight) === fits, size === "fits"));
      const resized = await edges(content);
      assert(resized.right === x.right && resized.gutter === 0, "the right edge after changing size: " + JSON.stringify(resized));
    }
    assert(!(await content.evaluate(scrollOwners)).length, "the frame stops scrolling when the fill fits again");
  }));

  await test("at_390_a_tall_slot_scrolls_once_and_uses_the_full_width", () => withScrollSlot("taller", 390, async (page, content) => {
    assert(isWhole(await whole(page)), "the frame fills the phone");
    const outer = await frameBox(page).evaluate(scrollOwners);
    const inner = await content.evaluate(scrollOwners);
    assert(!outer.length && inner.join() === "html", "only the frame document scrolls: " + JSON.stringify({ outer, inner }));
    await page.mouse.move(160, 200);
    await page.mouse.wheel(0, 1600);
    await eventually("the wheel reaches the bottom of the component", () => content.evaluate(e => scrollY > 0 && e.getBoundingClientRect().bottom <= innerHeight + 1));
    const x = await edges(content);
    assert(x.right === 390 && x.gutter === 0, "a tall component fills the screen: " + JSON.stringify(x));
  }));

  await test("at_1440_the_same_slot_keeps_its_desktop_scrollbar", () => withScrollSlot("taller", 1440, async (page, content, gutter) => {
    // A desktop slot can itself be narrower than 760. The editor's width decides.
    for (const width of [1440, 761, 760, 1440]) {
      await page.setViewportSize({ width, height: 844 });
      await eventually(`the slot at ${width} with its expected gutter`, async () => {
        const x = await whole(page);
        const inner = await edges(content);
        if (width === 760) return isPage(x) && inner.gutter === 0;
        return isDesk(x)
          && inner.gutter === gutter && near(inner.right + gutter, x.frame.w, 1);
      }, 5000);
    }
  }));

  await test("at_390_a_filled_note_opens_on_its_slot_the_whole_page_and_its_text_is_one_press_away", async () => {
    const id = note("Narrow", "One sentence.");
    fill(id, v2, "click two nodes to connect");
    const { page, context } = await phone(id);
    await eventually("the component, drawn", async () => (await graph(page).count()) === 1 && (await graph(page).isVisible()), 15_000);
    let x = await whole(page);
    assert(isWhole(x), `the component from the page's top to the app's bar, the full width, nothing over it: ${JSON.stringify(x)}`);
    assert(near(x.screen.y, 0, 0.5) && near(x.bar.b, x.view.h - 6, 1), `the page starts at the top of the window and the bar, 6 px off its foot, ends it: ${JSON.stringify(x)}`);
    assert(!(await seen(tabs(page))) && !(await seen(toSlot(page))), "no tab row and no row over it");
    assert(x.capsule && x.capsule.y >= x.slot.y && x.capsule.b <= x.slot.y + 48 && x.capsule.x + x.capsule.w <= x.view.w && x.capsule.x > x.view.w - 130, `the capsule in its top right corner: ${JSON.stringify(x.capsule)}`);
    assert(!x.sideways, "nothing scrolls sideways");
    assert((await capsule(page).locator("[data-action=versions]").textContent()).trim() === "v1", "the capsule says the version drawn");
    await shot(page, "phone-slot");
    // The component is used where it is.
    const self = await graph(page).getAttribute("data-self");
    await inside(page).locator("[data-node=notes]").click();
    await inside(page).locator("[data-node=quota]").click();
    await eventually("a line drawn", async () => (await lines(page)) === 1, 5_000);
    // One press to the text.
    await capsule(page).locator("[data-action=to-note]").click();
    await eventually("the note's text", async () => { const y = await whole(page); return y.note && y.slot === null && near(y.note.w, y.view.w, 0.5); }, 5_000);
    await editorUp(page);
    assert(await seen(toSlot(page)) && !(await seen(tabs(page))), "over the text, the row back and no tabs");
    assert(/^v1 of 1 · \d\d:\d\d · /.test((await toSlot(page).locator("[data-field=which]").textContent()).trim()) && (await toSlot(page).locator("[data-field=component]").textContent()).trim() === "graph-nodes", "the row names the component, its version, when and by whom");
    const row = await toSlot(page).boundingBox();
    assert(row.height >= 44 && near(row.width, 390, 0.5), `the row is the page's width and 44 px to press: ${JSON.stringify(row)}`);
    // The text is written in.
    await page.evaluate(() => { const v = document.querySelector("[data-surface=editor-body] [data-field=body]").editorView; v.focus(); v.dispatch({ selection: { anchor: v.state.doc.length } }); });
    await page.keyboard.type(" And more.");
    await eventually("the typing is kept", async () => (sy("notes", "get", "--id", id).find((e) => e.type === "note")?.note.body ?? "").includes("One sentence. And more."), 5_000);
    assert(!(await whole(page)).sideways, "nothing scrolls sideways over the text");
    await shot(page, "phone-text");
    // One press back: the same component, as it was left.
    await toSlot(page).click();
    await eventually("the slot again, whole", async () => isWhole(await whole(page)), 5_000);
    assert((await graph(page).getAttribute("data-self")) === self && (await lines(page)) === 1, "the component was not drawn again");
    await shot(page, "phone-slot-again");
    await context.close();
  });

  await test("at_390_the_side_a_reader_left_is_kept_for_the_tab_and_a_new_tab_opens_on_the_slot", async () => {
    const id = note("Kept side", "One sentence.");
    fill(id, v2, "click two nodes to connect");
    const other = note("Another filled", "Two sentences.");
    fill(other, v1, "nodes on a ring");
    const { page, context } = await phone(id);
    await eventually("opened on the slot", async () => isWhole(await whole(page)), 15_000);
    await capsule(page).locator("[data-action=to-note]").click();
    await eventually("the text", async () => seen(toSlot(page)), 5_000);
    assert(JSON.parse(await page.evaluate((k) => sessionStorage.getItem(k), SIDES))[id] === "note", "kept in the tab's session storage");
    // A reload, and coming back from another note: the text again.
    await page.reload();
    await editorUp(page);
    await eventually("the text after a reload", async () => (await seen(toSlot(page))) && (await whole(page)).slot === null, 10_000);
    await page.evaluate((h) => (location.hash = h), `#/note/${other}`);
    await eventually("another filled note opens on its slot", async () => (await page.locator(`[data-surface=editor-screen][data-ticket="${other}"]`).count()) === 1 && isWhole(await whole(page)), 15_000);
    await page.evaluate((h) => (location.hash = h), `#/note/${id}`);
    await eventually("the first note, on its text still", async () => (await page.locator(`[data-surface=editor-screen][data-ticket="${id}"]`).count()) === 1 && (await seen(toSlot(page))) && (await whole(page)).slot === null, 15_000);
    // Back on the slot, nothing is kept.
    await toSlot(page).click();
    await eventually("the slot", async () => isWhole(await whole(page)), 5_000);
    assert(JSON.parse(await page.evaluate((k) => sessionStorage.getItem(k), SIDES))[id] === undefined, "the slot is the default: nothing kept for it");
    await capsule(page).locator("[data-action=to-note]").click();
    await eventually("the text", async () => seen(toSlot(page)), 5_000);
    await context.close();
    // A new tab opens it on its slot.
    const again = await phone(id);
    await eventually("a new tab opens on the slot", async () => isWhole(await whole(again.page)), 15_000);
    await again.context.close();
  });

  await test("at_390_the_capsule_brings_the_versions_and_says_a_build", async () => {
    const id = note("Versions", "One sentence.");
    fill(id, v1, "nodes on a ring");
    fill(id, v2, "click two nodes to connect");
    const { page, context } = await phone(id);
    await eventually("opened on the slot", async () => isWhole(await whole(page)), 15_000);
    const versions = capsule(page).locator("[data-action=versions]");
    assert((await versions.textContent()).trim() === "v2" && (await versions.getAttribute("aria-pressed")) === "false" && (await versions.locator(".dot").count()) === 0, "v2, and no build");
    const at0 = await versions.boundingBox();
    await versions.click();
    await eventually("the head and the list", async () => { const x = await whole(page); return x.head && x.list && x.frame; }, 5_000);
    let x = await whole(page);
    const at1 = await versions.boundingBox();
    assert(near(at0.x, at1.x, 0.5) && near(at0.y, at1.y, 0.5), `the capsule stays where it was: ${JSON.stringify({ at0, at1 })}`);
    assert(x.head.y >= x.capsule.b && !x.sideways, `the head starts under the capsule: ${JSON.stringify(x)}`);
    assert(/v2 of 2/.test(await page.locator("[data-field=slot] .head [data-field=which]").textContent()), "which fill, said in the head");
    await shot(page, "phone-versions");
    // An earlier one, picked: the capsule says it.
    await page.locator("[data-field=fills] [data-fill='1']").click();
    await eventually("v1 drawn on this page", async () => (await mark(page).getAttribute("data-fill-version")) === v1, 5_000);
    assert((await versions.textContent()).trim() === "v1 of 2", "the capsule says the one drawn");
    await page.locator("[data-field=fills] [data-fill='2']").click();
    await eventually("v2 again", async () => (await mark(page).getAttribute("data-fill-version")) === v2, 5_000);
    await versions.click();
    await eventually("the component alone again", async () => isWhole(await whole(page)), 5_000);
    // A build is a dot on the capsule, red when it did not compile; the refusal is with the versions.
    sy("notes", "building", "--id", id, "--component", "graph-nodes", "--step", "written", "--say", "drag a node");
    await eventually("a dot while it builds", async () => (await versions.locator(".dot:not([data-failed])").count()) === 1, 5_000);
    assert(isWhole(await whole(page)), "the component is still the whole page");
    sy("notes", "building", "--id", id, "--component", "graph-nodes", "--step", "written", "--failed", "true", "--say", "graph-nodes.svelte:9:54 · `drag` is not defined");
    await eventually("the dot, failed", async () => (await versions.locator(".dot[data-failed]").count()) === 1, 5_000);
    assert(isWhole(await whole(page)) && !(await seen(page.locator("[data-field=refusal]"))), "no refusal over the component");
    await versions.click();
    await eventually("the refusal, with the versions", async () => ((await page.locator("[data-field=refusal]").textContent().catch(() => "")) ?? "").includes("`drag` is not defined") && (await seen(page.locator("[data-field=refusal]"))), 5_000);
    await context.close();
  });

  // APP-142: compare the same multi-fill slot at phone and desk sizes.
  for (const width of [390, 1440]) {
    const mobile = width === 390;
    const name = mobile ? "at_390_reloading_after_viewing_history_opens_the_component_alone"
                        : "at_1440_the_component_fills_its_column_and_the_version_toggles_history";
    await test(name, async () => {
      const id = note("Service map", "Pick two services to connect them. The current map shows how the notes, tickets and UI services relate.");
      for (const [i, say] of ["Place the services", "Connect the notes", "Label the nodes", "Show the current connections"].entries())
        fill(id, i % 2 ? v2 : v1, say);
      sy("notes", "props", "--id", id, "--patch", JSON.stringify({ lines: [["notes", "ui"], ["ui", "tickets"], ["tickets", "notes"]] }));
      const { page, context } = mobile ? await phone(id) : await openPage(`#/note/${id}`);
      try {
        const versions = versionsOf(page);
        const closed = mobile ? isWhole : isDesk;
        await graph(page).waitFor();
        await eventually("the frame meets all four edges", async () => closed(await whole(page)));
        assert(await versions.textContent() === "v4" && await versions.getAttribute("aria-pressed") === "false", "the capsule opens on v4, closed");
        assert(await page.locator("[data-action=to-note]").isVisible() === mobile, "note is available where the text is on the other side");
        const cap = await versions.boundingBox(), col = await slotOf(page).boundingBox();
        const last = (await whole(page)).capsule;
        assert(near(last.x + last.w, col.x + col.width - 10) && near(cap.y, col.y + 8), "the capsule sits over the top right corner");
        await shot(page, `slot-${width}-opened`);
        const self = await graph(page).getAttribute("data-self");
        await versions.click();
        await slotOf(page).locator(".head").waitFor();
        await page.locator("[data-field=fills]").waitFor();
        assert(await versions.getAttribute("aria-pressed") === "true" && await page.locator("[data-field=fills] [data-fill]").count() === 4, "all four versions are behind the press");
        await shot(page, `slot-${width}-history`);
        await versions.click();
        await eventually("the second press hides history", async () => closed(await whole(page)));
        assert(await graph(page).getAttribute("data-self") === self, "the same component throughout");
        await versions.click();
        await page.locator("[data-field=fills]").waitFor();
        await page.reload();
        await graph(page).waitFor();
        await eventually("the fresh page opens closed", async () => closed(await whole(page)) && await versions.getAttribute("aria-pressed") === "false");
      } finally { await context.close(); }
    });
  }

  await test("at_390_a_note_with_no_fill_opens_on_its_text_and_a_fill_that_arrives_moves_nobody", async () => {
    const id = note("No fill", "One sentence.");
    const { page, context } = await phone(id);
    await editorUp(page);
    await eventually("two tabs, the note first", async () => (await page.locator("[role=tab][data-tab=note]").isVisible()) && (await page.locator("[role=tab][data-tab=note]").getAttribute("aria-selected")) === "true", 5_000);
    let x = await whole(page);
    assert(x.note && x.slot === null && x.capsule === null && !(await seen(toSlot(page))), `the text, as it was: ${JSON.stringify(x)}`);
    // The empty slot is the other tab, as it was.
    await page.locator("[role=tab][data-tab=slot]").click();
    await eventually("the empty slot", async () => (await slotOf(page).getAttribute("data-state")) === "empty" && (await page.locator("[data-col=slot] [data-empty]").isVisible()), 5_000);
    assert((await capsule(page).count()) === 0, "no capsule over an empty slot");
    await page.locator("[role=tab][data-tab=note]").click();
    await editorUp(page);
    // Typing when the fill arrives: the text stays, the caret in it, and the row to the slot appears.
    await page.evaluate(() => { const v = document.querySelector("[data-surface=editor-body] [data-field=body]").editorView; v.focus(); v.dispatch({ selection: { anchor: v.state.doc.length } }); });
    await page.keyboard.type(" Typing");
    fill(id, v2, "click two nodes to connect");
    await eventually("the row to the slot", async () => seen(toSlot(page)), 5_000);
    x = await whole(page);
    assert(x.note && x.slot === null && !(await seen(tabs(page))), `still on the text, the tabs gone: ${JSON.stringify(x)}`);
    assert(await page.evaluate(() => document.activeElement?.closest(".cm-content") != null), "the caret is still in the text");
    await page.keyboard.type(" on.");
    await eventually("the typing went on", async () => (sy("notes", "get", "--id", id).find((e) => e.type === "note")?.note.body ?? "").includes("One sentence. Typing on."), 5_000);
    await toSlot(page).click();
    await eventually("the slot, whole", async () => (await graph(page).count()) === 1 && isWhole(await whole(page)), 10_000);
    await context.close();
  });

  await test("at_760_the_slot_is_the_page_and_from_761_the_note_and_its_slot_are_side_by_side", async () => {
    const id = note("A desk", "One sentence.");
    fill(id, v2, "click two nodes to connect");
    const { page, context } = await phone(id, { width: 760, height: 900 });
    // At 760 the app's nav is still beside the page (its bar is a phone's, 720 and under): the slot is the page it has.
    await eventually("at 760, the slot is the page", async () => (await graph(page).count()) === 1 && isPage(await whole(page)), 15_000);
    for (const width of [761, 1280]) {
      await page.setViewportSize({ width, height: 900 });
      await eventually(`side by side at ${width}`, async () => { const x = await whole(page); return isDesk(x) && (await divider(page).count()) === 1; }, 5_000);
      assert(!(await seen(tabs(page))) && !(await seen(toSlot(page))), `no tabs and no row at ${width}`);
      assert(await versionsOf(page).textContent() === "v1" && !(await page.locator("[data-action=to-note]").count()), "only the version over the slot");
    }
    await context.close();
    // Opened at 1280: side by side from the start.
    const desk = await openPage(`#/note/${id}`);
    await desk.page.setViewportSize({ width: 1280, height: 900 });
    await editorUp(desk.page);
    await eventually("side by side, opened at 1280", async () => { const x = await whole(desk.page); return isDesk(x); }, 10_000);
    await desk.context.close();
  });

  await test("a_ticket_on_the_surface_has_no_slot", async () => {
    const [t] = summaries("--limit", "1");
    const { page, context } = await openPage(`#/edit/${t.id}`);
    await editorUp(page);
    await sleep(500);
    assert((await slotOf(page).count()) === 0 && (await page.locator(".page[data-two]").count()) === 0, "no slot beside a ticket");
    await context.close();
  });
};

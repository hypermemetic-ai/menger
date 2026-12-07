// NOTES-5: what an agent leaves on a note — a mark (`notes.mark`) on a range
// of its text: the words underlined on every open page (in the accent when
// the mark carries a link, which a click opens), its line of state in the
// mono face under the block that holds it, with who left it, and a dot in
// that block's margin; the underline follows its words as the note is
// typed; every word deleted, it is drawn nowhere. The note's text is never
// written by a mark. Run alone by `node tests/pages_browser.mjs --group note-marks`.
//
// Marks: a drawn block `[data-marked]`; its underline `.nm-u[data-mark=<id>]`
// (`.nm-linked`, `[data-mark-link]`, `role=link`); a line of state
// `[data-mark-state=<id>]`; in the caret's block CodeMirror's own
// `.nm-u[data-mark]`, the line `.nm-dot` and `.nm-states`.
//
// And a component a mark places (`notes.mark { component, version, props }`),
// drawn under the block that holds the range, never in the text: a real
// component, node-legend, authored into the bundle `notes` (as
// tests/pages/slot.mjs authors graph-nodes), drawn on every open page and
// staying under its passage as the text moves; its props patched
// (`notes.mark_props`, by the component itself or an agent) reach every
// page's mounted component in place; typing in the passage above it moves
// no caret and mounts nothing again; its words deleted, it is drawn nowhere.
// Marks: `.nm-placed[data-placed=<mark>]` (`[data-field=component]`,
// `[data-field=placed-by]`), its bound mark `[data-slot=mark-<mark>]
// [data-component][data-version]`, and the component's own `[data-legend]
// [data-self]`, `[data-field=stopped]`, `[data-action=hollow]`.
//
// PAGES_SHOTS=DIR: a marked note at 1440 and 390, light and dark (`note-marked-*`),
// and one with a component under a passage (`note-placed-*`).
import { spawnSync } from "node:child_process";

/** node-legend: running and (when its props say `hollow`) stopped; its button patches its own props. */
const LEGEND = `<script module>
  export const uses = ["notes.mark_props"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { note = "", mark = "", props = "{}" } = $props();
  const b = bus();
  const self = Math.random().toString(36).slice(2, 10);
  const p = $derived.by(() => { try { return JSON.parse(props || "{}"); } catch { return {}; } });
  const hollow = $derived(p.hollow === true);
  const toggle = () => b.call("notes.mark_props", { id: note, mark, patch: { hollow: !hollow } });
</script>

<div class="legend" data-legend data-self={self}>
  <span><i></i>running</span>
  {#if hollow}<span data-field="stopped"><i class="hollow"></i>stopped</span>{/if}
  <button type="button" data-action="hollow" aria-pressed={hollow} onclick={toggle}>show stopped</button>
</div>

<style>
  .legend { display: flex; gap: 20px; align-items: center; padding: 12px 14px; font: 14px var(--sans); color: var(--ink); }
  span { display: inline-flex; gap: 7px; align-items: center; }
  i { display: inline-block; width: 12px; height: 12px; background: var(--ink); border-radius: 50%; }
  i.hollow { background: transparent; border: 1.5px dashed var(--ink); }
  button { margin-left: auto; padding: 3px 9px; font: 12px var(--mono); color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  button[aria-pressed=true] { color: var(--panel); background: var(--ink); border-color: var(--ink); }
</style>
`;

/** plain-answer: a component that asks for a bare placement (NOTES-14) on its root. */
const BARE = `<script module>
  export const uses = [];
</script>

<script>
  let { props = "{}" } = $props();
  const p = $derived.by(() => { try { return JSON.parse(props || "{}"); } catch { return {}; } });
</script>

<p class="answer" data-placement="bare" data-answer>{p.says ?? "An answer."}</p>

<style>
  .answer { margin: 0; padding: 2px 0 2px 12px; font: 14px var(--sans); color: var(--ink); border-left: 2px solid var(--line); }
</style>
`;

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, fs, path, session, ticketAt, server } = ctx;
  const BODY = "[data-surface=editor-body] [data-field=body]";
  const scratch = path.dirname(session);
  const file = (name, text) => { const f = path.join(scratch, `note-marks-${name}`); fs.writeFileSync(f, text); return `@${f}`; };
  const note = (title, body) => sy("notes", "create", "--title", title, "--body", file(title.replace(/\W+/g, "-"), body)).find((e) => e.type === "created").note.id;
  const get = (id) => sy("notes", "get", "--id", id).find((e) => e.type === "note")?.note;
  const marks = (id) => sy("notes", "marks", "--id", id).filter((e) => e.type === "mark").map((e) => e.mark);
  const mark = (id, from, to, ...flags) => {
    const out = sy("notes", "mark", "--id", id, "--from", String(from), "--to", String(to), ...flags);
    const m = out.find((e) => e.type === "marked");
    if (!m) throw new Error(`notes.mark: ${JSON.stringify(out)}`);
    return m.mark;
  };
  const openNote = async (id) => {
    const { context, page } = await openPage(`#/note/${id}`);
    const ed = page.locator(`[data-surface=editor-body][data-kind=note][data-ticket="${id}"]`);
    await eventually("the note is drawn", async () => (await ed.locator(".cm-content[data-field=body-source]").count()) === 1, 10_000);
    return { context, page, ed };
  };
  const caretAt = (page, pos) => page.evaluate(({ s, pos }) => { const v = document.querySelector(s).editorView; v.focus(); v.dispatch({ selection: { anchor: pos } }); }, { s: BODY, pos });
  const blur = (page) => page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODY);
  const underline = (ed, m) => ed.locator(`.nm-u[data-mark="${m}"]`);
  const underlined = async (ed, m) => (await underline(ed, m).allInnerTexts()).join("");

  const SERVICE_MAP = "Draw every service as a node on a graph.\n\nLet me connect two nodes by clicking one, then the other; clicking a line takes it away.\n\nThe names come from the service registry, so a new service shows up without anyone drawing it.\n\nA stopped service stays, drawn hollow.\n";
  const at = (text, words) => [SERVICE_MAP.indexOf(words), SERVICE_MAP.indexOf(words) + words.length];

  await test("a_sentence_became_a_ticket_underlined_on_every_page_and_its_link_opens", async () => {
    const ticket = sy("tickets", "create", "--epic", "KILN", "--kind", "scope", "--title", "the service map draws every service as a node").find((e) => e.type === "created").ticket.id;
    const id = note("The service map", SERVICE_MAP);
    const one = await openNote(id);
    const two = await openNote(id);
    try {
      await sleep(500);
      const before = get(id);
      const [a, z] = at(SERVICE_MAP, "Draw every service as a node on a graph.");
      const sent = Date.now();
      const m = mark(id, a, z, "--link", ticket, "--label", `filed ${ticket}`);
      for (const [k, { ed }] of [one, two].entries()) {
        await eventually(`page ${k + 1}: the words underlined`, async () => (await underlined(ed, m.mark)) === "Draw every service as a node on a graph.", 2_000);
      }
      assert(Date.now() - sent < 2_500, `on every open page within two seconds (${Date.now() - sent} ms)`);
      for (const { ed } of [one, two]) {
        const u = underline(ed, m.mark).first();
        assert((await u.getAttribute("data-mark-link")) === ticket && (await u.getAttribute("role")) === "link", "linked");
        const [colour, accent] = await u.evaluate((e) => [getComputedStyle(e).color, getComputedStyle(document.documentElement).getPropertyValue("--accent")]);
        assert(colour !== "" && accent !== "", `in the accent: ${colour}`);
        const state = ed.locator(`[data-mark-state="${m.mark}"]`);
        assert((await state.innerText()).includes(`filed ${ticket}`) && (await state.innerText()).includes(m.by), `its line of state, with who left it: ${await state.innerText()}`);
        assert((await state.evaluate((e) => getComputedStyle(e).fontFamily)).includes("Mono"), "in the mono face");
        assert((await ed.locator("[data-marked]").count()) === 1, "a dot in the margin of the block that holds it");
        assert((await state.evaluate((e) => e.parentElement.hasAttribute("data-marked"))), "under the block that holds it");
      }
      // Three words linked to an address of the app, and a line of state alone.
      const [ra, rz] = at(SERVICE_MAP, "the service registry");
      const reg = mark(id, ra, rz, "--link", "#/code/plexus-registry");
      const [sa, sz] = at(SERVICE_MAP, "A stopped service stays, drawn hollow.");
      const plain = mark(id, sa, sz, "--label", "built node-legend v1");
      await eventually("three words linked", async () => (await underlined(one.ed, reg.mark)) === "the service registry", 3_000);
      await eventually("an underline with no link", async () => (await underlined(one.ed, plain.mark)) === "A stopped service stays, drawn hollow.", 3_000);
      assert(!(await underline(one.ed, plain.mark).first().getAttribute("class")).includes("nm-linked"), "no link: in the ink");
      await sleep(100);
      const offs = await one.ed.locator("[data-marked]").evaluateAll((els) => els.map((el) => {
        const d = el.querySelector(":scope > .nm-mdot")?.getBoundingClientRect();
        const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, { acceptNode: (n) => (n.data.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP) });
        const r = document.createRange(); const t = walk.nextNode(); r.setStart(t, 0); r.setEnd(t, 1);
        const line = r.getClientRects()[0];
        return d ? Math.abs(d.top + d.height / 2 - (line.top + line.height / 2)) : 99;
      }));
      assert(offs.length === 3 && offs.every((d) => d <= 2), `three dots, each level with its block's first line: off by ${JSON.stringify(offs)} px`);
      // The text is not touched.
      const after = get(id);
      assert(after.body === before.body && after.revision === before.revision, `the body and revision as they were: ${before.revision} → ${after.revision}`);
      if (process.env.PAGES_SHOTS) {
        for (const [w, h] of [[1440, 900], [390, 844]]) for (const theme of ["light", "dark"]) {
          await one.page.setViewportSize({ width: w, height: h });
          await one.page.evaluate((th) => (document.documentElement.dataset.theme = th), theme);
          await sleep(400);
          await one.page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `note-marked-${w}-${theme}.png`) });
        }
        await one.page.setViewportSize({ width: 1440, height: 900 });
        await one.page.evaluate(() => (document.documentElement.dataset.theme = "light"));
        await sleep(300);
      }
      // A click on the underline opens the ticket.
      await underline(one.ed, m.mark).first().click();
      await eventually("the ticket opened", async () => ticketAt(await one.page.evaluate(() => location.hash), ticket), 5_000);
      // An address of the app, by the keyboard.
      await underline(two.ed, reg.mark).first().focus();
      await two.page.keyboard.press("Enter");
      await eventually("the app's address opened", async () => (await two.page.evaluate(() => location.hash)).startsWith("#/code/plexus-registry"), 5_000);
    } finally {
      await one.context.close();
      await two.context.close();
    }
  });

  await test("a_mark_follows_its_words_while_the_note_is_typed", async () => {
    const id = note("The text moves", SERVICE_MAP);
    const { context, page, ed } = await openNote(id);
    try {
      const [a, z] = at(SERVICE_MAP, "Let me connect two nodes");
      const m = mark(id, a, z, "--label", "built graph-nodes v3");
      await eventually("underlined", async () => (await underlined(ed, m.mark)) === "Let me connect two nodes", 3_000);
      // A paragraph written above it, typed.
      await caretAt(page, 0);
      await page.keyboard.type("A paragraph above.\n\n");
      // A word added inside it, typed in its own block: CodeMirror's underline in the caret's block.
      const inside = SERVICE_MAP.indexOf("two nodes") + "A paragraph above.\n\n".length;
      await caretAt(page, inside);
      await page.keyboard.type("more ");
      await eventually("underlined in the caret's block, the new word included", async () => (await underlined(ed, m.mark)) === "Let me connect more two nodes", 5_000);
      assert((await ed.locator(".cm-line.nm-dot").count()) === 1, "the caret's block keeps its dot");
      assert((await ed.locator(".nm-states [data-mark-state]").innerText()).includes("built graph-nodes v3"), "and its line of state");
      // Away from it, drawn: still on the same words.
      await blur(page);
      await eventually("drawn on the same words", async () => (await underlined(ed, m.mark)) === "Let me connect more two nodes" && (await ed.locator(`[data-marked] [data-mark-state="${m.mark}"]`).count()) === 1, 5_000);
      // notes.marks says where they are now.
      await eventually("notes.marks says where they are now", async () => {
        const now = marks(id).find((x) => x.mark === m.mark);
        const body = get(id).body;
        return now && now.words === "Let me connect more two nodes" && body.slice(now.from, now.to) === now.words && now.from === a + 20;
      }, 5_000);
    } finally {
      await context.close();
    }
  });

  // ── NOTES-5's third requirement: a component under a passage ──────────────
  /** `ui author` into the bundle `notes`, its params a file (`-p`, synapse's global option): the version. */
  function author(name, source) {
    const params = path.join(scratch, `note-marks-author-${name}-${Date.now()}.json`);
    fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name, profile: "svelte/1", source }] }));
    const r = spawnSync("synapse", ["--no-hold", "--token-file", session, "-j", "-p", `@${params}`, "-P", String(server.ws), "menger", "ui", "author"],
      { env: { ...process.env, XDG_CACHE_HOME: path.join(server.work, "cache") }, encoding: "utf8" });
    const authored = (r.stdout ?? "").split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return null; } }).find((i) => i?.content?.type === "authored");
    assert(authored, `ui author ${name}: ${r.stdout} ${r.stderr}`);
    return authored.content.version;
  }
  const legendV = author("node-legend", LEGEND);
  const LAST = "A stopped service stays, drawn hollow.";
  const place = (id, ...flags) => { const [a, z] = at(SERVICE_MAP, LAST); return mark(id, a, z, "--component", "node-legend", "--version", legendV, ...flags); };
  const card = (page, m) => page.locator(`.nm-placed[data-placed="${m}"]`);
  const legend = (page, m) => page.locator(`.nm-placed[data-placed="${m}"] [data-legend]`);
  /** Where the card stands against its passage's words: the gap from the words' bottom to the card's top, and whether it is outside every block of text. */
  const under = (page, m) => page.evaluate((m) => {
    const words = [...document.querySelectorAll(`.nm-u[data-mark="${m}"]`)].map((e) => e.getBoundingClientRect());
    const c = document.querySelector(`.nm-placed[data-placed="${m}"]`);
    if (!words.length || !c) return null;
    const bottom = Math.max(...words.map((r) => r.bottom));
    return { gap: c.getBoundingClientRect().top - bottom, outside: !c.closest("[data-block], .cm-line"), words: words.length };
  }, m);

  await test("a_component_under_a_passage_on_every_page_stays_as_the_text_moves", async () => {
    const id = note("A component under a passage", SERVICE_MAP);
    const one = await openNote(id);
    const two = await openNote(id);
    try {
      await sleep(500);
      const before = get(id);
      const sent = Date.now();
      const m = place(id, "--props", JSON.stringify({ hollow: false }));
      for (const [k, { page }] of [one, two].entries()) await eventually(`page ${k + 1}: the component drawn`, async () => (await legend(page, m.mark).count()) === 1, 3_000);
      assert(Date.now() - sent < 3_500, `on every open page (${Date.now() - sent} ms)`);
      for (const { page } of [one, two]) {
        const fill = card(page, m.mark).locator(`[data-slot="mark-${m.mark}"]`);
        assert((await fill.getAttribute("data-component")) === "node-legend" && (await fill.getAttribute("data-version")) === legendV, "a bound mark pinned to the version");
        assert((await card(page, m.mark).locator("[data-field=component]").innerText()) === "node-legend", "its name in the card's head");
        assert((await card(page, m.mark).locator("[data-field=placed-by]").innerText()).includes(m.by), "and who placed it");
        const u = await under(page, m.mark);
        assert(u && u.outside && u.gap >= 0 && u.gap < 80, `under the passage, never in the text: ${JSON.stringify(u)}`);
      }
      const self = await legend(two.page, m.mark).getAttribute("data-self");
      // The text moves: a paragraph written above, on the first page.
      await caretAt(one.page, 0);
      await one.page.keyboard.type("A paragraph written above.\n\n");
      await blur(one.page);
      await eventually("the second page has the paragraph", async () => (await two.page.evaluate((s) => document.querySelector(s).editorView.state.doc.toString(), BODY)).startsWith("A paragraph written above."), 5_000);
      await sleep(300);
      const u = await under(two.page, m.mark);
      assert(u && u.outside && u.gap >= 0 && u.gap < 80, `still under its passage: ${JSON.stringify(u)}`);
      assert((await legend(two.page, m.mark).getAttribute("data-self")) === self && (await legend(two.page, m.mark).count()) === 1, "the same component, not mounted again");
      const after = get(id);
      assert(after.body === "A paragraph written above.\n\n" + before.body, "only the typing wrote the text");
      if (process.env.PAGES_SHOTS) {
        for (const [w, h] of [[1440, 900], [390, 844]]) for (const theme of ["light", "dark"]) {
          await one.page.setViewportSize({ width: w, height: h });
          await one.page.evaluate((th) => (document.documentElement.dataset.theme = th), theme);
          await sleep(400);
          await one.page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `note-placed-${w}-${theme}.png`) });
        }
        await one.page.setViewportSize({ width: 1440, height: 900 });
        await one.page.evaluate(() => (document.documentElement.dataset.theme = "light"));
      }
    } finally {
      await one.context.close();
      await two.context.close();
    }
  });

  await test("its_props_change_on_every_page_in_place", async () => {
    const id = note("Its props change", SERVICE_MAP);
    const m = place(id);
    const one = await openNote(id);
    const two = await openNote(id);
    try {
      for (const { page } of [one, two]) await eventually("drawn", async () => (await legend(page, m.mark).count()) === 1, 8_000);
      const selves = await Promise.all([one, two].map(({ page }) => legend(page, m.mark).getAttribute("data-self")));
      // The component patches its own props (notes.mark_props, its mark's id handed to it).
      await legend(one.page, m.mark).locator("[data-action=hollow]").click();
      for (const [k, { page }] of [one, two].entries()) await eventually(`page ${k + 1}: shown`, async () => (await legend(page, m.mark).locator("[data-field=stopped]").count()) === 1, 3_000);
      // An agent patches them too.
      sy("notes", "mark_props", "--id", id, "--mark", m.mark, "--patch", JSON.stringify({ hollow: false }));
      for (const [k, { page }] of [one, two].entries()) await eventually(`page ${k + 1}: the agent's patch`, async () => (await legend(page, m.mark).locator("[data-field=stopped]").count()) === 0, 3_000);
      for (const [k, { page }] of [one, two].entries()) {
        assert((await legend(page, m.mark).getAttribute("data-self")) === selves[k] && (await legend(page, m.mark).count()) === 1, `page ${k + 1}: the same instance, not mounted again`);
      }
      const kept = marks(id).find((x) => x.mark === m.mark);
      assert(kept?.props?.hollow === false, `kept: ${JSON.stringify(kept?.props)}`);
    } finally {
      await one.context.close();
      await two.context.close();
    }
  });

  await test("a_component_that_says_bare_is_drawn_without_the_card", async () => {
    // NOTES-14: one component whose root says `data-placement="bare"`, one that does not, under two passages.
    const bareV = author("plain-answer", BARE);
    const id = note("A bare component", SERVICE_MAP);
    const carded = place(id);
    const [a, z] = at(SERVICE_MAP, "Draw every service as a node on a graph.");
    const bare = mark(id, a, z, "--component", "plain-answer", "--version", bareV, "--props", JSON.stringify({ says: "Each service is one node." }));
    const { page, context } = await openNote(id);
    try {
      await eventually("both drawn", async () => (await legend(page, carded.mark).count()) === 1 && (await card(page, bare.mark).locator("[data-answer]").count()) === 1, 8_000);
      const look = (m) => page.evaluate((m) => {
        const c = document.querySelector(`.nm-placed[data-placed="${m}"]`), s = getComputedStyle(c), cap = c.firstElementChild.getBoundingClientRect(), fill = c.lastElementChild.getBoundingClientRect(), r = c.getBoundingClientRect();
        return { border: s.borderTopWidth, back: s.backgroundColor, cap: [Math.round(cap.width), Math.round(cap.height)], head: c.firstElementChild.innerText, above: Math.round(fill.top - r.top) };
      }, m);
      const b = await look(bare.mark);
      assert(b.border === "0px" && /rgba\(0, 0, 0, 0\)|transparent/.test(b.back), `the bare one: no box (${JSON.stringify(b)})`);
      assert(b.cap[0] <= 1 && b.cap[1] <= 1 && b.above <= 1, `its head takes no room (${JSON.stringify(b)})`);
      assert(b.head.includes("plain-answer") && b.head.includes(bare.by), `and is kept for a reader that does not see (${JSON.stringify(b.head)})`);
      assert((await card(page, bare.mark).locator("[data-answer]").innerText()) === "Each service is one node.", "its component drawn, handed its props");
      const u = await under(page, bare.mark);
      assert(u && u.outside && u.gap >= 0 && u.gap < 80, `under its passage: ${JSON.stringify(u)}`);
      const c = await look(carded.mark);
      assert(c.border !== "0px" && c.cap[1] > 10 && c.above > 10, `the other in its card, its head in sight (${JSON.stringify(c)})`);
      if (process.env.PAGES_SHOTS) {
        for (const theme of ["light", "dark"]) {
          await page.evaluate((th) => (document.documentElement.dataset.theme = th), theme);
          await sleep(400);
          await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `note-bare-1440-${theme}.png`) });
        }
        await page.evaluate(() => (document.documentElement.dataset.theme = "light"));
      }
    } finally {
      await context.close();
    }
  });

  await test("components_under_passages_leave_the_editor_s_measure_the_page_s", async () => {
    // NOTES-15: a card's margins fell outside its block, which the editor does not count — 14 px a card, so a
    // click in the caret's block at the note's foot landed at the note's end.
    const id = note("Three components", SERVICE_MAP);
    const placed = ["Draw every service as a node on a graph.", "clicking a line takes it away.", "without anyone drawing it."].map((words) => {
      const [a, z] = at(SERVICE_MAP, words);
      return mark(id, a, z, "--component", "node-legend", "--version", legendV);
    });
    const { page, context } = await openNote(id);
    try {
      await eventually("three drawn", async () => (await page.locator(".nm-placed [data-legend]").count()) === 3, 8_000);
      const from = SERVICE_MAP.indexOf(LAST), to = from + LAST.length;
      await caretAt(page, to);
      await sleep(400);
      const seen = await page.evaluate((s) => {
        const v = document.querySelector(s).editorView;
        const lines = [...v.contentDOM.querySelectorAll(".cm-line")].filter((l) => l.textContent.includes("A stopped service stays"));
        const r = lines[0]?.getBoundingClientRect();
        return { off: Math.round(v.contentDOM.getBoundingClientRect().height - v.contentHeight), line: r ? { x: r.left + 120, y: r.top + r.height / 2 } : null };
      }, BODY);
      assert(seen.line, "the caret's block drawn as its line");
      await page.mouse.click(seen.line.x, seen.line.y);
      await sleep(200);
      const head = await page.evaluate((s) => document.querySelector(s).editorView.state.selection.main.head, BODY);
      assert(head > from && head < to, `a click in the last line lands inside it (at ${head}; the line is ${from}–${to}; the editor ${seen.off} px out)`);
      assert(Math.abs(seen.off) <= 1, `the editor's height is the page's (${seen.off} px apart with ${placed.length} placed)`);
    } finally {
      await context.close();
    }
  });

  await test("a_card_under_a_list_s_item_starts_where_its_words_do", async () => {
    // NOTES-15: under an item the card began at the column's edge, left of the item's words; and the editor's
    // `pre-wrap` reached into it, so a line break in a component's markup was drawn as a line.
    const LISTED = "Three questions.\n\n- How long is a firing?\n- Which cone?\n- Who loads the shelves?\n";
    const id = note("A card under an item", LISTED);
    const a = LISTED.indexOf("Which cone?");
    const m = mark(id, a, a + "Which cone?".length, "--component", "node-legend", "--version", legendV);
    const { page, context } = await openNote(id);
    try {
      await eventually("drawn", async () => (await legend(page, m.mark).count()) === 1, 8_000);
      const seen = await page.evaluate((m) => {
        const u = document.querySelector(`.nm-u[data-mark="${m}"]`).getBoundingClientRect();
        const c = document.querySelector(`.nm-placed[data-placed="${m}"]`), r = c.getBoundingClientRect();
        const next = [...document.querySelectorAll("[data-surface=editor-body] li")].find((li) => li.textContent.includes("Who loads"))?.getBoundingClientRect();
        return { words: Math.round(u.left), card: Math.round(r.left), white: getComputedStyle(c.lastElementChild).whiteSpace, top: r.top, bottom: r.bottom, under: u.bottom, next: next?.top ?? null };
      }, m.mark);
      assert(Math.abs(seen.card - seen.words) <= 2, `the card starts where the item's words do (${JSON.stringify(seen)})`);
      assert(seen.top >= seen.under - 1 && seen.next !== null && seen.bottom <= seen.next + 1, `between its item and the next (${JSON.stringify(seen)})`);
      assert(seen.white === "normal", `the editor's white-space stops at the card (${seen.white})`);
    } finally {
      await context.close();
    }
  });

  await test("a_list_right_under_a_line_of_text_takes_each_card_under_its_own_item", async () => {
    // EDITOR-34: a list begun right under a line of text (no blank line) was one block with that line, so
    // every component placed in it was drawn after the whole list.
    const TIGHT = "Three questions:\n- How long is a firing?\n- Which cone?\n- Who loads the shelves?\n";
    const id = note("A list under a line", TIGHT);
    const [one, two] = ["How long is a firing?", "Which cone?"].map((words) => mark(id, TIGHT.indexOf(words), TIGHT.indexOf(words) + words.length, "--component", "node-legend", "--version", legendV));
    const { page, context } = await openNote(id);
    try {
      await eventually("both drawn", async () => (await page.locator(".nm-placed [data-legend]").count()) === 2, 8_000);
      const seen = await page.evaluate(([one, two]) => {
        const rect = (s) => document.querySelector(s)?.getBoundingClientRect();
        const third = [...document.querySelectorAll("[data-surface=editor-body] li")].find((li) => li.textContent.includes("Who loads"))?.getBoundingClientRect();
        return { blocks: document.querySelectorAll("[data-surface=editor-body] .cm-content > .blk").length,
                 card1: rect(`.nm-placed[data-placed="${one}"]`).bottom, words2: rect(`.nm-u[data-mark="${two}"]`).top,
                 card2: rect(`.nm-placed[data-placed="${two}"]`).bottom, third: third?.top ?? null };
      }, [one.mark, two.mark]);
      assert(seen.blocks === 4, `the line and each item a block of its own (${seen.blocks})`);
      assert(seen.card1 <= seen.words2 + 1, `the first item's card above the second item (${JSON.stringify(seen)})`);
      assert(seen.third !== null && seen.card2 <= seen.third + 1, `the second's above the third (${JSON.stringify(seen)})`);
    } finally {
      await context.close();
    }
  });

  await test("writing_goes_on_in_the_passage_above_a_component", async () => {
    const id = note("Writing goes on", SERVICE_MAP);
    const m = place(id);
    const { context, page } = await openNote(id);
    try {
      await eventually("drawn", async () => (await legend(page, m.mark).count()) === 1, 8_000);
      const self = await legend(page, m.mark).getAttribute("data-self");
      // The caret in the passage the component is under, then typing.
      const at0 = SERVICE_MAP.indexOf("drawn hollow.");
      await caretAt(page, at0);
      const typed = "always ";
      for (let k = 0; k < typed.length; k++) {
        await page.keyboard.type(typed[k]);
        const head = await page.evaluate((s) => document.querySelector(s).editorView.state.selection.main.head, BODY);
        assert(head === at0 + k + 1, `the caret did not jump: at ${head}, want ${at0 + k + 1}`);
      }
      await eventually("written", async () => get(id).body.includes("stays, always drawn hollow."), 5_000);
      await sleep(400);
      assert((await legend(page, m.mark).getAttribute("data-self")) === self && (await legend(page, m.mark).count()) === 1, "not mounted again");
      assert(await page.evaluate((s) => document.activeElement?.closest(".cm-content") != null, BODY), "the focus stays in the text");
      // Out of the passage: still the same instance, under it.
      await blur(page);
      await sleep(300);
      assert((await legend(page, m.mark).getAttribute("data-self")) === self, "drawn again around it, the component is the same");
      const u = await under(page, m.mark);
      assert(u && u.outside && u.gap >= 0 && u.gap < 80, `under its passage: ${JSON.stringify(u)}`);
      // Its words deleted: drawn nowhere.
      sy("notes", "save", "--id", id, "--body", file("placed-cut", get(id).body.replace("A stopped service stays, always drawn hollow.\n", "")));
      await eventually("drawn nowhere", async () => (await card(page, m.mark).count()) === 0 && (await page.locator("[data-legend]").count()) === 0, 5_000);
      assert(marks(id).find((x) => x.mark === m.mark)?.detached === true, "listed detached");
    } finally {
      await context.close();
    }
  });

  // ── NOTES-16: a click under a placed component starts a line under it ─────
  // The owner: "When clicking under any component I want the cursor to start under it." Under the card (its
  // block's own margin, or the editor's end below the last one) the caret goes to an empty line right after the
  // block the component is under, two lines under its last line of text — the newlines the gap lacks added in
  // one edit — so what is typed is a paragraph of its own, drawn under the card and above the next block.
  const ITEM_Q = "How long is a firing?";
  /** The editor's text, the caret's place and line. */
  const caretOf = (page) => page.evaluate((s) => { const v = document.querySelector(s).editorView; const h = v.state.selection.main.head; const l = v.state.doc.lineAt(h); return { doc: v.state.doc.toString(), head: h, line: l.number, text: l.text }; }, BODY);
  /** Where the card stands: its box, its block's, and the top of the first words of the block after it. */
  const around = (page, m) => page.evaluate((m) => {
    const c = document.querySelector(`.nm-placed[data-placed="${m}"]`), u = c.closest(".nm-under");
    const words = (el) => { const t = el && document.createTreeWalker(el, NodeFilter.SHOW_TEXT, { acceptNode: (n) => (n.data.trim() ? 1 : 3) }).nextNode(); if (!t) return null; const r = document.createRange(); r.selectNodeContents(t); return r.getClientRects()[0].top; };
    const box = (el) => { const r = el.getBoundingClientRect(); return { top: r.top, bottom: r.bottom, left: r.left }; };
    // The first words after the block: past the empty lines a click under it made (each its own line).
    let n = u.nextElementSibling;
    while (n && !n.textContent.trim()) n = n.nextElementSibling;
    return { card: box(c), under: box(u), next: words(n) };
  }, m);
  /** The box of the editor's line holding `words`. */
  const lineBox = (page, words) => page.evaluate(({ s, words }) => { const l = [...document.querySelector(s).editorView.contentDOM.querySelectorAll(".cm-line")].find((x) => x.textContent.includes(words)); const r = l?.getBoundingClientRect(); return r ? { top: r.top, bottom: r.bottom } : null; }, { s: BODY, words });
  /** A note `text` with node-legend under `words`, open and drawn. */
  const placedNote = async (title, text, words) => {
    const id = note(title, text);
    const m = mark(id, text.indexOf(words), text.indexOf(words) + words.length, "--component", "node-legend", "--version", legendV);
    const open = await openNote(id);
    await eventually("drawn", async () => (await legend(open.page, m.mark).count()) === 1, 8_000);
    await sleep(300);
    return { id, m: m.mark, ...open };
  };
  /** Typed words (`words`) drawn under the card and above the next block (the one holding `then`, when there is one). */
  const typedBetween = async (page, m, words, then) => {
    const g = await around(page, m), l = await lineBox(page, words);
    const next = then && await page.evaluate(({ s, then }) => { const e = [...document.querySelector(s).editorView.contentDOM.children].find((x) => x.textContent.includes(then)); return e ? e.getBoundingClientRect().top : null; }, { s: BODY, then });
    assert(l && l.top >= g.card.bottom - 0.5, `the typed line under the card (${JSON.stringify({ l, g })})`);
    assert(!then || (next != null && l.bottom <= next + 0.5), `and above the next block (${JSON.stringify({ l, next })})`);
  };

  await test("presses_next_to_a_mark_do_not_scroll_to_an_old_caret", async () => {
    const text = Array.from({ length: 60 }, (_, i) => i === 30 ? "- " + ITEM_Q : `Paragraph ${i}. Some text to scroll through before and after the component.`).join("\n\n");
    const { context, page, m } = await placedNote("Keep the viewport at the component", text, ITEM_Q);
    try {
      for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: 840 });
        await page.evaluate((s) => {
          const v = document.querySelector(s).editorView;
          v.focus();
          v.dispatch({ selection: { anchor: v.state.doc.length } });
        }, BODY);
        await sleep(200);
        await card(page, m).evaluate(el => el.scrollIntoView({ block: "center" }));
        await sleep(200);
        const before = await card(page, m).boundingBox();
        // A list item's reply starts after the bullet. The point just to its left is the margin of its widget.
        await page.mouse.click(before.x - 1, before.y + before.height / 2);
        await sleep(200);
        const after = await card(page, m).boundingBox();
        assert(Math.abs(after.y - before.y) <= 1, `width ${width}: reply at ${before.y} moved to ${after.y}`);
      }
    } finally {
      await context.close();
    }
  });

  await test("a_click_under_the_last_component_of_a_note_starts_a_line_at_its_end", async () => {
    const TEXT = `Questions.\n\n- ${ITEM_Q}\n`;
    const { id, m, page, context } = await placedNote("Under the last", TEXT, ITEM_Q);
    try {
      const g = await around(page, m);
      // Below the card's block, in the editor's own space at its end.
      await page.mouse.click(g.card.left + 100, g.under.bottom + 8);
      await sleep(200);
      const c = await caretOf(page);
      assert(c.doc === `Questions.\n\n- ${ITEM_Q}\n\n`, `one newline added, a blank line after the item: ${JSON.stringify(c.doc)}`);
      assert(c.head === c.doc.length && c.text === "" && c.line === 5, `the caret on the empty line at the end: ${JSON.stringify(c)}`);
      await page.keyboard.type("Twelve hours.");
      await eventually("saved", async () => get(id).body === `Questions.\n\n- ${ITEM_Q}\n\nTwelve hours.`, 5_000);
      await typedBetween(page, m, "Twelve hours.");
      assert(marks(id).find((x) => x.mark === m)?.words === ITEM_Q, "the mark keeps its words");
      // One undo the typing, one the line.
      await page.keyboard.press("Control+z");
      await eventually("the typing undone", async () => (await caretOf(page)).doc === `Questions.\n\n- ${ITEM_Q}\n\n`, 3_000);
      await page.keyboard.press("Control+z");
      await eventually("the line undone", async () => (await caretOf(page)).doc === TEXT, 3_000);
    } finally {
      await context.close();
    }
  });

  await test("a_click_between_a_component_and_the_next_block_starts_a_line_between_them", async () => {
    // [shape, the note, the words placed on, the note after the click, the next block as drawn after]
    const shapes = [
      ["an item, then an item", `Questions.\n\n- ${ITEM_Q}\n- Which cone?\n`, ITEM_Q, `Questions.\n\n- ${ITEM_Q}\n\n\n\n- Which cone?\n`, "li"],
      ["an item, then a paragraph", `Questions.\n\n- ${ITEM_Q}\n\nMore text here.\n`, ITEM_Q, `Questions.\n\n- ${ITEM_Q}\n\n\n\nMore text here.\n`, "p"],
      ["a paragraph, then a paragraph", "First paragraph.\n\nSecond paragraph.\n", "First paragraph.", "First paragraph.\n\n\n\nSecond paragraph.\n", "p"],
    ];
    for (const [shape, text, words, made, kind] of shapes) {
      const { id, m, page, context } = await placedNote(`Between: ${shape}`, text, words);
      try {
        const g = await around(page, m);
        assert(g.next != null && g.next > g.card.bottom, `${shape}: a gap under the card (${JSON.stringify(g)})`);
        const shot = process.env.PAGES_SHOTS && shape === "an item, then a paragraph";
        if (shot) await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, "note-under-before.png") });
        // In the gap: under the card, above the next block's words.
        await page.mouse.click(g.card.left + 100, (g.card.bottom + g.next) / 2);
        await sleep(200);
        const c = await caretOf(page);
        const T = text.indexOf(words) + words.length;
        assert(c.doc === made, `${shape}: ${JSON.stringify(c.doc)}, want ${JSON.stringify(made)}`);
        assert(c.head === T + 2 && c.text === "", `${shape}: the caret on the empty line two under the block (${JSON.stringify(c)})`);
        await page.keyboard.type("An answer, typed.");
        const typed = made.slice(0, T + 2) + "An answer, typed." + made.slice(T + 2);
        await eventually(`${shape}: saved`, async () => get(id).body === typed, 5_000);
        await typedBetween(page, m, "An answer, typed.", text.slice(T).trim().split("\n").pop().replace(/^- /, ""));
        if (shot) await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, "note-under-after.png") });
        // Away from it: drawn as a paragraph of its own, the next block as it was.
        await blur(page);
        await sleep(300);
        const drawn = await page.evaluate(() => [...document.querySelectorAll("[data-surface=editor-body] .cm-content > .blk")].map((b) => [b.querySelector("li") ? "li" : b.querySelector("p") ? "p" : "?", b.textContent.trim()]));
        const own = drawn.find(([, t]) => t === "An answer, typed.");
        assert(own && own[0] === "p", `${shape}: the typed words a paragraph of their own: ${JSON.stringify(drawn)}`);
        assert(drawn[drawn.length - 1][0] === kind, `${shape}: the next block still a ${kind}: ${JSON.stringify(drawn)}`);
        const after = await page.evaluate((m) => { const c = document.querySelector(`.nm-placed[data-placed="${m}"]`).getBoundingClientRect(); const b = [...document.querySelectorAll("[data-surface=editor-body] .cm-content > .blk")].find((x) => x.textContent.trim() === "An answer, typed.").getBoundingClientRect(); return { card: c.bottom, typed: b.top }; }, m);
        assert(after.typed >= after.card - 0.5, `${shape}: drawn, still under the card (${JSON.stringify(after)})`);
        assert(marks(id).find((x) => x.mark === m)?.words === words, `${shape}: the mark keeps its words`);
      } finally {
        await context.close();
      }
    }
  });

  await test("a_second_click_under_a_component_writes_nothing", async () => {
    const TEXT = `Questions.\n\n- ${ITEM_Q}\n- Which cone?\n`;
    const { id, m, page, context } = await placedNote("Twice under", TEXT, ITEM_Q);
    try {
      const at = async () => { const g = await around(page, m); return [g.card.left + 100, (g.card.bottom + g.next) / 2]; };
      await page.mouse.click(...(await at()));
      await sleep(200);
      const one = await caretOf(page);
      await eventually("saved", async () => get(id).body === one.doc, 5_000);
      const rev = get(id).revision;
      await page.mouse.click(...(await at()));
      await sleep(200);
      const two = await caretOf(page);
      assert(two.doc === one.doc && two.head === one.head && two.text === "", `the same text, the caret on the same empty line (${JSON.stringify({ one, two })})`);
      await sleep(600);
      assert(get(id).body === one.doc && get(id).revision === rev, "nothing written");
    } finally {
      await context.close();
    }
  });

  await test("a_click_on_a_placed_component_stays_the_component_s", async () => {
    const TEXT = `Questions.\n\n- ${ITEM_Q}\n- Which cone?\n`;
    const { id, m, page, context } = await placedNote("On the component", TEXT, ITEM_Q);
    try {
      await caretAt(page, TEXT.indexOf("Which"));
      await sleep(200);
      const before = await caretOf(page);
      // Its words, then its button.
      const word = await legend(page, m).locator("span").first().boundingBox();
      await page.mouse.click(word.x + word.width / 2, word.y + word.height / 2);
      await sleep(200);
      const one = await caretOf(page);
      assert(one.doc === TEXT && one.head === before.head, `a click on its words: the caret stays (${JSON.stringify({ before, one })})`);
      await legend(page, m).locator("[data-action=hollow]").click();
      await eventually("the component took its click", async () => (await legend(page, m).locator("[data-field=stopped]").count()) === 1, 3_000);
      const two = await caretOf(page);
      assert(two.doc === TEXT && two.head === before.head, `a click on its button: the caret stays (${JSON.stringify({ before, two })})`);
      await sleep(300);
      assert(get(id).body === TEXT, "the note's text unchanged");
    } finally {
      await context.close();
    }
  });

  await test("a_mark_whose_words_are_deleted_is_drawn_nowhere", async () => {
    const id = note("The words go", SERVICE_MAP);
    const { context, page, ed } = await openNote(id);
    try {
      const [a, z] = at(SERVICE_MAP, "A stopped service stays, drawn hollow.");
      const m = mark(id, a, z, "--label", "built node-legend v1");
      await eventually("underlined", async () => (await underline(ed, m.mark).count()) > 0, 3_000);
      sy("notes", "save", "--id", id, "--body", file("cut", SERVICE_MAP.replace("A stopped service stays, drawn hollow.\n", "")));
      await eventually("drawn nowhere", async () => (await underline(ed, m.mark).count()) === 0 && (await ed.locator(`[data-mark-state="${m.mark}"]`).count()) === 0 && (await ed.locator("[data-marked]").count()) === 0, 5_000);
      const now = marks(id).find((x) => x.mark === m.mark);
      assert(now?.detached === true && now.from == null, `listed as detached: ${JSON.stringify(now)}`);
    } finally {
      await context.close();
    }
  });
};

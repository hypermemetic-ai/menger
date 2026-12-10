// A note written from anywhere (note-quick, placed by app-top's bound mark):
// ctrl+shift+l opens a small window on any page with the top bar — the global
// keys' chord (keys-global emits `note.open`), ctrl+alt+n too, and the bar's
// `note` button; in a field and in the editor as well. ctrl+enter keeps it
// as a note (`notes.create { title, body }`, the first line its title when
// none is typed), escape closes it and keeps nothing. Run alone by
// `node tests/pages_browser.mjs --group notes`.
// NOTES-3: a note's link is `#/note/<id>`; the link it had before,
// `#/doc/<id>`, opens the same note, and no word on the writing screen calls
// it a document.
//
// Marks: `[data-surface=note-quick]`, `[data-note-open]` (the window),
// `[data-field=note-title]`, `[data-field=note-body]`, `[data-action="note.keep"]`,
// `[data-note-kept=ID]` (the word that it was kept, linking the note),
// `[data-refused]`, and app-top's `[data-action="note.open"]`.
//
// NOTES-11: a mark's line of state under the line its range ends on, so a line
// typed after a marked paragraph is drawn below them all and stays put when its
// first letter is typed; and a click on an underline heard by a component in the
// note's slot (`note.mark.clicked { note, mark }` on the bus), the caret placed.
// Marks: the caret's block's `.nm-states [data-mark-state]`, an underline
// `.nm-u[data-mark]`, the listening component's `[data-ear][data-heard]`.
//
// The owner, 2026-11-30: "fix the issue when clicking an interactive element on a
// note before any text that scrolls me to the top of the note". A press on a
// drawn thing used where it is (a picture, which opens large) put the focus in
// the editor, whose caret, never placed, was the note's start: when the zoom
// gave the focus back, the start was shown as its source and scrolled to. Now
// the press leaves the focus where it was, and the note stays put.
import { spawnSync } from "node:child_process";
import { sentCalls } from "../../scripts/ui-throwaway.mjs";
import { png } from "./image-zoom.mjs";

/** mark-ear: a component in a note's slot that says every mark clicked on its note. */
const EAR = `<script module>
  export const uses = [];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { note = "" } = $props();
  const b = bus();
  let heard = $state([]);
  b.on("note.mark.clicked", (d) => { if (d?.note === note) heard = [...heard, d.mark]; });
</script>

<p class="ear" data-ear data-heard={heard.join(",")}>{heard.length} heard</p>

<style>
  .ear { margin: 0; padding: 12px; font: 12px var(--mono); color: var(--ink); }
</style>
`;

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, fs, path, session, server } = ctx;
  const doc = (id) => sy("notes", "get", "--id", id).find((e) => e.type === "note")?.note;
  const win = (page) => page.locator("[data-surface=note-quick] [data-note-open]");

  await test("a_note_keeps_named_pages_and_edits_on_their_own_page", async () => {
    const id = sy("notes", "create", "--title", "Field notes", "--body", "First observation").find(e => e.type === "created").note.id;
    const { page, context } = await openPage(`#/note/${id}`);
    const ed = page.locator("[data-surface=editor-body]");
    const nav = ed.getByRole("navigation", { name: "Note pages" });
    const namePage = async (action, title) => {
      await ed.getByRole("button", { name: action, exact: true }).click();
      const form = ed.locator(".page-form");
      await form.getByLabel("Page name").fill(title);
      await form.getByRole("button", { name: action }).click();
    };
    const other = await openPage(`#/note/${id}`);
    const otherEditor = other.page.locator("[data-surface=editor-body]");
    await otherEditor.locator(".cm-content").waitFor();
    await namePage("Add page", "Second visit");
    await ed.locator(".cm-content").click();
    await page.keyboard.insertText("Second observation");
    await eventually("both pages saved", () => doc(id)?.body.includes("Second observation"), 5000);
    assert(!(await ed.locator(".cm-content").innerText()).includes("First observation"), "only the selected page is drawn");
    await nav.getByRole("button", { name: "Page 1" }).click();
    await namePage("Rename page", "First visit");
    await eventually("renamed page saved", () => doc(id)?.body.includes("First visit"), 5000);
    await page.reload();
    await nav.getByRole("button", { name: "First visit" }).waitFor();
    assert((await ed.locator(".cm-content").innerText()).includes("First observation"), "the original note is its first page");
    await nav.getByRole("button", { name: "Second visit" }).click();
    assert((await ed.locator(".cm-content").innerText()).includes("Second observation"), "a reload keeps the second page");
    await ed.locator(".cm-content").click();
    await page.keyboard.press("Control+a");
    await page.keyboard.insertText("Revised second observation");
    await eventually("replacing the visible page preserves the first", () => {
      const body = doc(id)?.body ?? "";
      return body.includes("First observation") && body.endsWith("Revised second observation");
    }, 5000);
    const otherNav = otherEditor.getByRole("navigation", { name: "Note pages" });
    await otherNav.getByRole("button", { name: "First visit" }).waitFor();
    assert((await otherEditor.locator(".cm-content").innerText()).includes("First observation"), "the other reader is still on the first page");
    await otherNav.getByRole("button", { name: "Second visit" }).click();
    await eventually("the other reader sees the edit", async () => (await otherEditor.locator(".cm-content").innerText()).includes("Revised second observation"), 5000);
    await other.context.close();
    await context.close();
  });

  // APP-153: a comment on a row of the list of notes is a mark in that row, as on Threads and the board: the
  // row's own child, none drawn above the page; its click opens the thread and leaves the note closed.
  await test("a_comment_on_a_note_in_the_list_is_a_mark_in_its_row", async () => {
    const id = sy("notes", "create", "--title", "A note with a comment on its row, and a title long enough to be cut short", "--body", "x").find((e) => e.type === "created").note.id;
    const { page, context } = await openPage("#/");
    let thread = null;
    try {
      const row = page.locator(`[data-field=notes] button[data-note="${id}"]`);
      await row.waitFor({ timeout: 15_000 });
      assert((await row.count()) === 1, "the note is listed once");
      const text = "Note row mark " + Date.now();
      thread = sy("threads", "create", "--anchor.route", "#/", "--anchor.path", await page.evaluate((n) => "button[data-note=" + CSS.escape(n) + "]", id),
        "--anchor.fx", "0.4", "--anchor.fy", "0.5", "--text", text).find((e) => e.thread).thread;
      const mark = row.locator("[data-row-comment-mark]");
      await mark.waitFor();
      const at = await mark.evaluate((m) => { const k = m.getBoundingClientRect(), b = m.closest("button"), r = b.getBoundingClientRect(), list = b.closest("[data-field=notes]");
        return { inside: k.left >= r.left && k.right <= r.right + 1 && k.top >= r.top - 1 && k.bottom <= r.bottom + 1, right: r.right - (k.left + k.width / 2), floating: document.querySelectorAll(`[data-comment-overlay] [data-mark-id="${m.dataset.markId}"]`).length,
          cut: b.scrollWidth > b.clientWidth, sideways: list.scrollWidth - list.clientWidth, height: r.height }; });
      assert(at.inside && at.floating === 0 && at.right > 4 && at.right < 30, `the mark is in the note's row at its right edge, none above the page: ${JSON.stringify(at)}`);
      assert(at.sideways <= 0 && at.height < 32, `the row keeps its one line and the list does not scroll sideways: ${JSON.stringify(at)}`);
      if (process.env.SHOTS_DIR) await page.screenshot({ path: process.env.SHOTS_DIR + "/notes-row-mark-1440.png" });
      await mark.click();
      await page.locator("[data-page-thread]").getByText(text, { exact: true }).waitFor();
      assert((await page.evaluate(() => location.hash)) === "#/", "the mark opens its thread, not the note");
      assert((await page.locator("[data-failure]").count()) === 0, "the page raised no fault");
    } finally {
      if (thread) sy("threads", "resolve", "--id", thread.id);
      await context.close();
    }
  });

  await test("a_note_is_written_from_any_page", async () => {
    // The board (board-frame) and the writing screen (page-editor, `#/` since the interface prod runs; `#/notes` is no
    // route): two pages in app-frame, under its one top bar.
    for (const route of ["#/board", "#/"]) {
      const { page, context } = await openPage(route);
      await page.locator("[data-surface=app-top]").first().waitFor({ timeout: 15_000 });
      await sleep(300);
      // Each of the note's chords opens it; escape closes it.
      await page.keyboard.press("Control+Alt+n");
      await eventually(`${route}: ctrl+alt+n opens the note window`, async () => (await win(page).count()) === 1, 3_000);
      await page.keyboard.press("Escape");
      await eventually(`${route}: escape closes it`, async () => (await win(page).count()) === 0, 2_000);
      // `g n`, plain keys outside a text field: the chord no browser takes.
      await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
      await page.keyboard.press("g");
      await page.keyboard.press("n");
      await eventually(`${route}: g n opens the note window`, async () => (await win(page).count()) === 1, 3_000);
      await page.keyboard.press("Escape");
      await eventually(`${route}: escape closes it`, async () => (await win(page).count()) === 0, 2_000);
      await page.keyboard.press("Control+Shift+L");
      await eventually(`${route}: ctrl+shift+l opens the note window`, async () => (await win(page).count()) === 1, 3_000);
      const body = win(page).locator("[data-field=note-body]");
      assert(await body.evaluate((e) => e === document.activeElement), `${route}: the note's text has the focus`);
      const keep = win(page).locator("[data-action=\"note.keep\"]");
      assert(await keep.isDisabled(), `${route}: an empty note cannot be kept`);

      // Escape closes it and keeps nothing.
      await body.fill("thrown away");
      await page.keyboard.press("Escape");
      await eventually(`${route}: escape closes it`, async () => (await win(page).count()) === 0, 2_000);
      assert(!(await sentCalls(page)).some((c) => c.method === "notes.create"), `${route}: escape keeps nothing`);

      // Opened again it is empty; the first line is the title; ctrl+enter keeps it.
      await page.keyboard.press("Control+Shift+L");
      await eventually(`${route}: opened again`, async () => (await win(page).count()) === 1, 2_000);
      assert((await body.inputValue()) === "", `${route}: opened again, the note is empty`);
      const text = `# kiln note ${route}\n\nfire twice a week`;
      await body.fill(text);
      await page.keyboard.press("Control+Enter");
      await eventually(`${route}: kept, the window closes`, async () => (await win(page).count()) === 0, 5_000);
      const kept = page.locator("[data-note-kept]");
      await eventually(`${route}: it says the note was kept`, async () => (await kept.count()) === 1, 2_000);
      const id = await kept.getAttribute("data-note-kept");
      const d = doc(id);
      assert(d && d.title === `kiln note ${route}`, `${route}: kept under its first line: ${JSON.stringify(d?.title)}`);
      assert(d.body === text, `${route}: its body is the note as typed: ${JSON.stringify(d.body)}`);
      assert((await kept.locator("a").getAttribute("href")) === `#/note/${id}`, `${route}: the word links the note`);
      await context.close();
    }
  });

  // The app has one address: the bare one (`/#/board`) goes to `/app/#/board`, where the keys are bound.
  await test("the_bare_address_goes_to_the_app", async () => {
    const { page, context } = await openPage("#/board");
    await page.goto(`${ctx.server.origin}/#/board`);
    await page.locator("[data-surface=app-top]").first().waitFor({ timeout: 15_000 });
    await sleep(500);
    const at = await page.evaluate(() => location.pathname + location.hash);
    assert(at === "/app/#/board", `the bare address goes to /app/, the route kept: ${at}`);
    await page.keyboard.press("g");
    await page.keyboard.press("n");
    await eventually("g n opens the note window", async () => (await win(page).count()) === 1, 3_000);
    await context.close();
  });

  await test("a_note_has_its_typed_title_and_opens_from_the_bar", async () => {
    const { page, context } = await openPage("#/board");
    await page.locator("[data-surface=app-top] [data-action=\"note.open\"]").first().click({ timeout: 15_000 });
    await eventually("the bar's note button opens the window", async () => (await win(page).count()) === 1, 3_000);
    await win(page).locator("[data-field=note-title]").fill("glaze list");
    await win(page).locator("[data-field=note-body]").fill("celadon\ntenmoku");
    await win(page).locator("[data-action=\"note.keep\"]").click();
    const kept = page.locator("[data-note-kept]");
    await eventually("kept", async () => (await kept.count()) === 1, 5_000);
    const d = doc(await kept.getAttribute("data-note-kept"));
    assert(d?.title === "glaze list" && d.body === "celadon\ntenmoku", `the typed title and the text: ${JSON.stringify(d)}`);
    await context.close();
  });

  await test("a_note_opens_from_a_field_and_from_the_editor", async () => {
    const id = sy("notes", "create", "--title", "Kiln log").find((e) => e.type === "created").note.id;
    const { page, context } = await openPage(`#/note/${id}`);
    const text = page.locator(".cm-content[data-field=body-source]");
    await text.waitFor({ timeout: 15_000 });
    await sleep(300);
    // The caret in the editor's text, then in the top's search box: the chord is the host's in both.
    for (const [where, field] of [["the editor", text], ["the search box", page.locator("[data-surface=app-top] [data-form=search] input")]]) {
      await field.click();
      await page.keyboard.press("Control+Shift+L");
      await eventually(`ctrl+shift+l in ${where} opens the note window`, async () => (await win(page).count()) === 1, 3_000);
      assert(await win(page).locator("[data-field=note-body]").evaluate((e) => e === document.activeElement), `from ${where}, the note's text has the focus`);
      await page.keyboard.press("Escape");
      await eventually(`escape closes it (${where})`, async () => (await win(page).count()) === 0, 2_000);
    }
    assert(!(await sentCalls(page)).some((c) => c.method === "notes.create"), "nothing was kept");
    await context.close();
  });

  // NOTES-3: documents became notes — an old link opens the note, and the surface says note.
  await test("an_old_link_opens_the_note_and_the_surface_says_note", async () => {
    const id = sy("notes", "create", "--title", "Glaze trials", "--body", "cone 6\n").find((e) => e.type === "created").note.id;
    for (const route of [`#/doc/${id}`, `#/note/${id}`]) {
      const { page, context } = await openPage(route);
      const ed = page.locator(`[data-surface=editor-body][data-kind=note][data-ticket="${id}"]`);
      await ed.waitFor({ timeout: 15_000 });
      await eventually(`${route}: the note's title`, async () => (await ed.locator("[data-field=title]").textContent())?.includes("Glaze trials"), 5_000);
      await eventually(`${route}: the note in the list`, async () => (await page.locator(`[data-field=notes] [data-note="${id}"]`).count()) >= 1, 5_000);
      const words = await page.locator("[data-surface=editor-screen]").evaluate((e) => e.innerText);
      assert(!/\bdocuments?\b/i.test(words), `${route}: no word calls a note a document: ${words.match(/.{0,30}\bdocuments?\b.{0,30}/i)?.[0]}`);
      assert(!(await sentCalls(page)).some((c) => c.method.startsWith("docs.")), `${route}: nothing asks the docs service`);
      await context.close();
    }
  });

  // ── NOTES-11: the marks' lines and a click on an underline ────────────────
  const scratch = path.dirname(session);
  const file = (name, text) => { const f = path.join(scratch, `notes-${name}`); fs.writeFileSync(f, text); return `@${f}`; };
  const noteOf = (title, body) => sy("notes", "create", "--title", title, "--body", file(title.replace(/\W+/g, "-"), body)).find((e) => e.type === "created").note.id;
  const markOn = (id, from, to, ...flags) => {
    const m = sy("notes", "mark", "--id", id, "--from", String(from), "--to", String(to), ...flags).find((e) => e.type === "marked");
    assert(m, "notes.mark");
    return m.mark.mark; // the event's mark, and its id
  };
  const BODY = "[data-surface=editor-body] [data-field=body]";
  const openNote = async (id) => {
    const { context, page } = await openPage(`#/note/${id}`);
    const ed = page.locator(`[data-surface=editor-body][data-kind=note][data-ticket="${id}"]`);
    await eventually("the note is drawn", async () => (await ed.locator(".cm-content[data-field=body-source]").count()) === 1, 15_000);
    return { context, page, ed };
  };
  const view = (page, fn, arg) => page.evaluate(({ s, fn, arg }) => new Function("v", "arg", `return (${fn})(v, arg)`)(document.querySelector(s).editorView, arg), { s: BODY, fn: fn.toString(), arg });

  // The owner: "fix the issue when clicking an interactive element on a note before any text that scrolls me to
  // the top of the note".
  await test("a_click_on_a_picture_before_any_text_keeps_the_note_where_it_is", async () => {
    const para = (n) => Array.from({ length: n }, (_, i) => `Paragraph ${i + 1}: the kiln was loaded on the third shelf and fired slowly to cone six.`).join("\n\n");
    const id = noteOf("Far down", "placeholder\n");
    const [stored] = sy("media", "put", "--note", id, "--mime", "image/png", "--data", file("far-down.b64", png(400, 240, [170, 90, 60]).toString("base64")));
    assert(stored?.type === "stored", `media put: ${JSON.stringify(stored)}`);
    sy("notes", "save", "--id", id, "--body", file("far-down-body.md", `${para(60)}\n\n![far down](media:${stored.hash})\n\n${para(30)}\n`));
    const { context, page, ed } = await openNote(id);
    try {
      const img = ed.locator('img[alt="far down"]').first();
      await eventually("the picture is drawn", async () => { await img.evaluate((i) => i.scrollIntoView({ block: "center" })).catch(() => {}); return (await img.count()) === 1 && (await img.isVisible()); }, 15_000);
      await sleep(400);
      // The column that scrolls the note, and where it is.
      const where = () => img.evaluate((i) => { for (let e = i.parentElement; e; e = e.parentElement) { const o = getComputedStyle(e).overflowY; if ((o === "auto" || o === "scroll") && e.scrollHeight > e.clientHeight) return e.scrollTop; } return scrollY; });
      const before = await where();
      assert(before > 1000, `the picture is far down the note: ${before}`);
      const b = await img.boundingBox();
      await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2); // the pointer's own press: no scroll of Playwright's
      const zoom = page.locator("dialog[data-surface=image-zoom]");
      await eventually("the picture opens large", async () => zoom.evaluate((d) => d.open), 5000);
      await page.keyboard.press("Escape");
      await eventually("Escape closes it", async () => !(await zoom.evaluate((d) => d.open)), 3000);
      await sleep(500);
      const after = await where();
      assert(Math.abs(after - before) <= 2, `the note stays where it was: ${before} → ${after}`);
      const state = await view(page, (v) => ({ focus: v.hasFocus, source: v.contentDOM.textContent.includes("](media:") }));
      assert(!state.focus && !state.source, `the caret stays out and nothing is shown as its source: ${JSON.stringify(state)}`);
      // A click in the words still places the caret there, the note held where it is.
      const words = ed.locator(".blk", { hasText: "Paragraph 3:" }).last();
      const w = await words.boundingBox();
      await page.mouse.click(w.x + 40, w.y + 8);
      await eventually("the caret is in the clicked paragraph", async () => (await view(page, (v) => v.hasFocus && v.state.doc.lineAt(v.state.selection.main.head).text.startsWith("Paragraph 3"))), 3000);
      const typed = await where();
      assert(Math.abs(typed - after) < 200, `the note does not jump when the caret enters: ${after} → ${typed}`);
    } finally {
      await context.close();
    }
  });

  // The owner: "when i start typing it move up to the top".
  await test("a_line_typed_after_a_marked_paragraph_is_drawn_below_its_marks_lines_and_stays", async () => {
    const PARA = "So this is how it goes, and then this...\nthe thing i really want to prioritize is the grouping of similar ideas\n";
    const id = noteOf("Five marks", PARA);
    const last = PARA.indexOf("the thing");
    const ends = PARA.indexOf("ideas") + "ideas".length;
    const ids = [
      markOn(id, last, ends, "--label", "do: underline this note in sections"),
      markOn(id, PARA.indexOf("grouping"), ends, "--label", "idea: groupings by colour"),
      markOn(id, 0, PARA.indexOf("prioritize") + "prioritize".length, "--label", "idea: flags need input"),
      markOn(id, PARA.indexOf("this..."), PARA.indexOf("really") + "really".length, "--label", "ask: the research PDF"),
      markOn(id, PARA.indexOf("similar"), ends, "--label", "idea: top priority"),
    ];
    const { context, page, ed } = await openNote(id);
    try {
      await eventually("five underlines", async () => (await ed.locator(".nm-u[data-mark]").evaluateAll((els) => new Set(els.map((e) => e.dataset.mark)).size)) === 5, 5_000);
      // The caret at the paragraph's end; a new line, straight after it (one newline: it joins the paragraph).
      await view(page, (v, at) => { v.focus(); v.dispatch({ selection: { anchor: at } }); }, PARA.length - 1);
      await page.keyboard.press("Enter");
      const states = ed.locator(".nm-states [data-mark-state]");
      await eventually("five lines of state", async () => (await states.count()) === 5, 3_000);
      const place = () => page.evaluate((s) => {
        const v = document.querySelector(s).editorView;
        const caret = v.coordsAtPos(v.state.selection.main.head, 1);
        const marked = v.coordsAtPos(v.state.doc.line(2).to, -1);
        const st = [...document.querySelectorAll("[data-surface=editor-body] .nm-states [data-mark-state]")].map((e) => e.getBoundingClientRect());
        return { top: caret.top, marked: marked.bottom, statesTop: Math.min(...st.map((r) => r.top)), statesBottom: Math.max(...st.map((r) => r.bottom)), n: st.length };
      }, BODY);
      const before = await place();
      assert(before.statesTop >= before.marked - 1, `the lines of state under the line the marks end on: ${JSON.stringify(before)}`);
      assert(before.top >= before.statesBottom - 1, `the new line below the five lines of state: ${JSON.stringify(before)}`);
      await page.keyboard.type("w");
      await sleep(150);
      const after = await place();
      assert(after.n === 5 && Math.abs(after.top - before.top) < 1, `its place unchanged by its first letter: ${before.top} → ${after.top}`);
      await page.keyboard.type("hen i start typing");
      await sleep(150);
      const typed = await place();
      assert(Math.abs(typed.top - before.top) < 1 && typed.top >= typed.statesBottom - 1, `still below them as it is written: ${JSON.stringify(typed)}`);
      // Drawn (the caret away), each line of state still under the line its mark ends on: above the typed line.
      await page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODY);
      await eventually("drawn", async () => (await ed.locator(`[data-marked] [data-mark-state]`).count()) === 5, 5_000);
      const drawn = await ed.locator("[data-marked]").evaluate((el) => {
        const st = [...el.querySelectorAll("[data-mark-state]")].map((e) => e.getBoundingClientRect().bottom);
        const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
        for (let n = walk.nextNode(); n; n = walk.nextNode()) { const k = n.data.indexOf("when i start"); if (k >= 0) { const g = document.createRange(); g.setStart(n, k); g.setEnd(n, k + 4); return { typed: g.getBoundingClientRect().top, states: Math.max(...st) }; } }
        return null;
      });
      assert(drawn && drawn.typed >= drawn.states - 1, `drawn, the typed line below the lines of state: ${JSON.stringify(drawn)}`);
      assert(ids.length === 5, "five marks");
    } finally {
      await context.close();
    }
  });

  // The owner: "I want to be able to click the underlined text see what was produced from it".
  await test("a_click_on_an_underline_is_heard_in_the_slot_and_places_the_caret", async () => {
    const params = path.join(scratch, `notes-author-ear-${Date.now()}.json`);
    fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name: "mark-ear", profile: "svelte/1", source: EAR }] }));
    const r = spawnSync("synapse", ["--no-hold", "--token-file", session, "-j", "-p", `@${params}`, "-P", String(server.ws), "menger", "ui", "author"],
      { env: { ...process.env, XDG_CACHE_HOME: path.join(server.work, "cache") }, encoding: "utf8" });
    const authored = (r.stdout ?? "").split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return null; } }).find((i) => i?.content?.type === "authored");
    assert(authored, `ui author mark-ear: ${r.stdout} ${r.stderr}`);
    const BODY_TEXT = "Draw every service as a node on a graph.\n\nA stopped service stays, drawn hollow.\n";
    const id = noteOf("Clicked", BODY_TEXT);
    const f = sy("notes", "fill", "--id", id, "--component", "mark-ear", "--version", authored.content.version, "--say", "hears marks");
    assert(f[0]?.type === "filled", `notes fill: ${JSON.stringify(f)}`);
    const words = "every service as a node";
    const a = BODY_TEXT.indexOf(words), z = a + words.length;
    const m = markOn(id, a, z, "--label", "filed the service map");
    const other = markOn(id, BODY_TEXT.indexOf("hollow"), BODY_TEXT.indexOf("hollow") + 6, "--label", "built node-legend v1");
    const { context, page, ed } = await openNote(id);
    try {
      // KAYOKEN-16: the slot's component is in its frame, where the page's `note.mark.clicked` is said too.
      const ear = page.frameLocator("[data-field=fill]:not(.coming) iframe").locator("[data-ear]");
      await eventually("the listener in the slot", async () => (await ear.count()) === 1, 10_000);
      const u = ed.locator(`.nm-u[data-mark="${m}"]`).first();
      await eventually("underlined", async () => (await u.count()) === 1, 5_000);
      // Drawn (the caret away): a click on the underline.
      await u.click();
      await eventually("heard in the slot, the mark's id", async () => (await ear.getAttribute("data-heard")) === m, 3_000);
      const head = () => page.evaluate((s) => { const v = document.querySelector(s).editorView; return { head: v.state.selection.main.head, focus: v.hasFocus }; }, BODY);
      const one = await head();
      assert(one.focus && one.head >= a && one.head <= z, `the caret placed in the clicked words (${a}–${z}): ${JSON.stringify(one)}`);
      // In the caret's block (CodeMirror's underline): another click, at the underline's end.
      const box = await ed.locator(`.cm-line .nm-u[data-mark="${m}"]`).last().boundingBox();
      await page.mouse.click(box.x + box.width - 2, box.y + box.height / 2);
      await eventually("heard again", async () => (await ear.getAttribute("data-heard")) === `${m},${m}`, 3_000);
      const two = await head();
      assert(two.focus && two.head >= z - 2 && two.head <= z, `the caret placed where it was clicked: ${JSON.stringify(two)}`);
      // The other underline says its own id; a drag over one is no click.
      await ed.locator(`.nm-u[data-mark="${other}"]`).first().click();
      await eventually("the other mark heard", async () => (await ear.getAttribute("data-heard")) === `${m},${m},${other}`, 3_000);
      const g = await ed.locator(`.nm-u[data-mark="${other}"]`).first().boundingBox();
      await page.mouse.move(g.x + 2, g.y + g.height / 2);
      await page.mouse.down();
      await page.mouse.move(g.x + g.width + 40, g.y + g.height / 2, { steps: 4 });
      await page.mouse.up();
      await sleep(300);
      assert((await ear.getAttribute("data-heard")) === `${m},${m},${other}`, "a drag is not a click");
    } finally {
      await context.close();
    }
  });
};

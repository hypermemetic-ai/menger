// SHELL.176-5 (the owner, 2026-11-14: "the quick search should show the
// siblings and recents before any typing"): the quick search (jump-palette-sv,
// the page's `palette` section) opened with nothing typed lists the open
// ticket's siblings in their order, the open one marked, then the tickets
// opened in this browser most recently, newest first; typing replaces them
// with the hits and clearing brings them back; with no ticket open, recent
// alone.
//
// Marks: `[data-surface=jump-palette-sv]`, `input[data-palette-input]`,
// `[data-palette-siblings] [data-palette-sibling=<id>]` (the open one
// `[data-current]`), `[data-palette-recent] [data-palette-recent-hit=<id>]`,
// `[data-selected]`, `[data-palette-hit]`. NAV_SHOTS=DIR keeps a screenshot of
// each case there.
export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, groupsNow, attrs, ticketAt } = ctx;
  const shots = process.env.NAV_SHOTS || null;
  const shoot = async (page, name) => {
    if (!shots) return;
    await page.screenshot({ path: `${shots}/${name}.png` });
    await page.emulateMedia({ colorScheme: "dark" });
    await sleep(200);
    await page.screenshot({ path: `${shots}/${name}.dark.png` });
    await page.emulateMedia({ colorScheme: "light" });
  };
  const g = groupsNow().filter((x) => x.root && !x.shortcode.startsWith("AAA")).at(-1);
  let n = 0;
  const make = (title, parent) => {
    const [m] = sy("tickets", "create", "--epic", g.epic, "--parent", parent, "--title", `${title} ${++n}`);
    assert(m?.ticket?.id, `made "${title}": ${JSON.stringify(m)}`);
    return m.ticket.id;
  };
  const pal = (page) => page.locator("[data-surface=jump-palette-sv]").first();
  const input = (page) => pal(page).locator("input[data-palette-input]");
  const sibIds = (page) => attrs(pal(page).locator("[data-palette-siblings] [data-palette-sibling]"), "data-palette-sibling");
  const recentIds = (page) => attrs(pal(page).locator("[data-palette-recent] [data-palette-recent-hit]"), "data-palette-recent-hit");
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  async function visit(page, id) {
    await page.evaluate((x) => { location.hash = `#/ticket/${x}`; }, id);
    await eventually(`${id}'s page draws its head`, async () => (await page.locator(`[data-surface=ticket-page][data-ticket="${id}"] [data-surface=ticket-head] [data-field=title]`).count()) === 1, 20_000);
    // The palette hears the ticket once the page has it.
    await eventually(`${id} is first in this browser's record`, async () => (await page.evaluate(() => JSON.parse(localStorage.getItem("menger.recent") || "[]")[0]?.id)) === id, 10_000);
  }
  async function openPalette(page) {
    await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
    await page.keyboard.press("Control+k");
    await eventually("the palette's field is focused", async () => input(page).evaluate((e) => e === document.activeElement), 5_000);
  }

  // A parent with four children; then three of them opened in turn and the third child last.
  const p = make("the kiln yard", g.root);
  const kids = [make("the first shelf", p), make("the second shelf", p), make("the third shelf", p), make("the fourth shelf", p)];
  const [s1, s2, s3, s4] = kids;
  const opened = await openPage(`#/ticket/${s1}`);
  const { page, context } = opened;
  try {
    await test("the_empty_quick_search_lists_the_siblings_then_the_recent", async () => {
      await visit(page, s1);
      await visit(page, s2);
      await visit(page, s4);
      await visit(page, s3);
      await openPalette(page);
      await eventually("the siblings are listed in their order", async () => same(await sibIds(page), kids), 10_000);
      const cur = await attrs(pal(page).locator("[data-palette-sibling][data-current]"), "data-palette-sibling");
      assert(same(cur, [s3]), `the open one is marked: ${cur}`);
      await eventually("the recent follow, newest first, the open one left out", async () => same((await recentIds(page)).slice(0, 3), [s4, s2, s1]), 10_000);
      assert(!(await recentIds(page)).includes(s3), "the open ticket is not among the recent");
      const sel = await attrs(pal(page).locator("[data-selected]"), "data-palette-sibling");
      assert(same(sel, [s1]), `the first row that is not the open one is selected: ${sel}`);
      await shoot(page, "quick-on-a-ticket");
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("ArrowDown");
      const moved = await attrs(pal(page).locator("[data-selected]"), "data-palette-sibling");
      assert(same(moved, [s3]), `the arrows move over the siblings: ${moved}`);
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("ArrowDown");
      const into = await attrs(pal(page).locator("[data-selected]"), "data-palette-recent-hit");
      assert(same(into, [s4]), `and on into the recent: ${into}`);
      await page.keyboard.press("Enter");
      await eventually(`enter opens ${s4}`, async () => ticketAt(await page.evaluate(() => location.hash), s4), 10_000);
    });

    await test("typing_replaces_them_and_clearing_brings_them_back", async () => {
      await visit(page, s3);
      await openPalette(page);
      await eventually("the siblings are listed", async () => (await sibIds(page)).length === 4, 10_000);
      await input(page).fill("kiln yard");
      await eventually("the hits replace both groups", async () => (await pal(page).locator("[data-palette-hit]").count()) > 0
        && (await pal(page).locator("[data-palette-siblings], [data-palette-recent]").count()) === 0, 10_000);
      await shoot(page, "quick-typed");
      await input(page).fill("");
      await eventually("cleared, both groups come back", async () => same(await sibIds(page), kids) && (await recentIds(page)).length > 0, 10_000);
      await page.keyboard.press("Escape");
    });

    await test("with_no_ticket_open_the_recent_alone", async () => {
      await page.evaluate(() => { location.hash = "#/board"; });
      await eventually("the board draws", async () => (await page.locator("[data-board-layout]").count()) === 1, 20_000);
      await sleep(300);
      await openPalette(page);
      await eventually("the recent are listed, newest first", async () => same((await recentIds(page)).slice(0, 2), [s3, s4]), 10_000);
      assert((await pal(page).locator("[data-palette-siblings]").count()) === 0, "no siblings with no ticket open");
      await shoot(page, "quick-on-the-board");
    });

    // SHELL.176-6 (the owner, 2026-11-17: "I also want the search to
    // prioritize number entries and recency"): a number typed lists the
    // tickets of that number first, the one changed most recently at the
    // top, before any that only holds it in its id or title.
    await test("a_number_lists_its_tickets_first_newest_first", async () => {
      const numbered = (id, num) => id.slice(id.lastIndexOf("-") + 1) === num;
      const ofNumber = (num) => sy("tickets", "find", "--query", num, "--limit", "1000").filter((e) => e.type === "summary").map((e) => e.summary).filter((t) => numbered(t.id, num));
      const num = ["3", "4", "5", "6", "7", "8"].find((x) => new Set(ofNumber(x).map((t) => t.id.slice(0, t.id.lastIndexOf("-")))).size >= 3);
      assert(num, "a number three shortcodes hold");
      const three = ofNumber(num).slice(0, 3);
      // Each changed in turn, a second apart: the last the newest.
      for (const t of three) {
        await sleep(1_100);
        const out = sy("tickets", "amend", "--id", t.id, "--title", `${t.title} ·`);
        assert(!out.some((e) => e.type === "error" || e.type === "refused"), `amended ${t.id}: ${JSON.stringify(out)}`);
      }
      const newest = three.map((t) => t.id).reverse();
      await openPalette(page);
      await input(page).fill(num);
      await eventually(`the tickets numbered ${num} first, newest first`, async () => same((await attrs(pal(page).locator("[data-palette-hit]"), "data-palette-hit")).slice(0, 3), newest), 10_000);
      const drawn = await attrs(pal(page).locator("[data-palette-hit]"), "data-palette-hit");
      const firstOther = drawn.findIndex((id) => !numbered(id, num));
      assert(firstOther === -1 || drawn.slice(firstOther).every((id) => !numbered(id, num)), `every ticket numbered ${num} before any other: ${drawn}`);
      assert(drawn.some((id) => !numbered(id, num)) || drawn.length === 12, `the rest follow: ${drawn}`);
      await shoot(page, "quick-a-number");
      await page.keyboard.press("Escape");
    });

    // SHELL.176-12 (the owner, 2026-12-01: "can you add notes to the ctrl k
    // search"): a word a note's body holds lists the note under *notes*,
    // between the tickets found by id and title and those found by their
    // bodies, with the passage that matched; the arrows reach it and enter
    // opens it. The empty box and a command list no note.
    // Marks: `[data-results] [data-note-hit=<id>]` (APP-130: a row of the one list), `[data-field=snippet] mark`.
    await test("a_word_a_note_holds_lists_the_note_and_enter_opens_it", async () => {
      const word = "quartzglint";
      const made = sy("notes", "create", "--title", "Glaze trials", "--body", `The ${word} batch ran clear at cone six.`).find((e) => e.type === "created")?.note;
      assert(made?.id, `made a note: ${JSON.stringify(made)}`);
      const also = make(`the ${word} shelf`, p);   // a ticket whose title holds the word too
      const noteIds = () => attrs(pal(page).locator("[data-results] [data-note-hit]"), "data-note-hit");
      const hitIds = () => attrs(pal(page).locator("[data-palette-hit]"), "data-palette-hit");
      await openPalette(page);
      assert((await pal(page).locator("[data-note-hit]").count()) === 0, "no note is listed on the empty box");
      // A command asks for no note.
      await input(page).fill(">" + word);
      await sleep(500);
      assert((await pal(page).locator("[data-note-hit]").count()) === 0, "no note is listed for a command");
      await input(page).fill(word);
      await eventually("the note is listed under notes", async () => same(await noteIds(), [made.id]), 10_000);
      await eventually("and the ticket whose title holds the word among the tickets", async () => (await hitIds()).includes(also), 10_000);
      const row = pal(page).locator(`[data-note-hit="${made.id}"]`);
      assert((await row.locator(".row-title").textContent()) === "Glaze trials", "the row carries the note's title");
      await eventually("the passage that matched, the word marked in it", async () => (await row.locator("[data-field=snippet] mark").allTextContents()).some((t) => t.toLowerCase() === word), 5_000);
      // The notes sit between the tickets by id and title and the tickets by their bodies.
      // APP-130: one list now, in that order: its rows' kinds, runs folded.
      const runs = (await pal(page).locator("[data-results] [data-kind]").evaluateAll((els) => els.map((e) => (e.hasAttribute("data-note-hit") ? "notes" : e.hasAttribute("data-search-hit") ? "bodies" : e.hasAttribute("data-palette-hit") ? "ids" : "pages")))).filter((k, i, a) => k !== a[i - 1]);
      assert(same(runs.filter((k) => k !== "pages"), ["ids", "notes", "bodies"].filter((k) => runs.includes(k))) && runs.includes("ids") && runs.includes("notes"), `the kinds in their order: ${runs}`);
      await shoot(page, "quick-notes");
      // The arrows pass the tickets found by id and title and reach the note; enter opens it.
      const before = (await hitIds()).length;
      for (let i = 0; i < before; i++) await page.keyboard.press("ArrowDown");
      await eventually("the note is the selected row", async () => same(await attrs(pal(page).locator("[data-selected]"), "data-note-hit"), [made.id]), 5_000);
      await page.keyboard.press("Enter");
      await eventually("enter opens the note", async () => (await page.evaluate(() => location.hash)) === `#/note/${made.id}`, 10_000);
      await eventually("and the palette is closed", async () => (await input(page).count()) === 0, 5_000);
    });
  } finally { await context.close(); }
};

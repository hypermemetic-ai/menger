// APP-130: the app's one search (ui/src/jump-palette-sv.svelte). The owner, 2026-12-04: "the search option
// should also include a pages search. we should only have one search box across the application and it
// should be a unified search". One field, kind chips under it, one list in which every row says what it
// is: a page (found by its name, no `>` typed), a ticket (an id typed loosely first), a note. The same
// component wherever the search is opened: in the page at #/search (the phone's Search under More, the
// sidebar's Search), over the page on ctrl+k, the bar's jump button and `/`. Its results and their order
// are the same in each. In the page, what is typed is kept in the address. At 390 px the rows are two
// lines and 48 px or more, the field's text 16 px, and the app's bar is out of the way while it is typed in.
// Run alone by `node tests/pages_browser.mjs --group search-one`; PAGES_SHOTS=DIR keeps screenshots.
//
// Marks: `[data-surface=jump-palette-sv]` (`[data-place=page]` in the page), `input[data-palette-input]`,
// `[data-results]` the one list, its rows `[data-kind=page|ticket|note]` (`[data-command=<page>]`,
// `[data-palette-hit=<id>]` or `[data-search-hit=<id>]`, `[data-note-hit=<id>]`), each with `.row-kind`;
// `[data-kind-chip=all|page|ticket|note]` (`aria-pressed`), `[data-action=more|clear|close]`.
import { browserSession } from "../../scripts/throwaway-login.mjs";

export default async (ctx) => {
  const { test, assert, eventually, sleep, browser, server, sy, fs, path, groupsNow } = ctx;
  const BAR = "[data-surface=app-top]";
  const PAL = "[data-surface=jump-palette-sv]";

  async function open(route, { width = 1440, height = 900, touch = false } = {}) {
    const context = await browser.newContext({ viewport: { width, height }, hasTouch: touch, isMobile: touch && width < 800 });
    await context.addCookies((await browserSession(server.origin, "owner")).cookies);
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(`${server.origin}/app/${route}`);
    await page.locator(BAR).waitFor({ state: "attached", timeout: 30_000 });
    await eventually("the page, drawn", async () => (await page.locator("app-frame [data-slot=page] > *").count()) > 0 && (await page.locator("app-frame .frame-status").count()) === 0, 20_000);
    return { context, page, errors };
  }
  const phone = (route) => open(route, { width: 390, height: 844, touch: true });
  const shot = async (page, name) => { if (process.env.PAGES_SHOTS) { await sleep(500); await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `${name}.png`) }); } };
  const pal = (page) => page.locator(PAL).first();
  const field = (page) => pal(page).locator("input[data-palette-input]");
  const hash = (page) => page.evaluate(() => location.hash);
  /** The one list's rows, in order: "page:queue", "ticket:KILN-3", "note:ab12". */
  const rows = (page) => pal(page).locator("[data-results] [data-kind]").evaluateAll((els) => els.map((e) =>
    e.dataset.kind + ":" + (e.dataset.command ?? e.dataset.paletteHit ?? e.dataset.searchHit ?? e.dataset.noteHit)));
  const settled = async (page, what, want) => {
    let got = [];
    await eventually(what, async () => { got = await rows(page); return want(got); }, 8_000).catch((e) => { throw Error(`${e.message}: ${JSON.stringify(got)}`); });
    return got;
  };

  // What the cases read: a ticket titled with the word, one with it in its body alone, and a note that says it.
  const root = groupsNow().filter((g) => g.root).at(-1);
  const make = (title, body) => {
    const [made] = sy("tickets", "create", "--epic", root.epic, "--parent", root.root, "--title", title, "--body", body);
    assert(made?.ticket?.id, `${title} was made: ${JSON.stringify(made)}`);
    return made.ticket.id;
  };
  const titled = make("the zimvar kettle", "a kettle for the tea room");
  const bodied = make("a second firing note", "the glaze ran where the zimvar wash was thin, so the shelf needs grinding");
  const noteFile = path.join(path.dirname(ctx.session), "search-one-note.md");
  fs.writeFileSync(noteFile, "The zimvar slip needs a day longer to dry.\n");
  const note = sy("notes", "create", "--title", "Slip chart", "--body", "@" + noteFile).find((e) => e.note)?.note;
  assert(note?.id, "the note was made");
  const all = (got) => got.includes("ticket:" + titled) && got.includes("ticket:" + bodied) && got.includes("note:" + note.id);

  await test("cmd_k_results_update_without_entry_or_exit_animations", async () => {
    const { page, context } = await open("#/board");
    try {
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await pal(page).waitFor({ state: "attached" });
      await page.locator("body").click({ position: { x: 700, y: 880 } });
      await page.keyboard.press("Control+k");
      await field(page).waitFor();
      await page.evaluate(() => {
        window.paletteUpdates = [];
        const animate = Element.prototype.animate;
        Element.prototype.animate = function (...args) {
          if (this.closest(".palette-sheet") || (this.dataset.still === "ghost" && this.querySelector(".palette-cmd, .palette-hit"))) {
            window.paletteUpdates.push(this.tagName);
          }
          return animate.apply(this, args);
        };
      });
      await page.keyboard.type(">");
      await settled(page, "pages offered", (got) => got.length > 2);
      await page.keyboard.press("ArrowDown");
      assert(await pal(page).locator("[data-results] li:nth-child(2) [data-selected]").count() === 1, "the down arrow selects the next result");
      await page.keyboard.type("queue");
      await settled(page, "pages narrowed", (got) => got[0] === "page:queue");
      const animated = await page.evaluate(() => window.paletteUpdates);
      assert(animated.length === 0, `search update animated ${animated.join(", ")}`);
      await page.keyboard.press("Enter");
      await eventually("enter opens queue", async () => (await hash(page)) === "#/queue", 8_000);
    } finally {
      await context.close();
    }
  });

  await test("at_390_search_under_more_finds_a_page_by_its_name_with_no_prefix_and_enter_opens_it", async () => {
    const { page, context, errors } = await phone("#/board");
    // More, then Search: the page that is the search.
    await page.locator(`${BAR} [data-action='pages.open']`).tap();
    await page.locator(`${BAR} [data-pages-menu] [data-page=search]`).tap();
    await eventually("the search page", async () => (await hash(page)) === "#/search" && (await pal(page).getAttribute("data-place")) === "page", 8_000);
    await field(page).waitFor();
    await shot(page, "phone-search-empty");
    await field(page).tap();
    await page.keyboard.type("queue");
    const got = await settled(page, "the Queue page is among the first results", (g) => g.slice(0, 3).includes("page:queue"));
    const row = pal(page).locator("[data-results] [data-command=queue]");
    assert((await row.locator(".row-kind").textContent()).trim() === "page", "the row says it is a page");
    assert(got[0] === "page:queue", `with no ticket named queue-something as an id, the page is first: ${JSON.stringify(got)}`);
    // The phone's measures: the field's text 16 px (no zoom on iOS), rows 48 px or more, nothing sideways, the bar out of the way.
    const m = await page.evaluate((PAL) => {
      const p = document.querySelector(PAL), f = p.querySelector("input[data-palette-input]"), top = document.querySelector("[data-surface=app-top]");
      return { font: parseFloat(getComputedStyle(f).fontSize), fieldH: f.getBoundingClientRect().height, fieldY: f.getBoundingClientRect().y,
        rows: [...p.querySelectorAll("[data-results] [data-kind]")].map((e) => e.getBoundingClientRect().height),
        chips: [...p.querySelectorAll("[data-kind-chip]")].map((e) => e.getBoundingClientRect().height),
        sideways: document.documentElement.scrollWidth > document.documentElement.clientWidth, typing: top.hasAttribute("data-typing"), bar: top.getBoundingClientRect().height };
    }, PAL);
    assert(m.font >= 16, `the field's text is 16 px or more: ${m.font}`);
    assert(m.fieldH >= 44, `the field is 44 px or more tall: ${m.fieldH}`);
    assert(m.rows.length > 0 && m.rows.every((h) => h >= 47.5), `every row is 48 px or more: ${m.rows}`);
    assert(m.chips.length === 4 && m.chips.every((h) => h >= 36), `four chips, 36 px or more: ${m.chips}`);
    assert(!m.sideways, "nothing scrolls sideways");
    assert(m.typing && m.bar === 0, `the app's bar is out of the way while the field is typed in: ${JSON.stringify(m)}`);
    await shot(page, "phone-search-queue");
    // What is left of the screen with a keyboard up (about 336 px of an 844 px phone): the field, the chips and the first rows.
    if (process.env.PAGES_SHOTS) {
      await page.setViewportSize({ width: 390, height: 508 });
      await field(page).fill("zimvar");
      await settled(page, "the three", all);
      await shot(page, "phone-search-keyboard-up");
      const fits = await page.evaluate((PAL) => [...document.querySelectorAll(PAL + " [data-results] [data-kind]")].filter((e) => e.getBoundingClientRect().bottom <= innerHeight).length, PAL);
      console.log(`     at 390 by 508 (a keyboard up) ${fits} rows are wholly in view`);
      await field(page).fill("queue");
      await settled(page, "the Queue page again", (g) => g[0] === "page:queue");
      await page.setViewportSize({ width: 390, height: 844 });
    }
    await page.keyboard.press("Enter");
    await eventually("enter opens the Queue page", async () => (await hash(page)) === "#/queue", 5_000);
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });

  await test("a_ticket_and_a_note_are_in_the_one_list_each_said_to_be_what_it_is", async () => {
    const { page, context, errors } = await open("#/search/zimvar");
    await settled(page, "the title's ticket, the body's ticket and the note, in one list", all);
    assert((await pal(page).locator("[data-results]").count()) === 1, "one list");
    assert((await field(page).inputValue()) === "zimvar", "the route's words are in the field");
    for (const [sel, word] of [[`[data-palette-hit="${titled}"]`, "ticket"], [`[data-search-hit="${bodied}"]`, "ticket"], [`[data-note-hit="${note.id}"]`, "note"]]) {
      const r = pal(page).locator(`[data-results] ${sel}`);
      assert((await r.count()) === 1, `${sel} is listed once`);
      assert((await r.locator(".row-kind").textContent()).trim() === word, `${sel} says it is a ${word}`);
    }
    const passage = (await pal(page).locator(`[data-search-hit="${bodied}"] [data-field=snippet]`).textContent()).trim();
    assert(passage.includes("zimvar wash"), `the body's ticket shows its passage: ${passage}`);
    assert((await pal(page).locator(`[data-note-hit="${note.id}"] [data-field=snippet] mark`).first().textContent()).toLowerCase() === "zimvar", "the note's passage marks the word");
    await shot(page, "desk-search-page");
    // A row opens what it names.
    await pal(page).locator(`[data-note-hit="${note.id}"]`).click();
    await eventually("the note opens", async () => (await hash(page)) === "#/note/" + note.id, 5_000);
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });

  await test("the_same_results_in_the_same_order_from_the_page_the_key_the_button_the_slash_and_the_sidebar", async () => {
    const { page, context } = await open("#/search/zimvar");
    const inPage = await settled(page, "#/search/zimvar", all);
    // ctrl+k on the search page puts the caret in the page's own field: no second one opens.
    await page.locator("body").click({ position: { x: 700, y: 880 } }).catch(() => {});
    await page.keyboard.press("Control+k");
    await eventually("ctrl+k focuses the page's field", async () => field(page).evaluate((e) => e === document.activeElement), 3_000);
    assert((await page.locator("input[data-palette-input]").count()) === 1, "one field on the search page");
    // The palette's key, on the board.
    await page.evaluate(() => (location.hash = "#/board"));
    await eventually("the board", async () => (await page.locator("[data-layout=board-frame]").count()) > 0 && (await pal(page).getAttribute("data-place")) == null, 8_000);
    await page.locator("body").click({ position: { x: 700, y: 880 } }).catch(() => {});
    await page.keyboard.press("Control+k");
    await field(page).waitFor();
    await page.keyboard.type("zimvar");
    const byKey = await settled(page, "ctrl+k on the board", all);
    await shot(page, "desk-search-over-board");
    await page.keyboard.press("Escape");
    await eventually("escape closes it", async () => (await field(page).count()) === 0, 3_000);
    // The bar's button, on the queue.
    await page.evaluate(() => (location.hash = "#/queue"));
    await eventually("the queue", async () => (await page.locator("[data-surface=queue-page]").count()) > 0, 8_000);
    await page.locator(`${BAR} [data-action="palette.open"]`).click();
    await field(page).waitFor();
    await page.keyboard.type("zimvar");
    const byButton = await settled(page, "the bar's button on the queue", all);
    await page.keyboard.press("Escape");
    await eventually("escape closes it", async () => (await field(page).count()) === 0, 3_000);
    // `/`, on the queue: no list there keeps it.
    await page.locator("body").click({ position: { x: 700, y: 880 } }).catch(() => {});
    await page.keyboard.press("/");
    await field(page).waitFor();
    assert((await field(page).inputValue()) === "", "the slash opens it and is not typed");
    await page.keyboard.type("zimvar");
    const bySlash = await settled(page, "the slash on the queue", all);
    await page.keyboard.press("Escape");
    // The sidebar's field: enter goes to the search page with the words.
    const side = page.locator(`${BAR} [data-form=search] input`);
    if (await side.count()) {
      await side.fill("zimvar");
      await side.press("Enter");
      await eventually("the sidebar's field opens the search page", async () => (await hash(page)) === "#/search/zimvar" && (await pal(page).getAttribute("data-place")) === "page", 8_000);
      const bySide = await settled(page, "from the sidebar", all);
      assert(JSON.stringify(bySide) === JSON.stringify(inPage), `the sidebar's: ${JSON.stringify(bySide)} vs ${JSON.stringify(inPage)}`);
    }
    for (const [name, got] of [["ctrl+k", byKey], ["the button", byButton], ["the slash", bySlash]]) assert(JSON.stringify(got) === JSON.stringify(inPage), `${name}: ${JSON.stringify(got)} vs the page's ${JSON.stringify(inPage)}`);
    await context.close();
  });

  await test("a_code_typed_loosely_is_the_first_result", async () => {
    const { page, context } = await open("#/search");
    const [epic, n] = [titled.slice(0, titled.lastIndexOf("-")), titled.slice(titled.lastIndexOf("-") + 1)];
    await field(page).fill(`${epic.toLowerCase()} ${n}`);
    const got = await settled(page, `${epic.toLowerCase()} ${n} names ${titled}`, (g) => g[0] === "ticket:" + titled);
    assert(got.filter((r) => r === "ticket:" + titled).length === 1, `listed once: ${JSON.stringify(got)}`);
    await page.keyboard.press("Enter");
    await eventually("enter opens it", async () => (await hash(page)).includes(titled), 5_000);
    await context.close();
  });

  await test("the_chips_narrow_the_one_list_by_kind_and_gt_still_says_pages_only", async () => {
    const { page, context } = await open("#/search/zimvar");
    await settled(page, "everything", all);
    const pressed = () => pal(page).locator("[data-kind-chip][aria-pressed=true]").getAttribute("data-kind-chip");
    assert((await pressed()) === "all", "All is the chip at first");
    await pal(page).locator("[data-kind-chip=note]").click();
    await settled(page, "notes alone", (g) => g.length > 0 && g.every((r) => r.startsWith("note:")) && g.includes("note:" + note.id));
    assert(await field(page).evaluate((e) => e === document.activeElement), "the caret is back in the field");
    await pal(page).locator("[data-kind-chip=ticket]").click();
    await settled(page, "tickets alone", (g) => g.length > 0 && g.every((r) => r.startsWith("ticket:")) && g.includes("ticket:" + titled) && g.includes("ticket:" + bodied));
    await pal(page).locator("[data-kind-chip=page]").click();
    await field(page).fill("que");
    await settled(page, "pages alone", (g) => g.length > 0 && g.every((r) => r.startsWith("page:")) && g.includes("page:queue"));
    await pal(page).locator("[data-kind-chip=all]").click();
    await field(page).fill(">que");
    await settled(page, "> says pages only", (g) => g.length > 0 && g.every((r) => r.startsWith("page:")) && g.includes("page:queue"));
    assert((await pressed()) === "page", "with > typed the Pages chip is the pressed one");
    await context.close();
  });

  await test("in_the_page_the_words_are_kept_in_the_address_and_back_returns_to_the_results", async () => {
    const { page, context } = await open("#/search");
    await field(page).fill("zimvar");
    await eventually("the address holds the words", async () => (await hash(page)) === "#/search/zimvar", 3_000);
    await settled(page, "the results", all);
    await pal(page).locator(`[data-palette-hit="${titled}"]`).click();
    await eventually("the ticket opens", async () => (await hash(page)).includes(titled), 5_000);
    await page.goBack();
    await eventually("back at the search", async () => (await hash(page)) === "#/search/zimvar", 5_000);
    await eventually("the field has the words again", async () => (await field(page).count()) === 1 && (await field(page).inputValue()) === "zimvar", 8_000);
    await settled(page, "the results again", all);
    // Clear empties the field and the address.
    await pal(page).locator("[data-action=clear]").click();
    await eventually("cleared", async () => (await field(page).inputValue()) === "" && (await hash(page)) === "#/search", 3_000);
    await context.close();
  });

  await test("the_slash_stays_the_lists_where_a_page_keeps_it", async () => {
    const { page, context } = await open("#/board");
    await eventually("the board", async () => (await page.locator("[data-layout=board-frame] .board-row").count()) > 0, 15_000);
    await page.locator("body").click({ position: { x: 700, y: 880 } }).catch(() => {});
    await page.keyboard.press("/");
    await eventually("the board's filter line has the caret", async () => page.evaluate(() => document.activeElement?.matches?.("[data-filter-input]") ?? false), 3_000);
    assert((await page.locator("input[data-palette-input]").count()) === 0, "the search did not open on the board's slash");
    await context.close();
  });

  await test("at_390_the_opened_search_fills_the_screen_and_closes_by_its_button", async () => {
    const { page, context, errors } = await phone("#/queue");
    await page.evaluate(() => document.querySelector("[data-surface=jump-palette-sv]") && null);
    await eventually("the queue's search is mounted", async () => (await page.locator(PAL).count()) === 1, 8_000);
    // The bar's jump button is under More on a phone.
    await page.locator(`${BAR} [data-action='pages.open']`).tap();
    await page.locator(`${BAR} [data-action="palette.open"]`).tap();
    await field(page).waitFor();
    await page.keyboard.type("zimvar");
    await settled(page, "the results", all);
    const m = await page.evaluate((PAL) => {
      const s = document.querySelector(PAL + " .palette-sheet").getBoundingClientRect(), c = document.querySelector(PAL + " [data-action=close]").getBoundingClientRect();
      return { x: s.x, y: s.y, w: s.width, h: s.height, vw: innerWidth, vh: innerHeight, close: { w: c.width, h: c.height },
        rows: [...document.querySelectorAll(PAL + " [data-results] [data-kind]")].map((e) => e.getBoundingClientRect().height) };
    }, PAL);
    assert(m.x === 0 && m.y === 0 && Math.abs(m.w - m.vw) < 1 && Math.abs(m.h - m.vh) < 1, `it fills the screen: ${JSON.stringify(m)}`);
    assert(m.close.w >= 44 && m.close.h >= 44, `its close button is 44 px or more: ${JSON.stringify(m.close)}`);
    assert(m.rows.every((h) => h >= 47.5), `rows 48 px or more: ${m.rows}`);
    await shot(page, "phone-search-over-queue");
    await pal(page).locator("[data-action=close]").tap();
    await eventually("closed", async () => (await field(page).count()) === 0, 3_000);
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });
  // A push replaces the whole interface: the pages the search sits on still draw, at a phone's width and a desk's.
  await test("with_the_one_search_on_them_the_board_a_ticket_a_note_the_queue_and_the_search_page_draw_at_390_and_1440", async () => {
    for (const [route, mark] of [["#/board", "[data-layout=board-frame] .board-row"], ["#/ticket/" + titled, "[data-surface=ticket-head], .ticket-head"], ["#/note/" + note.id, "[data-surface=editor-screen]"], ["#/queue", "[data-surface=queue-page]"], ["#/search/zimvar", `${PAL}[data-place=page] [data-results] [data-kind]`]]) {
      for (const width of [390, 1440]) {
        const { page, context, errors } = await open(route, { width, height: width === 390 ? 844 : 900, touch: width === 390 });
        const failed = [];
        page.on("console", (m) => { if (m.type() === "error" && /failed to mount/.test(m.text())) failed.push(m.text()); });
        await eventually(`${route} at ${width} draws ${mark}`, async () => (await page.locator(mark).count()) > 0, 20_000);
        await eventually(`${route} at ${width} holds one search`, async () => (await page.locator(PAL).count()) === 1, 10_000);
        await sleep(600);
        assert(errors.length === 0 && failed.length === 0, `${route} at ${width}: ${[...errors, ...failed].join("; ")}`);
        await shot(page, `draws-${route.split("/")[1]}-${width}`);
        await context.close();
      }
    }
  });
};

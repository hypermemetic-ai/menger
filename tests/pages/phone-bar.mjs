// APP-126: the phone's bar (ui/src/app-top.svelte at 720 px and narrower). The owner, 2026-12-03: "I also
// don't like the bottom menu"; 2026-12-04, of four kept drafts: "use A · floats, icons alone"; and then:
// "search can also be in the ...". The bar floats: inset from the left, right and bottom edges, the
// page's ground around it. Four places, icons alone, each named for a screen reader and at least 44 px
// both ways: Tickets, Notes, Queue, More. Search and Studio are under More, which lists every page with
// the tools under it; Search there opens what it opened from the bar. The bar says its own height
// (`--foot` on the root), so a page ends above it. While a field outside the bar is typed in on a touch
// screen the bar is out of the way (`[data-typing]`, `--foot` 0) and comes back when the field is left;
// with a mouse it stays. At 1440 the sidebar, pinned wide (APP-132: it is a rail otherwise), is as it was,
// Search and Studio in it.
// Run alone by `node tests/pages_browser.mjs --group phone-bar`.
//
// Marks: `[data-surface=app-top]` (`[data-typing]`, `[data-open]`), `.side-link`, `[data-action=pages.open]`,
// `[data-pages-menu]`, `[data-page=NAME]`.
import { browserSession } from "../../scripts/throwaway-login.mjs";

export default async (ctx) => {
  const { test, assert, eventually, sleep, browser, server, sy, fs, path } = ctx;
  const BAR = "[data-surface=app-top]";

  async function open(route, { width = 390, height = 844, touch = true } = {}) {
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
  const shot = async (page, name) => { if (process.env.PAGES_SHOTS) { await sleep(500); await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `${name}.png`) }); } };
  /** The bar and what is drawn in it, in the window. */
  const bar = (page) => page.evaluate((BAR) => {
    const box = (e) => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, r: r.right, b: r.bottom }; };
    const top = document.querySelector(BAR);
    const places = [...top.querySelectorAll(".side-main > .side-link, .side-main [data-action='pages.open']")].filter((e) => e.getClientRects().length)
      .map((e) => ({ name: (e.querySelector("span")?.textContent ?? "").trim(), href: e.getAttribute("href"), current: e.getAttribute("aria-current"), words: [...e.querySelectorAll("span")].some((s) => s.getBoundingClientRect().width > 2), ...box(e) }));
    const pageBox = document.querySelector("app-frame .frame-page");
    return { view: { w: innerWidth, h: innerHeight }, bar: box(top), typing: top.hasAttribute("data-typing"), places,
      foot: document.documentElement.style.getPropertyValue("--foot"), pad: parseFloat(getComputedStyle(document.body).paddingBottom),
      page: pageBox ? box(pageBox) : null, sideways: document.documentElement.scrollWidth > document.documentElement.clientWidth };
  }, BAR);

  await test("at_390_the_bar_floats_inset_with_four_icon_places_each_44_or_more", async () => {
    const { page, context, errors } = await open("#/board");
    const x = await bar(page);
    await shot(page, "phone-bar-board");
    assert(x.places.map((p) => p.name).join(",") === "Tickets,Notes,Queue,More", `the four places, in order: ${JSON.stringify(x.places.map((p) => p.name))}`);
    for (const p of x.places) {
      assert(p.w >= 44 && p.h >= 44, `${p.name} is at least 44 by 44: ${p.w}x${p.h}`);
      assert(!p.words, `${p.name} is an icon alone, its word kept for a screen reader`);
      assert(p.x >= x.bar.x && p.r <= x.bar.r + 0.5 && p.y >= x.bar.y && p.b <= x.bar.b + 0.5, `${p.name} lies inside the bar`);
    }
    assert(x.bar.x >= 8 && x.view.w - x.bar.r >= 8 && x.view.h - x.bar.b >= 4, `inset from the left, right and bottom edges: ${JSON.stringify(x.bar)}`);
    assert(x.bar.h >= 44 && x.bar.h <= 56, `one row tall: ${x.bar.h}`);
    assert(x.places.find((p) => p.name === "Tickets").current === "page", "the board's place is the current one");
    // The page ends above the bar: the bar says its height, and the body keeps that much under the page.
    assert(/^calc\(60px/.test(x.foot) && x.pad === 60, `--foot is the bar's 60 px and the body keeps it: ${x.foot}, ${x.pad}`);
    assert(x.view.h - x.pad <= x.bar.y, `the bar lies wholly in the room kept for it: ${JSON.stringify({ pad: x.pad, bar: x.bar })}`);
    assert(!x.sideways, "nothing scrolls sideways");
    assert((await page.locator(`${BAR} .side-link[href='#/search']`).isVisible()) === false && (await page.locator(`${BAR} .side-link[href='#/studio']`).isVisible()) === false, "Search and Studio are not on the bar");
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });

  await test("at_390_a_place_goes_there_and_becomes_the_current_one", async () => {
    const { page, context } = await open("#/board");
    for (const [href, name] of [["#/queue", "Queue"], ["#/", "Notes"], ["#/board", "Tickets"]]) {
      await page.locator(`${BAR} .side-link[href='${href}']`).tap();
      await eventually(`${name} is where we are`, async () => (await page.evaluate(() => location.hash || "#/")) === href && (await bar(page)).places.find((p) => p.name === name)?.current === "page");
    }
    await context.close();
  });

  await test("at_390_more_lists_every_page_and_search_and_studio_are_reached_from_it", async () => {
    const { page, context } = await open("#/board");
    const more = page.locator(`${BAR} [data-action='pages.open']`);
    await more.tap();
    const menu = page.locator("[data-pages-menu]");
    await menu.waitFor();
    await shot(page, "phone-bar-more");
    assert((await more.getAttribute("aria-expanded")) === "true", "More says it is open");
    for (const name of ["search", "studio", "queue", "board"]) assert((await menu.locator(`[data-page='${name}']`).count()) === 1, `${name} is listed under More`);
    const row = await menu.locator("[data-page='search']").evaluate((e) => e.offsetHeight); // its laid-out height: the menu scales in as it opens
    assert(row >= 44, `a page's row is at least 44 px: ${row}`);
    // The tools are under the list: the note window, the jump, the theme, the count.
    assert(await page.locator(`${BAR} [data-action='note.open']`).isVisible(), "the note button is under More");
    // Search, from More: the search page, as its place on the bar opened.
    await menu.locator("[data-page='search']").scrollIntoViewIfNeeded();
    await menu.locator("[data-page='search']").tap();
    await eventually("the search page", async () => (await page.evaluate(() => location.hash)) === "#/search" && (await page.locator("app-frame [data-slot=page][data-component=page-search]").count()) === 1);
    await eventually("More closed by going", async () => (await menu.count()) === 0);
    // Opened again, Escape closes it and nothing went anywhere.
    await more.tap();
    await menu.waitFor();
    await page.keyboard.press("Escape");
    await eventually("Escape closes More", async () => (await menu.count()) === 0);
    assert((await page.evaluate(() => location.hash)) === "#/search", "Escape went nowhere");
    await context.close();
  });

  await test("on_a_touch_screen_the_bar_is_out_of_the_way_while_a_field_is_typed_in_and_comes_back", async () => {
    const id = sy("notes", "create", "--title", "A note to type in", "--body", "@" + (() => { const f = path.join(path.dirname(ctx.session), "phone-bar-note.md"); fs.writeFileSync(f, "Some words.\n"); return f; })()).find((e) => e.type === "created").note.id;
    const { page, context } = await open(`#/note/${id}`);
    const field = page.locator("[data-surface=editor-body] [contenteditable=true]").first();
    await field.waitFor({ timeout: 15_000 });
    let x = await bar(page);
    assert(!x.typing && x.bar.h >= 44, `the bar is there before a field is touched: ${JSON.stringify(x.bar)}`);
    await field.tap();
    await eventually("the bar is out of the way", async () => { const y = await bar(page); return y.typing && y.bar.h === 0 && y.foot === "0px" && y.pad === 0; });
    await shot(page, "phone-bar-typing");
    await page.evaluate(() => document.activeElement?.blur());
    await eventually("the bar is back", async () => { const y = await bar(page); return !y.typing && y.bar.h >= 44 && /^calc\(60px/.test(y.foot); });
    await context.close();
    // With a mouse there is no keyboard to make room for: the bar stays.
    const desk = await open(`#/note/${id}`, { touch: false });
    await desk.page.locator("[data-surface=editor-body] [contenteditable=true]").first().click();
    await sleep(300);
    x = await bar(desk.page);
    assert(!x.typing && x.bar.h >= 44, `with a mouse the bar stays while typing: ${JSON.stringify(x.bar)}`);
    await desk.context.close();
  });

  await test("at_390_every_page_of_the_bar_draws_above_it", async () => {
    for (const route of ["#/board", "#/", "#/queue", "#/search"]) {
      const { page, context, errors } = await open(route);
      const x = await bar(page);
      assert(x.page && x.page.b <= x.bar.y + 0.5, `${route}: the page ends above the bar: ${JSON.stringify({ page: x.page, bar: x.bar })}`);
      assert(!x.sideways && errors.length === 0, `${route}: nothing sideways, no page error (${errors.join("; ")})`);
      await context.close();
    }
  });

  // APP-132: the sidebar is a rail unless the reader pinned it wide; pinned, it is what it was.
  await test("at_1440_the_sidebar_is_as_it_was_search_and_studio_in_it", async () => {
    const { page, context, errors } = await open("#/board", { width: 1440, height: 900, touch: false });
    await page.evaluate(() => localStorage.setItem("menger.side", "wide"));
    await page.reload();
    await page.locator(`${BAR}[data-side=wide]`).waitFor({ timeout: 30_000 });
    await eventually("the board, drawn again", async () => (await page.locator("app-frame [data-slot=page] > *").count()) > 0 && (await page.locator("app-frame .frame-status").count()) === 0, 20_000);
    const x = await bar(page);
    await shot(page, "phone-bar-1440");
    assert(x.bar.x === 0 && x.bar.y === 0 && x.bar.w === 224 && x.bar.h === 900, `the sidebar, the window's height at the left: ${JSON.stringify(x.bar)}`);
    assert(x.places.map((p) => p.name).join(",") === "Tickets,Notes,Queue,Search,Studio,More" && x.places.every((p) => p.words), `six places with their words: ${JSON.stringify(x.places.map((p) => p.name))}`);
    assert(x.foot === "" && x.pad === 0, `no room kept under the page: ${x.foot}, ${x.pad}`);
    assert((await page.locator("app-frame [data-slot=page][data-component=board-frame]").count()) === 1, "the board is the page");
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });
};

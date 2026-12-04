// APP-132: the app's sidebar (ui/src/app-top.svelte, from 721 px). The owner, 2026-12-04: "sidebars generally
// neex to be custom and really tiny or hidden". A reader who has chosen nothing gets a 48 px rail of icons and
// the page has the rest. The rail's control, or ctrl+\, opens the sidebar to its full width over the page:
// nothing of the page moves. Escape, a press outside or going somewhere closes it; `keep open` pins it beside
// the page, as it was before this change, and the pin is this browser's (`menger.side` = `wide`). A page says
// its sidebar on the bus (`side.page`): a note with live pages asks for none, and one control at the top left
// corner brings it back over the note; the board says its tree and a ticket its sections, drawn under the
// places while the bar is open, in the same element. The phone's bar is not this file's (phone-bar.mjs).
// Run alone by `node tests/pages_browser.mjs --group sidebar`.
//
// Marks: `[data-surface=app-top]` (`[data-side=rail|wide|none]`, `[data-over]`, `[data-thin]`),
// `[data-action=side.fold]`, `[data-action=side.pin]`, `[data-action=side.show]`, `[data-field=own]`
// (`[data-slot=own][data-component]`), `.side-link`.
import { browserSession } from "../../scripts/throwaway-login.mjs";

export default async (ctx) => {
  const { test, assert, eventually, sleep, browser, server, sy, fs, path, session } = ctx;
  const BAR = "[data-surface=app-top]";
  const file = (name, text) => { const f = path.join(path.dirname(session), name); fs.writeFileSync(f, text); return "@" + f; };

  async function open(route, { width = 1440, height = 900, side = null } = {}) {
    const context = await browser.newContext({ viewport: { width, height } });
    await context.addCookies((await browserSession(server.origin, "owner")).cookies);
    if (side) await context.addInitScript((v) => { if (!sessionStorage.getItem("app132.set")) { localStorage.setItem("menger.side", v); sessionStorage.setItem("app132.set", "1"); } }, side);
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(`${server.origin}/app/${route}`);
    await drawn(page);
    return { context, page, errors };
  }
  const drawn = async (page) => {
    await page.locator(BAR).waitFor({ state: "attached", timeout: 30_000 });
    await eventually("the page, drawn", async () => (await page.locator("app-frame [data-slot=page] > *").count()) > 0 && (await page.locator("app-frame .frame-status").count()) === 0, 20_000);
  };
  const shot = async (page, name) => { if (process.env.PAGES_SHOTS) { await sleep(500); await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `${name}.png`) }); } };
  /** The sidebar and the page beside it, in the window. */
  const look = (page) => page.evaluate((BAR) => {
    const box = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, r: r.right, b: r.bottom }; };
    const top = document.querySelector(BAR);
    const seen = (e) => !!e && e.getClientRects().length > 0 && getComputedStyle(e).visibility !== "hidden" && e.getBoundingClientRect().width > 0;
    const places = [...top.querySelectorAll(".side-main > .side-link, .side-main [data-action='pages.open']")]
      .map((e) => ({ name: (e.querySelector("span")?.textContent ?? "").trim(), seen: seen(e), words: [...e.querySelectorAll("span")].some((s) => getComputedStyle(s).opacity !== "0" && s.getBoundingClientRect().width > 2), ...box(e) }));
    return { side: top.dataset.side, over: top.hasAttribute("data-over"), thin: top.hasAttribute("data-thin"), bar: box(top), places,
      fold: box(top.querySelector("[data-action='side.fold']")), foldSeen: seen(top.querySelector("[data-action='side.fold']")),
      pin: seen(top.querySelector("[data-action='side.pin']")), edge: box(top.querySelector("[data-action='side.show']")),
      tools: seen(top.querySelector(".side-tools")), search: seen(top.querySelector(".top-search input")),
      own: top.querySelector("[data-field=own] [data-slot=own]")?.dataset.component ?? null,
      pad: parseFloat(getComputedStyle(document.body).paddingLeft), page: box(document.querySelector("app-frame .frame-page")),
      kept: localStorage.getItem("menger.side"), hash: location.hash,
      sideways: document.documentElement.scrollWidth > document.documentElement.clientWidth };
  }, BAR);
  /** Waits out the bar's width transition. */
  const settled = async (page, w) => eventually(`the bar is ${w} px wide`, async () => Math.abs((await look(page)).bar.w - w) < 0.6, 4_000);
  const mark = (page) => page.evaluate((BAR) => { document.querySelector(BAR).__app132 = true; }, BAR);
  const same = (page) => page.evaluate((BAR) => document.querySelector(BAR).__app132 === true, BAR);

  const id = sy("tickets", "create", "--epic", "SIDE", "--kind", "scope", "--title", "A ticket with sections", "--body",
    file("sidebar-ticket.md", "# A ticket with sections\n\n## Why\n\nBecause.\n\n## Requirements\n\n### Requirement: The kiln can be paused\n\nThe kiln SHALL pause.\n\n#### Scenario: paused\n\n- **WHEN** pause is pressed\n- **THEN** it pauses\n\n## Tasks\n\n- [ ] 1. Pause it\n")).find((e) => e.ticket).ticket.id;

  await test("the_board_at_1440_has_a_rail_and_the_sidebar_opens_over_it_without_moving_a_row", async () => {
    const { page, context, errors } = await open("#/board");
    let x = await look(page);
    await shot(page, "sidebar-rail-1440");
    assert(x.side === "rail" && !x.over && x.kept == null, `a reader who chose nothing has the rail: ${JSON.stringify([x.side, x.over, x.kept])}`);
    assert(x.bar.x === 0 && x.bar.w === 48 && x.bar.h === 900, `the rail is 48 px at the left, the window's height: ${JSON.stringify(x.bar)}`);
    assert(x.pad === 48 && x.page.x === 48 && Math.abs(x.page.r - 1440) < 1, `the board has the rest of the width: ${JSON.stringify({ pad: x.pad, page: x.page })}`);
    assert(x.places.map((p) => p.name).join(",") === "Tickets,Notes,Queue,Search,Studio,More", `six places: ${JSON.stringify(x.places.map((p) => p.name))}`);
    for (const p of x.places) assert(p.seen && !p.words && p.w >= 44 && p.h >= 44 && p.r <= 48.5, `${p.name} is an icon alone, 44 px or more, inside the rail: ${JSON.stringify(p)}`);
    assert(x.foldSeen && x.fold.w >= 44 && x.fold.h >= 44, `the control is 44 px or more: ${JSON.stringify(x.fold)}`);
    assert(!x.tools && !x.search && !x.pin && x.own == null, "the rail draws no tools, no search, no pin and nothing of the page's");
    const row = page.locator("app-frame [data-slot=main] [data-id]").first();
    await row.waitFor({ timeout: 20_000 });
    const before = await row.boundingBox();
    await page.locator(`${BAR} [data-action='side.fold']`).click();
    await settled(page, 224);
    x = await look(page);
    await shot(page, "sidebar-over-1440");
    assert(x.side === "rail" && x.over && !x.thin, `it is open over the page: ${JSON.stringify([x.side, x.over, x.thin])}`);
    assert(x.pad === 48 && x.page.x === 48, `the page did not move: ${JSON.stringify({ pad: x.pad, page: x.page })}`);
    const after = await row.boundingBox();
    assert(before.x === after.x && before.y === after.y && before.width === after.width, `no row moved: ${JSON.stringify({ before, after })}`);
    assert(x.places.every((p) => p.words) && x.tools && x.search && x.pin, "open, it has its words, its search, its tools and the pin");
    assert(x.kept == null, "opening it over the page keeps nothing");
    // A press outside closes it.
    await page.mouse.click(900, 860);
    await settled(page, 48);
    x = await look(page);
    assert(!x.over && x.side === "rail" && x.hash === "#/board", `a press outside closes it: ${JSON.stringify([x.side, x.over, x.hash])}`);
    assert(!x.sideways && errors.length === 0, `nothing sideways, no page error: ${errors.join("; ")}`);
    await context.close();
  });

  await test("escape_closes_the_opened_sidebar_and_nothing_else_happens", async () => {
    // On a ticket Escape goes to the board: with the sidebar open over the ticket it closes the sidebar alone.
    const { page, context } = await open(`#/ticket/${id}`);
    await page.locator("[data-surface=ticket-page]").waitFor({ timeout: 20_000 });
    const at = (await look(page)).hash;
    await page.locator(`${BAR} [data-action='side.fold']`).click();
    await settled(page, 224);
    await page.keyboard.press("Escape");
    await settled(page, 48);
    await sleep(300);
    let x = await look(page);
    assert(!x.over && x.hash === at, `Escape closed it and went nowhere: ${JSON.stringify([x.over, x.hash, at])}`);
    // The key opens it and closes it; with the sidebar closed Escape is the page's again.
    await page.keyboard.press("Control+\\");
    await settled(page, 224);
    assert((await look(page)).over, "ctrl+\\ opens it");
    await page.keyboard.press("Control+\\");
    await settled(page, 48);
    assert(!(await look(page)).over, "ctrl+\\ closes it");
    await page.keyboard.press("Escape");
    await eventually("Escape is the ticket's again", async () => (await look(page)).hash === "#/board");
    await context.close();
  });

  await test("pinned_open_it_is_beside_the_page_and_stays_so_after_a_reload", async () => {
    const { page, context } = await open("#/board");
    await page.locator(`${BAR} [data-action='side.fold']`).click();
    await settled(page, 224);
    await page.locator(`${BAR} [data-action='side.pin']`).click();
    await eventually("pinned", async () => { const x = await look(page); return x.side === "wide" && !x.over && x.pad === 224 && x.kept === "wide"; });
    await page.reload();
    await drawn(page);
    await settled(page, 224);
    let x = await look(page);
    await shot(page, "sidebar-pinned-1440");
    assert(x.side === "wide" && !x.over && x.pad === 224 && x.page.x === 224 && x.bar.w === 224, `after a reload it is open beside the page: ${JSON.stringify({ side: x.side, pad: x.pad, page: x.page, bar: x.bar })}`);
    assert(x.places.every((p) => p.words) && x.tools && x.search && !x.pin, "as before this change: words, search, tools");
    // Pinned, a press on the page and Escape leave it; going somewhere leaves it.
    await page.mouse.click(900, 860);
    await page.locator(`${BAR} .side-link[href='#/queue']`).click();
    await eventually("the queue", async () => (await look(page)).hash === "#/queue");
    await sleep(400);
    x = await look(page);
    assert(x.side === "wide" && x.bar.w === 224 && x.pad === 224, `pinned, it stays through a press outside and a change of page: ${JSON.stringify([x.side, x.bar.w, x.pad])}`);
    // Its control folds it to the rail, and that is kept.
    await page.locator(`${BAR} [data-action='side.fold']`).click();
    await settled(page, 48);
    x = await look(page);
    assert(x.side === "rail" && !x.over && x.pad === 48 && x.kept === "thin", `folded by its control: ${JSON.stringify([x.side, x.over, x.pad, x.kept])}`);
    await context.close();
  });

  await test("a_note_with_live_pages_has_no_sidebar_and_one_control_brings_it_back", async () => {
    const plain = sy("notes", "create", "--title", "A plain note", "--body", file("sidebar-plain.md", "Some words.\n")).find((e) => e.note).note.id;
    const note = sy("notes", "create", "--title", "A desk of pages", "--body", file("sidebar-note.md", "# A desk of pages\n\nSome words about the pages.\n")).find((e) => e.note).note.id;
    const set = sy("notes", "props", "--id", note, "--patch", file("sidebar-canvas.json", JSON.stringify({ "menger.canvas": { frames: [{ id: "phone", route: "#/queue", x: 26, y: 96, w: 390, h: 844 }] } })));
    assert(set.some((e) => e.slot), "the note has a desk: " + (set[0]?.message ?? "no slot"));
    // Pinned wide elsewhere: the note still asks for none.
    const { page, context, errors } = await open(`#/note/${note}`, { side: "wide" });
    await eventually("no sidebar", async () => { const x = await look(page); return x.side === "none" && x.bar.w === 0 && x.pad === 0; }, 20_000);
    await page.locator("[data-slot=live-canvas]").waitFor({ timeout: 20_000 });
    let x = await look(page);
    await shot(page, "sidebar-none-1440");
    assert(x.page.x === 0 && Math.abs(x.page.r - 1440) < 1, `the note and its desk have the whole window: ${JSON.stringify(x.page)}`);
    assert(x.places.every((p) => !p.seen) && !x.foldSeen && !x.tools, "nothing of the sidebar is drawn");
    assert(x.edge && x.edge.x === 0 && x.edge.y === 0 && x.edge.w >= 44 && x.edge.h >= 44 && x.edge.w <= 48, `one control at the corner, 44 px: ${JSON.stringify(x.edge)}`);
    const list = await page.locator("[data-surface=editor-screen] [data-field=notes]").boundingBox();
    assert(list.x + list.width <= 0.5, `the notes list is not drawn: ${JSON.stringify(list)}`);
    const text = page.locator("[data-surface=editor-screen] .note-col").first();
    const before = await text.boundingBox();
    await page.locator(`${BAR} [data-action='side.show']`).click();
    await settled(page, 224);
    x = await look(page);
    await shot(page, "sidebar-none-over-1440");
    assert(x.side === "none" && x.over && x.pad === 0 && x.places.every((p) => p.seen && p.words) && x.tools && !x.pin && !x.edge, `it is back, over the note: ${JSON.stringify([x.side, x.over, x.pad, x.pin])}`);
    const after = await text.boundingBox();
    assert(before.x === after.x && before.width === after.width, "the note did not move");
    await page.keyboard.press("Escape");
    await settled(page, 0);
    x = await look(page);
    assert(x.side === "none" && !x.over && x.edge && x.hash === `#/note/${note}`, "Escape closes it and the control is back");
    // The key does what the control does; a place in it goes there, and the next page has its sidebar as pinned.
    await page.keyboard.press("Control+\\");
    await settled(page, 224);
    await page.locator(`${BAR} .side-link[href='#/queue']`).click();
    await eventually("the queue, with the sidebar as pinned", async () => { const y = await look(page); return y.hash === "#/queue" && y.side === "wide" && y.pad === 224; });
    // A note with no desk has the sidebar.
    await page.evaluate((h) => (location.hash = h), `#/note/${plain}`);
    await eventually("a plain note has the sidebar", async () => { const y = await look(page); return y.hash === `#/note/${plain}` && y.side === "wide" && y.bar.w === 224; });
    await page.evaluate((h) => (location.hash = h), `#/note/${note}`);
    await eventually("and the desk has none again", async () => { const y = await look(page); return y.side === "none" && y.bar.w === 0 && y.pad === 0; });
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });

  await test("the_board_says_its_tree_and_a_ticket_its_sections_in_the_same_element", async () => {
    const { page, context, errors } = await open("#/board", { side: "wide" });
    await mark(page);
    const own = page.locator(`${BAR} [data-field=own]`);
    await eventually("the board's own is its tree", async () => (await look(page)).own === "nav-tree-sv" && (await own.locator("[role=tree], [role=treeitem]").count()) > 0, 20_000);
    await shot(page, "sidebar-own-board");
    const box = await own.boundingBox(), bar = (await look(page)).bar;
    assert(box.x >= 0 && box.x + box.width <= bar.r + 0.5 && box.height > 40, `the tree lies inside the sidebar: ${JSON.stringify({ box, bar })}`);
    await page.evaluate((h) => (location.hash = h), `#/ticket/${id}`);
    await eventually("the ticket's own is its sections", async () => (await look(page)).own === "spec-outline" && (await own.locator("[data-surface=spec-outline]").count()) === 1, 20_000);
    await eventually("the outline names the requirement", async () => /The kiln can be paused/.test(await own.innerText()), 20_000);
    await shot(page, "sidebar-own-ticket");
    assert(await same(page), "the sidebar is the same element");
    // A page that says nothing holds nothing.
    await page.evaluate(() => (location.hash = "#/queue"));
    await eventually("the queue's sidebar holds nothing of its own", async () => { const x = await look(page); return x.hash === "#/queue" && x.own == null; });
    assert(await same(page), "the sidebar is the same element still");
    // Folded to the rail, the page's own is not drawn; opened over the page, it is.
    await page.evaluate(() => (location.hash = "#/board"));
    await eventually("the board again", async () => (await look(page)).own === "nav-tree-sv");
    await page.locator(`${BAR} [data-action='side.fold']`).click();
    await settled(page, 48);
    assert((await look(page)).own == null, "the rail draws nothing of the page's");
    await page.locator(`${BAR} [data-action='side.fold']`).click();
    await settled(page, 224);
    await eventually("opened over the board, its tree", async () => (await look(page)).own === "nav-tree-sv" && (await own.locator("[role=tree], [role=treeitem]").count()) > 0);
    assert(errors.length === 0, `no page error: ${errors.join("; ")}`);
    await context.close();
  });

  await test("with_the_rail_every_page_draws_at_1440_1024_and_800", async () => {
    const note = sy("notes", "create", "--title", "Widths", "--body", file("sidebar-widths.md", "Some words.\n")).find((e) => e.note).note.id;
    for (const width of [1440, 1024, 800]) {
      for (const route of ["#/board", `#/ticket/${id}`, `#/note/${note}`, "#/queue", "#/search"]) {
        const { page, context, errors } = await open(route, { width, height: 800 });
        await sleep(600);
        const x = await look(page);
        await shot(page, `sidebar-${route.split("/")[1] || "home"}-${width}`);
        assert(x.side === "rail" && x.bar.w === 48 && x.pad === 48 && x.page.x === 48 && Math.abs(x.page.r - width) < 1, `${route} at ${width}: the rail, and the page has the rest: ${JSON.stringify({ side: x.side, bar: x.bar, page: x.page })}`);
        assert(!x.sideways && errors.length === 0, `${route} at ${width}: nothing sideways, no page error (${errors.join("; ")})`);
        await context.close();
      }
    }
  });
};

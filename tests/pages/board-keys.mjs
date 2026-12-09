// SURFACE-2: the app's top and the board's keys — `node tests/pages_browser.mjs --group board-keys`.
//
// The Svelte board (owner, 2026-10-30: the default, `#/`): board-frame's sections.
//
// Marks:
//   [data-layout=board-frame][data-slot=top] app-top   `[data-surface=app-top]`, `[data-field=health]` (`[data-health-count]`, live;
//                       V2-25: no `[data-field=epic]` — the switcher went with the `epics` activation),
//                       `[data-form=search] input` (enter → #/search/:q); STUDIO-30: `[data-pages]`, the pages dropdown —
//                       `[data-action="pages.open"]` (its toggle, `[data-pages-here]` the page you are on), open:
//                       `[data-pages-menu]` with `input[data-pages-filter]` and `[data-page=<name>]` (href the pattern,
//                       `[data-active]` the arrows' option, `aria-current=page` the one you are on);
//                       `[data-action="palette.open"]` (emits palette.open); STUDIO-11: for an editor
//                       (auth.requires ui.author, held on *) `[data-action="page.edit"]` — the pencil, ctrl+e —
//                       to /studio/#/page/<the hash, encodeURIComponent'd>; a viewer has neither
//   board-rows-sv       `.board-row[data-id]` with `[data-selected]` (one) and `[data-checked]` (any), the check
//                       box `[data-check=<id>]` (`[data-action=check]`), `[data-field=checked]` (how many)
//   keys-help           `[data-surface=keys-help]` (the `keys` section) with `[data-chord]` rows; it says what it
//                       heard on the bus: `data-selected-ids` (board.selected's ids, comma-joined) and
//                       `data-focus` (board.focus's id)
//   the host's overlay  `[data-engine-keys]` (FRAME-36), `[data-component=board-rows-sv]`, `[data-chord]`
//
// The keys are FRAME-36's: a window listener the test adds before the page's
// scripts (an init script) records each press and reads `defaultPrevented`
// after the host had it; a document listener says whether it reached the page.
import { browserSession, devPrincipal } from "../../scripts/throwaway-login.mjs";

/** A token's light and dark values as the page computes them (`rgb(r, g, b)`), read from ui/theme.toml. */
function themeRgb(fs, path, token) {
  const toml = fs.readFileSync(path.join(path.dirname(new URL(import.meta.url).pathname), "../../ui/theme.toml"), "utf8");
  const m = new RegExp(`^"${token}"\\s*=\\s*\\['(#[0-9a-f]{6})',\\s*'(#[0-9a-f]{6})'`, "mi").exec(toml);
  if (!m) throw new Error(`ui/theme.toml has no ${token}`);
  const rgb = (h) => `rgb(${parseInt(h.slice(1, 3), 16)}, ${parseInt(h.slice(3, 5), 16)}, ${parseInt(h.slice(5, 7), 16)})`;
  return { light: rgb(m[1]), dark: rgb(m[2]) };
}

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, marked, sameDocument, sy, main, section, boardUp, BOARDS, server, path, fs, ticketAt } = ctx;
  const B = BOARDS.sv;

  const SPY = () => {
    window.__keys = [];
    addEventListener(
      "keydown",
      (e) => {
        const rec = { key: e.key, ctrl: e.ctrlKey, prevented: null, reached: false };
        window.__keys.push(rec);
        setTimeout(() => (rec.prevented = e.defaultPrevented), 0);
      },
      true,
    );
    document.addEventListener("keydown", () => {
      const r = window.__keys.at(-1);
      if (r) r.reached = true;
    }, true);
  };

  /** The board, with the spy in before the page's scripts, focus on the board's head (no input). */
  // SHELL.176-3: the unfiltered board (`#/board` is Recent now, its filter in the line).
  async function board(route = `#/f/${encodeURIComponent("· order code")}`) {
    const { context, page, seen } = await openPage(route);
    await context.addInitScript(SPY);
    await page.reload();
    await boardUp(page, B);
    await calm(page);
    return { context, page, seen };
  }
  /** Focus off every field: a click on the board's head. */
  const calm = (page) => main(page, B).locator(".board-head").click({ timeout: 2000 });
  const lastKey = async (page) => {
    await sleep(30);
    return page.evaluate(() => window.__keys.at(-1));
  };
  const rows = (page) => main(page, B).locator(".board-row[data-id]");
  const ids = (page) => rows(page).evaluateAll((els) => els.map((e) => e.getAttribute("data-id")));
  const selected = (page) => main(page, B).locator(".board-row[data-selected]").evaluateAll((els) => els.map((e) => e.getAttribute("data-id")));
  const checked = (page) => main(page, B).locator(".board-row[data-checked]").evaluateAll((els) => els.map((e) => e.getAttribute("data-id")));
  const layoutSays = (page, attr) => section(page, B, "keys").locator("[data-surface=keys-help]").getAttribute(attr);
  const hash = (page) => page.evaluate(() => location.hash);
  // APP-120: the top is app-frame's `top` section (app-top), around every page of the frame, the board's among them.
  const top = (page) => page.locator("app-frame [data-slot=top][data-here] [data-surface=app-top]");

  await test("the_top_shows_the_health_and_no_epic", async () => {
    const health = () => sy("tickets", "health").find((e) => e.type === "health").ticket_count;
    const { page } = await board();
    const t = top(page);
    await eventually("app-top is drawn in the layout's top section", async () => (await t.count()) === 1, 5_000);
    // V2-25: no epic switcher — the board is the organization's whole set.
    assert((await t.locator("[data-field=epic]").count()) === 0, "no epic field in the top");
    const n0 = health();
    const shown = async () => Number((await t.locator("[data-field=health] [data-health-count]").textContent()).replace(/[^0-9]/g, ""));
    await eventually(`the health says ${n0}`, async () => (await shown()) === n0, 5_000);
    // STUDIO-30: the fixed links went for the pages dropdown; it says the board, and lists the board's pages.
    assert((await t.locator("[data-link]").count()) === 0, "STUDIO-30: no fixed links");
    assert((await t.locator("[data-pages-here]").textContent()).trim() === "board", "the dropdown says the board");
    await t.locator('[data-action="pages.open"]').click();
    await eventually("the dropdown lists the board's pages", async () => (await t.locator("[data-page]").count()) >= 6, 5_000);
    for (const [link, href] of [["board", "#/board"], ["queue", "#/queue"], ["ready", "#/ready"], ["waves", "#/waves"], ["filters", "#/filters"], ["new", "#/new"]]) {
      assert((await t.locator(`[data-page="${link}"]`).getAttribute("href")) === href, `the ${link} page is ${href}`);
    }
    assert((await t.locator('[data-page="me"]').count()) === 0, "V2-25: no me page");
    assert((await t.locator('[data-page="board"]').getAttribute("aria-current")) === "page", "the board is the current page");
    await page.keyboard.press("Escape");
    await eventually("escape closes the dropdown", async () => (await t.locator("[data-pages-menu]").count()) === 0, 2_000);
    await t.locator('[data-action="palette.open"]').click();
    await eventually("the palette's button opens the palette (palette.open on the bus)", async () => (await section(page, B, "palette").locator("input[data-palette-input]").count()) === 1, 2_000);
    await page.keyboard.press("Escape");
    await eventually("escape closes it", async () => (await section(page, B, "palette").locator("input[data-palette-input]").count()) === 0, 2_000);

    // Live: a ticket made elsewhere is counted, one deleted is taken off.
    const epic = ctx.extentsNow()[0].epic;
    const [made] = sy("tickets", "create", "--epic", epic, "--title", "the top's kettle");
    assert(made?.ticket?.id, `made: ${JSON.stringify(made)}`);
    await eventually(`the health counts the new ticket (${n0 + 1})`, async () => (await shown()) === n0 + 1, 5_000);
    sy("tickets", "delete", "--ids", made.ticket.id, "--message", "the top's test");
    await eventually(`the health takes the deleted one off (${n0})`, async () => (await shown()) === n0, 5_000);
    assert(health() === n0, "the service agrees");

    // Dark, once: the top on --panel's dark value.
    const bg = (theme) => page.evaluate((theme) => {
      document.documentElement.dataset.theme = theme;
      return getComputedStyle(document.querySelector("[data-surface=app-top]")).backgroundColor;
    }, theme);
    // The values are ui/theme.toml's (the margin redesign moved --panel).
    const panel = themeRgb(fs, path, "--panel");
    assert((await bg("light")) === panel.light, `light: the top on --panel (${panel.light})`);
    assert((await bg("dark")) === panel.dark, `dark: the top on --panel's dark (${panel.dark})`);
    const help = page.locator("[data-surface=keys-help]");
    assert((await help.locator("[data-chord]").count()) >= 8, "keys-help lists the board's chords at the nav's foot");
  });

  // SHELL.176-9: the count is a link to the board (owner, 2026-11-17: "we need the ticket count to open the tickets").
  await test("the_ticket_count_opens_the_board", async () => {
    const { page } = await openPage("#/queue");
    const health = page.locator("[data-surface=app-top] a[data-field=health]");
    await eventually("the count is a link in the top", async () => (await health.count()) === 1, 5_000);
    assert((await health.getAttribute("href")) === "#/board", "it names the board");
    await health.click();
    await eventually("the board opens", async () => (await hash(page)) === "#/board", 5_000);
    // `#/board` is Recent (SHELL.176-3), which a throwaway's seed may leave empty: the board's frame is the proof.
    await eventually("the board's frame is drawn", async () => (await main(page, B).count()) === 1, 5_000);
    assert((await top(page).locator("[data-pages-here]").textContent()).trim() === "board", "the top says the board");
  });

  // STUDIO-30: every argument-free page in one dropdown, read live from the routes.
  await test("the_top_lists_every_page_live", async () => {
    // What the live bundle routes (ui/routes.json, no row over it yet): no `:param`, no `#/rhx/` or `#/sv/`
    // alias, one entry per component; the board's pages first, then the rest by name.
    const ui = path.join(path.dirname(new URL(import.meta.url).pathname), "../../ui");
    const routes = JSON.parse(fs.readFileSync(path.join(ui, "routes.json"), "utf8"));
    // APP-120: a route to app-frame draws the page app-frame's route→page map names for it (its module script's `framePages`).
    const frameModule = /<script module>([\s\S]*?)<\/script>/.exec(fs.readFileSync(path.join(ui, "src", "app-frame.svelte"), "utf8"))[1];
    const { framePages } = await import("data:text/javascript;charset=utf-8," + encodeURIComponent(frameModule));
    const FIRST = ["board", "queue", "ready", "waves", "filters", "search", "new", "bulk"];
    const nameOf = (p) => p.replace(/^#\//, "").replace(/\/$/, "") || "home";
    // The permissions page also has the orgs address. The menu lists its first name. `#/alone/…` is each page alone, an alias too.
    const free = Object.entries(routes).filter(([p]) => !p.includes("/:") && !/^#\/(rhx|sv|alone)(\/|$)/.test(p) && p !== "#/permissions")
      .map(([p, c]) => [p, c === "app-frame" ? framePages[p] : c]);
    const rest = free.map(([p]) => nameOf(p)).filter((n) => !FIRST.includes(n)).sort();
    const want = [...FIRST, ...rest];
    assert(new Set(free.map(([, c]) => c)).size === free.length, `the non-alias routes are one per component: ${JSON.stringify(free)}`);
    const hrefOf = Object.fromEntries(free.map(([p]) => [nameOf(p), p]));
    const listed = (t) => t.locator("[data-page]").evaluateAll((els) => els.map((e) => [e.getAttribute("data-page"), e.getAttribute("href")]));

    const { page } = await board();
    const origin = await marked(page);
    const t = top(page);
    await eventually("app-top drawn", async () => (await t.count()) === 1, 5_000);
    const toggle = t.locator('[data-action="pages.open"]');
    await toggle.click();
    await eventually(`the dropdown lists ${want.join(", ")}`, async () => JSON.stringify((await listed(t)).map(([n]) => n)) === JSON.stringify(want), 5_000);
    for (const [n, href] of await listed(t)) {
      assert(href === hrefOf[n], `${n} goes to ${hrefOf[n]}, not ${href}`);
      assert(!href.includes(":") && !/^#\/(rhx|sv)\//.test(href), `no alias or argument: ${href}`);
      assert((await t.locator(`[data-page="${n}"] .top-page-href`).textContent()) === href, `${n} shows its address`);
    }
    assert((await t.locator("[data-pages-filter]").evaluate((e) => e === document.activeElement)), "opened, the filter has the focus");

    // A click on one goes there.
    await t.locator('[data-page="queue"]').click();
    await eventually("a click on queue goes to #/queue", async () => (await hash(page)) === "#/queue", 3_000);
    await eventually("closed after it", async () => (await t.count()) === 0 || (await top(page).locator("[data-pages-menu]").count()) === 0, 2_000);

    // The keyboard: Enter opens, typing filters, the arrows move, Enter goes; Space opens, Escape closes.
    await page.evaluate(() => (location.hash = "#/board"));
    await boardUp(page, B);
    const tt = top(page);
    await eventually("the dropdown says the board again", async () => (await tt.locator("[data-pages-here]").textContent()).trim() === "board", 3_000);
    await tt.locator('[data-action="pages.open"]').focus();
    await page.keyboard.press("Enter");
    await eventually("enter opens it", async () => (await tt.locator("[data-pages-menu]").count()) === 1, 2_000);
    assert((await tt.locator("[data-page][data-active]").getAttribute("data-page")) === "board", "the arrows start on the page you are on");
    await page.keyboard.press("ArrowDown");
    assert((await tt.locator("[data-page][data-active]").getAttribute("data-page")) === "queue", "down moves to queue");
    await page.keyboard.press("ArrowUp");
    assert((await tt.locator("[data-page][data-active]").getAttribute("data-page")) === "board", "up moves back");
    await page.keyboard.type("re");
    await eventually("typing filters", async () => JSON.stringify((await listed(tt)).map(([n]) => n)) === JSON.stringify(want.filter((n) => n.includes("re") || hrefOf[n].includes("re"))), 2_000);
    await page.keyboard.type("lea");
    await eventually("…to releases alone", async () => JSON.stringify((await listed(tt)).map(([n]) => n)) === JSON.stringify(["releases"]), 2_000);
    await page.keyboard.press("Enter");
    await eventually("enter goes to #/releases", async () => (await hash(page)) === "#/releases", 3_000);
    const rt = page.locator("[data-surface=app-top]");
    await eventually("on releases the dropdown says releases", async () => (await rt.count()) === 1 && (await rt.locator("[data-pages-here]").textContent()).trim() === "releases", 5_000);
    await rt.locator('[data-action="pages.open"]').focus();
    await page.keyboard.press(" ");
    await eventually("space opens it", async () => (await rt.locator("[data-pages-menu]").count()) === 1, 2_000);
    await page.keyboard.press("Escape");
    await eventually("escape closes it", async () => (await rt.locator("[data-pages-menu]").count()) === 0, 2_000);
    assert(await rt.locator('[data-action="pages.open"]').evaluate((e) => e === document.activeElement), "the focus is back on the toggle");
    assert((await hash(page)) === "#/releases", "escape went nowhere");
    // ctrl+k is unchanged: the palette's button is still there.
    assert((await rt.locator('[data-action="palette.open"]').count()) === 1, "the palette's button stays");

    // A route the studio sets appears in the open page's dropdown, no reload; cleared, it goes. Its component is one no
    // plain route names (page-t-key): the dropdown shows each component once (STUDIO-30).
    const set = sy("ui", "routes", "set", "--pattern", "#/kiln-log", "--component", "page-t-key");
    assert(set.some((e) => e.type === "route_set"), `route set: ${JSON.stringify(set)}`);
    try {
      await rt.locator('[data-action="pages.open"]').click();
      const withKiln = [...FIRST, ...[...rest, "kiln-log"].sort()];
      await eventually("kiln-log appears in its place, without a reload", async () => JSON.stringify((await listed(rt)).map(([n]) => n)) === JSON.stringify(withKiln), 5_000);
      assert((await rt.locator('[data-page="kiln-log"]').getAttribute("href")) === "#/kiln-log", "it goes to #/kiln-log");
      await sameDocument(page, origin, "the route arrived on ui.watch");
    } finally {
      const cleared = sy("ui", "routes", "clear", "--pattern", "#/kiln-log");
      assert(cleared.some((e) => e.type === "route_cleared"), `route cleared: ${JSON.stringify(cleared)}`);
    }
    await eventually("cleared, kiln-log goes", async () => JSON.stringify((await listed(rt)).map(([n]) => n)) === JSON.stringify(want), 5_000);
    await sameDocument(page, origin, "the clear arrived on ui.watch");
  });

  await test("search_from_the_top_routes", async () => {
    const { page } = await board();
    const input = top(page).locator("[data-form=search] input");
    await input.fill("kettle");
    await input.press("Enter");
    await eventually("enter in the top's search goes to #/search/kettle", async () => (await hash(page)) === "#/search/kettle", 3_000);
    await page.evaluate(() => (location.hash = "#/board"));
    await boardUp(page, B);
    const again = top(page).locator("[data-form=search] input");
    await again.fill("glaze/ash #2");
    await again.press("Enter");
    await eventually("a query's / and # are escaped (the space is the browser's %20)", async () => (await hash(page)).replace(/%20/g, " ") === "#/search/glaze%2Fash %232", 3_000);
    // Under the board's filter, the search carries it (SURFACE-8's #/search/:q/f/:filter).
    await page.evaluate(() => (location.hash = "#/f/ready"));
    await boardUp(page, B);
    const under = top(page).locator("[data-form=search] input");
    await under.fill("kettle");
    await under.press("Enter");
    await eventually("under #/f/ready the search goes to #/search/kettle/f/ready", async () => (await hash(page)) === "#/search/kettle/f/ready", 3_000);
  });

  await test("j_k_move_the_selection_and_enter_opens", async () => {
    const { page } = await board();
    const first = await ids(page);
    assert(first.length > 5, `rows drawn: ${first.length}`);
    assert((await selected(page)).length === 0, "nothing selected at first");
    const press = async (key, want) => {
      await page.keyboard.press(key);
      await eventually(`${key} selects ${want}`, async () => JSON.stringify(await selected(page)) === JSON.stringify([want]), 2_000);
      const k = await lastKey(page);
      assert(k.prevented === true && k.reached === false, `${key} is the host's: ${JSON.stringify(k)}`);
    };
    await press("j", first[0]);
    await press("j", first[1]);
    await press("j", first[2]);
    await press("k", first[1]);
    await press("ArrowDown", first[2]);
    await press("ArrowUp", first[1]);
    await eventually("board.focus heard on the bus", async () => (await layoutSays(page, "data-focus")) === first[1], 2_000);

    // Scrolled into view: forty rows down is below the fold, and in view.
    for (let i = 0; i < 40; i++) await page.keyboard.press("j");
    await eventually(`j × 40 selects ${first[41]}`, async () => JSON.stringify(await selected(page)) === JSON.stringify([first[41]]), 3_000);
    const seen = await main(page, B).evaluate((m) => {
      const s = m.querySelector(".board-scroll").getBoundingClientRect();
      const r = m.querySelector(".board-row[data-selected]").getBoundingClientRect();
      return r.top >= s.top - 1 && r.bottom <= s.bottom + 1;
    });
    assert(seen, "the selected row is scrolled into view");
    for (let i = 0; i < 40; i++) await page.keyboard.press("k");
    await eventually(`k × 40 is back on ${first[1]}`, async () => JSON.stringify(await selected(page)) === JSON.stringify([first[1]]), 3_000);

    // Kept across a window move: far down, and back.
    const scroller = main(page, B).locator(".board-scroll");
    await scroller.evaluate((el) => (el.scrollTop = 28 * 5_000));
    await eventually("the window moved", async () => !(await ids(page)).includes(first[1]), 5_000);
    await scroller.evaluate((el) => (el.scrollTop = 0));
    await eventually("the window is back", async () => (await ids(page)).includes(first[1]), 5_000);
    await eventually(`${first[1]} is still selected`, async () => JSON.stringify(await selected(page)) === JSON.stringify([first[1]]), 3_000);

    await calm(page);
    await page.keyboard.press("Enter");
    await eventually(`enter opens ${first[1]}'s page`, async () => ticketAt(await hash(page), first[1]), 3_000);
  });

  // APP-153: a comment on a board row is a mark in the row (owner, 2026-12-09, of the mark that followed its row
  // from a layer above the page: "it's a curios little character. might not be suitable for our ui"). The row's
  // line draws it at the one place every row shares; the browser scrolls it and clips it under the board's head;
  // the layer above the page draws none for it, and still draws a comment on what is not a row.
  await test("a_comment_on_a_board_row_is_a_mark_in_the_row", async () => {
    const { context, page } = await board();
    const made = [];
    const threads = () => sy("threads", "list").map((e) => e.thread).filter(Boolean);
    try {
      const menu = page.locator("[data-ticket-menu]"), dialog = page.locator("[data-page-thread]");
      const [, , , id, , other] = await ids(page);
      const line = (i) => main(page, B).locator(`.board-line:has(> .board-row[data-id="${i}"])`);
      const text = "Board row mark " + Date.now();
      await line(id).locator("[data-field=title]").click({ button: "right" });
      await menu.getByRole("menuitem", { name: "Add comment…" }).click();
      await menu.locator("[data-comment-composer] textarea").fill(text);
      await menu.getByRole("button", { name: "Post comment" }).click();
      let left = null;
      await eventually("the comment was posted", async () => (left = threads().find((t) => t.text === text) ?? null) !== null);
      made.push(left);
      assert(left.anchor.path.includes(id), `the comment is on the row: ${JSON.stringify(left.anchor)}`);
      const mark = line(id).locator("[data-row-comment-mark]");
      await mark.waitFor();
      // A second row's comment, and one on the board's head, which is no row.
      const path2 = await page.evaluate((i) => "a[data-id=" + CSS.escape(i) + "]", other);
      for (const [path, words] of [[path2, "Board row mark, another row"], [".board-head", "Board head mark"]])
        made.push(sy("threads", "create", "--anchor.route", left.anchor.route, "--anchor.path", path, "--anchor.fx", "0.3", "--anchor.fy", "0.5", "--text", words).find((e) => e.thread).thread);
      await line(other).locator("[data-row-comment-mark]").waitFor();
      const head = page.locator(`[data-comment-overlay] [data-mark-id="${made[2].id}"]`);
      await head.waitFor();
      assert(await head.evaluate((el) => { const m = el.getBoundingClientRect(), r = document.querySelector(".board-head").getBoundingClientRect(); const y = m.top + m.height / 2; return y >= r.top && y <= r.bottom; }), "a comment on the board's head keeps its floating mark, on the head");
      const where = () => page.evaluate(([a, b2]) => [a, b2].map((mid) => {
        const m = document.querySelector(`[data-mark-id="${mid}"]`), row = m?.closest(".board-line"), floating = document.querySelectorAll(`[data-comment-overlay] [data-mark-id="${mid}"]`).length;
        if (!row) return { row: null, floating };
        const k = m.getBoundingClientRect(), r = row.getBoundingClientRect();
        return { row: row.querySelector(".board-row").dataset.id, floating, x: k.left + k.width / 2, down: k.top + k.height / 2 - r.top, inside: k.left >= r.left && k.right <= r.right && k.top >= r.top && k.bottom <= r.bottom };
      }), [left.id, made[1].id]);
      const [one, two] = await where();
      assert(one.row === id && two.row === other && one.inside && two.inside && one.floating === 0 && two.floating === 0, `each mark is in its own row, none above the page: ${JSON.stringify([one, two])}`);
      assert(Math.abs(one.x - two.x) < 0.5 && Math.abs(one.down - two.down) < 0.5, `every row draws its mark at the same place: ${JSON.stringify([one, two])}`);
      const clear = () => line(id).evaluate((el) => { const m = el.querySelector("[data-row-comment-mark]").getBoundingClientRect(); return [...el.querySelectorAll(".board-row > span")].filter((n) => n.getClientRects().length).every((n) => n.getBoundingClientRect().right <= m.left + 6); });
      assert(await clear(), "the row's words stop before the mark");
      // The browser scrolls it: the row and its mark have moved together before any script could place one.
      const moved = await main(page, B).locator(".board-scroll").evaluate((scroller, mid) => {
        const m = document.querySelector(`[data-mark-id="${mid}"]`), row = m.closest(".board-line");
        const before = [m.getBoundingClientRect().top, row.getBoundingClientRect().top];
        scroller.scrollTop += 17;
        const after = [m.getBoundingClientRect().top, row.getBoundingClientRect().top];
        return { by: scroller.scrollTop, mark: before[0] - after[0], row: before[1] - after[1] };
      }, left.id);
      assert(moved.by === 17 && Math.abs(moved.mark - 17) < 0.01 && Math.abs(moved.row - 17) < 0.01, `scrolling the board moves the mark with its row, at once: ${JSON.stringify(moved)}`);
      // Under the board's head the mark is clipped with its row.
      const under = await main(page, B).locator(".board-scroll").evaluate(async (scroller, mid) => {
        const m = document.querySelector(`[data-mark-id="${mid}"]`), s = scroller.getBoundingClientRect(), k = m.getBoundingClientRect();
        scroller.scrollTop += k.top + k.height / 2 - s.top + 6;
        await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
        const now = document.querySelector(`[data-mark-id="${mid}"]`)?.getBoundingClientRect();
        if (!now) return { drawn: false };
        const x = now.left + now.width / 2, y = now.top + now.height / 2;
        return { drawn: true, above: s.top - y, hit: !!document.elementFromPoint(x, y)?.closest("[data-comment-pins]"), floating: document.querySelectorAll(`[data-comment-overlay] [data-mark-id="${mid}"]`).length };
      }, left.id);
      assert(under.drawn && under.above > 4 && !under.hit && under.floating === 0, `a row under the board's head takes its mark under with it: ${JSON.stringify(under)}`);
      await main(page, B).locator(".board-scroll").evaluate((s) => (s.scrollTop = 0));
      // Its click opens the thread and leaves the ticket closed.
      const route = page.url();
      await mark.click();
      await dialog.getByText(text, { exact: true }).waitFor();
      assert(page.url() === route, `the mark opens its thread, not the row's ticket: ${page.url()}`);
      if (process.env.SHOTS_DIR) await page.screenshot({ path: process.env.SHOTS_DIR + "/board-row-mark-1440.png" });
      await dialog.getByRole("button", { name: "Close thread" }).click();
      await dialog.waitFor({ state: "detached" });
      // A phone: in the row, the row's words beside it, nothing scrolling sideways.
      await page.setViewportSize({ width: 390, height: 844 });
      await eventually("at 390 the mark is in its row", async () => { const [at] = await where(); return at.row === id && at.inside && at.floating === 0; });
      const narrow = await line(id).evaluate((el) => { const t = el.querySelector("[data-field=title]").getBoundingClientRect(), s = el.closest(".board-scroll"); return { title: t.width, sideways: Math.max(document.documentElement.scrollWidth - innerWidth, s.scrollWidth - s.clientWidth) }; });
      assert(narrow.title > 150 && narrow.sideways <= 0 && (await clear()), `at 390 the row keeps its words beside the mark and nothing scrolls sideways: ${JSON.stringify(narrow)}`);
      if (process.env.SHOTS_DIR) await page.screenshot({ path: process.env.SHOTS_DIR + "/board-row-mark-390.png" });
      await mark.click();
      const chat = page.locator("[data-comment-chat]");
      await chat.getByText(text, { exact: true }).first().waitFor();
      await chat.evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
      const full = await chat.boundingBox();
      assert(full.x <= 1 && full.y <= 1 && full.width >= 389 && full.height >= 800, `on a phone the mark's thread is the whole window: ${JSON.stringify(full)}`);
      assert((await page.locator("[data-failure]").count()) === 0, "the page raised no fault");
    } finally {
      for (const t of [...made, ...threads().filter((t) => t.text.startsWith("Board row mark"))]) sy("threads", "resolve", "--id", t.id);
      await context.close();
    }
  });

  await test("x_checks_rows_and_board_selected_is_emitted", async () => {
    const { page } = await board();
    const r = await ids(page);
    // By click (no key): the box checks its row and selects it.
    await main(page, B).locator(`[data-check="${r[4]}"]`).click();
    await eventually("a click on the box checks the row", async () => JSON.stringify(await checked(page)) === JSON.stringify([r[4]]), 2_000);
    assert(JSON.stringify(await selected(page)) === JSON.stringify([r[4]]), "… and selects it");
    await eventually("board.selected { ids } heard", async () => (await layoutSays(page, "data-selected-ids")) === r[4], 2_000);
    await main(page, B).locator(`[data-check="${r[4]}"]`).click();
    await eventually("a second click unchecks it", async () => (await checked(page)).length === 0, 2_000);
    await eventually("board.selected { ids: [] } heard", async () => (await layoutSays(page, "data-selected-ids")) === "", 2_000);

    await calm(page);
    await page.keyboard.press("Escape");
    for (const k of ["j", "x", "j", "j", "x"]) await page.keyboard.press(k);
    await eventually("x checked the first and the third", async () => JSON.stringify((await checked(page)).sort()) === JSON.stringify([r[0], r[2]].sort()), 2_000);
    await eventually("board.selected says both", async () => (await layoutSays(page, "data-selected-ids")) === `${r[0]},${r[2]}`, 2_000);
    const k = await lastKey(page);
    assert(k.prevented === true && k.reached === false, `x is the host's: ${JSON.stringify(k)}`);
    await page.keyboard.press("j");
    await page.keyboard.press("j");
    await page.keyboard.press("Shift+X");
    await eventually("shift+x checks the range from the last checked to here", async () => JSON.stringify((await checked(page)).sort()) === JSON.stringify([r[0], r[2], r[3], r[4]].sort()), 2_000);
    assert(Number((await main(page, B).locator("[data-field=checked]").textContent()).replace(/[^0-9]/g, "")) === 4, "the head says 4 checked");
    await page.keyboard.press("Escape");
    await eventually("escape clears the selection and the checks", async () => (await checked(page)).length === 0 && (await selected(page)).length === 0, 2_000);
    await eventually("board.selected { ids: [] } heard", async () => (await layoutSays(page, "data-selected-ids")) === "", 2_000);
  });

  await test("slash_focuses_the_filter_and_escape_clears", async () => {
    const { page } = await board();
    await page.keyboard.press("/");
    const k = await lastKey(page);
    assert(k.prevented === true && k.reached === false, `/ is the host's: ${JSON.stringify(k)}`);
    assert((await page.locator("input[data-palette-input]").count()) === 0, "/ does not open the palette (ctrl+k does, the palette's own)");
    // `/` says filter.focus on the bus, and the filter line (filter-line-sv, SURFACE-6) takes it.
    await eventually("/ focuses the filter line", async () => page.evaluate(() => document.activeElement?.matches?.("input[data-filter-input]") ?? false), 2_000);
    const typed = await page.locator("input[data-filter-input]").inputValue();
    assert(typed === "", `the / was typed nowhere: ${JSON.stringify(typed)}`);
    // Out of the line, so the board's keys are the board's again.
    await page.evaluate(() => document.activeElement?.blur?.());
    // escape clears the selection.
    await page.keyboard.press("j");
    await eventually("j selected a row", async () => (await selected(page)).length === 1, 2_000);
    await page.keyboard.press("Escape");
    await eventually("escape clears it", async () => (await selected(page)).length === 0, 2_000);
    // c and the g chords route.
    for (const [keys, want] of [[["c"], "#/new"], [["g", "r"], "#/ready"], [["g", "w"], "#/waves"], [["g", "b"], "#/board"]]) {
      await page.evaluate(() => (location.hash = "#/f/ready"));
      await boardUp(page, B);
      await calm(page);
      for (const key of keys) await page.keyboard.press(key);
      await eventually(`${keys.join(" ")} goes to ${want}`, async () => (await hash(page)) === want, 3_000);
    }
  });

  await test("a_bound_key_is_prevented_on_the_board", async () => {
    const { page } = await board();
    for (const key of ["/", "Control+k"]) {
      await calm(page);
      await page.keyboard.press(key);
      const k = await lastKey(page);
      assert(k.prevented === true && k.reached === false, `${key} is prevented and never reaches the page: ${JSON.stringify(k)}`);
    }
    // ctrl+k opened the palette (its own key): escape in its field closes it.
    await eventually("ctrl+k opened the palette", async () => (await section(page, B, "palette").locator("input[data-palette-input]").count()) === 1, 2_000);
    await page.keyboard.press("Escape");
    await eventually("escape closed it", async () => (await section(page, B, "palette").locator("input[data-palette-input]").count()) === 0, 2_000);
    await calm(page);
    await page.keyboard.press("?");
    const q = await lastKey(page);
    assert(q.prevented === true && q.reached === false, `? is the host's: ${JSON.stringify(q)}`);
    const overlay = page.locator("[data-engine-keys]");
    await eventually("? opens the host's overlay", async () => (await overlay.count()) === 1, 2_000);
    const mine = overlay.locator("[data-component=board-rows-sv]");
    assert((await mine.count()) === 1, "the overlay has board-rows-sv's section");
    const chords = await mine.locator("[data-chord]").evaluateAll((els) => els.map((e) => [e.getAttribute("data-chord"), e.querySelector("[data-label]")?.textContent ?? ""]));
    for (const c of ["j", "k", "arrowdown", "arrowup", "enter", "x", "shift+x", "c", "/", "g b", "g r", "g q", "g w", "escape"]) {
      const row = chords.find(([chord]) => chord === c);
      assert(row && row[1].trim() && row[1] !== c, `the overlay lists ${c} with its label: ${JSON.stringify(chords)}`);
    }
    await page.keyboard.press("Escape");
    await eventually("escape closes the overlay", async () => (await overlay.count()) === 0, 2_000);
    await calm(page);
    await page.keyboard.press("t");
    const t = await lastKey(page);
    assert(t.prevented === false && t.reached === true, `t, unbound, is the page's: ${JSON.stringify(t)}`);
  });

  await test("ctrl_e_edits_this_page_for_an_editor", async () => {
    const { page } = await board("#/f/ready");
    const pencil = top(page).locator('[data-action="page.edit"]');
    await eventually("the pencil is lit for an editor", async () => (await pencil.count()) === 1, 5_000);
    // APP-120: a page inside app-frame is opened in the studio alone, `#/alone/…` (the frame's sidebar is not the page's).
    const want = "#/studio/page/" + encodeURIComponent("#/alone/f/ready");
    assert(((await pencil.getAttribute("href")) ?? "") === want, `the pencil goes to ${want}: ${await pencil.getAttribute("href")}`);
    assert(((await pencil.textContent()) ?? "").includes(want.replace("/studio/", "")) || ((await pencil.getAttribute("title")) ?? "").includes("f/ready"), "its tooltip names where it goes");
    // The host's overlay lists it under the global keys.
    await calm(page);
    await page.keyboard.press("?");
    const overlay = page.locator("[data-engine-keys]");
    await eventually("? opens the overlay", async () => (await overlay.count()) === 1, 2_000);
    const mine = await overlay.locator("[data-component=keys-global] [data-chord]").evaluateAll((els) => els.map((e) => [e.getAttribute("data-chord"), e.querySelector("[data-label]")?.textContent ?? ""]));
    assert(mine.some(([c, l]) => c === "ctrl+e" && l.includes("edit this page")), `the overlay lists ctrl+e · edit this page under keys-global: ${JSON.stringify(mine)}`);
    await page.keyboard.press("Escape");
    await calm(page);
    await page.keyboard.press("Control+e");
    await eventually(`ctrl+e goes to ${want}`, async () => {
      const u = new URL(page.url());
      return u.pathname === "/app/" && u.hash === want;
    }, 5_000);
    const captured = await page.evaluate(() => JSON.parse(sessionStorage.getItem("menger.studio.page")));
    assert(captured.route === "#/alone/f/ready", `the selection belongs to the page just left: ${captured.route}`);
    const names = captured.items.map(item => item.name);
    for (const name of ["app-top", "board-rows-sv", "keys-global"]) assert(names.includes(name), `${name} is on the canvas handoff`);
    assert(names.length === new Set(names).size, "one entry per component definition");
  });

  await test("ctrl_e_does_nothing_for_a_viewer", async () => {
    // KEEL-48: the viewer's page, a browser signed in for real as a dev user.
    const principal = devPrincipal("viewer-edit");
    const g = sy("members", "grant", "--principal", principal, "--scope", "*", "--role", "viewer");
    assert(g.some((e) => e.type === "grant"), `viewer granted: ${JSON.stringify(g)}`);
    const { context, page: first } = await openPage("");
    await first.close();
    await context.clearCookies();
    await context.addCookies((await browserSession(server.origin, "viewer-edit")).cookies);
    await context.addInitScript(SPY);
    const page = await context.newPage();
    try {
      await page.goto(`${server.origin}/app/#/f/ready`);
      await boardUp(page, B);
      await eventually("app-top drawn", async () => (await top(page).count()) === 1, 5_000);
      await sleep(1_000);
      assert((await top(page).locator('[data-action="page.edit"]').count()) === 0, "a viewer has no pencil");
      await calm(page);
      await page.keyboard.press("Control+e");
      await sleep(500);
      const u = new URL(page.url());
      assert(u.pathname === "/app/" && u.hash === "#/f/ready", `ctrl+e moved a viewer to ${page.url()}`);
    } finally {
      await context.close();
      sy("members", "revoke", "--principal", principal, "--scope", "*");
    }
  });
};

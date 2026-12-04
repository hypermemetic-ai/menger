// APP-130: the search page is the app's one search now — `jump-palette-sv` drawn in the page
// (`[data-place=page]`), one list of pages, tickets and notes; search-page's two lists are no longer
// placed at #/search. Its rows: `[data-palette-hit=<id>]` (found by id or title), `[data-search-hit=<id>]`
// (found in a title or a body, with `[data-field=snippet]`; a ticket already listed is not listed
// again), `[data-note-hit=<id>]`; `more` where the pager was. tests/pages/search-one.mjs holds APP-130's
// own scenarios. What follows is the older text, kept for the marks it still names.
// SURFACE-8: search and the palette — `search-page` (svelte/1) at
// #/search/:q (#/search and #/search/:q/f/:filter too) and the Svelte
// board's palette, `jump-palette-sv`, with FRAME-36's keys and its `>`
// commands. The key cases are real: FRAME-36's probe, a window listener
// installed before the engine, reads each press's `defaultPrevented` and
// whether it reached the window's bubble phase.
//
// Marks: `[data-surface=search-page]` (`data-q`), its results
// `[data-result=find|search][data-id]` (each with `[data-field=title]`, a
// search row with `[data-field=snippet]`, the match in `<mark>`),
// `[data-empty]`, `[data-refused]`, the pager `[data-pager]` with
// `[data-field=matched]`, `[data-action=prev|next]`, the filter
// `[data-field=filter]` and `[data-action=everything]`, the jump button
// `[data-action="palette.open"]`; `[data-surface=jump-palette-sv]`, its
// `input[data-palette-input]`, `[data-palette-hit=<id>]`,
// `[data-search-hit=<id>]`, `[data-command=<name>]`, the row
// `[data-selected]`, `[data-palette-need]`.
import { sentCalls } from "../../scripts/ui-throwaway.mjs";

// Before the host (FRAME-36's own probe): every keydown the window's capture
// phase sees, read after the press for `defaultPrevented`, and every one
// that reaches the window's bubble phase.
const KEYS_PROBE = `(() => {
  window.__events = [];
  window.__reached = [];
  window.addEventListener("keydown", (e) => window.__events.push(e), true);
  window.addEventListener("keydown", (e) => window.__reached.push(e.key));
})();`;

export default async ({ test, assert, eventually, sleep, openPage, sy, groupsNow, attrs, BOARDS, ticketAt }) => {
  // The palette is the Svelte board's (jump-palette-sv), the default board.
  const SV = BOARDS.sv;
  const trimmed = (t) => String(t ?? "").trim();
  const root = groupsNow().filter((g) => g.root).at(-1);
  const other = groupsNow().filter((g) => g.root).at(-2);
  const make = (title, body, under = root) => {
    const [made] = sy("tickets", "create", "--epic", under.epic, "--parent", under.root, "--title", title, "--body", body);
    assert(made?.ticket?.id, `${title} was made: ${JSON.stringify(made)}`);
    return made.ticket.id;
  };
  const findIds = (q, ...f) => sy("tickets", "find", "--query", q, "--limit", "12", ...f).filter((e) => e.type === "summary").map((e) => e.summary.id);
  // SHELL.176-6: the palette's find, and both lists' search, ask `order: recent`.
  const palFind = (q, ...f) => findIds(q, ...f, "--order", "recent");
  const searchOf = (q, ...f) => {
    const out = sy("tickets", "search", "--query", q, "--limit", "8", "--order", "recent", ...f);
    return { ids: out.filter((e) => e.type === "hit").map((e) => e.summary.id), hits: out.filter((e) => e.type === "hit"), searched: out.find((e) => e.type === "searched") };
  };
  // APP-130: the search page is the one search, drawn in the page; find's rows and search's are rows of its one list.
  const sp = (page) => page.locator("[data-surface=jump-palette-sv][data-place=page]");
  const MARK = { find: "data-palette-hit", search: "data-search-hit", note: "data-note-hit" };
  const resultIds = (page, kind) => attrs(sp(page).locator(`[data-results] [${MARK[kind]}]`), MARK[kind]);
  const result = (page, kind, id) => sp(page).locator(`[data-results] [${MARK[kind]}="${id}"]`);
  /** search's ids that find has not already listed: a ticket is in the one list once. */
  const rest = (ids, found) => ids.filter((id) => !found.includes(id));
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const hash = (page) => page.evaluate(() => location.hash);
  async function pressed(page, combo) {
    const before = await page.evaluate(() => window.__reached.length);
    await page.keyboard.press(combo);
    return page.evaluate((b) => {
      const e = window.__events[window.__events.length - 1];
      return { key: e.key, prevented: e.defaultPrevented, reached: window.__reached.slice(b).includes(e.key) };
    }, before);
  }
  const taken = (p, combo) => assert(p.prevented && !p.reached, `${combo} (${p.key}) is the host's alone: prevented ${p.prevented}, reached ${p.reached}`);
  const free = (p, combo) => assert(!p.prevented && p.reached, `${combo} (${p.key}) is the browser's: prevented ${p.prevented}, reached ${p.reached}`);
  /** The board with the keys probe installed before the engine. */
  async function probed(route = "") {
    const opened = await openPage(route);
    await opened.context.addInitScript(KEYS_PROBE);
    await opened.page.reload();
    return opened;
  }
  const pal = (page) => page.locator("[data-surface=jump-palette-sv]").first();
  const palInput = (page) => pal(page).locator("input[data-palette-input]");

  // The tickets the cases read: one titled `qorvex`, one with it in its body.
  const titled = make("the qorvex kettle", "a kettle for the tea room");
  const bodied = make("a firing note", "the glaze ran where the qorvex wash was thin, so the shelf needs grinding");

  await test("a_note_body_is_searchable_from_the_page_and_keyboard_palette", async () => {
    const note = sy("notes", "create", "--title", "Firing chart", "--body", "The ceruleankiln needs more time.")[0].note;
    const { page, context } = await openPage("#/search/ceruleankiln");
    try {
      const link = result(page, "note", note.id);
      await link.waitFor();
      assert((await link.textContent()).includes("ceruleankiln"), "search displays the matching passage");
      await page.keyboard.press("Control+k");
      await palInput(page).fill("ceruleankiln");
      await pal(page).locator(`[data-note-hit="${note.id}"][data-selected]`).waitFor();
      await palInput(page).press("Enter");
      await eventually("the note opened", async () => await hash(page) === "#/note/" + note.id);
    } finally { await context.close(); }
  });

  await test("find_and_search_both_answer", async () => {
    const found = palFind("qorvex");
    const { ids, hits } = searchOf("qorvex");
    assert(found.includes(titled) && ids.includes(bodied), `find answers the title (${found}) and search the body (${ids})`);
    const { page } = await openPage("#/search/qorvex");
    await eventually("the search page draws, the route's words in its field", async () => (await sp(page).count()) === 1 && (await sp(page).locator("input[data-palette-input]").inputValue()) === "qorvex");
    await eventually("find's rows, in find's order", async () => same(await resultIds(page, "find"), found));
    await eventually("search's rows not already listed, in search's order", async () => same(await resultIds(page, "search"), rest(ids, found)));
    // The match highlighted: the title's word, search's snippet as the method marked it.
    const t = result(page, "find", titled).locator("[data-field=title] mark");
    assert(trimmed(await t.textContent()).toLowerCase() === "qorvex", `the title's match is marked: ${await t.textContent()}`);
    const marked = hits.find((h) => h.summary.id === bodied).snippet.filter((m) => m.hit).map((m) => m.text);
    const drawn = await result(page, "search", bodied).locator("[data-field=snippet] mark").allTextContents();
    assert(marked.length > 0 && JSON.stringify(drawn) === JSON.stringify(marked), `the snippet's marks are search's: ${JSON.stringify(drawn)} vs ${JSON.stringify(marked)}`);
    const snippet = trimmed(await result(page, "search", bodied).locator("[data-field=snippet]").textContent());
    assert(snippet.includes("qorvex wash"), `the passage is drawn: ${snippet}`);
    // A row opens its ticket.
    await result(page, "find", titled).click();
    await eventually(`${titled}'s page`, async () => ticketAt(await hash(page), titled), 3_000);
  });

  // SHELL.176-6: search is newest first, and above its hits the tickets a
  // number or an id names, newest first — `[data-named] [data-result=named]`.
  await test("the_search_page_names_the_tickets_of_a_number_or_an_id_newest_first", async () => {
    const older = make("a zentrix shelf, first", "zentrix once");
    await sleep(1_100);
    const newer = make("a zentrix shelf, second", "zentrix again");
    const found = palFind("zentrix");
    assert(JSON.stringify(found.slice(0, 2)) === JSON.stringify([newer, older]), `find recent answers the newer first: ${found}`);
    const { page } = await openPage("#/search/zentrix");
    await eventually("the rows, newest first", async () => same(await resultIds(page, "find"), found), 5_000);
    const calls = (await sentCalls(page)).filter((c) => c.method === "tickets.search" || c.method === "tickets.find");
    assert(calls.length > 1 && calls.every((c) => c.params.order === "recent"), `find and search ask order recent: ${JSON.stringify(calls.map((c) => c.params))}`);
    // A number: the tickets of it first, in find's ranked order.
    const num = newer.slice(newer.lastIndexOf("-") + 1);
    const ranked = palFind(num);
    const ofNumber = ranked.filter((id) => id.slice(id.lastIndexOf("-") + 1) === num);
    assert(ofNumber[0] === newer && same(ranked.slice(0, ofNumber.length), ofNumber), `the tickets of ${num} lead, the newest first: ${ranked}`);
    await page.evaluate((n) => (location.hash = "#/search/" + n), num);
    await eventually(`the tickets numbered ${num} first, newest first`, async () => same((await resultIds(page, "find")).slice(0, ofNumber.length), ofNumber), 5_000);
    // An id with a space for its dash: that ticket, the first row of the whole list.
    const spaced = newer.replace(/-(?=[^-]*$)/, " ").toLowerCase();
    await page.evaluate((q) => (location.hash = "#/search/" + encodeURIComponent(q)), spaced);
    await eventually(`${spaced} names ${newer}`, async () => (await sp(page).locator("[data-results] [data-kind]").first().getAttribute("data-palette-hit", { timeout: 500 }).catch(() => null)) === newer, 5_000);
  });

  await test("search_pages_through_results", async () => {
    // Fifteen in one root, five of them saying the word in the body alone, and three in another: `under` the first is the filter.
    const made = [];
    for (let i = 1; i <= 10; i++) made.push(make(`plumbix note ${i}`, `the plumbix line number ${i} of the batch`));
    for (let i = 1; i <= 15; i++) made.push(make(`a batch line ${i}`, `the plumbix wash, line ${i}`));
    for (let i = 1; i <= 3; i++) make(`plumbix elsewhere ${i}`, `plumbix outside the root, ${i}`, other);
    const filter = `under ${root.root}`;
    const all = sy("tickets", "search", "--query", "plumbix", "--filter", filter, "--limit", "100").filter((e) => e.type === "hit").map((e) => e.summary.id);
    const found = palFind("plumbix", "--filter", filter);
    const p1 = searchOf("plumbix", "--filter", filter);
    const p2 = sy("tickets", "search", "--query", "plumbix", "--limit", "16", "--order", "recent", "--filter", filter).filter((e) => e.type === "hit").map((e) => e.summary.id);
    assert(p1.searched.matched === all.length && all.length >= 25 && p1.searched.next != null, `the method has more than a page (${all.length})`);
    const { page } = await openPage(`#/search/plumbix/f/${encodeURIComponent(filter)}`);
    await eventually("find's rows under the filter", async () => same(await resultIds(page, "find"), found));
    await eventually("search's first eight, those not already listed", async () => same(await resultIds(page, "search"), rest(p1.ids, found)));
    assert(trimmed(await sp(page).locator("[data-field=filter]").textContent()).includes(filter), "the page says the filter it honours");
    let calls = await sentCalls(page);
    assert(calls.some((c) => c.method === "tickets.search" && c.params.filter === filter && c.params.limit === 8), `search asks under the filter, eight: ${JSON.stringify(calls.filter((c) => c.method === "tickets.search").map((c) => c.params))}`);
    assert(calls.some((c) => c.method === "tickets.find" && c.params.filter === filter), "find asks under the filter");
    const asked = calls.length;
    // More: each list is asked for as many again.
    await sp(page).locator("[data-action=more]").click();
    await eventually("more: search's first sixteen, those not already listed", async () => {
      const got = await resultIds(page, "search");
      return got.length > rest(p1.ids, found).length && same(got, rest(p2, await resultIds(page, "find")));
    });
    calls = (await sentCalls(page)).slice(asked);
    assert(calls.some((c) => c.method === "tickets.search" && c.params.limit === 16) && calls.some((c) => c.method === "tickets.find" && c.params.limit === 24), `more asks sixteen and twenty-four: ${JSON.stringify(calls.map((c) => c.params))}`);
    // Search everything: the route without the filter.
    await sp(page).locator("[data-action=everything]").click();
    await eventually("the route drops the filter", async () => (await hash(page)) === "#/search/plumbix", 3_000);
    const wide = palFind("plumbix");
    await eventually("everything's rows", async () => same(await resultIds(page, "find"), wide) && (await sp(page).locator("[data-field=filter]").count()) === 0);
  });

  await test("an_empty_query_says_so", async () => {
    const { page } = await openPage("#/search");
    await eventually("#/search says to type", async () => (await sp(page).locator("[data-empty]").count()) === 1);
    const calls = (await sentCalls(page)).filter((c) => c.method === "tickets.find" || c.method === "tickets.search" || c.method === "notes.search");
    assert(calls.length === 0, `an empty query asks nothing: ${JSON.stringify(calls)}`);
    await page.evaluate(() => (location.hash = "#/search/zzqxwvnothing"));
    await eventually("the one list says none", async () => trimmed(await sp(page).locator("[data-empty]").textContent({ timeout: 500 }).catch(() => "")) === "Nothing says “zzqxwvnothing”.", 5_000);
    assert((await sp(page).locator("[data-results] [data-kind]").count()) === 0, "no rows");
    // A filter the service refuses is said where it was asked, in its words.
    await page.evaluate(() => (location.hash = "#/search/qorvex/f/text%20foo"));
    await eventually("the refusal is drawn", async () => trimmed(await sp(page).locator("[data-refused]").first().textContent({ timeout: 1000 })).length > 0, 5_000);
    // Dark: the tokens do it (no literal colour) — the refusal's colour moves with the wrapper.
    const refused = sp(page).locator("[data-refused]").first();
    const light = await refused.evaluate((e) => getComputedStyle(e).color);
    await sp(page).evaluate((e) => e.setAttribute("data-plexus-theme", "dark"));
    const dark = await refused.evaluate((e) => getComputedStyle(e).color);
    assert(light !== dark, `--warn has its dark value under data-plexus-theme=dark: ${light} vs ${dark}`);
  });

  await test("the_palette_opens_on_ctrl_k_and_enter_opens", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
    // Closed, the palette binds neither Enter nor Escape (its overlay rows: the_open_keys_come_and_go_with_the_palette);
    // on the board they are the rows' (SURFACE-2: open the selected, clear the selection), so they leave it shut.
    await pressed(page, "Enter");
    await pressed(page, "Escape");
    assert((await palInput(page).count()) === 0, "closed, enter and escape leave the palette shut");
    taken(await pressed(page, "Control+k"), "ctrl+k");
    await eventually("ctrl+k focuses the palette's field", async () => palInput(page).evaluate((e) => e === document.activeElement), 2_000);
    // ctrl+k in the field is still the host's (a ctrl chord).
    taken(await pressed(page, "Control+k"), "ctrl+k in the field");
    const found = palFind("qorvex");
    const { ids } = searchOf("qorvex");
    await palInput(page).fill("qorvex");
    await eventually("the find hits are drawn", async () => JSON.stringify(await attrs(pal(page).locator("[data-palette-hit]"), "data-palette-hit")) === JSON.stringify(found), 3_000);
    await eventually("the search hits below, those not already listed", async () => JSON.stringify(await attrs(pal(page).locator("[data-search-hit]"), "data-search-hit")) === JSON.stringify(rest(ids, found)), 3_000);
    const selected = async () => (await pal(page).locator("[data-selected]").first().getAttribute("data-palette-hit")) ?? (await pal(page).locator("[data-selected]").first().getAttribute("data-search-hit"));
    assert((await pal(page).locator("[data-selected]").count()) === 1 && (await selected()) === found[0], "the first hit is selected");
    const order = [...found, ...rest(ids, found)];
    taken(await pressed(page, "ArrowDown"), "arrowdown");
    await eventually("arrowdown moves the selection", async () => (await selected()) === order[1], 2_000);
    taken(await pressed(page, "ArrowDown"), "arrowdown");
    taken(await pressed(page, "ArrowUp"), "arrowup");
    // APP-130: a ticket is in the one list once, so the list may end at its second row: the second arrowdown stays there.
    const back = order[order.length > 2 ? 1 : 0];
    await eventually("arrowup moves it back", async () => (await selected()) === back, 2_000);
    taken(await pressed(page, "Enter"), "enter");
    await eventually(`enter opens ${back}`, async () => ticketAt(await hash(page), back), 3_000);

    // Escape closes; the bus's palette.open opens (the page's top's jump button emits it; STUDIO-12: app-top's, the one on the page).
    // APP-130: on the queue — at #/search the search is in the page, and the button puts the caret in it.
    await page.evaluate(() => (location.hash = "#/queue"));
    await eventually("the queue draws, its search shut", async () => (await page.locator("[data-surface=queue-page]").count()) === 1 && (await palInput(page).count()) === 0);
    await page.locator('[data-surface=app-top] [data-action="side.fold"]').click();
    await page.locator('[data-surface=app-top] [data-action="palette.open"]').click();
    await eventually("palette.open on the bus opens it", async () => (await palInput(page).count()) === 1, 2_000);
    await palInput(page).focus();
    taken(await pressed(page, "Escape"), "escape");
    await eventually("escape closes it", async () => (await palInput(page).count()) === 0, 2_000);
    await pressed(page, "Enter"); // the queue's own, or the browser's: never the closed search's
    assert((await palInput(page).count()) === 0, "enter leaves the closed search shut");
  });

  // APP-119: `>` finds any page of the app — the live routes (page-list's everyPage), matched anywhere, an argument
  // taken after a page's name. `opened(page)` opens the palette on the board; `go(…)` types, checks the selected page
  // and presses Enter.
  const opened = async (page) => {
    await page.evaluate((r) => (location.hash = r), SV.route);
    await eventually("the board's palette", async () => (await pal(page).count()) === 1);
    await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
    taken(await pressed(page, "Control+k"), "ctrl+k");
    await eventually("open", async () => (await palInput(page).count()) === 1, 2_000);
  };
  const shownPages = (page) => attrs(pal(page).locator("[data-command]"), "data-command");
  const selectedPage = (page) => pal(page).locator("[data-command][data-selected]").getAttribute("data-command", { timeout: 500 });
  const askedByGt = async (page) => (await sentCalls(page)).filter((c) => ["tickets.find", "tickets.search", "notes.search"].includes(c.method) && String(c.params.query ?? "").startsWith(">"));

  await test("a_command_routes", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    const run = async (typed, route, first) => {
      await opened(page);
      await palInput(page).fill(typed);
      await eventually(`${typed}: ${first} is the selected page`, async () => (await selectedPage(page)) === first, 3_000);
      taken(await pressed(page, "Enter"), "enter");
      await eventually(`${typed} → ${route}`, async () => (await hash(page)) === route, 2_000);
    };
    await run(">ready", "#/ready", "ready");
    await run(">waves", "#/waves", "waves");
    await run(">new", "#/new", "new");
    // `>board` is the board, no longer `#/` (the editor's since EDITOR-4).
    await run(">board", "#/board", "board");
    await run(">waves to GLAZE-12", "#/waves/to/GLAZE-12", "waves to");
    await run(">waves under GLAZE-12", "#/waves/GLAZE-12", "waves under");
    await run(">search qorvex", "#/search/qorvex", "search");
    // An argument is one segment, encoded whole: an address holds `/`, and `?` `#` would be cut.
    await run(">waves to MENGER/ORG-3", "#/waves/to/MENGER%2FORG-3", "waves to");
    await run(">search a/b?c#d", "#/search/a%2Fb%3Fc%23d", "search");
    // `>wa` lists the waves pages, the names that start with it by name; arrows move among them.
    await opened(page);
    await palInput(page).fill(">wa");
    await eventually("the waves pages", async () => JSON.stringify(await shownPages(page)) === JSON.stringify(["waves", "waves in", "waves to", "waves under"]), 3_000);
    assert((await pal(page).locator("[data-palette-hit], [data-search-hit], [data-note-hit]").count()) === 0, "a page asks no tickets");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await eventually("waves under selected", async () => (await selectedPage(page)) === "waves under", 2_000);
    // A page that needs an argument says so and stays.
    await page.keyboard.press("Enter");
    await eventually("it asks for its id", async () => trimmed(await pal(page).locator("[data-palette-need]").textContent({ timeout: 500 })).includes("waves under needs an id"), 2_000);
    assert((await hash(page)) === SV.route, "no route without its id");
    // A click on it does the same: says so and stays (never #/waves/to).
    await palInput(page).fill(">waves t");
    await eventually("waves to listed", async () => (await pal(page).locator('[data-command="waves to"]').count()) === 1, 2_000);
    await pal(page).locator('[data-command="waves to"]').click();
    await eventually("a click asks for its id", async () => trimmed(await pal(page).locator("[data-palette-need]").textContent({ timeout: 500 })).includes("waves to"), 2_000);
    assert((await hash(page)) === SV.route && (await palInput(page).count()) === 1, `a click without its id stays: ${await hash(page)}`);
    const calls = await askedByGt(page);
    assert(calls.length === 0, `a page never asks find, search or the notes: ${JSON.stringify(calls)}`);
  });

  await test("gt_finds_any_page_by_any_part_of_its_name_or_address", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    // A page nobody listed by hand: `>users` offers the users page, and Enter opens #/users.
    await opened(page);
    await palInput(page).fill(">users");
    await eventually(">users offers the users page", async () => (await selectedPage(page)) === "users", 3_000);
    assert((await pal(page).locator('[data-command="users"]').getAttribute("href")) === "#/users", "it goes to #/users");
    taken(await pressed(page, "Enter"), "enter");
    await eventually("enter opens #/users", async () => (await hash(page)) === "#/users", 3_000);
    // Part of a name, any case: `>MISS` offers the permissions page (page-orgs' other address, an alias in the menu).
    await opened(page);
    await palInput(page).fill(">MISS");
    await eventually(">MISS offers permissions", async () => JSON.stringify(await shownPages(page)) === JSON.stringify(["permissions"]), 3_000);
    assert((await pal(page).locator('[data-command="permissions"]').getAttribute("href")) === "#/permissions", "it goes to #/permissions");
    assert(trimmed(await pal(page).locator('[data-command="permissions"] .cmd b').textContent()) === "miss", "the part typed is marked where it is");
    // Part of an address: `>#/gan` is no name, but the Gantt chart's address holds it.
    await palInput(page).fill(">#/gan");
    await eventually(">#/gan offers the Gantt chart", async () => (await shownPages(page)).includes("gantt"), 3_000);
    // The names that start with it first, by name, then the pages that hold it elsewhere in a name or an address, by name.
    await palInput(page).fill(">s");
    await eventually(">s: the names that start with s first, by name, then those that hold it, by name", async () => {
      const got = await shownPages(page);
      const first = got.filter((n) => n.startsWith("s"));
      return first.length > 2 && JSON.stringify(got.slice(0, first.length)) === JSON.stringify([...first].sort())
        && got.length > first.length && JSON.stringify(got.slice(first.length)) === JSON.stringify([...got.slice(first.length)].sort());
    }, 3_000);
    // Nothing matches: the palette says no page holds it.
    await palInput(page).fill(">zzz");
    await eventually(">zzz says no page holds it", async () => trimmed(await pal(page).locator("[data-empty]").textContent({ timeout: 500 })) === "No page holds “zzz”.", 3_000);
    assert((await pal(page).locator("[data-command]").count()) === 0, "nothing offered");
    // `>` alone: every page — each the top bar's menu lists among them, and those that take an argument.
    await palInput(page).fill(">");
    const all = async () => shownPages(page);
    await eventually("> lists every page", async () => (await all()).length > 30, 3_000);
    const every = await all();
    const t = page.locator("[data-surface=app-top]");
    await page.keyboard.press("Escape");
    await t.locator('[data-action="pages.open"]').click();
    await eventually("the top's menu", async () => (await t.locator("[data-pages-menu] [data-page]").count()) > 10, 3_000);
    const menu = await attrs(t.locator("[data-pages-menu] [data-page]"), "data-page");
    for (const n of menu) assert(every.includes(n), `> lists ${n}, as the top's menu does: ${JSON.stringify(every)}`);
    for (const n of ["blockers", "gantt", "sheet", "studio", "usage", "media", "users", "waves to"]) assert(every.includes(n), `> lists ${n}: ${JSON.stringify(every)}`);
    assert(!every.some((n) => /^(rhx|sv)\b/.test(n)), `no alias: ${JSON.stringify(every)}`);
    const calls = await askedByGt(page);
    assert(calls.length === 0, `> asks the tickets and the notes nothing: ${JSON.stringify(calls)}`);
  });

  await test("a_page_takes_its_argument_and_says_what_it_needs", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    // A page that takes a filter: `>gantt under ACCESS` opens the Gantt chart on `under ACCESS`.
    await opened(page);
    await palInput(page).fill(">gantt under ACCESS");
    await eventually("gantt takes the filter", async () => (await selectedPage(page)) === "gantt", 3_000);
    assert(trimmed(await pal(page).locator('[data-command="gantt"] .arg').textContent()) === "under ACCESS", "the argument is shown");
    taken(await pressed(page, "Enter"), "enter");
    await eventually("#/gantt/under%20ACCESS", async () => (await hash(page)) === "#/gantt/under%20ACCESS", 3_000);
    // The argument is missing: `>blockers` and Enter — the palette says it needs an id and stays open.
    await opened(page);
    await palInput(page).fill(">blockers");
    await eventually("blockers offered", async () => (await selectedPage(page)) === "blockers", 3_000);
    assert(trimmed(await pal(page).locator('[data-command="blockers"] .to').textContent()) === "#/blockers/‹an id›", "it shows what it needs");
    taken(await pressed(page, "Enter"), "enter");
    await eventually("it says it needs an id", async () => trimmed(await pal(page).locator("[data-palette-need]").textContent({ timeout: 500 })) === ">blockers needs an id: type it after the name", 2_000);
    assert((await hash(page)) === SV.route && (await palInput(page).count()) === 1, `it stays open, where it was: ${await hash(page)}`);
    await palInput(page).fill(">blockers GLAZE-12");
    await eventually("given one, it goes", async () => (await pal(page).locator('[data-command="blockers"]').getAttribute("href")) === "#/blockers/GLAZE-12", 2_000);
    taken(await pressed(page, "Enter"), "enter");
    await eventually("#/blockers/GLAZE-12", async () => (await hash(page)) === "#/blockers/GLAZE-12", 3_000);
  });

  await test("a_route_set_at_run_time_is_found_by_gt", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    const before = await page.evaluate(() => performance.timeOrigin);
    // A component no route draws yet (ui-versions; page-releases places it), so the page is its own, not an alias.
    const set = sy("ui", "routes", "set", "--pattern", "#/zzkiln-log", "--component", "ui-versions");
    assert(set.some((e) => e.type === "route_set"), `route set: ${JSON.stringify(set)}`);
    try {
      await opened(page);
      await palInput(page).fill(">kiln");
      await eventually("the route set is offered, no reload", async () => (await shownPages(page)).includes("zzkiln-log"), 5_000);
      assert((await pal(page).locator('[data-command="zzkiln-log"]').getAttribute("href")) === "#/zzkiln-log", "it goes to #/zzkiln-log");
      assert((await page.evaluate(() => performance.timeOrigin)) === before, "the same document: no reload");
    } finally {
      const cleared = sy("ui", "routes", "clear", "--pattern", "#/zzkiln-log");
      assert(cleared.some((e) => e.type === "route_cleared"), `route cleared: ${JSON.stringify(cleared)}`);
    }
    await eventually("cleared, it goes", async () => trimmed(await pal(page).locator("[data-empty]").textContent({ timeout: 500 })) === "No page holds “kiln”.", 5_000);
  });

  await test("the_slash_is_typed_in_the_palettes_field_and_does_not_reopen_it", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
    // On the page `/` is the board's (the filter line's, SURFACE-2): the palette stays shut.
    taken(await pressed(page, "/"), "/ on the page");
    await sleep(200);
    assert((await palInput(page).count()) === 0, "/ does not open the palette");
    taken(await pressed(page, "Control+k"), "ctrl+k");
    await eventually("ctrl+k opens the palette, its field focused", async () => palInput(page).evaluate((e) => e === document.activeElement), 2_000);
    // In a field `/` is a character: not the host's, typed, and the palette stays as it is.
    free(await pressed(page, "/"), "/ in the field");
    await eventually("the slash is typed", async () => (await palInput(page).inputValue()) === "/", 2_000);
    assert((await palInput(page).count()) === 1, "one palette, open");
  });

  await test("the_open_keys_come_and_go_with_the_palette", async () => {
    const { page } = await probed(SV.route);
    await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
    const blank = () => page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
    // The host's `?` overlay: the palette's rows, by chord.
    const chords = async () => {
      await page.keyboard.press("?");
      const sec = page.locator("[data-engine-keys] [data-component=jump-palette-sv]");
      await eventually("the ? overlay", async () => (await page.locator("[data-engine-keys]").count()) === 1, 2_000);
      const got = (await attrs(sec.locator("[data-chord]"), "data-chord")).sort();
      await page.keyboard.press("Escape");
      await eventually("the overlay closes", async () => (await page.locator("[data-engine-keys]").count()) === 0, 2_000);
      return got;
    };
    await blank();
    const closed = await chords();
    // ctrl+k is the global keys' (keys-global emits palette.open): closed, the palette holds one key, APP-130's `/`
    // (it opens the search where the page keeps `/` for no list of its own).
    assert(JSON.stringify(closed) === JSON.stringify(["/"]), `closed, the palette holds the slash alone: ${JSON.stringify(closed)}`);
    // Ten opens and closes: nothing left behind.
    for (let i = 0; i < 10; i++) {
      taken(await pressed(page, "Control+k"), `ctrl+k (${i + 1})`);
      await eventually("open", async () => (await palInput(page).count()) === 1, 2_000);
      taken(await pressed(page, "Escape"), `escape (${i + 1})`);
      await eventually("closed", async () => (await palInput(page).count()) === 0, 2_000);
    }
    await blank();
    const after = await chords();
    assert(JSON.stringify(after) === JSON.stringify(closed), `after ten opens the closed palette holds the same keys: ${JSON.stringify(after)}`);
    await pressed(page, "Enter"); // the rows' on the board (SURFACE-2), never the palette's once it is closed
    assert((await palInput(page).count()) === 0, "enter after ten opens leaves the palette shut");
    // Open, out of the field: the open-only keys are listed, once each.
    await page.keyboard.press("Control+k");
    await eventually("open", async () => (await palInput(page).count()) === 1, 2_000);
    await pal(page).locator(".palette-foot").click();
    const open = await chords();
    // ARCHIVE-9: and ctrl+i, the archive switch.
    assert(JSON.stringify(open) === JSON.stringify(["/", "arrowdown", "arrowup", "ctrl+i", "enter", "escape"]), `open, its five keys and the slash, once each: ${JSON.stringify(open)}`);
  });

  await test("a_corrected_query_says_so", async () => {
    const typo = "qorvax";
    const { searched, ids } = searchOf(typo);
    const also = (searched?.words ?? []).filter((w) => w.also?.length);
    assert(ids.includes(bodied) && also.length > 0, `search reads ${typo} as a typo: ${JSON.stringify(searched?.words)} (${ids})`);
    const { page } = await openPage(`#/search/${typo}`);
    const note = sp(page).locator("p[data-corrected]");
    await eventually("the correction is said", async () => trimmed(await note.textContent({ timeout: 1000 })).includes(also[0].also[0]), 5_000);
    assert(trimmed(await note.textContent()).includes(typo), "it names the word typed");
    await eventually("the corrected rows are marked", async () => (await sp(page).locator(`[data-search-hit="${bodied}"][data-corrected]`).count()) === 1, 5_000);
    // A query the index knows is not corrected.
    await page.evaluate(() => (location.hash = "#/search/qorvex"));
    const known = searchOf("qorvex");
    assert(!(known.searched?.words ?? []).some((w) => w.also?.length), `qorvex is no typo: ${JSON.stringify(known.searched?.words)}`);
    await eventually("qorvex's rows, uncorrected", async () => same(await resultIds(page, "search"), rest(known.ids, palFind("qorvex"))) && (await sp(page).locator("[data-results] [data-corrected]").count()) === 0, 5_000);
    await eventually("no correction for a known word", async () => (await note.count()) === 0, 5_000);
  });

  await test("a_title_is_text_never_markup", async () => {
    const id = make('<img src=x onerror="window.__xss=1">qorvex', "<b>bold</b> qorvex body");
    const { page } = await openPage("#/search/qorvex");
    await eventually("the row is drawn", async () => (await result(page, "find", id).count()) === 1, 5_000);
    assert((await sp(page).locator("img, [data-results] [data-field=title] b, [data-field=snippet] b").count()) === 0, "no element from a title or a body");
    const title = trimmed(await result(page, "find", id).locator("[data-field=title]").textContent());
    assert(title.startsWith("<img"), `the title is its text: ${title}`);
    await sleep(300);
    assert(!(await page.evaluate(() => window.__xss)), "nothing ran");
    // The palette draws it as text too.
    await page.evaluate((r) => (location.hash = r), SV.route);
    // SV-4: the board's own palette, in board-frame's section, and the search page's gone with its page.
    await eventually("the board's palette", async () => (await page.locator("[data-surface=jump-palette-sv]").count()) === 1 && (await page.locator("[data-layout=board-frame][data-slot=palette] [data-surface=jump-palette-sv]").count()) === 1);
    await page.keyboard.press("Control+k");
    await eventually("open", async () => (await palInput(page).count()) === 1, 2_000);
    await palInput(page).fill("qorvex");
    await eventually("the hit is drawn", async () => (await pal(page).locator(`[data-palette-hit="${id}"]`).count()) === 1, 3_000);
    assert((await pal(page).locator("img").count()) === 0 && !(await page.evaluate(() => window.__xss)), "the palette draws no element from a title");
  });

  // ARCHIVE-8 (the owner, 2026-11-13: "we need search to optionally search through archived"): the page's
  // archive switch, `[data-action=archived]`, off by default. Off, nothing archived is found, as ever; on
  // (#/search/:q/include/archived, and …/f/:filter after it), both lists ask under `(archived or not
  // archived)` and an archived row says so (`[data-archived]`, `[data-field=archived]`). The choice is the
  // address's: a reload keeps it. An agent says the same with the filter.
  await test("the_archive_switch_finds_archived_tickets_and_says_so", async () => {
    const EITHER = "archived or not archived";
    const live = make("the zembla shelf", "a shelf that is still in use");
    const goneTitle = make("the zembla kiln", "a kiln that was sold");
    const goneBody = make("an old firing note", "the zembla slip crazed on every pot, so the batch was thrown out");
    const archived = sy("tickets", "archive", "--ids", `${goneTitle},${goneBody}`, "--message", "the first season");
    assert(!archived.some((e) => e.type === "refused" || e.type === "error"), `archived: ${JSON.stringify(archived)}`);
    // The service: off by default, on by the filter (find and search alike).
    assert(JSON.stringify(findIds("zembla")) === JSON.stringify([live]), `find alone answers the live one: ${findIds("zembla")}`);
    assert(searchOf("zembla").ids.every((id) => id !== goneBody && id !== goneTitle), `search alone answers nothing archived: ${searchOf("zembla").ids}`);
    const found = findIds("zembla", "--filter", EITHER), searched = searchOf("zembla", "--filter", EITHER).ids;
    assert(found.includes(live) && found.includes(goneTitle), `find under the filter answers both titles: ${found}`);
    assert(searched.includes(goneBody), `search under the filter answers the archived body: ${searched}`);

    const { page } = await openPage("#/search/zembla");
    const box = sp(page).locator("input[data-action=archived]");
    await eventually("off: the live one alone", async () => JSON.stringify(await resultIds(page, "find")) === JSON.stringify([live]));
    assert(!(await box.isChecked()), "the switch is off by default");
    assert((await sp(page).locator("[data-archived]").count()) === 0 && !(await resultIds(page, "search")).includes(goneBody), "nothing archived is drawn");
    assert((await sp(page).locator("label[data-field=include]").innerText()).trim() === "include archived", "the switch is named");

    // On: the address says so, both lists find the archived, each archived row is marked.
    await box.focus();
    await page.keyboard.press(" ");
    await eventually("the address holds the choice", async () => (await hash(page)) === "#/search/zembla/include/archived", 3_000);
    const foundRecent = palFind("zembla", "--filter", EITHER);
    await eventually("find's rows, the archived too", async () => same(await resultIds(page, "find"), foundRecent), 5_000);
    await eventually("search's rows, the archived too", async () => same(await resultIds(page, "search"), rest(searched, foundRecent)), 5_000);
    assert(await box.isChecked(), "the switch is on");
    for (const [kind, id] of [["find", goneTitle], ["search", goneBody]]) {
      const row = result(page, kind, id);
      assert((await row.getAttribute("data-archived")) === "" && trimmed(await row.locator("[data-field=archived]").textContent()) === "archived", `${kind}: ${id}'s row says it is archived`);
    }
    assert((await sp(page).locator(`[data-palette-hit="${live}"][data-archived]`).count()) === 0 && (await result(page, "find", live).locator("[data-field=archived]").count()) === 0, "a live row carries no mark");
    assert(await page.evaluate(() => document.scrollingElement.scrollWidth <= document.scrollingElement.clientWidth), "the page does not scroll sideways");

    // A reload keeps it; under a filter too; off again is as before.
    await page.reload();
    await eventually("after a reload, still on", async () => (await box.isChecked()) && (await resultIds(page, "find")).includes(goneTitle), 10_000);
    await page.evaluate(() => (location.hash = "#/search/zembla/include/archived/f/" + encodeURIComponent("status Draft")));
    await eventually("under the route's filter, the archived too", async () => (await resultIds(page, "find")).includes(goneTitle) && trimmed(await sp(page).locator("[data-field=filter] code").textContent()) === "status Draft", 5_000);
    await box.click();
    await eventually("off keeps the filter", async () => (await hash(page)) === "#/search/zembla/f/" + encodeURIComponent("status Draft"), 3_000);
    await eventually("off: the live one alone again", async () => JSON.stringify(await resultIds(page, "find")) === JSON.stringify([live]), 5_000);
    sy("tickets", "restore", "--ids", `${goneTitle},${goneBody}`);
  });

  // ARCHIVE-9 (the owner, 2026-11-13: "we need it on the quick search too"): the palette's archive switch,
  // `input[data-action=archived]` beside its field, off at every load. Off, nothing archived is found; on
  // (ctrl+i, the caret staying in the field; or Tab to the box and space), both lists ask under `archived
  // or not archived` and an archived row says so (`[data-archived]`, `[data-field=archived]`), as the
  // search page's; enter opens it. `>search words` with it on routes to …/include/archived.
  await test("the_palettes_archive_switch_finds_archived_tickets_and_says_so", async () => {
    const EITHER = "archived or not archived";
    const live = make("the vexlor shelf", "a shelf that is still in use");
    const goneTitle = make("the vexlor kiln", "a kiln that was sold");
    const goneBody = make("an old glaze note", "the vexlor slip crazed on every pot, so the batch was thrown out");
    const archived = sy("tickets", "archive", "--ids", `${goneTitle},${goneBody}`, "--message", "the first season");
    assert(!archived.some((e) => e.type === "refused" || e.type === "error"), `archived: ${JSON.stringify(archived)}`);
    try {
      const found = palFind("vexlor", "--filter", EITHER), searched = searchOf("vexlor", "--filter", EITHER).ids;
      assert(found.includes(goneTitle) && searched.includes(goneBody), `the service answers the archived under the filter: ${found} / ${searched}`);
      const palHits = () => attrs(pal(page).locator("[data-palette-hit]"), "data-palette-hit");
      const palBest = () => attrs(pal(page).locator("[data-search-hit]"), "data-search-hit");
      const box = () => pal(page).locator("input[data-action=archived]");
      const inField = () => palInput(page).evaluate((e) => e === document.activeElement);

      const { page } = await probed(SV.route);
      await eventually("the board's palette is mounted", async () => (await pal(page).count()) === 1);
      await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
      await page.keyboard.press("Control+k");
      await eventually("ctrl+k opens the palette, its field focused", inField, 2_000);
      assert(!(await box().isChecked()), "the switch is off at load");
      assert(trimmed(await pal(page).locator("label[data-field=include]").innerText()) === "include archived", "the switch is named");
      await page.keyboard.type("vexlor");
      await eventually("off: the live one alone", async () => JSON.stringify(await palHits()) === JSON.stringify([live]), 3_000);
      await sleep(300);
      assert(!(await palBest()).includes(goneBody) && (await pal(page).locator("[data-archived]").count()) === 0, "off: nothing archived is drawn");

      // On by the key, the caret in the field: both lists hold the archived, each row marked.
      taken(await pressed(page, "Control+i"), "ctrl+i");
      await eventually("the switch is on", async () => box().isChecked(), 2_000);
      assert(await inField(), "the caret stays in the field");
      assert((await palInput(page).inputValue()) === "vexlor", "nothing typed into the field");
      await eventually("find's hits, the archived too", async () => JSON.stringify(await palHits()) === JSON.stringify(found), 5_000);
      await eventually("search's hits, the archived too, those not already listed", async () => JSON.stringify(await palBest()) === JSON.stringify(rest(searched, found)), 5_000);
      for (const [mark, id] of [["data-palette-hit", goneTitle], ["data-search-hit", goneBody]]) {
        const row = pal(page).locator(`[${mark}="${id}"]`);
        assert((await row.getAttribute("data-archived")) === "" && trimmed(await row.locator("[data-field=archived]").textContent()) === "archived", `${mark}: ${id}'s row says it is archived`);
      }
      assert((await pal(page).locator(`[data-palette-hit="${live}"][data-archived], [data-palette-hit="${live}"] [data-field=archived]`).count()) === 0, "a live row carries no mark");
      assert(await page.evaluate(() => document.scrollingElement.scrollWidth <= document.scrollingElement.clientWidth), "the page does not scroll sideways");
      // Typing goes on in the field; the arrows move to the archived title; enter opens it.
      await page.keyboard.type(" ");
      await page.keyboard.press("Backspace");
      const order = [...found, ...rest(searched, found)];
      for (let i = 0; i < order.indexOf(goneTitle); i++) taken(await pressed(page, "ArrowDown"), "arrowdown");
      await eventually("the archived title is selected", async () => (await pal(page).locator("[data-selected]").getAttribute("data-palette-hit", { timeout: 500 })) === goneTitle, 2_000);
      taken(await pressed(page, "Enter"), "enter");
      await eventually(`enter opens ${goneTitle}`, async () => ticketAt(await hash(page), goneTitle), 3_000);

      // Kept while the page stays loaded; off again by Tab to the box and space, then nothing archived.
      await page.evaluate((r) => (location.hash = r), SV.route);
      await eventually("the board's palette", async () => (await pal(page).count()) === 1);
      await page.locator("body").click({ position: { x: 5, y: 5 } }).catch(() => {});
      await page.keyboard.press("Control+k");
      await eventually("open again", inField, 2_000);
      assert(await box().isChecked(), "still on while the page stays loaded");
      await page.keyboard.type("vexlor");
      await eventually("the archived body found again", async () => (await palBest()).includes(goneBody), 5_000);
      await page.keyboard.press("Tab");
      assert(await box().evaluate((e) => e === document.activeElement), "Tab from the field reaches the switch");
      await page.keyboard.press(" ");
      await eventually("off by space", async () => !(await box().isChecked()), 2_000);
      await eventually("the caret back in the field", inField, 2_000);
      await eventually("off: the live one alone again", async () => JSON.stringify(await palHits()) === JSON.stringify([live]) && !(await palBest()).includes(goneBody), 5_000);

      // `>search` carries the switch to the search page.
      await page.keyboard.press("Control+i");
      await eventually("on again", async () => box().isChecked(), 2_000);
      await palInput(page).fill(">search vexlor");
      await eventually("search is the selected command", async () => (await pal(page).locator("[data-command][data-selected]").getAttribute("data-command", { timeout: 500 })) === "search", 2_000);
      await page.keyboard.press("Enter");
      await eventually(">search keeps the archive", async () => (await hash(page)) === "#/search/vexlor/include/archived", 3_000);

      // A reload: off again.
      // APP-130: at the search page the switch is the address's (on, here); the opened search's own is off again.
      await page.reload();
      await eventually("the search page draws, its switch on as its address says", async () => (await sp(page).count()) === 1 && (await sp(page).locator("input[data-action=archived]").isChecked()));
      await page.evaluate((r) => (location.hash = r), SV.route);
      await eventually("the board's palette", async () => (await page.locator("[data-layout=board-frame][data-slot=palette] [data-surface=jump-palette-sv]").count()) === 1);
      await page.locator('[data-surface=app-top] [data-action="side.fold"]').click();
      await page.locator('[data-surface=app-top] [data-action="palette.open"]').click();
      await eventually("open after a reload", async () => (await palInput(page).count()) === 1, 2_000);
      assert(!(await box().isChecked()), "a reload turns it off");
    } finally {
      sy("tickets", "restore", "--ids", `${goneTitle},${goneBody}`);
    }
  });
};

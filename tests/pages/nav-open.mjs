// SHELL.176-4 (the owner, 2026-11-14: "I want the nav to always show the
// ticket i'm open on"): the nav of a ticket — APP-120: the sidebar's tree
// (app-top's `[data-surface=tree]`, nav-tree-sv handed the open ticket as
// `current`), opened by Tickets pressed again and closed by any move, so it is
// opened again after each move here — opens the way to the
// ticket, marks its row and scrolls it into the nav's column — by a link, by
// back and forward, past a node's first page — and leaves the scroll alone once
// the person has moved the nav; a ticket the tree does not hold is pinned
// above the rows, saying why — at once, from what was read (FRAME-67), never while a page on the way is out.
//
// Marks: `[data-surface=tree]` (the column, the scroller), in it the
// nav's row `[data-nav-current=<id>]` (its link `[aria-current=page]`), the
// pin `[data-nav-pinned=<id>]` with `[data-nav-pinned-why]`, `[data-nav-mode]`.
// NAV_SHOTS=DIR keeps a screenshot of each case there.
//
// SHELL.176-7: a tap on a row with children follows it at once (a mouse still waits for a double
// click, which opens the row); a ticket opened from the board is asked for once, its body in one answer,
// and the nav reads the way up without a whole ticket.
import { INIT, sentCalls } from "../../scripts/ui-throwaway.mjs";
import { browserSession } from "../../scripts/throwaway-login.mjs";

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, groupsNow, summaries } = ctx;
  const shots = process.env.NAV_SHOTS || null;
  const shoot = async (page, name) => {
    if (!shots) return;
    await page.screenshot({ path: `${shots}/${name}.png` });
    await page.emulateMedia({ colorScheme: "dark" });
    await sleep(200);
    await page.screenshot({ path: `${shots}/${name}.dark.png` });
    await page.emulateMedia({ colorScheme: "light" });
  };
  const groups = groupsNow().filter((g) => g.root && !g.shortcode.startsWith("AAA"));
  const g = groups.at(-1);
  let n = 0;
  const make = (title, parent) => {
    const [m] = sy("tickets", "create", "--epic", g.epic, "--parent", parent, "--title", `${title} ${++n}`);
    assert(m?.ticket?.id, `made "${title}": ${JSON.stringify(m)}`);
    return m.ticket.id;
  };
  const navOf = (page) => page.locator("[data-surface=app-top] [data-surface=tree]");
  /** The tree, opened by Tickets pressed again on a ticket's page (on the board, the first press opens it too). */
  async function showTree(page) {
    const tickets = page.locator('[data-surface=app-top] a.side-link[href="#/board"]');
    await eventually("Tickets offers the tree", async () => (await navOf(page).count()) === 1 || (await tickets.getAttribute("aria-expanded")) === "false", 20_000);
    if ((await navOf(page).count()) === 0) await tickets.click();
    await eventually("the tree is drawn", async () => (await navOf(page).locator("[data-nav-mode]").count()) > 0, 20_000);
  }
  const marked = (page, id) => navOf(page).locator(`[data-nav] .nav-body [data-nav-current="${id}"]`);
  /** Whether the row is inside the nav column's visible box. */
  const inView = (page, id) => marked(page, id).first().evaluate((el) => {
    const sc = el.closest("[data-surface=tree]");
    const r = el.getBoundingClientRect(), b = sc.getBoundingClientRect();
    return r.top >= b.top - 1 && r.bottom <= b.bottom + 1;
  });
  async function openTicket(id) {
    const o = await openPage("#/board");
    await showTree(o.page);
    await navOf(o.page).locator("[data-nav]").getByRole("button", { name: "Filter and sort tickets" }).click();
    await navOf(o.page).locator("[data-nav]").getByRole("combobox", { name: "Ticket filter" }).selectOption("all");
    await o.page.evaluate(id => { location.hash = "#/ticket/" + id; }, id);
    await eventually("the ticket is drawn", async () => (await o.page.locator("[data-surface=ticket-page]").count()) === 1, 20_000);
    await showTree(o.page);
    return o;
  }

  // A chain three deep under the last shortcode's root, which a fresh browser has closed.
  const a = make("the kiln shed", g.root);
  const bb = make("the kiln", a);
  const c = make("the third firing", bb);

  await test("the_nav_opens_the_way_to_the_open_ticket", async () => {
    const { page, context } = await openTicket(c);
    try {
      await eventually(`${c}'s row is drawn and marked`, async () => (await marked(page, c).count()) === 1, 20_000);
      assert((await marked(page, c).locator("[aria-current=page]").count()) === 1, "its link says aria-current=page");
      assert((await navOf(page).locator("[data-nav] [data-nav-current]").count()) === 1, "one row is marked");
      const opened = await page.evaluate(() => JSON.parse(localStorage.getItem("menger.nav.open") || "[]"));
      assert(opened.includes(g.shortcode) && opened.includes(a) && opened.includes(bb), `the shortcode and both ancestors are open: ${opened}`);
      await eventually("the row is in the nav's view", () => inView(page, c), 5000);
      await shoot(page, "deep");
    } finally { await context.close(); }
  });

  await test("back_and_forward_move_the_mark", async () => {
    const other = groups.at(-2);
    const d = make("the glaze shelf", g.root);
    const { page, context } = await openTicket(c);
    try {
      await eventually(`${c} marked`, async () => (await marked(page, c).count()) === 1, 20_000);
      // Another ticket in another shortcode, by a link from the page.
      await page.evaluate((id) => { location.hash = `#/ticket/${id}`; }, other.root);
      await showTree(page);
      await eventually(`${other.root} marked, ${c} not`, async () => (await marked(page, other.root).count()) === 1 && (await marked(page, c).count()) === 0, 20_000);
      await page.goBack();
      await showTree(page);
      await eventually(`back: ${c} marked again`, async () => (await marked(page, c).count()) === 1 && (await marked(page, other.root).count()) === 0, 20_000);
      await page.goForward();
      await showTree(page);
      await eventually(`forward: ${other.root} marked again`, async () => (await marked(page, other.root).count()) === 1, 20_000);
      await page.evaluate((id) => { location.hash = `#/ticket/${id}`; }, d);
      await showTree(page);
      await eventually(`${d} marked`, async () => (await marked(page, d).count()) === 1, 20_000);
      await page.reload();
      await showTree(page);
      await eventually(`reloaded: ${d} marked`, async () => (await marked(page, d).count()) === 1, 20_000);
    } finally { await context.close(); }
  });

  // A child far past its parent's first page of 200: the node pages until it is drawn.
  const far = (() => {
    for (const x of [...groups].reverse()) {
      const kids = summaries("--parent", x.root, "--limit", "400", "--fields", "id").map((s) => s.id).filter((id) => !/\.\d+$/.test(id));
      if (kids.length >= 300) return kids[279];
    }
    return null;
  })();

  await test("past_the_first_page_the_row_is_drawn_and_in_view", async () => {
    assert(far, "a root with 300 children in the seed");
    const { page, context } = await openTicket(far);
    try {
      await eventually(`${far}, the 280th child, drawn and marked`, async () => (await marked(page, far).count()) === 1, 30_000);
      await eventually("and scrolled into the nav's view", () => inView(page, far), 5_000);
      assert((await navOf(page).evaluate((e) => e.scrollTop)) > 2000, "the nav scrolled down to it");
      await shoot(page, "far");
    } finally { await context.close(); }
  });

  await test("the_nav_leaves_the_scroll_to_the_person", async () => {
    assert(far, "a root with 300 children in the seed");
    // The node's second page (`limit: 400`, asked only on the way to the row) held back 1.5 s in the page, so
    // the person's wheel comes before the row, every run.
    const { page, context } = await openTicket(far);
    try {
      await context.addInitScript(() => {
        const send = WebSocket.prototype.send;
        WebSocket.prototype.send = function (d) {
          if (typeof d === "string" && d.includes('"tickets.list"') && /"limit":\s*400\b/.test(d)) { setTimeout(() => send.call(this, d), 1500); return; }
          return send.call(this, d);
        };
      });
      await page.reload();
      await showTree(page);
      const nav = navOf(page);
      await eventually("the shortcodes are drawn", async () => (await nav.locator("[data-nav-group]").count()) > 0, 20_000);
      const box = await nav.boundingBox();
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.wheel(0, 40);
      // FRAME-67: the pin is decided from what was read — while the page that holds the row is out, nothing is pinned.
      let pinned = 0;
      await eventually(`${far} drawn and marked`, async () => {
        pinned += await nav.locator("[data-nav-pinned]").count();
        return (await marked(page, far).count()) === 1;
      }, 30_000);
      assert(pinned === 0, "nothing pinned while the node's next page was out");
      await sleep(500);
      assert((await nav.locator("[data-nav-pinned]").count()) === 0, "nothing pinned once it is drawn");
      assert(!(await inView(page, far)), "the nav did not scroll to the row after the person wheeled it");
      assert((await nav.evaluate((e) => e.scrollTop)) < 1000, "the nav is where the person left it");
    } finally { await context.close(); }
  });

  await test("a_ticket_the_tree_does_not_hold_is_pinned", async () => {
    const e = make("the cracked saggar", bb);
    const out = sy("tickets", "archive", "--ids", e, "--message", "broken");
    assert(out.some((x) => x.type === "archived"), `archived: ${JSON.stringify(out)}`);
    const { page, context } = await openTicket(e);
    try {
      const pin = navOf(page).locator(`[data-nav-pinned="${e}"]`);
      await eventually(`${e} is pinned above the rows`, async () => (await pin.count()) === 1, 20_000);
      assert((await pin.locator("[data-nav-pinned-why]").textContent()).trim() === "archived", "it says why: archived");
      assert((await pin.locator("[aria-current=page]").count()) === 1, "the pinned row is marked");
      // Flat, one page of the store's order: the ticket made last is past it.
      await shoot(page, "pinned-archived");
    } finally { await context.close(); }
    const { page: p2, context: c2 } = await openTicket(c);
    try {
      await eventually(`${c} marked in Tree`, async () => (await marked(p2, c).count()) === 1, 20_000);
      // FRAME-67: a node on the way closed by the person — the row goes, and the ticket is pinned from that, at once.
      const toggle = navOf(p2).locator(`.nav-body [data-nav-toggle="${bb}"]`);
      await toggle.click();
      const closedPin = navOf(p2).locator(`[data-nav-pinned="${c}"]`);
      await eventually(`${bb} closed: ${c} is pinned`, async () => (await closedPin.count()) === 1, 2_000);
      assert((await closedPin.locator("[data-nav-pinned-why]").textContent()).trim() === "not in the tree", "it says why: not in the tree");
      await toggle.click();
      await eventually(`${bb} open again: the pin goes, the row is marked`, async () => (await closedPin.count()) === 0 && (await marked(p2, c).count()) === 1, 20_000);
      await navOf(p2).locator("[data-nav-mode=flat]").click();
      const pin = navOf(p2).locator(`[data-nav-pinned="${c}"]`);
      await eventually(`in Flat ${c} is pinned`, async () => (await pin.count()) === 1, 20_000);
      assert((await pin.locator("[data-nav-pinned-why]").textContent()).trim() === "past the first 200", "it says why: past the first 200");
      await navOf(p2).locator("[data-nav-mode=tree]").click();
      await eventually("back in Tree, the pin goes and the row is marked", async () => (await pin.count()) === 0 && (await marked(p2, c).count()) === 1, 20_000);
    } finally { await c2.close(); }
  });

  // SHELL.176-7 (the owner, 2026-11-17: "menger takes forever on mobile to load a page when clicking from
  // the nav. what's that ?"): a tap follows a row with children at once; the ticket's body is read once.
  const rowLink = (page, id) => navOf(page).locator(`[data-nav] .nav-body a[data-nav-row="${id}"]`).first();
  /** The page's clock from the tap's end (the finger lifted: the touch's end, else the pointer's up — the
   *  driver's start and end of a touch are two round trips apart) to the next change of the address, as
   *  `hashchange` hears it. */
  const ARM = () => {
    window.__tap = { down: null, moved: null };
    const press = () => { if (window.__tap.down == null || window.__tap.moved != null) window.__tap = { down: performance.now(), moved: null }; };
    for (const ev of ["touchend", "pointerup", "mouseup"]) addEventListener(ev, press, { capture: true });
    addEventListener("hashchange", () => { if (window.__tap.down != null && window.__tap.moved == null) window.__tap.moved = performance.now(); });
  };
  const tapTimes = (page) => page.evaluate(() => window.__tap);

  await test("a_tap_on_a_row_with_children_follows_at_once", async () => {
    // A touch screen: the click a tap makes says `pointerType: touch`.
    const context = await ctx.browser.newContext({ viewport: { width: 1440, height: 900 }, hasTouch: true });
    try {
      await context.addCookies((await browserSession(ctx.server.origin, "owner")).cookies); // KEEL-48: the owner's browser
      await context.addInitScript(INIT);
      await context.addInitScript(ARM);
      const page = await context.newPage();
      await page.goto(`${ctx.server.origin}/app/#/ticket/${c}`);
      await showTree(page);
      await eventually(`${c} marked, ${bb}'s row drawn`, async () => (await marked(page, c).count()) === 1 && (await rowLink(page, bb).count()) === 1, 20_000);
      await rowLink(page, bb).tap();
      await eventually(`the address is ${bb}'s`, async () => ctx.ticketAt(await page.evaluate(() => location.hash), bb), 5_000);
      // `location.hash` moves at once, `hashchange` a task later: wait for the page to have heard it, then read its clock.
      await eventually("the page heard the address change", async () => (await tapTimes(page)).moved != null, 5_000);
      const t = await tapTimes(page);
      assert(t.down != null && t.moved != null && t.moved - t.down < 50, `the address changed within 50 ms of the tap (${Math.round(t.moved - t.down)} ms)`);
      // The opener still opens and closes the row on a tap, and follows nothing (the move closed the tree: open it again).
      await showTree(page);
      await eventually(`${bb} marked`, async () => (await marked(page, bb).count()) === 1, 20_000);
      const item = navOf(page).locator(`.nav-body [role=treeitem]:has(> .nav-row [data-nav-toggle="${bb}"])`).first();
      const was = await item.getAttribute("aria-expanded");
      await navOf(page).locator(`.nav-body [data-nav-toggle="${bb}"]`).first().tap();
      await eventually("the toggle flipped the row", async () => (await item.getAttribute("aria-expanded")) !== was, 2_000);
      assert(ctx.ticketAt(await page.evaluate(() => location.hash), bb), "the toggle followed no link");
    } finally { await context.close(); }
  });

  await test("a_mouse_click_waits_for_a_double_click_and_a_double_click_opens_the_row", async () => {
    const { page, context } = await openTicket(c);
    try {
      await context.addInitScript(ARM);
      await page.reload();
      await showTree(page);
      await eventually(`${c} marked, ${bb}'s row drawn`, async () => (await marked(page, c).count()) === 1 && (await rowLink(page, bb).count()) === 1, 20_000);
      // A double click opens or closes the row and follows nothing.
      const item = navOf(page).locator(`.nav-body [role=treeitem]:has(> .nav-row [data-nav-toggle="${bb}"])`).first();
      const was = await item.getAttribute("aria-expanded");
      await rowLink(page, bb).dblclick();
      await eventually("the double click flipped the row", async () => (await item.getAttribute("aria-expanded")) !== was, 2_000);
      await sleep(400);
      assert(ctx.ticketAt(await page.evaluate(() => location.hash), c), "the double click followed no link");
      await rowLink(page, bb).dblclick();
      await eventually("and back", async () => (await item.getAttribute("aria-expanded")) === was, 2_000);
      await sleep(400);
      // One click: the link, after the wait for a second.
      await rowLink(page, bb).click();
      await eventually(`the address is ${bb}'s`, async () => ctx.ticketAt(await page.evaluate(() => location.hash), bb), 5_000);
      const t = await tapTimes(page);
      assert(t.moved - t.down >= 200, `a mouse waits out the double click (${Math.round(t.moved - t.down)} ms)`);
    } finally { await context.close(); }
  });

  await test("a_ticket_opened_from_the_board_is_read_once", async () => {
    const MARK = `the-kiln-log-${Date.now().toString(36)}`;
    const file = ctx.path.join(ctx.path.dirname(ctx.session), `nav-once-${MARK}.md`);
    ctx.fs.writeFileSync(file, `A body read once: ${MARK}.\n\n${"The firing log, line by line. ".repeat(400)}\n`);
    const [m] = sy("tickets", "create", "--epic", g.epic, "--parent", bb, "--title", `the log ${++n}`, "--body", `@${file}`);
    const d = m?.ticket?.id;
    assert(d, `made the logged ticket: ${JSON.stringify(m)}`);
    const { page, context } = await openPage("#/board");
    try {
      // Every frame the page receives, kept (from the next load on).
      await context.addInitScript(() => {
        const R = (window.__recv = []);
        const W = window.WebSocket;
        window.WebSocket = class extends W {
          constructor(...a) { super(...a); this.addEventListener("message", (e) => R.push({ t: performance.now(), d: typeof e.data === "string" ? e.data : "" })); }
        };
      });
      await page.reload();
      await eventually("the board is drawn", async () => (await page.locator("[data-board][data-drawn]").count()) > 0, 20_000);
      await sleep(500);
      const t0 = await page.evaluate(() => performance.now());
      await page.evaluate((id) => { location.hash = `#/ticket/${id}`; }, d);
      await eventually(`${d} drawn, its body`, async () => (await page.locator(`[data-surface=ticket-page][data-ticket="${d}"] [data-ticket-title]`).count()) === 1
        && (await page.getByText(MARK).count()) > 0, 20_000);
      await showTree(page);
      await eventually(`${d}'s row in the nav`, async () => (await marked(page, d).count()) === 1, 20_000);
      await sleep(1500);
      const gets = (await sentCalls(page)).filter((x) => x.t >= t0 && x.method === "tickets.get" && x.params.id === d);
      assert(gets.length === 1, `tickets.get for ${d} is sent once (${gets.length})`);
      const bodies = await page.evaluate(([t, mark]) => window.__recv.filter((r) => r.t >= t && r.d.includes(mark)).length, [t0, MARK]);
      assert(bodies === 1, `one answer carries its body (${bodies})`);
      // The nav read the way up by thinned rows: no whole ancestor (the head's chip reads the parent, bb).
      const sent = (await sentCalls(page)).filter((x) => x.t >= t0);
      const up = sent.filter((x) => x.method === "tickets.get" && [a, g.root].includes(x.params.id));
      assert(up.length === 0, `no ancestor read whole (${up.map((x) => x.params.id)})`);
      const way = sent.filter((x) => x.method === "tickets.list" && /^ticket /.test(x.params.filter ?? ""));
      assert(way.length >= 3 && way.every((x) => Array.isArray(x.params.fields) && !x.params.fields.includes("body")), `the way read as thinned rows (${way.length})`);
    } finally { await context.close(); }
  });

  // SHELL.176-7: a row links by uid (`#/t/<uid>/…`). page-t reads the uid, then the key is read once for both
  // the check for a namesake (page-t-key) and the page (page-ticket): two answers carry the body, not three.
  await test("a_ticket_opened_by_its_uid_link_reads_its_key_once", async () => {
    const MARK = `the-glaze-log-${Date.now().toString(36)}`;
    const file = ctx.path.join(ctx.path.dirname(ctx.session), `nav-uid-${MARK}.md`);
    ctx.fs.writeFileSync(file, `A body by uid: ${MARK}.\n\n${"The glaze log, line by line. ".repeat(400)}\n`);
    const [m] = sy("tickets", "create", "--epic", g.epic, "--parent", bb, "--title", `the glaze ${++n}`, "--body", `@${file}`);
    const d = m?.ticket?.id, uid = m?.ticket?.uid;
    assert(d && uid, `made the logged ticket with its uid: ${JSON.stringify(m)}`);
    const { page, context } = await openPage("#/board");
    try {
      await context.addInitScript(() => {
        const R = (window.__recv = []);
        const W = window.WebSocket;
        window.WebSocket = class extends W {
          constructor(...a) { super(...a); this.addEventListener("message", (e) => R.push({ t: performance.now(), d: typeof e.data === "string" ? e.data : "" })); }
        };
      });
      await page.reload();
      await eventually("the board is drawn", async () => (await page.locator("[data-board][data-drawn]").count()) > 0, 20_000);
      await sleep(500);
      const t0 = await page.evaluate(() => performance.now());
      await page.evaluate((u) => { location.hash = `#/t/${u}`; }, uid);
      await eventually(`${d} drawn by its uid, its body`, async () => (await page.locator(`[data-surface=ticket-by-uid][data-uid="${uid}"] [data-surface=ticket-page][data-ticket="${d}"] [data-ticket-title]`).count()) === 1
        && (await page.getByText(MARK).count()) > 0, 20_000);
      await showTree(page);
      await eventually(`${d}'s row in the nav`, async () => (await marked(page, d).count()) === 1, 20_000);
      await sleep(1500);
      const gets = (await sentCalls(page)).filter((x) => x.t >= t0 && x.method === "tickets.get");
      const byUid = gets.filter((x) => x.params.id === uid).length, byKey = gets.filter((x) => x.params.id === d).length;
      assert(byUid === 1, `tickets.get for the uid is sent once (${byUid})`);
      assert(byKey === 1, `tickets.get for the key ${d} is sent once, for the namesake's check and the page both (${byKey})`);
      const bodies = await page.evaluate(([t, mark]) => window.__recv.filter((r) => r.t >= t && r.d.includes(mark)).length, [t0, MARK]);
      assert(bodies === 2, `two answers carry its body, the uid's and the key's (${bodies})`);
    } finally { await context.close(); }
  });
};

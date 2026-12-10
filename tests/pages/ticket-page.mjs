// SURFACE-3: the ticket page, whole — composed of its parts, each a svelte/1
// component the host fills into its bound mark; STUDIO-12: the page is
// page-ticket (SV-4: svelte/1), its root still `[data-surface=ticket-page]`.
// Marks: `[data-surface=ticket-page]` (`[data-loading]`, `[data-empty]` "No
// ticket …", `[data-deleted]`), `[data-surface=ticket-head]`
// `[data-field=id|title|kind|status|severity|labels|parent|address]`,
// `[data-badge=hidden|archived|frozen]` and `[data-sib=prev|next]`,
// `[data-surface=ticket-body]` `[data-field=body]` (SURFACE-16: drawn by `[data-surface=ticket-view]`, the
// rendering alone, its code inlined: props in, no call), `[data-surface=ticket-relations]`
// (`[data-ticket-child=<id>]`, `[data-field=blocked_by|unlocks]`), `[data-surface=ticket-subtasks]`
// (`[data-id]`, `[data-form=tickets.subtasks.create]`, `[data-refused]`), `[data-surface=ticket-commits]`
// (`[data-id=<ref>]`, `[data-form=tickets.commits.link]`, `[data-action=tickets.commits.unlink]`,
// `[data-refused]`), `[data-surface=ticket-history]` (`[data-transition]`, `[data-field=from|to|at|actor]`),
// `[data-surface=ticket-revisions]` (`[data-open]`, `li[data-id=<rev>]` `[data-ab=a|b]`, `[data-view=side|text|was]`,
// `[data-revision-open]`, `[data-diff]` `[data-side-by-side]` `[data-text]`, `[data-pick]`), and the other
// tickets' marks `[data-mark=X]` (carrying `data-id`) holding — or being — the bound mark
// `[data-slot=X][data-component=X]` for ticket-edit, ticket-actions (SURFACE-4; the page's
// wrapper around its ticket-edit mark, STUDIO-12) and work-blockers (SURFACE-7, ticket-relations' own).
import { bundle, playwright, push, sentCalls, webkit } from "../../scripts/ui-throwaway.mjs";
import { browserSession } from "../../scripts/throwaway-login.mjs";

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, groupsNow, fs, path, session, server, v1, ticketAt } = ctx;
  const trimmed = (t) => String(t ?? "").trim();
  const text = async (loc) => trimmed(await loc.first().textContent({ timeout: 1000 }));
  const scratch = path.dirname(session);
  // The page is page-ticket (rhx, STUDIO-12) at #/ticket/:id and its alias #/sv/ticket/:id.
  const ROUTE = "#/sv/ticket/";
  let n = 0;
  const root = () => groupsNow().filter((g) => g.root && !g.shortcode.startsWith("AAA")).at(-1);
  /** A fresh ticket under the last shortcode's root: its row, as `create` answers it. */
  function made(title, ...flags) {
    const g = root();
    const [m] = sy("tickets", "create", "--epic", g.epic, "--parent", g.root, "--title", `${title} ${++n}`, ...flags);
    assert(m?.ticket?.id, `made "${title}": ${JSON.stringify(m)}`);
    return m.ticket;
  }
  const body = (md) => {
    const f = path.join(scratch, `s3-body-${++n}.md`);
    fs.writeFileSync(f, md);
    return `@${f}`;
  };
  async function open(id) {
    const o = await openPage(`${ROUTE}${id}`);
    const tp = o.page.locator("[data-surface=ticket-page]");
    await eventually(`#/ticket/${id} draws its head`, async () => (await text(tp.locator("[data-surface=ticket-head] [data-field=title]"))).length > 0, 10_000);
    return { ...o, tp };
  }

  // APP-135. Both widths open the same ticket with its details in their default state.
  let datedTicket;
  function dated() {
    if (!datedTicket) {
      const { id } = made("a dated ticket", "--body", body("First firing"));
      sy("tickets", "amend", "--id", id, "--body", body("Second firing"));
      datedTicket = sy("tickets", "get", "--id", id)[0].ticket;
    }
    return datedTicket;
  }
  for (const [device, width, height, timezoneId] of [
    ["phone", 390, 844, "Pacific/Kiritimati"],
    ["desk", 1440, 900, "America/Adak"],
  ]) {
    await test(`creation_and_history_on_a_${device}`, async () => {
      const t = dated();
      const { context, page } = await openPage(`${ROUTE}${t.id}`);
      try {
        await page.setViewportSize({ width, height });
        const devtools = await context.newCDPSession(page);
        await devtools.send("Emulation.setTimezoneOverride", { timezoneId });
        await page.reload();
        const head = page.locator("[data-surface=ticket-head]");
        await head.locator("h1").waitFor();
        const date = head.locator("time[datetime]").first();
        assert(await date.count() === 1 && await date.isVisible(), "the creation date is visible by the title");
        const dateBox = await date.boundingBox();
        assert(dateBox.y >= 0 && dateBox.y + dateBox.height <= height, "the date is visible on opening");
        const local = await page.evaluate(ms => {
          const d = new Date(ms);
          return { day: d.toLocaleDateString(undefined, { dateStyle: "medium" }),
            full: d.toLocaleString(undefined, { dateStyle: "long", timeStyle: "long" }), iso: d.toISOString() };
        }, t.created_unix * 1000);
        assert(await date.getAttribute("datetime") === local.iso && await text(date) === local.day, "the head shows the date in the reader's timezone");
        const h = page.locator("[data-surface=ticket-history]");
        const main = page.locator(".tp .cell.main");
        assert(await main.locator("[data-surface=ticket-history]").count() === 1 && await h.count() === 1, "one history in the main column");
        assert(await main.evaluate(el => el.lastElementChild.contains(el.querySelector("[data-surface=ticket-history]"))), "history ends the main column");
        assert(await page.locator("[data-side-hide]").getAttribute("aria-expanded") === String(device === "desk"), "details are in their default state");
        await h.scrollIntoViewIfNeeded();
        await eventually("the foot shows the body amendment and the creation", async () =>
          await h.locator("[data-transition=body]").isVisible() && await h.locator("[data-transition=status]").isVisible());
        const birth = sy("tickets", "history", "--id", t.id).map(e => e.transition).find(h => h?.field === "status" && h.from == null);
        const creator = birth.name || birth.actor;
        const trigger = head.locator("summary:has(time[datetime])");
        const hover = await trigger.getAttribute("title");
        assert(hover.includes(creator) && hover.includes(local.full), "hover gives creator and full local time");
        await trigger.click();
        const detail = head.locator("details[open]");
        assert((await detail.innerText()).includes(creator) && (await detail.innerText()).includes(local.full), "one press reveals creator and full local time");
        const box = await trigger.boundingBox();
        assert(box.height >= 44 && box.width >= 44, "the date has a finger-sized target");
      } finally { await context.close(); }
    });
  }

  await test("a_transition_arrives_at_the_head_of_history", async () => {
    const t = made("an open ticket", "--body", body("First firing"));
    const { page, tp, context } = await open(t.id);
    try {
      await page.setViewportSize({ width: 390, height: 844 });
      const h = tp.locator(".main [data-surface=ticket-history]");
      await eventually("the creation is at the foot", async () => await h.locator("[data-transition=status]").count() === 1);
      const origin = await ctx.marked(page);
      sy("tickets", "amend", "--id", t.id, "--body", body("Revised firing"));
      await eventually("the body amendment arrives live", async () => await h.locator("[data-transition=body]").count() === 1);
      sy("tickets", "set_status", "--id", t.id, "--status", "Pending", "--message", "Kiln is booked");
      const first = h.locator("li").first();
      await eventually("the new status leads the combined history", async () =>
        await text(first.locator("[data-field=to]")) === "Pending" && await text(first.locator(".why")) === "Kiln is booked");
      assert(await text(first.locator("[data-field=actor]")) && await text(first.locator("time")), "the new row says who and when");
      await ctx.sameDocument(page, origin, "a transition and a body amendment");
    } finally { await context.close(); }
  });

  await test("a_sixty_entry_history_folds_and_opens", async () => {
    const t = made("a long history", "--body", body("First firing"));
    sy("tickets", "amend", "--id", t.id, "--body", body("Second firing"));
    // One birth, one old body revision, then 58 distinct transitions.
    for (let i = 1; i <= 58; i++) sy("tickets", "set_status", "--id", t.id,
      "--status", i % 2 ? "Pending" : "Ready", "--message", `Firing ${i}`);
    const { tp, context } = await open(t.id);
    try {
      const h = tp.locator("[data-surface=ticket-history]");
      const rows = h.locator("li");
      await eventually("the latest firing has arrived", async () => (await text(rows.first())).includes("Firing 58"));
      const shown = await rows.count();
      assert(shown === 5, `only the newest five are drawn (saw ${shown})`);
      assert((await rows.locator(".why").allTextContents()).join(",") ===
        ["Firing 58", "Firing 57", "Firing 56", "Firing 55", "Firing 54"].join(","), "the preview runs newest first");
      const more = h.getByRole("button", { name: "show all 60", exact: true });
      assert(await more.count() === 1, "one press offers all sixty entries");
      assert((await more.boundingBox()).height >= 44, "the fold has a finger-sized target");
      await more.click();
      await eventually("all sixty entries, including the old amendment", async () =>
        await rows.count() === 60 && await h.locator("[data-transition=body]").count() === 1);
      assert((await text(rows.last())).includes("created"), "creation is last");
      await h.getByRole("button", { name: "show fewer" }).click();
      assert(await rows.count() === shown, "folding restores the newest entries");
    } finally { await context.close(); }
  });

  // APP-120 (the margin redesign): the tree is the sidebar's, not a column of the ticket's page. On a ticket's
  // page, Tickets pressed again opens it (`[data-surface=tree]`, nav-tree-sv inside) beside the sidebar, left of
  // the ticket, to the bottom of the window (the plain route: the tree is the app's, under `#/ticket/` and `#/t/`); pressed again, or Escape, closes it; a page opened again starts
  // with it closed (it is not kept), and going anywhere closes it.
  const tickets = (page) => page.locator('[data-surface=app-top] a.side-link[href="#/board"]');
  const tree = (page) => page.locator("[data-surface=app-top] [data-surface=tree]");
  async function openTree(page) {
    await eventually("Tickets is pressed on a ticket's page", async () => (await tickets(page).getAttribute("aria-expanded")) === "false", 20_000);
    await tickets(page).click();
    await eventually("the tree is drawn", async () => (await tree(page).locator("[data-nav-mode]").count()) > 0, 20_000);
    return tree(page);
  }
  await test("the_nav_sits_beside_the_ticket_and_collapses", async () => {
    const g = root();
    const { context, page } = await openPage(`#/ticket/${g.root}`);
    try {
      await eventually("the ticket is drawn", async () => (await page.locator("[data-surface=ticket-head] [data-field=title]").count()) > 0, 20_000);
      assert((await tree(page).count()) === 0, "the tree starts closed");
      const nav = await openTree(page);
      assert((await tickets(page).getAttribute("aria-expanded")) === "true", "Tickets says the tree is open");
      const side = await page.locator("[data-surface=app-top]").evaluate((e) => e.getBoundingClientRect().right);
      // It slides in (tree-in): where it stands is where it comes to rest.
      await eventually("the tree stands beside the sidebar", async () => Math.abs((await nav.evaluate((e) => e.getBoundingClientRect().left)) - side) <= 1, 5_000);
      const left = await nav.evaluate((e) => e.getBoundingClientRect().left);
      const ticketRight = await page.locator("[data-surface=ticket-page]").evaluate((e) => e.getBoundingClientRect().right);
      assert(left < ticketRight, `the tree (${left}) is over the ticket's left (${ticketRight})`);
      const fills = await nav.evaluate((e) => { const r = e.getBoundingClientRect(); return Math.abs(r.bottom - innerHeight) <= 1 && r.top >= 0; });
      assert(fills, "the tree runs to the bottom of the window");
      await tickets(page).click();
      await eventually("pressed again, the tree is not placed", async () => (await tree(page).count()) === 0 && (await tickets(page).getAttribute("aria-expanded")) === "false", 5_000);
      await openTree(page);
      await page.keyboard.press("Escape");
      await eventually("Escape closes it", async () => (await tree(page).count()) === 0, 5_000);
      await openTree(page);
      await page.reload();
      await eventually("opened again, the page is drawn", async () => (await page.locator("[data-surface=ticket-head] [data-field=title]").count()) > 0, 20_000);
      await eventually("and the tree is closed: it is not kept", async () => (await tickets(page).getAttribute("aria-expanded")) === "false" && (await tree(page).count()) === 0, 20_000);
      await openTree(page);
      await page.evaluate(() => (location.hash = "#/queue"));
      await eventually("going anywhere closes it", async () => (await tree(page).count()) === 0, 5_000);
    } finally { await context.close(); }
  });

  // EDITOR-25: the owner, 2026-11-13: "I don't want scroll bar on the nav". Taller than the window, the tree
  // (APP-120: the nav is the sidebar's tree) still scrolls (by the wheel, and by script as keys and touch do),
  // and shows no bar: `scrollbar-width: none`, no width taken by one (`offsetWidth === clientWidth` less its border).
  await test("the_nav_scrolls_with_no_scroll_bar", async () => {
    const g = root();
    const { context, page } = await openPage(`#/ticket/${g.root}`);
    try {
      await page.setViewportSize({ width: 1280, height: 400 });
      const nav = await openTree(page);
      // Taller than itself whatever the seed: a spacer under the tree, as a long tree would be.
      await nav.evaluate((e) => { const s = document.createElement("div"); s.style.height = "3000px"; s.dataset.spacer = ""; e.append(s); });
      const m = await nav.evaluate((e) => { const c = getComputedStyle(e); return { sh: e.scrollHeight, ch: e.clientHeight, ow: e.offsetWidth, cw: e.clientWidth, bl: parseFloat(c.borderLeftWidth), br: parseFloat(c.borderRightWidth), sbw: c.scrollbarWidth, oy: c.overflowY }; });
      assert(m.sh > m.ch, `the nav is taller than its box: ${JSON.stringify(m)}`);
      assert(m.oy === "auto" || m.oy === "scroll", `the nav scrolls: ${JSON.stringify(m)}`);
      assert(m.sbw === "none", `no scroll bar drawn: scrollbar-width ${m.sbw}`);
      assert(m.ow - m.bl - m.br === m.cw, `no width taken by a bar: ${JSON.stringify(m)}`);
      const box = await nav.boundingBox();
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.wheel(0, 600);
      await eventually("the wheel scrolls it", async () => (await nav.evaluate((e) => e.scrollTop)) > 0, 5_000);
    } finally { await context.close(); }
  });

  // The column right of the body collapses the same way: hidden, its parts are not placed and the body takes
  // the width; hidden still when the page is opened again.
  await test("the_side_column_collapses", async () => {
    const t = made("the kiln's side");
    const { page, tp, context } = await open(t.id);
    try {
      const grid = page.locator("[data-surface=ticket-page] .tp");
      await eventually("the side is drawn", async () => (await tp.locator("[data-mark=ticket-actions]").count()) === 1, 10_000);
      assert((await grid.getAttribute("data-side")) === "open", "the side starts open");
      const width = () => tp.locator("[data-surface=ticket-body]").evaluate((e) => e.getBoundingClientRect().width);
      const before = await width();
      await page.locator("[data-side-hide]").click();
      await eventually("hidden, its parts are not placed", async () => (await grid.getAttribute("data-side")) === "closed" && (await tp.locator("[data-mark=ticket-actions], [data-surface=ticket-commits], [data-surface=ticket-revisions]").count()) === 0, 5_000);
      assert(await tp.locator(".main [data-surface=ticket-history]").isVisible(), "history stays in the main column with details hidden");
      assert((await width()) > before + 200, "the body takes the width");
      await page.reload();
      await eventually("it is hidden still", async () => (await page.locator("[data-surface=ticket-page] .tp").getAttribute("data-side").catch(() => null)) === "closed", 20_000);
      await page.locator("[data-side-hide]").click();
      await eventually("shown again", async () => (await page.locator("[data-surface=ticket-page] [data-mark=ticket-actions]").count()) === 1, 10_000);
    } finally { await context.close(); }
  });

  // The column right of the body collapses by itself under 1360px, before the nav (which goes under 960px):
  // its button shows it there without keeping anything, and a column hidden by hand stays hidden at every
  // width. Collapsed either way, its parts are not placed. Each width is set after the page opens, then the
  // page is reloaded where it must be opened at that width.
  await test("the_side_column_collapses_by_width", async () => {
    const t = made("the kiln's narrow window");
    const { page, tp, context } = await open(t.id);
    try {
      const grid = () => page.locator("[data-surface=ticket-page] .tp");
      const parts = () => page.locator("[data-surface=ticket-page]").locator("[data-mark=ticket-actions], [data-surface=ticket-commits], [data-surface=ticket-revisions]").count();
      // APP-120: the nav is the sidebar's tree, drawn only when Tickets is pressed again; at any width the page
      // starts with it closed and the sidebar offering it.
      const navOffered = async () => (await page.locator("[data-surface=app-top] [data-surface=tree]").count()) === 0 && (await page.locator('[data-surface=app-top] a.side-link[href="#/board"]').isVisible());
      const state = async () => [await grid().getAttribute("data-side", { timeout: 1000 }).catch(() => null), await grid().getAttribute("data-side-why", { timeout: 1000 }).catch(() => null)];
      const collapsed = (why) => async () => { const [s, w] = await state(); return s === "closed" && w === why && (await parts()) === 0; };
      const drawn = async () => (await state())[0] === "open" && (await page.locator("[data-surface=ticket-page] [data-mark=ticket-actions]").count()) === 1;
      const reopen = async () => {
        await page.reload();
        await eventually("the head is drawn again", async () => (await text(page.locator("[data-surface=ticket-head] [data-field=title]"))).length > 0, 20_000);
      };
      // 1. Opened at 1200px, nothing hidden: the tree offered (not drawn over the page), the column collapsed, its button offers it.
      await page.setViewportSize({ width: 1200, height: 900 });
      await reopen();
      await eventually("at 1200px the column is collapsed for want of room", collapsed("width"), 10_000);
      assert(await navOffered(), "at 1200px the tree is offered by the sidebar, not drawn over the ticket");
      const button = page.locator("[data-side-hide]");
      assert((await button.getAttribute("aria-expanded")) === "false" && /show/i.test(await button.getAttribute("title")), "its button offers to show it");
      // 2. Widened to 1500px: drawn, with no click.
      await page.setViewportSize({ width: 1500, height: 900 });
      await eventually("widened, the column is drawn by itself", drawn, 10_000);
      // 3. At 1200px the button shows it; nothing is kept, so at 1500px after a reload it is shown as well.
      await page.setViewportSize({ width: 1200, height: 900 });
      await eventually("narrowed, it collapses again", collapsed("width"), 10_000);
      await button.click();
      await eventually("its button shows it in the narrow window", drawn, 10_000);
      assert((await page.evaluate(() => localStorage.getItem("menger.ticket.side"))) !== "closed", "showing it kept no hidden");
      await page.setViewportSize({ width: 1500, height: 900 });
      await reopen();
      await eventually("reloaded at 1500px, it is shown", drawn, 10_000);
      // 4. Hidden by hand at 1500px: hidden at 1200px and at 1500px again.
      await page.locator("[data-side-hide]").click();
      await eventually("hidden by hand", collapsed("hand"), 5_000);
      await page.setViewportSize({ width: 1200, height: 900 });
      await eventually("narrowed, hidden by hand still", collapsed("hand"), 5_000);
      await page.setViewportSize({ width: 1500, height: 900 });
      await eventually("widened, hidden by hand still", collapsed("hand"), 5_000);
      await page.locator("[data-side-hide]").click();
      await eventually("shown again by hand", drawn, 10_000);
      // 5. Opened at 800px: neither the tree nor the column is drawn, and the body has the page's width.
      await page.setViewportSize({ width: 800, height: 900 });
      await reopen();
      await eventually("at 800px the column is collapsed", collapsed("width"), 10_000);
      assert(await navOffered(), "at 800px the tree is not drawn");
      const w = await tp.locator("[data-surface=ticket-body]").evaluate((e) => e.getBoundingClientRect().width);
      const pw = await tp.evaluate((e) => e.getBoundingClientRect().width);
      assert(w >= pw * 0.85, `the body has the page's width (${w} of ${pw}, the sidebar beside it)`);
    } finally { await context.close(); }
  });

  // A link by uid followed from a ticket's page gives the page another ticket: the page, the sidebar and the
  // frame's top (APP-120: app-frame's `top`, app-top, the nav's place now) are the ones that were there
  // (nothing flashes), and the head says the new ticket.
  await test("a_ticket_followed_from_a_ticket_keeps_the_page", async () => {
    const a = made("the kiln, stayed on"), z = made("the kiln, gone to");
    const hashOf = async (id) => {
      const o = await openPage(`${ROUTE}${id}`);
      try {
        await eventually(`${id}'s address is its uid's`, async () => /#\/(?:sv\/)?t\//.test(o.page.url()), 10_000);
        return o.page.url().slice(o.page.url().indexOf("#"));
      } finally { await o.context.close(); }
    };
    const ha = await hashOf(a.id), hz = await hashOf(z.id);
    const { context, page } = await openPage(ha);
    try {
      const head = page.locator("[data-surface=ticket-head] [data-field=title]");
      await eventually("the first is drawn, the sidebar too", async () => /stayed on/.test(await text(head)) && (await page.locator("app-frame [data-slot=top][data-here] [data-surface=app-top] .side-main").count()) > 0, 20_000);
      await page.evaluate(() => { const q = (s) => document.querySelector(s); window.__kept = { page: q(".page-ticket"), nav: q("[data-surface=app-top] .side-main"), top: q("app-frame [data-slot=top][data-here] > *") }; });
      for (const [hash, want] of [[hz, /gone to/], [ha, /stayed on/]]) {
        await page.evaluate((h) => { location.hash = h.slice(1); }, hash);
        await eventually(`the head says ${want}`, async () => want.test(await text(head)), 10_000);
        const kept = await page.evaluate(() => Object.entries(window.__kept).filter(([, n]) => !n || !document.contains(n)).map(([k]) => k));
        assert(kept.length === 0, `made again: ${kept.join(", ")}`);
      }
    } finally { await context.close(); }
  });

  await test("the_page_draws_every_field", async () => {
    const parent = made("the kiln's parent");
    const blocker = made("the kiln's blocker");
    const t = made("the kiln, every field", "--severity", "High", "--blocked-by", blocker.id, "--body", body("The **glaze** fires at cone 6.\n\n- bisque\n- glaze\n"));
    sy("tickets", "set_parent", "--id", t.id, "--parent", parent.id);
    sy("tickets", "label", "--id", t.id, "--add", "needs-you");
    const sibling = sy("tickets", "create", "--epic", parent.epic, "--parent", parent.id, "--title", "the kiln next door")[0].ticket;
    const child = sy("tickets", "create", "--epic", t.epic, "--parent", t.id, "--title", "the kiln shelf")[0].ticket;
    const { page, tp, context } = await open(t.id);
    try {
      const head = tp.locator("[data-surface=ticket-head]");
      const family = head.locator("[data-ticket-family]");
      for (const [group, related] of [["Siblings", sibling], ["Children", child]]) {
        const link = family.locator(`[data-family-group="${group}"] a[data-menu-ticket="${related.id}"]`);
        await eventually(group + " links by uid", async () => (await link.getAttribute("href", { timeout: 1000 })).includes("/" + related.uid + "/"), 5000);
      }
      assert(await family.locator(`[data-family-group=Siblings] a[data-menu-ticket="${t.id}"]`).count() === 0);
      const f = (name) => head.locator(`[data-field=${name}]`);
      assert((await text(f("id"))) === t.id, `id ${t.id}`);
      assert((await text(f("title"))) === t.title, `title ${t.title}`);
      assert((await text(f("kind"))) === t.kind, `kind ${t.kind}`);
      assert((await text(f("status"))) === t.status, `status ${t.status}`);
      assert((await f("status").getAttribute("data-status")) === t.status, "the status chip carries its status");
      await eventually("severity High", async () => (await f("severity").getAttribute("data-severity")) === "High");
      await eventually("the label", async () => (await f("labels").locator("[data-label=needs-you]").count()) === 1);
      await eventually("the parent chip", async () => (await f("parent").locator(`[data-chip=parent][data-chip-id="${parent.id}"]`).count()) === 1);
      assert((await text(f("address"))).includes(t.id), `the address names ${t.id}: ${await text(f("address"))}`);
      const b = tp.locator("[data-surface=ticket-body] [data-field=body]");
      assert((await text(b)).includes("fires at cone 6"), "the body");
      assert(trimmed(await b.locator("strong").textContent({ timeout: 1000 })) === "glaze" && (await b.locator("li").count()) === 2, "the body as markdown");
      const rel = tp.locator("[data-surface=ticket-relations]");
      assert((await rel.locator(`[data-field=blocked_by] [data-chip=blocker][data-chip-id="${blocker.id}"]`).count()) === 1, "the blocker chip");
      for (const s of ["ticket-head", "ticket-body", "ticket-relations", "ticket-subtasks", "ticket-commits", "ticket-history", "ticket-revisions"]) {
        assert((await tp.locator(`[data-surface=${s}]`).count()) === 1, `${s} is placed`);
      }
      await eventually("no skeleton once get answered", async () => (await tp.locator(".skeleton[data-loading]").count()) === 0);
      // Live: the badges and the title move without a reload.
      sy("tickets", "update", "--id", t.id, "--hidden", "true");
      await eventually("the hidden badge", async () => (await head.locator("[data-badge=hidden]").count()) === 1, 5_000);
      sy("tickets", "archive", "--ids", t.id);
      await eventually("the archived badge", async () => (await head.locator("[data-badge=archived]").count()) === 1, 5_000);
      sy("tickets", "restore", "--ids", t.id);
      await eventually("restored: no archived badge", async () => (await head.locator("[data-badge=archived]").count()) === 0, 5_000);
      sy("tickets", "amend", "--id", t.id, "--title", `${t.title} (amended)`);
      await eventually("the amended title", async () => (await text(f("title"))) === `${t.title} (amended)`, 5_000);
      // Both schemes: the tokens paint the chip.
      const chip = async (theme) => page.evaluate((th) => {
        document.documentElement.dataset.theme = th;
        const e = document.querySelector("[data-surface=ticket-head] [data-field=status]");
        return getComputedStyle(e).backgroundColor;
      }, theme);
      const shots = process.env.PAGES_SHOTS;
      const light = await chip("light");
      if (shots) await page.screenshot({ path: path.join(shots, "ticket-page-light.png"), fullPage: true });
      const dark = await chip("dark");
      if (shots) await page.screenshot({ path: path.join(shots, "ticket-page-dark.png"), fullPage: true });
      assert(light && dark && light !== dark, `the status chip's ground moves with the scheme: ${light} → ${dark}`);
    } finally {
      await context.close();
    }
  });

  await test("children_and_subtasks_are_live", async () => {
    const t = made("the kiln with children");
    const { tp, context } = await open(t.id);
    try {
      const rel = tp.locator("[data-surface=ticket-relations]");
      await eventually("no children yet", async () => (await rel.locator("[data-field=children] [data-empty]").count()) === 1);
      const [c] = sy("tickets", "create", "--epic", t.epic, "--parent", t.id, "--title", "a child made elsewhere");
      await eventually(`the child ${c.ticket.id} appears`, async () => (await rel.locator(`[data-ticket-child="${c.ticket.id}"]`).count()) === 1, 5_000);
      sy("tickets", "set_status", "--id", c.ticket.id, "--status", "Ready");
      await eventually("its status moves in place", async () => (await rel.locator(`[data-ticket-child="${c.ticket.id}"]`).getAttribute("data-status")) === "Ready", 5_000);
      const subs = tp.locator("[data-surface=ticket-subtasks]");
      const form = subs.locator("[data-form='tickets.subtasks.create']");
      await form.locator("[data-action='tickets.subtasks.create']").click({ timeout: 2000 });
      await eventually("a blank title is refused where it was typed", async () => (await text(subs.locator("[data-refused]"))).includes("not blank") && (await form.locator("input").getAttribute("aria-invalid")) === "true");
      await form.locator("input").fill("load the shelves");
      await eventually("the refusal goes as the title is typed", async () => (await subs.locator("[data-refused]").count()) === 0);
      await form.locator("input").press("Enter");
      await eventually(`the subtask ${t.id}.1 appears`, async () => (await subs.locator(`[data-id="${t.id}.1"]`).count()) === 1, 5_000);
      assert((await text(subs.locator(`[data-id="${t.id}.1"] [data-field=title]`))) === "load the shelves", "its title");
      assert((await form.locator("input").inputValue()) === "", "the field is cleared");
      assert((await rel.locator(`[data-ticket-child="${t.id}.1"]`).count()) === 0, "a subtask is not drawn twice as a child");
      const listed = sy("tickets", "subtasks", "list", "--parent", t.id).flatMap((e) => (e.type === "rows" ? e.items : [e])).filter((e) => (e.summary ?? e.ticket)?.id?.startsWith(`${t.id}.`));
      assert(listed.length === 1, `the service holds one subtask: ${JSON.stringify(listed)}`);
      sy("tickets", "subtasks", "create", "--parent", t.id, "--title", "glaze the shelves");
      await eventually(`one made elsewhere, ${t.id}.2, appears`, async () => (await subs.locator(`[data-id="${t.id}.2"]`).count()) === 1, 5_000);
    } finally {
      await context.close();
    }
    // The head links the siblings (the parent's children, subtasks passed over): ‹ prev, next ›.
    const [c2] = sy("tickets", "create", "--epic", t.epic, "--parent", t.id, "--title", "a second child");
    const kids = sy("tickets", "list", "--parent", t.id, "--summary", "true").flatMap((e) => (e.type === "rows" ? e.items : [e])).filter((e) => e.type === "summary").map((e) => e.summary.id).filter((x) => !x.includes("."));
    assert(kids.length === 2 && kids[1] === c2.ticket.id, `two children in order: ${kids}`);
    const { tp: tp2, context: ctx2 } = await open(kids[0]);
    try {
      const head = tp2.locator("[data-surface=ticket-head]");
      await eventually("next › the second child", async () => { const h = (await head.locator("[data-sib=next]").getAttribute("href", { timeout: 1000 })) ?? ""; return h.startsWith(`${ROUTE.replace("ticket/", "t/")}${c2.ticket.uid}/`) && ticketAt(h, kids[1]); }, 5_000);
      assert((await head.locator("[data-sib=prev]").count()) === 0, "no ‹ prev for the first");
    } finally {
      await ctx2.close();
    }
  });

  await test("commits_link_and_unlink", async () => {
    const t = made("the kiln's commits");
    const { tp, context } = await open(t.id);
    try {
      const box = tp.locator("[data-surface=ticket-commits]");
      const form = box.locator("[data-form='tickets.commits.link']");
      await eventually("none linked", async () => (await box.locator("[data-empty]").count()) === 1);
      await form.locator("input").fill("not a hash");
      await form.locator("[data-action='tickets.commits.link']").click({ timeout: 2000 });
      await eventually("a bad reference is refused in the service's words", async () => (await text(box.locator("[data-refused]"))).includes("is not a commit reference"));
      assert(!sy("tickets", "get", "--id", t.id).find((e) => e.type === "ticket").ticket.commits.length, "nothing was linked");
      await form.locator("input").fill("77df9a0");
      await form.locator("[data-action='tickets.commits.link']").click({ timeout: 2000 });
      await eventually("77df9a0 is listed", async () => (await box.locator('[data-id="77df9a0"]').count()) === 1, 5_000);
      await eventually("the service has it", async () => sy("tickets", "get", "--id", t.id).find((e) => e.type === "ticket").ticket.commits.includes("77df9a0"));
      sy("tickets", "commits", "link", "--id", t.id, "--commits", "menger@1a2b3c4");
      await eventually("one linked elsewhere appears", async () => (await box.locator('[data-id="menger@1a2b3c4"]').count()) === 1, 5_000);
      await box.locator('[data-id="77df9a0"] [data-action="tickets.commits.unlink"]').click({ timeout: 2000 });
      await eventually("unlinked: 77df9a0 goes", async () => (await box.locator('[data-id="77df9a0"]').count()) === 0, 5_000);
      const left = sy("tickets", "get", "--id", t.id).find((e) => e.type === "ticket").ticket.commits;
      assert(JSON.stringify(left) === '["menger@1a2b3c4"]', `the service keeps the other: ${JSON.stringify(left)}`);
    } finally {
      await context.close();
    }
  });

  await test("history_shows_a_status_move", async () => {
    const t = made("the kiln's history");
    sy("tickets", "set_status", "--id", t.id, "--status", "Pending");
    const { tp, context } = await open(t.id);
    try {
      const h = tp.locator("[data-surface=ticket-history]");
      const steps = h.locator("[data-transition=status]");
      // The birth (— → Draft) and the move made before the page opened.
      await eventually("the birth and the move before the page opened", async () => (await steps.count()) === 2);
      const moved = steps.first();
      assert((await text(moved.locator("[data-field=from]"))) === t.status && (await text(moved.locator("[data-field=to]"))) === "Pending", `${t.status} → Pending as chips`);
      assert(/^\d\d-\d\d \d\d:\d\d$/.test(await text(moved.locator("[data-field=at]"))), `when, as a date: ${await text(moved.locator("[data-field=at]"))}`);
      assert((await text(moved.locator("[data-field=actor]"))).length > 0, "who");
      sy("tickets", "set_status", "--id", t.id, "--status", "Ready", "--message", "promoted by the owner");
      await eventually("the new move appears live, newest first", async () => (await steps.count()) === 3 && (await text(steps.first().locator("[data-field=to]"))) === "Ready", 5_000);
      assert((await text(steps.first().locator(".why"))) === "promoted by the owner", "why");
      assert((await steps.first().locator("[data-field=to]").getAttribute("data-status")) === "Ready", "the status chip");
      const y = await steps.evaluateAll((els) => els.map((e) => e.getBoundingClientRect().top));
      assert(y[0] < y[1] && y[1] < y[2], `newest first on screen: ${y}`);
    } finally {
      await context.close();
    }
  });

  await test("revisions_list_open_and_diff", async () => {
    const t = made("the kiln's revisions", "--body", body("first line\nsecond line\n"));
    sy("tickets", "amend", "--id", t.id, "--body", body("first line\nsecond line, changed\n"));
    const { page, tp, context } = await open(t.id);
    try {
      const r = tp.locator("[data-surface=ticket-revisions]");
      const revs = sy("tickets", "revisions", "list", "--id", t.id).filter((e) => e.type === "revision").map((e) => e.revision.rev);
      await eventually(`every revision listed (${revs})`, async () => (await r.locator("li[data-id]").count()) === revs.length);
      const top = Math.max(...revs);
      // A row opens the diff wide: that revision against the one before it, side by side.
      await r.locator(`li[data-id="${top}"]`).click({ timeout: 2000 });
      await eventually("the diff is open wide", async () => (await r.getAttribute("data-open")) === "true");
      const d = r.locator(`[data-diff="${top - 1}..${top}"] [data-side-by-side]`);
      await eventually("the two compared side by side", async () => (await d.locator("[data-body=old] [data-op=del]").count()) >= 1 && (await d.locator("[data-body=new] [data-op=add]").count()) >= 1, 5_000);
      assert((await text(d.locator("[data-body=new] [data-op=add]"))).includes("changed"), "the new side holds the change");
      assert((await sentCalls(page)).some((c) => c.method === "tickets.revisions.diff" && c.params.text === true && c.params.from === top - 1 && c.params.to === top), "revisions.diff --text asked");
      const wide = await page.evaluate(() => { const e = document.querySelector("[data-surface=ticket-revisions]"); const m = document.querySelector("[data-surface=ticket-body]"); return [e.getBoundingClientRect().width, m.getBoundingClientRect().width]; });
      assert(wide[0] > wide[1], `open, it is wider than the body's column: ${wide}`);
      await r.locator("[data-view=text]").click({ timeout: 2000 });
      await eventually("the text form", async () => (await text(r.locator("[data-text] [data-op=add]"))).startsWith("+ "));
      // The b revision as it stood (revisions.get), then b moved to the one before.
      await r.locator("[data-view=was]").click({ timeout: 2000 });
      await eventually("rev top as it stood", async () => (await text(r.locator(`[data-revision-open="${top}"] [data-field=body]`))).includes("changed"), 5_000);
      await r.locator(`li[data-id="${top - 1}"] [data-ab=b]`).click({ timeout: 2000 });
      await eventually("the older revision as it stood", async () => { const b = await text(r.locator(`[data-revision-open="${top - 1}"] [data-field=body]`)); return b.includes("second line") && !b.includes("changed"); }, 5_000);
      assert((await sentCalls(page)).some((c) => c.method === "tickets.revisions.get" && c.params.rev === top - 1), "revisions.get asked");
      // Pick says ticket.revision_picked on the bus; its button shows it.
      await r.locator("[data-pick]").click({ timeout: 2000 });
      await eventually("picked", async () => (await r.locator("[data-pick]").getAttribute("aria-pressed")) === "true");
      await r.locator("[data-close]").click({ timeout: 2000 });
      await eventually("closed, back in its column", async () => (await r.getAttribute("data-open")) === "false");
      // Two revisions made while the page is open: both listed, the count the service's. V2-37
      // coalesces the same actor's writes within 120 s into its latest revision unless one says
      // why, so the first says why (it is kept apart from the amend's rev) and the second, after
      // a revision with a message, is kept as its own.
      sy("tickets", "update", "--id", t.id, "--severity", "Low", "--message", "the case's first");
      sy("tickets", "update", "--id", t.id, "--severity", "High");
      await eventually("both new revisions appear live", async () => (await r.locator(`li[data-id="${top + 1}"]`).count()) === 1 && (await r.locator(`li[data-id="${top + 2}"]`).count()) === 1, 5_000);
      // EDITOR-16: a third, soon and saying nothing, is coalesced into top+2 (`revised` says
      // top+2 again): no row is added, and top+2's row shows the fields of both live.
      sy("tickets", "update", "--id", t.id, "--title", `${t.title}, renamed`);
      await eventually("the coalesced write shows in top+2's row", async () => { const f = await text(r.locator(`li[data-id="${top + 2}"] [data-field=fields]`)); return f.includes("severity") && f.includes("title"); }, 5_000);
      const held = sy("tickets", "revisions", "list", "--id", t.id).filter((e) => e.type === "revision").map((e) => e.revision.rev);
      assert(Math.max(...held) === top + 2, `the third write was coalesced (${held})`);
      await eventually(`the list is the service's (${held})`, async () => JSON.stringify(await r.locator("li[data-id]").evaluateAll((els) => els.map((e) => Number(e.dataset.id)))) === JSON.stringify(held), 5_000);
      // Opened, the newest is compared with the one before it, which is listed.
      await r.locator(`li[data-id="${top + 2}"]`).click({ timeout: 2000 });
      await eventually("rev top+2 against top+1", async () => (await r.locator(`[data-diff="${top + 1}..${top + 2}"] [data-field=severity]`).count()) === 1, 5_000);
      // Escape closes the open diff first, and the page stays.
      await page.keyboard.press("Escape");
      await eventually("escape closed the diff", async () => (await r.getAttribute("data-open")) === "false");
      assert(ticketAt(await page.evaluate(() => location.hash), t.id), "the first escape stayed on the page");
    } finally {
      await context.close();
    }
  });

  // V2-24: a body's `![alt](media:<hash>)` draws from the shell's `/media/<hash>`:
  // the image put by synapse (`media put`), the body naming its hash, the page's
  // `img` sourced at this origin and drawn with its pixels (the route is behind
  // the session the page holds).
  await test("a_bodys_media_image_draws_from_the_shell", async () => {
    // A real 2×1 PNG (signature, IHDR, IDAT, IEND).
    const PNG_2X1 = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR42mP8z8DwnwEJMAIAKQgD/2zM2wkAAAAASUVORK5CYII=";
    const t = made("the kiln, with a picture");
    const png = path.join(scratch, `s3-png-${++n}.b64`);
    fs.writeFileSync(png, PNG_2X1);
    const [stored] = sy("media", "put", "--ticket", t.id, "--mime", "image/png", "--data", `@${png}`);
    assert(stored?.type === "stored" && stored.hash?.length === 64 && stored.width === 2, `media put: ${JSON.stringify(stored)}`);
    const [amended] = sy("tickets", "amend", "--id", t.id, "--body", body(`The curve:\n\n![the curve](media:${stored.hash.toUpperCase()})\n`));
    assert(amended?.type === "amended", `amend: ${JSON.stringify(amended)}`);
    const { tp, context } = await open(t.id);
    try {
      const img = tp.locator("[data-surface=ticket-body] [data-field=body] img");
      await eventually("the image is sourced at this origin's /media/<hash>", async () => (await img.count()) === 1 && (await img.first().getAttribute("src")) === `${server.origin}/media/${stored.hash}`, 10_000);
      assert((await img.first().getAttribute("alt")) === "the curve", "its alt text");
      await eventually("and is drawn with its pixels", async () => (await img.first().evaluate((e) => e.complete && e.naturalWidth)) === 2, 10_000);
    } finally {
      await context.close();
    }
  });

  // The owner, of a phone's ticket page (note 540tjd3a): the family's rows ran past the column, and "make sure
  // all elements in the tickets page fit the window"; then (2026-12-09): "the ticket page must fit view width on
  // all devices". Every viewport below stands for a device: the small phones (320, 360, 375), the phones (390,
  // 414, 440), the phones on their side (568×320, 844×390, 932×430: the app's landscape rule is max-height 520),
  // a small tablet (600), the tablets (768, 820, 1024 on its side), the laptops and desktops (1280, 1440, 1920),
  // and a pixel either side of each of the page's widths (720: the bottom bar; 760: the discussion and its
  // composer; 960: the page's one column; 1360: the details collapsed by the page). At each, in Chromium,
  // Firefox (which sizes a grid's implicit track to what it holds unbroken, as Safari does) and WebKit when it
  // runs (scripts/ui-throwaway.mjs's webkit(): MENGER_WEBKIT=container): the page is no wider than the window;
  // nothing inside a column of the page runs past that column, and nothing anywhere past the window's edges —
  // but what scrolls or clips inside itself (a code block, a table's own scroller, an ellipsized title), which
  // is measured itself. The states: the details as the page opens them and toggled, a revision's diff open,
  // the family's "Show more" out, a question asked, a page discussion's mark and its panel open — and the
  // ticket drawn alone (`#/alone/sv/ticket/:id`, the page with no app around it). Phone and tablet viewports
  // are measured twice: as a desktop window, and with touch (`pointer: coarse`; a mobile viewport in Chromium
  // and WebKit, whose engines have one). The case prints what it measured, and names an engine it could not.
  await test("every_element_of_the_ticket_page_fits_the_window", async () => {
    const zlib = await import("node:zlib");
    const png = (w, h) => {
      const chunk = (type, data) => {
        const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
        const td = Buffer.concat([Buffer.from(type), data]);
        const crc = Buffer.alloc(4); crc.writeUInt32BE(zlib.crc32(td) >>> 0);
        return Buffer.concat([len, td, crc]);
      };
      const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
      const raw = Buffer.alloc((w * 3 + 1) * h, 0x80); for (let y = 0; y < h; y++) raw[y * (w * 3 + 1)] = 0;
      return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", zlib.deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
    };
    const long = "plexus-signin as built — the page, begin and finish, the cookie, and what the tests hold of a session that ends in a sign-in";
    const word = "a-long-unbroken-identifier-" + "x".repeat(90);
    const top = made(`A browser reaches a Layers service: the gate, sessions, sign-in, and what a page holds of a session ${long}`);
    const sib = (t) => sy("tickets", "create", "--epic", top.id.split("-")[0], "--parent", top.id, "--title", t)[0].ticket;
    sib(`the modules' interfaces, the order of the builds and where they wait for each other ${long}`);
    sib(word);
    const g = root();
    const me = sy("tickets", "create", "--epic", top.id.split("-")[0], "--parent", top.id, "--title", `the sign-in page ends in a session ${word} ${long}`, "--severity", "High")[0].ticket;
    assert(me?.id, `the ticket: ${JSON.stringify(me)}`);
    const labels = ["needs-you", "a-label-as-long-as-labels-can-be", "another-label", "sign-in", "sessions", "the-gate",
      "browser", "cookies", "a-second-long-label-for-the-head", "layers", "security", "phone"];
    const labelled = sy("tickets", "label", "--id", me.id, ...labels.flatMap((l) => ["--add", l]));
    const held = sy("tickets", "get", "--id", me.id)[0]?.ticket?.labels ?? [];
    assert(labels.every((l) => held.includes(l)), `the head's labels: ${JSON.stringify(labelled)} → ${JSON.stringify(held)}`);
    sib(`plexus-gate: a WebSocket upgrade served as whoever a resolver answers ${long}`);
    for (const t of [`${me.id}: ${long}`, word, `and a third child ${long}`])
      sy("tickets", "create", "--epic", top.id.split("-")[0], "--parent", me.id, "--title", t);
    const b64 = path.join(scratch, `fits-png-${++n}.b64`);
    fs.writeFileSync(b64, png(1600, 40).toString("base64"));
    const [stored] = sy("media", "put", "--ticket", me.id, "--mime", "image/png", "--data", `@${b64}`);
    assert(stored?.type === "stored", `media put: ${JSON.stringify(stored)}`);
    const cols = Array.from({ length: 12 }, (_, i) => `column ${i + 1}`);
    sy("tickets", "amend", "--id", me.id, "--body", body([
      `**Fulfils:** ${top.id} › sign-in › *The sign-in page ends in a session that a page holds for as long as its cookie does*`, "",
      `See ${top.id}, ${g.root} and ${me.id} for the rest, and ${word} for the word.`, "",
      `https://example.com/${"path/".repeat(30)}?query=${"q".repeat(80)}`, "",
      "```rust", `fn main() { let a_very_long_line = ${"\"the kiln fires at cone six for twelve hours\", ".repeat(6)}; }`, "```", "",
      `| ${cols.join(" | ")} |`, `|${cols.map(() => "---").join("|")}|`, `| ${cols.map((c) => `${c} holds a value`).join(" | ")} |`, "",
      `![a wide picture](media:${stored.hash})`, "",
      "- a list item that holds `" + word + "` in code", "",
      "> a quote with " + word, "",
      `<m-input id="fits" kind="text"><m-question>Does it fit, ${word}?</m-question></m-input>`, "",
    ].join("\n")));
    sy("tickets", "inputs", "ask", "--ticket", me.id, "--question", `Which ${word} holds the session, and for how long — ${long}?`);

    const VIEWPORTS = [
      [320, 568], [360, 740], [375, 667], [390, 844], [414, 896], [440, 956],
      [568, 320], [844, 390], [932, 430],
      [600, 960], [719, 900], [721, 900], [759, 900], [761, 900], [768, 1024], [820, 1180], [959, 900], [961, 900], [1024, 768],
      [1280, 800], [1359, 900], [1361, 900], [1440, 900], [1920, 1080],
    ];
    // FITS_VIEWPORTS=WxH,… narrows the sweep (to look again at one that failed); the run says so.
    if (process.env.FITS_VIEWPORTS) VIEWPORTS.splice(0, Infinity, ...process.env.FITS_VIEWPORTS.split(",").map((v) => v.split("x").map(Number)));
    const TOUCH = VIEWPORTS.filter(([w]) => w <= 1024);
    const shots = process.env.FITS_SHOTS;
    /** Every overflow on the page as it stands: the page wider than the window, an element past its column
     *  of the page, past the window's edges, or past the page discussion's panel. */
    const overflows = (page, width) => page.evaluate((width) => {
      const out = [];
      const doc = document.documentElement;
      // On a phone's viewport (touch, below) a page wider than the device grows the layout viewport to fit
      // it and draws it zoomed out: the device's width is the bound, never what the window grew to.
      if (innerWidth > width) out.push(`the layout viewport grew to ${innerWidth}, past the device's ${width}: the page is drawn zoomed out`);
      const win_ = width;
      if (doc.scrollWidth > win_) out.push(`the page scrolls sideways: ${doc.scrollWidth} > ${win_}`);
      const name = (e) => e.nodeType === 3 ? `text "${e.textContent.trim().slice(0, 40)}" in ${name(e.parentElement)}` : `${e.tagName.toLowerCase()}${e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\s+/).join(".") : ""}${[...e.attributes].filter((a) => a.name.startsWith("data-")).map((a) => `[${a.name}${a.value ? "=" + a.value.slice(0, 20) : ""}]`).join("")}`;
      /** Each element and text drawn in `box`'s element `within`, and not seen through a scroller or a clip
       *  below it, that ends past `box` (left and right); `fixed` too, when asked. */
      const past = (within, box, where, { fixed = false } = {}) => {
        const clipped = (e) => { for (let a = e.parentElement; a && a !== within; a = a.parentElement) if (getComputedStyle(a).overflowX !== "visible") return true; return false; };
        const walker = document.createTreeWalker(within, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
        for (let e = walker.nextNode(); e; e = walker.nextNode()) {
          if (e.nodeType === 3 && !e.textContent.trim()) continue;
          if (clipped(e)) continue;
          const st = getComputedStyle(e.nodeType === 3 ? e.parentElement : e);
          if ((!fixed && st.position === "fixed") || st.visibility === "hidden") continue;
          let r;
          if (e.nodeType === 3) { const range = document.createRange(); range.selectNodeContents(e); r = range.getBoundingClientRect(); }
          else r = e.getBoundingClientRect();
          if (!r.width && !r.height) continue;
          if (r.right > box.right + 1) out.push(`${name(e)} ends at ${Math.round(r.right)}, past ${where}'s ${Math.round(box.right)}`);
          else if (r.left < box.left - 1) out.push(`${name(e)} begins at ${Math.round(r.left)}, before ${where}'s ${Math.round(box.left)}`);
        }
      };
      const win = { left: 0, right: win_ };
      const tp = document.querySelector("[data-surface=ticket-page] .tp");
      if (!tp) return [...out, "no .tp"];
      const pad = getComputedStyle(tp);
      const tpBox = tp.getBoundingClientRect();
      const inner = { left: tpBox.left + parseFloat(pad.paddingLeft), right: tpBox.right - parseFloat(pad.paddingRight) };
      if (inner.right > win_ + 0.5) out.push(`the page's column ends at ${inner.right} past the window's ${win_}`);
      for (const cell of tp.querySelectorAll(":scope > .cell")) {
        // On a phone with the details open the main cell is `display: contents`: its column is the page's.
        const box = getComputedStyle(cell).display === "contents" ? inner : cell.getBoundingClientRect();
        past(cell, { left: Math.max(box.left, 0), right: Math.min(box.right, win_) }, `its column (${cell.className})`);
      }
      // Everything else the window holds — the app's bars, the marks, what is fixed — within its edges.
      past(document.body, win, "the window", { fixed: true });
      // The page discussion's panel: inside the window, and what it holds inside it. On a phone's window
      // (page-comment-marks' PHONE) it is comment-thread's window, the whole window (a80c1c5a).
      for (const panel of document.querySelectorAll("[data-page-thread], [data-comment-chat]")) {
        const r = panel.getBoundingClientRect();
        if (r.left < -1 || r.right > win_ + 1) out.push(`the discussion's panel spans ${Math.round(r.left)}–${Math.round(r.right)}, outside the window's 0–${win_}`);
        past(panel, r, "the discussion's panel", { fixed: true });
        for (const talk of panel.querySelectorAll("[data-thread-talk], [data-comment-words], [data-chat-talk], [data-chat-words]"))
          if (talk.scrollWidth > talk.clientWidth + 1) out.push(`${name(talk)} scrolls sideways: ${talk.scrollWidth} > ${talk.clientWidth}`);
      }
      return out;
    }, width);
    const all = [];
    const measured = [];
    /** Each engine and mode whose page discussion failed to open once. */
    const failedAt = new Set();
    /** Two frames and a beat: the layout after a resize or a toggle has settled. */
    const settle = async (page) => { await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))); await sleep(150); };
    /** The page measured in a state; `still`, when given, says the state held through the measuring (else
     *  nothing is kept, and it answers false). */
    async function record(engine, mode, page, [width, height], state, still = null) {
      await settle(page);
      const tag = `${engine} ${mode} ${width}×${height}, ${state}`;
      if (shots) await page.screenshot({ path: path.join(shots, `fits-${engine}-${mode}-${width}x${height}-${state.replace(/[^a-z0-9]+/gi, "-")}.png`), fullPage: true });
      const found = (await overflows(page, width)).slice(0, 30);
      if (still && !(await still())) return false;
      measured.push({ engine, mode, width, height, state, overflows: found.length });
      all.push(...found.map((f) => `${tag}: ${f}`));
      return true;
    }
    const drawn = (page) => page.evaluate(() => ({
      head: !!document.querySelector("[data-surface=ticket-head] [data-field=title]")?.textContent.trim(),
      children: document.querySelectorAll("[data-ticket-family] [data-family-group=Children] a").length,
      image: [...document.querySelectorAll("[data-surface=ticket-body] img")].map((i) => i.complete && i.naturalWidth).join(","),
      question: document.querySelectorAll("[data-surface=ticket-questions] [data-input]").length,
    }));
    /** The page's family shows two of each until asked for more: every row out, the longest among them. */
    async function showMore(engine, page) {
      for (const group of ["Siblings", "Children"]) {
        const more = page.locator(`[data-family-group=${group}] button`, { hasText: "Show more" });
        await more.waitFor({ timeout: 10_000 });
        await more.click();
      }
      await eventually(`${engine}: the family's children, the body's image and the question drawn`, async () => {
        const d = await drawn(page);
        return d.head && d.children === 3 && d.image === "1600" && d.question >= 1;
      }, 20_000).catch(async (e) => { throw new Error(`${e.message}: ${JSON.stringify(await drawn(page))}`); });
    }
    /** The page in one browser, at each viewport, in each state. */
    async function sweep(engine, mode, page, viewports, { discussion = null, diff = true } = {}) {
      for (const vp of viewports) {
        const [width, height] = vp;
        await page.setViewportSize({ width, height });
        await eventually(`${engine} ${width}: still drawn`, async () => { const d = await drawn(page); return d.head && d.children === 3 && d.image === "1600"; }, 10_000);
        const toggle = page.locator("[data-side-hide]");
        for (const details of ["as opened", "toggled"]) {
          if (details === "toggled") await toggle.click();
          const open = await toggle.getAttribute("aria-expanded") === "true";
          await record(engine, mode, page, vp, `details ${details} (${open ? "open" : "closed"})`);
          // With the details out, a revision's diff opened wide fits too.
          if (!open || !diff) continue;
          const r = page.locator("[data-surface=ticket-revisions]");
          // The diff open and drawn, and still open once measured: a diff opened as the page draws the
          // details again closes with them (the discussion's source, just closed, is a second copy of the
          // app in a frame), so it is opened and measured again.
          const opened = async () => (await r.getAttribute("data-open")) === "true" && (await r.locator("[data-diff]").count()) > 0;
          for (let attempt = 1; ; attempt++) {
            await eventually(`${engine} ${width}: the diff is open and drawn`, async () => {
              if (await opened()) return true;
              await r.locator("li[data-id]").first().click({ timeout: 5000 });
              return false;
            }, 10_000);
            if (await record(engine, mode, page, vp, "a revision's diff open", opened)) break;
            assert(attempt < 3, `${engine} ${width}: the diff closed itself while it was measured, three times`);
          }
          await r.locator("[data-close]").click({ timeout: 5000 });
          await eventually(`${engine} ${width}: the diff closed`, async () => (await r.getAttribute("data-open")) === "false");
        }
        await toggle.click();
        if (!discussion) continue;
        // The page discussion: its mark on the head, and its panel opened from it — the floating panel, or on a
        // phone's window (max-width 760px or max-height 520px, page-comment-marks' PHONE) comment-thread's
        // window over the whole page (a80c1c5a, owner 2026-12-09: "even that one should be the actual mobile
        // thread ui too"). Once it has failed in an engine and mode it is not waited for again there: one line
        // says so, and the sizes left are measured without it.
        const key = `${engine} ${mode}`;
        if (failedAt.has(key)) continue;
        const pin = page.locator(`[data-mark-id="${discussion}"]`);
        const panel = page.locator(`[data-page-thread], [data-comment-chat="${discussion}"]`);
        // A mark is drawn where its anchor is in view: the head, scrolled back to.
        const h1 = page.locator("[data-surface=ticket-head] h1");
        await h1.evaluate((h) => h.scrollIntoView({ block: "center" }));
        try {
          await pin.waitFor({ timeout: 10_000 });
          await pin.click();
          await panel.locator("[data-comment-words], [data-chat-words]").first().waitFor({ timeout: 10_000 });
          await panel.evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
          await record(engine, mode, page, vp, "the page discussion open");
          await panel.getByRole("button", { name: /^Close (thread|comment)$/ }).click();
          await panel.waitFor({ state: "detached", timeout: 5_000 });
          await sleep(500);
        } catch (e) {
          const at = await h1.evaluate((h) => { const r = h.getBoundingClientRect(), x = r.left + r.width * 0.95, y = r.top + r.height / 2;
            return { hash: location.hash, innerWidth, innerHeight, h1: [r.left, r.top, r.width, r.height].map(Math.round), hit: document.elementsFromPoint(x, y).slice(0, 3).map((n) => n.tagName + "." + n.className) }; });
          all.push(`${engine} ${mode} ${width}×${height}, the page discussion: ${e.message.split("\n")[0]} ${JSON.stringify(at)} (not waited for again at ${key}'s other sizes)`);
          failedAt.add(key);
          await page.keyboard.press("Escape").catch(() => {});
        }
      }
    }
    // FITS_ENGINES narrows the engines (`webkit` alone, say, to run it in its container apart); the run says
    // which it left out.
    const wanted = (process.env.FITS_ENGINES ?? "chromium,firefox,webkit").split(",");
    const pw = await playwright();
    const wk = wanted.includes("webkit") ? await webkit() : { missing: "left out by FITS_ENGINES" };
    const engines = [["chromium", "Chromium"], ["firefox", "Firefox"]].filter(([e]) => wanted.includes(e)).map(([e, label]) => [e, pw[e].launch(), label]);
    const ran = [];
    let thread = null;
    try {
      for (const [engine, starting, label] of [...engines, ...(wk.browser ? [["webkit", Promise.resolve(wk.browser), wk.how]] : [])]) {
        const browser = await starting;
        ran.push(engine === "webkit" ? label : `${label} ${browser.version()}`);
        try {
          for (const mode of ["window", "touch"]) {
            const viewports = mode === "touch" ? TOUCH : VIEWPORTS;
            // FITS_VIEWPORTS may leave touch no size (none ≤ 1024).
            if (!viewports.length) continue;
            const [width, height] = viewports[0];
            // Touch: `pointer: coarse` and, where the engine has one, a phone's viewport (Firefox has none).
            const context = await browser.newContext({ viewport: { width, height }, ...(mode === "touch" ? { hasTouch: true, ...(engine === "firefox" ? {} : { isMobile: true, deviceScaleFactor: 3 }) } : {}) });
            try {
              await context.addCookies((await browserSession(server.origin, "owner")).cookies);
              const page = await context.newPage();
              // Once the discussion is there, the page is opened at its route: a mark is drawn on the route it
              // is anchored to, and the name form becomes the uid form only once the page has drawn.
              await page.goto(`${server.origin}/app/${thread ? thread.anchor.route : ROUTE + me.id}`);
              await eventually(`${engine}: #/ticket/${me.id} draws its head`, async () => (await drawn(page)).head, 20_000);
              if (!thread) {
                // A discussion is anchored to the route the page settles on: the same for a second.
                let route = null;
                for (let was = ""; route !== was;) { was = route; await sleep(1000); route = await page.evaluate(() => location.hash); }
                thread = sy("threads", "create", "--anchor.route", route, "--anchor.path", "[data-surface=ticket-head] h1", "--anchor.fx", "0.95", "--anchor.fy", "0.5",
                  "--text", `See ${me.id} first. ${word} ${long}`).find((e) => e.thread)?.thread;
                assert(thread?.id, `the discussion: ${JSON.stringify(thread)}`);
                await page.reload();
                await eventually(`${engine}: drawn again`, async () => (await drawn(page)).head, 20_000);
              }
              await showMore(engine, page);
              await sweep(engine, mode, page, viewports, { discussion: thread.id });
              if (mode === "window") {
                // The ticket alone: the page with no app around it.
                await page.goto(`${server.origin}/app/#/alone/sv/ticket/${me.id}`);
                await eventually(`${engine}: alone, the head drawn`, async () => (await drawn(page)).head, 20_000);
                await showMore(engine, page);
                await sweep(engine, "alone", page, viewports, { diff: false });
              }
            } finally { await context.close(); }
          }
        } finally { if (engine !== "webkit") await browser.close(); }
      }
    } finally {
      // Every browser closed, WebKit's container stopped with it, however the sweep ended.
      await wk.close?.();
      for (const [, starting] of engines) await (await starting.catch(() => null))?.close().catch(() => {});
      if (thread) sy("threads", "resolve", "--id", thread.id);
    }
    const by = (engine) => measured.filter((m) => m.engine === engine);
    for (const engine of ["chromium", "firefox", "webkit"]) {
      const m = by(engine);
      if (!m.length) { console.log(`     ${engine}: NOT MEASURED — ${engine === "webkit" ? wk.missing ?? "did not run" : wanted.includes(engine) ? "did not run" : "left out by FITS_ENGINES"}`); continue; }
      const sizes = new Set(m.map((x) => `${x.width}×${x.height}`)).size;
      console.log(`     ${engine}: ${m.length} measurements, ${sizes} viewports (window ${m.filter((x) => x.mode === "window").length}, touch ${m.filter((x) => x.mode === "touch").length}, alone ${m.filter((x) => x.mode === "alone").length}), ${m.reduce((s, x) => s + x.overflows, 0)} overflow`);
    }
    console.log(`     engines: ${ran.join("; ")}${process.env.FITS_VIEWPORTS ? ` — viewports narrowed by FITS_VIEWPORTS to ${process.env.FITS_VIEWPORTS}` : ""}`);
    if (process.env.FITS_TABLE) fs.writeFileSync(process.env.FITS_TABLE, JSON.stringify(measured, null, 1));
    assert(all.length === 0, `${all.length} overflow:\n  ${all.slice(0, 200).join("\n  ")}`);
  });

  await test("a_missing_ticket_says_so", async () => {
    const { page, context } = await openPage(`${ROUTE}NOPE-99999`);
    try {
      const tp = page.locator("[data-surface=ticket-page]");
      await eventually("[data-empty] says no such ticket", async () => (await text(tp.locator("[data-empty]"))).startsWith("No ticket NOPE-99999"), 10_000);
      assert((await tp.locator("[data-surface=ticket-head]").count()) === 0, "no head drawn");
    } finally {
      await context.close();
    }
    // A ticket deleted while its page is open says "deleted", and offers the actions mark.
    const t = made("the kiln to delete");
    const { tp, context: c2 } = await open(t.id);
    try {
      sy("tickets", "delete", "--ids", t.id);
      await eventually("the page says deleted", async () => (await text(tp.locator("[data-deleted]"))).includes("was deleted"), 5_000);
      assert((await tp.locator("[data-deleted] [data-mark=ticket-actions]").count()) === 1, "the actions mark is offered beside it");
      sy("tickets", "undelete", "--ids", t.id);
      await eventually("undeleted: the ticket again", async () => (await tp.locator("[data-deleted]").count()) === 0 && (await tp.locator("[data-surface=ticket-head]").count()) === 1, 5_000);
    } finally {
      await c2.close();
    }
    // A ticket deleted before its page opened says so too.
    const d = made("the kiln deleted before");
    sy("tickets", "delete", "--ids", d.id);
    const { page: p3, context: c3 } = await openPage(`${ROUTE}${d.id}`);
    try {
      const tp3 = p3.locator("[data-surface=ticket-page]");
      await eventually("the page says deleted, with its title", async () => (await text(tp3.locator("[data-deleted]"))).includes(`${d.id} was deleted — ${d.title}`), 10_000);
      assert((await tp3.locator("[data-empty]").count()) === 0 && (await tp3.locator("[data-surface=ticket-head]").count()) === 0, "not 'no such ticket', no head");
    } finally {
      await c3.close();
    }
  });

  await test("the_marks_for_edit_and_actions_are_there", async () => {
    const t = made("the kiln's marks");
    const { page, tp, context } = await open(t.id);
    try {
      // What the page sends: one `get` of the ticket for every part reading it, five watch streams.
      await eventually("every part drawn", async () => (await tp.locator("[data-surface=ticket-revisions] li[data-id]").count()) > 0 && (await tp.locator("[data-surface=ticket-history] [data-transition]").count()) > 0, 5_000);
      await sleep(300);
      const calls = await sentCalls(page);
      const by = calls.reduce((m, c) => ((m[c.method] = (m[c.method] ?? 0) + 1), m), {});
      console.log(`     sent: ${JSON.stringify(by)}`);
      assert(calls.filter((c) => c.method === "tickets.get" && c.params.id === t.id).length === 1, `one get of ${t.id}: ${JSON.stringify(by)}`);
      // STUDIO-12: the page carries the app's top (app-top, its count live on `watch { membership }`), apart from the six (V2-20: ticket-questions the sixth).
      const own = calls.filter((c) => c.method === "tickets.watch" && c.params?.membership !== true).length;
      // The nav beside the ticket (owner, 2026-11-12) keeps its groups on one watch more, as it does on the board: seven with it shown.
      assert(own <= 7, `at most six watches of the ticket's and the nav's one (${own}): ${JSON.stringify(by)}`);
      for (const [mark, where] of [["ticket-edit", tp], ["ticket-actions", tp], ["work-blockers", tp.locator("[data-surface=ticket-relations]")]]) {
        const m = where.locator(`[data-mark=${mark}]`);
        assert((await m.count()) === 1, `${mark}'s mark is placed`);
        assert((await m.getAttribute("data-id")) === t.id, `${mark}'s mark carries id=${t.id}`);
        const bound = m.locator(`xpath=descendant-or-self::*[@data-slot="${mark}" and @data-component="${mark}"]`);
        assert((await bound.count()) === 1, `${mark}'s mark is (or holds) its bound mark`);
        const filled = await bound.locator(`[data-surface=${mark}]`).count();
        console.log(`     ${mark}: ${filled ? "the component" : "a hole (its ticket not merged)"}`);
      }
    } finally {
      await context.close();
    }
  });

  await test("the_page_keys_e_escape_and_siblings", async () => {
    const t = made("the kiln's keys");
    const kids = [1, 2, 3].map((i) => sy("tickets", "create", "--epic", t.epic, "--parent", t.id, "--title", `a sibling ${i}`)[0].ticket.id);
    const { page, tp, context } = await open(kids[1]);
    try {
      // The host takes a bound key on the window's capture phase and stops it: the page below never sees it.
      await page.evaluate(() => {
        window.__keys = [];
        document.addEventListener("keydown", (e) => window.__keys.push(e.key), true);
      });
      const head = tp.locator("[data-surface=ticket-head]");
      await eventually("the siblings are known", async () => (await head.locator("[data-sib=next]").count()) === 1, 5_000);
      await page.keyboard.press("]");
      await eventually(`] goes to ${kids[2]}`, async () => ticketAt(await page.evaluate(() => location.hash), kids[2]), 5_000);
      await eventually(`${kids[2]} is drawn`, async () => (await text(page.locator("[data-surface=ticket-head] [data-field=id]"))) === kids[2], 5_000);
      await eventually("its siblings", async () => (await page.locator("[data-surface=ticket-head] [data-sib=prev]").count()) === 1, 5_000);
      await page.keyboard.press("[");
      await eventually(`[ goes back to ${kids[1]}`, async () => ticketAt(await page.evaluate(() => location.hash), kids[1]), 5_000);
      // STUDIO-12: an rhx page takes a new route by drawing again from its initial state (CONTRACT, rhx/1): count from its new draw.
      await eventually(`the page is ${kids[1]}'s`, async () => (await tp.getAttribute("data-ticket")) === kids[1], 5_000);
      // e says ticket.edit on the bus (SURFACE-4 hears it): the page counts it on its root and the edit mark flashes; no navigation.
      const asked = Number(await tp.getAttribute("data-edit-asked"));
      await page.keyboard.press("e");
      await eventually("e asked for the edit", async () => Number(await tp.getAttribute("data-edit-asked")) === asked + 1);
      assert(await tp.locator("[data-mark=ticket-edit]").evaluate((e) => e.classList.contains("heard")), "the edit mark heard it");
      assert(ticketAt(await page.evaluate(() => location.hash), kids[1]), "e moved nothing");
      await page.keyboard.press("x");
      await page.keyboard.press("Escape");
      // Escape goes nowhere (owner, 2026-12-06: "need to remove the esc taking us back to the tickets page").
      await sleep(300);
      assert(ticketAt(await page.evaluate(() => location.hash), kids[1]), "escape stays on the ticket");
      const seen = await page.evaluate(() => window.__keys);
      assert(seen.includes("x"), `an unbound key reaches the page: ${JSON.stringify(seen)}`);
      for (const k of ["]", "[", "e"]) assert(!seen.includes(k), `${k} never reached the page: ${JSON.stringify(seen)}`);
      // g b, a sequence, goes to the board.
      await page.evaluate((r) => (location.hash = r), `${ROUTE}${kids[0]}`);
      await eventually(`${kids[0]} is drawn`, async () => (await text(page.locator("[data-surface=ticket-head] [data-field=id]"))) === kids[0], 5_000);
      await page.keyboard.press("g");
      await page.keyboard.press("b");
      await eventually("g b goes to the board", async () => !/\/(?:ticket|t)\//.test(await page.evaluate(() => location.hash)), 5_000);
    } finally {
      await context.close();
    }
  });

  // SURFACE-16: ticket-body keeps its live spec and places ticket-view, a
  // sibling inlined in its module: the marks as before, no section of its own.
  // EDITOR-29: the page's body is drawn, never the editor (EDITOR-24 had put editor-body here).
  await test("ticket_body_draws_through_ticket_view", async () => {
    const t = made("the view's ticket", "--body", body("The **glaze** fires at cone 6.\n"));
    const none = made("the view's empty ticket");
    const { page, tp, context, seen } = await open(t.id);
    try {
      const b = tp.locator("[data-surface=ticket-body] [data-surface=ticket-view] [data-field=body][data-ticket-body]");
      await eventually("the body, through the view", async () => (await text(b)).includes("fires at cone 6"));
      assert(trimmed(await b.locator("strong").textContent({ timeout: 1000 })) === "glaze", "the body as markdown");
      assert((await tp.locator("[data-surface=ticket-body] [data-field=title], [data-surface=ticket-body] [data-field=status]").count()) === 0, "the page's title and status stay ticket-head's");
      assert(await tp.locator('[data-surface=ticket-body] [data-slot=message-body][data-component=body-content]').count() === 1 &&
        await tp.locator('[data-surface=ticket-body] [data-slot=prose][data-component=media-draw]').getAttribute("data-version") === await page.locator('meta[name="menger-ui-version"]').getAttribute("content"), "the shared rich child places prose at the loaded interface version");
      assert((await page.locator("[data-surface=page-ticket] [data-surface=editor-body], [data-surface=page-ticket] .cm-editor").count()) === 0, "the page holds no editor (EDITOR-29)");
      assert(!seen.requests.some((u) => /\/components\/ticket-view\.js$/.test(new URL(u).pathname)), "the view's code came inside ticket-body's module");
      sy("tickets", "amend", "--id", t.id, "--body", body("Now *bisque* first.\n"));
      await eventually("an amend redraws the body in place", async () => (await text(b)).includes("bisque"), 5_000);
      await page.evaluate((r) => (location.hash = r), `${ROUTE}${none.id}`);
      const empty = tp.locator("[data-surface=ticket-body] [data-surface=ticket-view] [data-field=body][data-empty]");
      await eventually("no body yet", async () => (await text(empty)) === "No body yet.", 5_000);
    } finally {
      await context.close();
    }
  });

  // SURFACE-16: a bundle of ticket-view and a page that places it, nothing else
  // of menger — by its sibling import and by its bound mark — draws from props
  // alone: `uses` empty, and no call of a service's on the wire. EDITOR-9: and
  // what draws its diagrams and code beside it: mermaid-diagram (Pele) and the
  // code card's components (code-card, code-paint, a painter per language; CODE-3: not code-ide, a view of the code service's of its own), EDITOR-14: and its pages' components (m-mockup, m-live, m-page; COMPS-3), each
  // `uses` empty too.
  await test("ticket_view_draws_from_props_with_no_call", async () => {
    const live = () => sy("ui", "versions").find((e) => e.type === "version" && e.live)?.hash;
    const host = `<script module>
  export const uses = [];
</script>
<script>
  import View from "./ticket-view.svelte";
  import Bound from "plexus-ui:ticket-view";
  const md = "The **glaze** fires.\\n\\n<img src=x onerror=alert(1)><script>window.pwned = 1</scr" + "ipt>\\n";
</script>
<main id="host">
  <div id="inlined"><View body={md} title="KILN-1 the kiln" status="Ready"/></div>
  <div id="bare"><View body=""/></div>
  <div id="bound"><Bound body={md} title="KILN-2 the bound" status="Coding"/></div>
</main>
`;
    // What draws beside the view (EDITOR-9, EDITOR-14, EDITOR-22, COMPS-4, COMPS-16, CODE-3: not code-ide), and everything
    // those place in turn — a sibling import (`./X.svelte`) or a bound mark (`plexus-ui:X`, `data-component="X"`): APP-137
    // draws a body through body-renderer and body-content (and its prose through media-draw), so the bundle is that closure.
    const ROOTS = ["ticket-view", "mermaid-diagram", "m-mockup", "m-live", "m-page", "m-details", "tag-components", "tag-source", "component-def", "ticket-links"];
    const srcDir = path.join(path.dirname(new URL(import.meta.url).pathname), "..", "..", "ui", "src");
    const kept = new Set();
    for (const todo = [...ROOTS, ...fs.readdirSync(srcDir).filter((f) => f.startsWith("code-") && !f.startsWith("code-ide") && f.endsWith(".svelte")).map((f) => f.slice(0, -7))]; todo.length;) {
      const c = todo.pop();
      if (kept.has(c)) continue;
      kept.add(c);
      const src = fs.readFileSync(path.join(srcDir, `${c}.svelte`), "utf8");
      for (const [, sib] of src.matchAll(/from\s+"\.\/([\w-]+)\.svelte"|"plexus-ui:([\w-]+)"|data-component="([\w-]+)"/g).map((m) => [m[0], m[1] ?? m[2] ?? m[3]])) todo.push(sib);
    }
    const alone = bundle(path.dirname(session), "view-alone", {
      engine: v1.engine,
      edit: (ui) => {
        for (const f of fs.readdirSync(path.join(ui, "src"))) if (!kept.has(f.replace(/\.svelte$/, ""))) fs.rmSync(path.join(ui, "src", f));
        fs.writeFileSync(path.join(ui, "src", "view-host.svelte"), host);
        fs.writeFileSync(path.join(ui, "routes.json"), JSON.stringify({ "#/": "view-host" }));
        fs.writeFileSync(path.join(ui, "slots.json"), "{}");
      },
    });
    const m = JSON.parse(alone.manifest);
    const drawers = Object.keys(m.components).filter((c) => c !== "ticket-view" && c !== "view-host");
    assert(JSON.stringify([...drawers].sort()) === JSON.stringify([...kept].filter((c) => c !== "ticket-view").sort()) && Object.keys(m.components).includes("ticket-view") && Object.keys(m.components).includes("view-host") && drawers.includes("mermaid-diagram") && ["m-mockup", "m-live", "m-page"].every((c) => drawers.includes(c)) && drawers.includes("code-card") && drawers.includes("code-rust") && !drawers.some((c) => c.startsWith("code-ide")), `the bundle holds the view, what draws its diagrams and code and their siblings, and its page: ${Object.keys(m.components)}`);
    // COMPS-4: nothing of menger's called — the only uses are the framework's ui service's (what a tag names,
    // asked only once a tag or a definition is on screen; a definition's save), which every tenant mounts.
    // APP-137: three of what the renderer places name menger's reads for what a body may hold and this one does not —
    // a ticket's pills (body-content, ticket-pills: drawn only when a pill source is handed, and the view hands none here)
    // and a media link (media-draw). The wire below is what says nothing is read.
    const SOURCES = { "body-content": ["tickets.get", "tickets.list"], "ticket-pills": ["tickets.list", "tickets.watch"], "media-draw": ["media.info", "media.unfurl"] };
    // A component's `uses` in the manifest holds its siblings' too (media-draw places ticket-pills); ticket-view's own, the ui service's alone.
    const optional = new Set(Object.values(SOURCES).flat());
    assert(Object.entries(m.components).every(([k, c]) => c.uses.every((u) => u.startsWith("ui.") || ((k in SOURCES) && optional.has(u)))) && m.components["ticket-view"].uses.every((u) => u.startsWith("ui.")), `uses the ui service's alone, every one but a body's optional sources: ${JSON.stringify(Object.fromEntries(Object.entries(m.components).map(([k, c]) => [k, c.uses])))}`);
    const was = live();
    const answer = push(server, session, path.join(path.dirname(session), "signer.key"), alone);
    assert(answer?.type === "pushed", `pushed: ${JSON.stringify(answer)}`);
    await eventually("the view's bundle is live", async () => live() === alone.version);
    const { page, context, seen } = await openPage("#/");
    try {
      const v = (at) => page.locator(`#${at} [data-surface=ticket-view]`);
      // EDITOR-14: a body holding a script (raw HTML) is drawn whole in a sandboxed frame, its markdown inside it.
      const framed = async (at) => {
        const el = await v(at).locator("[data-surface=page-frame][data-kind=body] iframe[data-buffer=shown]").elementHandle({ timeout: 1000 }).catch(() => null);
        const f = await el?.contentFrame();
        return f ? f.locator("strong").count() : 0;
      };
      await eventually("the view draws", async () => (await framed("inlined")) === 1, 10_000);
      await eventually("the bound one draws", async () => (await framed("bound")) === 1, 10_000);
      assert((await text(v("inlined").locator("[data-field=title]"))) === "KILN-1 the kiln", "the title, from its prop");
      assert((await v("inlined").locator("[data-field=status]").getAttribute("data-status")) === "Ready", "the status, from its prop");
      assert((await page.locator("#bound [data-component=ticket-view][data-slot]").count()) === 1, "the bound one is a section");
      assert((await text(v("bare").locator("[data-field=body][data-empty]"))) === "No body yet.", "no body: says so");
      assert((await v("bare").locator("[data-field=title], [data-field=status]").count()) === 0, "no title, no status: neither drawn");
      assert((await page.locator("[data-ticket-body] script, [data-ticket-body] [onerror]").count()) === 0 && !(await page.evaluate(() => window.pwned)), "the body's script never reaches the app: framed, sandboxed");
      await sleep(300);
      const calls = (await sentCalls(page)).filter((c) => !String(c.method).startsWith("ui."));
      assert(calls.length === 0, `no call: ${calls.map((c) => c.method).join(", ")}`);
      const failed = seen.console.filter((l) => /pageerror/.test(l));
      assert(failed.length === 0, `no page error:\n${failed.join("\n")}`);
    } finally {
      await context.close();
      sy("ui", "rollback", "--to", was);
      await eventually("the version the runner left is live again", async () => live() === was);
    }
  });
};

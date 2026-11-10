// V2-31: the quota pages — a person's usage (#/usage: a bar per source, used
// against the cap) and the admin's table of everyone (#/quota: sortable, the
// cap edited in place through quota.set). Run alone by
// `node tests/pages_browser.mjs --group quota`.
//
// Marks: `[data-surface=quota-usage]` with a row per source `[data-id=<source>]`
// (`[data-field=used|cap|from]`, `[data-bar][data-fill][data-state]`),
// `[data-field=stored]`, `[data-exempt]`; `[data-surface=quota-table]` with
// `[data-box][data-state]`, `[data-sort=<key>][aria-sort]`, a row
// `[data-id=<principal>]` and its cells `[data-cell=<source>]`
// (`[data-field=used]`, `[data-action=quota.set]`, `input[data-cap-input]`),
// `[data-total]`, `[data-refused]`; V2-68's `[data-surface=quota-total]` (on
// #/usage, an admin of *'s) with `[data-box]`, `[data-total]`
// (`[data-field=bytes|principals]`), a row per source `[data-source]`, the
// five storing the most `[data-top=<principal>]`, the link `[data-everyone]`.
//
// The owner (an admin of *, exempt) and an editor of its own, made here;
// every case leaves the editor's allowance as the default.
import path from "node:path";
import { devPrincipal, writeBrowserSession } from "../../scripts/throwaway-login.mjs";
import { sentCalls, synapse } from "../../scripts/ui-throwaway.mjs";

export default async (ctx) => {
  const { test, assert, eventually, openPage, sy, server, session } = ctx;
  const work = path.dirname(session);
  const text = async (loc) => String(await loc.first().textContent({ timeout: 2000 })).trim();
  const shots = process.env.QUOTA_SHOTS || null;

  // An editor on *, its own session — KEEL-48: a browser's, signed in for real; its
  // synapse calls (`as`) ride the same session, so the page and the writer are one principal.
  const editor = devPrincipal("quota-editor");
  const g = sy("members", "grant", "--principal", editor, "--scope", "*", "--role", "editor");
  assert(g.find((e) => e.type === "grant"), `editor granted: ${JSON.stringify(g)}`);
  const file = path.join(work, "quota-editor.session");
  const s = await writeBrowserSession(server.origin, "quota-editor", file);
  const as = (...a) => synapse(server, file, ...a);
  assert(sy("tickets", "create", "--epic", "QUOTA", "--kind", "scope", "--title", "quota pages").find((e) => e.type === "created"), "the scope");
  const body = path.join(work, "quota-body.md");
  (await import("node:fs")).writeFileSync(body, "x".repeat(4321));
  assert(as("tickets", "create", "--epic", "QUOTA", "--title", "an editor's ticket", "--body", `@${body}`).find((e) => e.type === "created"), "the editor writes");

  async function openAs(who, route) {
    const { context, page, seen } = await openPage("", { signedIn: false });
    await context.clearCookies();
    await context.addCookies(who.cookies);
    await page.goto(`${server.origin}/app/${route}`);
    return { context, page, seen };
  }
  async function shoot(page, name) {
    if (!shots) return;
    for (const [w, h] of [[1440, 900], [390, 844]]) {
      for (const theme of ["light", "dark"]) {
        await page.setViewportSize({ width: w, height: h });
        await page.emulateMedia({ colorScheme: theme });
        await page.evaluate((t) => document.querySelectorAll("[data-plexus-theme], quota-usage, quota-table").forEach((e) => e.setAttribute("data-plexus-theme", t)), theme);
        await page.waitForTimeout(150);
        await page.screenshot({ path: path.join(shots, `${name}-${w}-${theme}.png`), fullPage: true });
      }
    }
    await page.setViewportSize({ width: 1440, height: 900 });
  }

  await test("usage_page_a_bar_per_source", async () => {
    const { page, context } = await openAs(s, "#/usage");
    const root = page.locator("[data-surface=quota-usage]");
    try {
      await eventually("a row per source", async () => (await root.locator("[data-id]").count()) === 9);
      const tickets = root.locator('[data-id="tickets.bytes"]');
      // V2-40: one 4,321-byte ticket is kept twice — its current body (the
      // tickets row) and its first revision's copy (revision_bodies) — 8.6 KB.
      assert((await text(tickets.locator("[data-field=used]"))) === "8.6 KB", `tickets used: ${await text(tickets.locator("[data-field=used]"))}`);
      assert((await text(tickets.locator("[data-field=cap]"))) === "50 MB", "the free tier's 50 MB");
      assert((await text(tickets.locator("[data-field=from]"))) === "the default", "from the default");
      assert((await text(root.locator('[data-id="tickets.count"] [data-field=cap]'))) === "unlimited", "a count unlimited");
      assert((await root.locator('[data-id="media.fetch.calls"]').getAttribute("data-window")) === "day", "a day's counter");
      // Capped near what is used: the bar fills and says so, live after a reload.
      sy("quota", "set", "--principal", editor, "--source", "tickets.bytes", "--cap", "10000");
      await page.reload();
      await eventually("the bar near its cap", async () => (await tickets.locator("[data-bar]").getAttribute("data-state")) === "near");
      assert(Number(await tickets.locator("[data-bar]").getAttribute("data-fill")) === 86, "8642 of 10000: 86%");
      assert((await text(tickets.locator("[data-field=from]"))) === "yours", "their own now");
      await shoot(page, "usage");
    } finally {
      sy("quota", "set", "--principal", editor, "--source", "tickets.bytes", "--cap", "clear");
      await context.close();
    }
  });

  await test("usage_page_the_owner_is_exempt", async () => {
    const { page, context } = await openPage("#/usage");
    try {
      const root = page.locator("[data-surface=quota-usage]");
      await eventually("the exempt mark", async () => (await root.locator("[data-exempt]").count()) === 1);
      assert((await text(root.locator('[data-id="media.bytes"] [data-field=cap]'))) === "unlimited", "never capped");
    } finally {
      await context.close();
    }
  });

  await test("quota_table_sorts_and_edits_a_cap_in_place", async () => {
    const { page, context } = await openPage("#/quota");
    const root = page.locator("[data-surface=quota-table]");
    try {
      await eventually("the editor's row", async () => (await root.locator(`[data-id="${editor}"]`).count()) === 1);
      assert(["ok", "warn", "full", "unknown"].includes(await root.locator("[data-box]").getAttribute("data-state")), "the box");
      assert((await root.locator("[data-sort=bytes]").getAttribute("aria-sort")) === "descending", "stored, most first, by default");
      await root.locator("[data-sort=principal]").click();
      await eventually("sorted by principal", async () => (await root.locator("[data-sort=principal]").getAttribute("aria-sort")) === "ascending");
      const ids = await root.locator(".tr[data-id]").evaluateAll((rs) => rs.map((r) => r.getAttribute("data-id")));
      assert(JSON.stringify(ids) === JSON.stringify([...ids].sort()), `in order: ${ids}`);
      const cell = root.locator(`[data-id="${editor}"] [data-cell="tickets.bytes"]`);
      assert((await text(cell.locator("[data-field=used]"))) === "8.6 KB", "the editor's tickets: the body and its revision's copy");
      await cell.locator("[data-action='quota.set']").click();
      const input = cell.locator("input[data-cap-input]");
      await input.fill("1 MB");
      await input.press("Enter");
      await eventually("the cap as set", async () => (await cell.locator("[data-action='quota.set']").count()) === 1 && (await text(cell.locator("[data-action='quota.set']"))) === "1 MB");
      const u = sy("quota", "usage", "--principal", editor).find((e) => e.type === "usage");
      const t = u.sources.find((x) => x.source === "tickets.bytes");
      assert(t.cap === 1000000 && t.from === "own", `quota.set landed: ${JSON.stringify(t)}`);
      // A cap that is no cap is refused, said, nothing set.
      await cell.locator("[data-action='quota.set']").click();
      await cell.locator("input[data-cap-input]").fill("lots");
      await cell.locator("input[data-cap-input]").press("Enter");
      await eventually("the refusal said", async () => (await root.locator("[data-refused]").count()) === 1);
      assert((await root.locator("[data-total]").count()) === 1, "the total");
      await page.keyboard.press("Escape");
      await shoot(page, "quota");
    } finally {
      sy("quota", "set", "--principal", editor, "--source", "tickets.bytes", "--cap", "clear");
      await context.close();
    }
  });

  // V2-68: the amount as the pages say it (bytes in powers of 1000).
  const words = (n) => {
    const units = ["B", "KB", "MB", "GB", "TB"];
    let v = Number(n), u = 0;
    while (v >= 1000 && u < units.length - 1) { v /= 1000; u += 1; }
    return u === 0 ? `${n} B` : `${(Math.round(v * 10) / 10).toString()} ${units[u]}`;
  };

  await test("usage_page_shows_an_admin_the_whole_system", async () => {
    const { page, context } = await openPage("#/usage");
    const root = page.locator("[data-surface=quota-total]");
    try {
      await eventually("the system's total", async () => (await root.locator("[data-total]").count()) === 1, 5_000);
      const ev = sy("quota", "table");
      const total = ev.find((e) => e.type === "total");
      const rows = ev.filter((e) => e.type === "usage");
      assert((await text(root.locator("[data-total] [data-field=bytes]"))) === words(total.bytes), `stored: ${await text(root.locator("[data-total] [data-field=bytes]"))} vs ${words(total.bytes)}`);
      assert(Number(await text(root.locator("[data-total] [data-field=principals]"))) === total.principals, `principals: ${total.principals}`);
      assert((await root.locator("[data-source]").count()) === total.sources.length, "a row per source");
      const tb = total.sources.find((x) => x.source === "tickets.bytes");
      assert((await text(root.locator('[data-source="tickets.bytes"] [data-field=used]'))) === words(tb.used), "tickets' total used");
      assert((await root.locator('[data-source="media.fetch.calls"]').getAttribute("data-window")) === "day", "a day's counter said");
      const top = await root.locator("[data-top]").evaluateAll((rs) => rs.map((r) => r.getAttribute("data-top")));
      assert(JSON.stringify(top) === JSON.stringify(rows.slice(0, 5).map((r) => r.principal)), `the five storing the most: ${top}`);
      assert((await root.locator("[data-everyone]").getAttribute("href")) === "#/quota", "everyone's on #/quota");
      assert(["ok", "warn", "full", "unknown"].includes(await root.locator("[data-box]").getAttribute("data-state")), "the box");
      // Above the person's own.
      const above = await page.evaluate(() => {
        const t = document.querySelector("[data-surface=quota-total]"), u = document.querySelector("[data-surface=quota-usage]");
        return !!(t && u && t.compareDocumentPosition(u) & Node.DOCUMENT_POSITION_FOLLOWING);
      });
      assert(above, "above the person's own");
      // An admin looking at another person: the section too.
      await page.goto(`${server.origin}/app/#/usage/${encodeURIComponent(editor)}`);
      await eventually("the editor's usage", async () => (await page.locator("[data-surface=quota-usage] [data-id]").count()) === 9, 5_000);
      await eventually("and the system's", async () => (await root.locator("[data-total]").count()) === 1, 5_000);
      await shoot(page, "usage-admin");
    } finally {
      await context.close();
    }
  });

  await test("usage_page_shows_no_one_else_the_whole_system", async () => {
    const { page, context } = await openAs(s, "#/usage");
    try {
      await eventually("their own usage", async () => (await page.locator("[data-surface=quota-usage] [data-id]").count()) === 9, 5_000);
      await eventually("the roles asked", async () => (await sentCalls(page)).some((c) => c.method === "auth.requires" && c.params.method === "quota.table"), 5_000);
      await eventually("who they are asked", async () => (await sentCalls(page)).some((c) => c.method === "auth.whoami"), 5_000);
      await page.waitForTimeout(500);
      assert((await page.locator("[data-surface=quota-total]").count()) === 0, "no whole-system section");
      assert(!(await sentCalls(page)).some((c) => c.method === "quota.table"), "quota.table never asked");
    } finally {
      await context.close();
    }
  });

  await test("quota_table_is_an_admins", async () => {
    const { page, context } = await openAs(s, "#/quota");
    try {
      await eventually("refused", async () => (await page.locator("[data-surface=quota-table] [data-refused]").count()) === 1);
    } finally {
      await context.close();
    }
  });
};

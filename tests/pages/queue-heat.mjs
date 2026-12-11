// The owner, 2026-12-11: "make the queue icon change smoothly into yellow then red as there are more and more
// messages there. make it glow a little bit too". The side navigation's queue icon keeps its colour with nothing
// waiting, warms toward the pending yellow and then the warning red as more waits, and glows in that colour.
export default async function ({ test, assert, eventually, sy, openPage }) {
  await test("the_queue_icon_warms_with_what_waits", async () => {
    const make = (...args) => sy("tickets", "create", "--epic", "QHEAT", ...args).find((e) => e.ticket).ticket.id;
    const root = make("--kind", "scope", "--title", "Queue heat");
    const ids = Array.from({ length: 11 }, (_, k) => make("--parent", root, "--title", "Waits " + (k + 1)));
    const { context, page } = await openPage("#/board");
    try {
      await page.setViewportSize({ width: 1440, height: 900 });
      const link = page.locator('.side-link[href="#/queue"]').first();
      await link.waitFor();
      const look = () => link.locator("svg").evaluate((s) => { const c = getComputedStyle(s); return { stroke: c.stroke, filter: c.filter }; });
      await page.waitForTimeout(1500);
      assert((await link.getAttribute("data-waiting")) == null, "nothing waits: the icon is as it was");
      const cold = await look();
      assert(cold.filter === "none", `no glow with nothing waiting: ${JSON.stringify(cold)}`);
      for (const id of ids.slice(0, 5)) sy("tickets", "queue", "--id", id, "--urgency", "now", "--reason", "waits");
      await eventually("five wait", async () => (await link.getAttribute("data-waiting")) === "5", 45_000);
      await page.waitForTimeout(1200); // the change is a slow one
      const warm = await look();
      assert(warm.stroke !== cold.stroke && /drop-shadow/.test(warm.filter), `warm and glowing at five: ${JSON.stringify([cold, warm])}`);
      await page.screenshot({ path: (process.env.PAGES_SHOTS ?? "/tmp") + "/queue-heat-5.png", clip: { x: 0, y: 150, width: 230, height: 330 } });
      for (const id of ids.slice(5)) sy("tickets", "queue", "--id", id, "--urgency", "now", "--reason", "waits");
      await eventually("eleven wait", async () => (await link.getAttribute("data-waiting")) === "11", 45_000);
      await page.waitForTimeout(1200);
      const hot = await look();
      assert(hot.stroke !== warm.stroke && hot.stroke !== cold.stroke && /drop-shadow/.test(hot.filter), `hotter at eleven: ${JSON.stringify([warm, hot])}`);
      assert(/11 waiting/.test(await link.getAttribute("title")), "its title says how many");
      await page.screenshot({ path: (process.env.PAGES_SHOTS ?? "/tmp") + "/queue-heat-11.png", clip: { x: 0, y: 150, width: 230, height: 330 } });
    } finally { await context.close(); }
  });
}

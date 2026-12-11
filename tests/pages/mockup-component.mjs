// APP-157: `<m-mockup component="name" version="hash" widths="…">` draws a kept component of that version, as
// itself, in the mockup's frame at the mockup's standard viewports (the owner, 2026-12-11: "if the mockup component
// can't support this make sure it does. we need to use it so that we can ensure the size of the viewports are
// standardized"). Here the live version's own navigation (app-top) in a ticket's body, at 1440 and at 390.
export default async function ({ test, assert, eventually, sy, openPage, fs, path, server }) {
  await test("a_mockup_draws_a_kept_component_at_its_standard_viewports", async () => {
    const live = sy("ui", "versions").flatMap((e) => e.versions ?? [e]).find((v) => v.live === true);
    const id = sy("tickets", "create", "--epic", "MOCKC", "--kind", "scope", "--title", "a kept component in a mockup").find((e) => e.type === "created").ticket.id;
    const file = path.join(process.env.SHOTS_DIR || fs.mkdtempSync("/tmp/mockc-"), `mockup-component-${id}.md`);
    fs.writeFileSync(file, `The navigation.\n\n<m-mockup label="the navigation" component="app-top" version="${live.hash}" widths="1440,390"></m-mockup>\n`);
    assert(!sy("tickets", "amend", "--id", id, "--body", "@" + file).some((e) => e.type === "error"), "the body is kept");
    const { context, page } = await openPage(`#/ticket/${id}`);
    try {
      await page.setViewportSize({ width: 1700, height: 1300 });
      const m = page.locator("[data-surface=page-frame]").first();
      await m.waitFor({ timeout: 20000 });
      const inside = async () => { const f = page.frames().filter((x) => x !== page.mainFrame()).at(-1); return f ? f.evaluate(() => [innerWidth, innerHeight, document.body.innerText]).catch(() => null) : null; };
      await m.locator("[data-action=width][data-width='1440']").click();
      await eventually("the component drawn in a 1440 by 900 window", async () => { const v = await inside(); return v && v[0] === 1440 && v[1] === 900 && v[2].includes("Tickets") && (await m.getAttribute("data-state")) === "drawn"; }, 20000);
      if (process.env.SHOTS_DIR) await m.screenshot({ path: path.join(process.env.SHOTS_DIR, "mockup-component-1440.png") });
      await m.locator("[data-action=width][data-width='390']").click();
      await eventually("and in a phone's, 390 by 844", async () => { const v = await inside(); return v && v[0] === 390 && v[1] === 844 && v[2].includes("Tickets"); }, 20000);
      assert((await m.getAttribute("data-device")) === "phone", "drawn in the phone");
      if (process.env.SHOTS_DIR) await m.screenshot({ path: path.join(process.env.SHOTS_DIR, "mockup-component-390.png") });
    } finally { await context.close(); }
  });
}

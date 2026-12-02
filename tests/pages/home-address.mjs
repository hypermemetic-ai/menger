// The title's link (`#/`) opens the note last opened here; the address becomes that note's.
export default async (ctx) => {
  const { test, assert, eventually, openPage, sy } = ctx;
  await test("the_title_opens_the_last_note_at_its_own_address", async () => {
    const id = sy("notes", "create", "--title", "Home's note", "--body", "Opened again.").find((e) => e.type === "created").note.id;
    const { context, page } = await openPage(`#/note/${id}`);
    const hash = () => page.evaluate(() => location.hash);
    const drawn = () => page.locator(`[data-surface=editor-body][data-kind=note][data-ticket="${id}"] .cm-content`).count();
    try {
      await eventually("the note", async () => (await drawn()) === 1, 10_000);
      // From another page, and from the note itself.
      await page.evaluate(() => (location.hash = "#/board"));
      await eventually("the board", async () => (await page.locator("[data-layout=board-frame]").count()) > 0, 10_000);
      for (const from of ["the board", "the note"]) {
        await page.locator("[data-surface=app-top] .brand").first().click();
        await eventually(`the title from ${from}`, async () => (await hash()) === `#/note/${id}` && (await drawn()) === 1, 10_000);
      }
      // Back leaves the note: no `#/` is in the history to open it again.
      await page.evaluate(() => (location.hash = "#/board"));
      await page.locator("[data-surface=app-top] .brand").first().click();
      await eventually("the note again", async () => (await hash()) === `#/note/${id}`, 10_000);
      await page.goBack();
      await eventually("back on the board", async () => (await hash()) === "#/board", 5_000);
      // Nothing opened here before: `#/` stays.
      await page.evaluate(() => { localStorage.removeItem("menger.editor.last"); location.hash = "#/"; });
      await page.reload();
      await eventually("the welcome", async () => (await page.locator("[data-welcome]").count()) === 1, 10_000);
      assert((await hash()) === "#/", `no note, so the address stays: ${await hash()}`);
    } finally { await context.close(); }
  });
};

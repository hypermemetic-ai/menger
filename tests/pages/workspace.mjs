// Run with --group workspace. DESIGN.200-27: the Design notes workspace as the
// app's first screen — its shell fills the window at `#/`, its Tickets, Notes
// and Search surfaces read this server, and what is open is kept through a
// reload. WORKSPACE_SHOTS=<dir> also writes a picture of each surface there.
export default async ({ test, assert, openPage, sy, fs, path, eventually }) => {
  const shots = process.env.WORKSPACE_SHOTS || "";
  const shot = async (page, name) => { if (shots) { fs.mkdirSync(shots, { recursive: true }); await page.screenshot({ path: path.join(shots, name + ".png") }); } };

  await test("the_first_screen_is_the_workspace", async () => {
    const [{ note }] = sy("notes", "create", "--title", "Workspace first screen", "--body", "A note the workspace opens.");
    const { page, seen } = await openPage("#/");
    const shell = page.locator("section.study-shell");
    await shell.waitFor();
    const box = await shell.boundingBox();
    assert(box.width >= 1400 && box.height >= 860, `the shell fills the window: ${JSON.stringify(box)}`);

    // Tickets: this server's tickets listed; one opened and read.
    const desk = shell.locator('[data-component="ticket-reading-desk"] .desk');
    await desk.waitFor();
    const hits = desk.locator(".results .hit");
    await eventually("the open tickets are listed", async () => (await hits.count()) > 0, 30_000);
    const code = (await hits.first().locator(".code").innerText()).trim();
    await hits.first().click();
    await eventually("the ticket is read", async () => (await desk.locator(".reader .folio").count()) === 1 && (await desk.locator(".reader .folio").innerText()).trim() === code, 30_000);
    await eventually("its body is drawn", async () => (await desk.locator('.reader [data-component="ticket-body"] > *').count()) > 0, 30_000);
    await shot(page, "1-tickets");

    // The sidebar: every page of the app is still a link away.
    await shell.locator(".nav-toggle").click();
    await eventually("the page finder lists the app's pages", async () => (await shell.locator('[data-component="workspace-destinations"] a[href^="#/"]').count()) > 3, 30_000);
    await shot(page, "2-sidebar");

    // Notes: the notes of this server; one opened in the app's own editor.
    await shell.locator(".pages-area button", { hasText: "Notes" }).click();
    const notes = shell.locator('[data-component="workspace-notes"] .notes');
    await notes.waitFor();
    if (!(await notes.locator("aside .entry").first().isVisible().catch(() => false))) await notes.getByRole("button", { name: "Browse", exact: true }).click();
    const entry = notes.locator("aside .entry", { hasText: "Workspace first screen" });
    await eventually("the note is listed", async () => (await entry.count()) === 1, 30_000);
    await entry.click();
    await eventually("the note is opened in the editor", async () => (await notes.locator(`.paper [data-component="editor-body"][data-id="${note.id}"] > *`).count()) > 0, 30_000);
    await shot(page, "3-notes");

    const divider = notes.getByRole("separator", { name: "Note and Slot pane widths" });
    const paper = notes.locator(".paper");
    const width = (await paper.boundingBox()).width;
    await divider.press("ArrowRight");
    await eventually("the editor grows by one keyboard step", async () => Math.abs((await paper.boundingBox()).width - width - 24) < 2);
    await divider.press("End");
    assert(!(await notes.locator(".own-slot").isVisible()), "the slot collapses");
    await notes.getByRole("group", { name: "Visible panes" }).getByRole("button", { name: "Slot", exact: true }).click();
    await divider.waitFor();

    // Search: tickets by the app's own search page, and note titles.
    await shell.locator(".pages-area button", { hasText: "Search" }).click();
    await shell.locator('.search-pane input[type="search"]').fill("Workspace first");
    await eventually("the note's title is found", async () => (await shell.locator('[data-component="workspace-search"] section[aria-label="Note titles"] a[href="#/note/' + note.id + '"]').count()) === 1, 30_000);
    await eventually("the tickets' search is drawn", async () => (await shell.locator('[data-component="workspace-search"] [data-component="search-page"] > *').count()) > 0, 30_000);
    await shot(page, "4-search");

    // What is open is kept through a reload.
    await page.reload();
    await page.locator("section.study-shell .search-pane").waitFor();
    assert((await page.locator('section.study-shell .search-pane input[type="search"]').inputValue()) === "Workspace first", "the search is kept through a reload");

    // Another page of the app is where it was.
    await page.goto(page.url().replace(/#.*$/, "#/board"));
    await page.locator("[data-layout=board-frame][data-slot=main]").waitFor({ state: "attached" });
    const errors = seen.console.filter((l) => l.startsWith("pageerror"));
    assert(errors.length === 0, `no page error: ${errors.slice(0, 3).join(" | ")}`);
  });
};

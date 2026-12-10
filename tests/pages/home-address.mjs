// The home address (`#/`, the sidebar's Notes and the title's link) is an empty note with the list open (owner,
// 2026-12-09, page discussion bdk5yypv on #/threads: "there should be no threads page; the page should open to an
// empty thread and the side panel open (same for notes)"). Opening it makes nothing; the first keystroke makes the
// note, whose address takes the place of `#/`. It opened the note last opened in this browser before; that note now
// leads the list's recent. APP-150 (the owner, the same day: "on mobile drawers should take up the whole page and slide
// from the right. the ux is like we are sliding to the right and then sliding back to the left"): on a phone the list
// is the whole page, comes in from the right edge and leaves to it, closed by its own back button.
import { sentCalls } from "../../scripts/ui-throwaway.mjs";
import { slide, cameFromTheRight, leftToTheRight, sideways } from "./support/drawer-slide.mjs";

export default async (ctx) => {
  const { test, assert, eventually, openPage, sy } = ctx;
  const notes = () => sy("notes", "list", "--limit", "1000").filter((e) => e.note).map((e) => e.note.id);
  for (const width of [1440, 390]) await test(`the_home_address_is_an_empty_note_with_the_list_open_${width}`, async () => {
    const id = sy("notes", "create", "--title", `Home's note ${width}`, "--body", "Opened again.").find((e) => e.type === "created").note.id;
    const { context, page } = await openPage(`#/note/${id}`);
    const hash = () => page.evaluate(() => location.hash);
    const screen = page.locator("[data-surface=editor-screen]"), list = screen.locator("[data-field=notes]");
    const blank = screen.locator("[data-blank-note]");
    const drawn = (n) => page.locator(`[data-surface=editor-body][data-kind=note][data-ticket="${n}"] .cm-content`).count();
    let made;
    try {
      await page.setViewportSize({ width, height: 844 });
      await eventually("the note", async () => (await drawn(id)) === 1, 10_000);
      // From the note, the title's link: the empty note, not the note last opened.
      await page.locator("[data-surface=app-top] .brand").first().evaluate((a) => a.click());
      await blank.waitFor();
      assert((await hash()) === "#/", `the address stays #/: ${await hash()}`);
      const before = notes();
      await page.reload();
      await blank.waitFor();
      await eventually("the list is open", async () => (await screen.getAttribute("data-drawer")) === "open" && (await list.isVisible()), 5_000);
      assert((await screen.getAttribute("data-kind")) === "note" && (await screen.locator("[data-surface=editor-body]").count()) === 0, "an empty note's page, no editor yet");
      await list.locator(`[data-note="${id}"][data-recent]`).waitFor();
      const l = await list.boundingBox(), s = await blank.boundingBox();
      if (width >= 1024) assert(l.x >= 0 && l.x + l.width <= s.x + 1, `the list is a column beside the note: ${JSON.stringify({ l, s })}`);
      else if (width > 760) assert(l.x >= -1 && l.width < width && (await screen.getByRole("button", { name: "close the notes" }).isVisible()), `the list is a drawer over it: ${JSON.stringify(l)}`);
      else {
        const bar = await page.locator("[data-surface=app-top]").boundingBox(), box = await screen.boundingBox();
        assert(Math.abs(l.x) <= 1 && Math.abs(l.width - width) <= 1 && Math.abs(l.y - box.y) <= 1 && Math.abs(l.y + l.height - (box.y + box.height)) <= 1 && l.y + l.height <= bar.y + 1, `the list is the whole page above the bar: ${JSON.stringify({ l, box, bar })}`);
        assert(await list.getByRole("button", { name: "close the notes" }).isVisible(), "its back button is at its top");
        assert((await screen.locator(".scrim").evaluate((e) => getComputedStyle(e).display)) === "none", "no scrim beside it");
      }
      const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
      assert(wide <= 0, `nothing scrolls sideways: ${wide}`);
      if (width <= 760) {
        const bar = await page.locator("[data-surface=app-top]").boundingBox(), box = await screen.boundingBox();
        assert(box.y + box.height <= bar.y + 1, `the page ends above the bottom bar: ${JSON.stringify({ box, bar })}`);
      }
      if (process.env.SHOTS_DIR) await page.screenshot({ path: `${process.env.SHOTS_DIR}/notes-empty-${width}.png` });
      // Opening it made nothing, and asked nothing to be made.
      await page.waitForTimeout(800);
      assert(JSON.stringify(notes()) === JSON.stringify(before), "opening #/ creates no note");
      assert(!(await sentCalls(page)).some((c) => c.method === "notes.create"), "nor asks for one");
      // Choosing a note opens it; on a phone the list leaves to the right and the note has the window.
      const out = await slide(page, "[data-surface=editor-screen] [data-field=notes]", () => list.locator(`[data-note="${id}"]`).first().click());
      await eventually("the chosen note", async () => (await hash()) === `#/note/${id}` && (await drawn(id)) === 1, 10_000);
      if (width <= 760) {
        assert(leftToTheRight(out, width), `the list leaves to the right: ${JSON.stringify(out)}`);
        assert(sideways(out) <= 0, `nothing scrolls sideways as it goes: ${JSON.stringify(out)}`);
        const note = await page.locator("[data-surface=editor-screen] .page").boundingBox();
        assert(Math.abs(note.x) <= 1 && Math.abs(note.width - width) <= 1 && !(await list.isVisible()), `the note has the window: ${JSON.stringify(note)}`);
        if (process.env.SHOTS_DIR) await page.screenshot({ path: `${process.env.SHOTS_DIR}/notes-chosen-${width}.png` });
        // Notes pressed again: the list comes back in from the right.
        const back = await slide(page, "[data-surface=editor-screen] [data-field=notes]", () => page.locator('[data-surface=app-top] a.side-link[href="#/"]').evaluate((a) => a.click()));
        assert(cameFromTheRight(back, width) && sideways(back) <= 0, `the list comes in from the right: ${JSON.stringify(back)}`);
        // Escape closes it.
        await page.keyboard.press("Escape");
        await eventually("Escape closes it", async () => (await screen.getAttribute("data-drawer")) == null && !(await list.isVisible()), 3_000);
      }
      // Back is the empty note again; written in, it is made, with what was written, at its own address.
      await page.goBack();
      await blank.waitFor();
      if (width <= 760) {
        // Back on the empty note the list came in again: once it is in, its back button.
        await eventually("the list is in", async () => list.evaluate((l) => l.getAnimations().length === 0 && Math.round(l.getBoundingClientRect().left) === 0), 3_000);
        const shut = await slide(page, "[data-surface=editor-screen] [data-field=notes]", () => list.getByRole("button", { name: "close the notes" }).click());
        assert((await screen.getAttribute("data-drawer")) == null && leftToTheRight(shut, width), `its back button closes it, to the right: ${JSON.stringify(shut)}`);
      } else if (width < 1024) { await screen.getByRole("button", { name: "close the notes" }).click({ position: { x: width - 20, y: 400 } }); await eventually("the drawer closes", async () => (await screen.getAttribute("data-drawer")) == null, 3_000); }
      await blank.locator("[data-field=blank-body]").click();      await page.keyboard.type("Written on the empty note", { delay: 15 });
      await eventually("its own address", async () => /^#\/note\/[0-9a-z]{8}$/.test(await hash()), 10_000);
      made = (await hash()).slice("#/note/".length);
      assert(!before.includes(made) && notes().length === before.length + 1, "one note was made");
      await eventually("drawn in the note's editor", async () => (await drawn(made)) === 1, 10_000);
      const bodyOf = () => sy("notes", "get", "--id", made).find((e) => e.note)?.note.body;
      await eventually("what was written is the note's", async () => bodyOf() === "Written on the empty note", 10_000).catch((e) => { throw new Error(`${e.message}: ${JSON.stringify(bodyOf())}`); });
      // The caret went on in the editor: typing goes on in the note.
      await page.waitForTimeout(300);
      await page.keyboard.type(" and on");
      await eventually("typing goes on in the note", async () => sy("notes", "get", "--id", made).find((e) => e.note)?.note.body === "Written on the empty note and on", 10_000);
      assert(sy("notes", "get", "--id", made).find((e) => e.note)?.note.title === "Untitled", "titled Untitled");
      if (process.env.SHOTS_DIR) await page.screenshot({ path: `${process.env.SHOTS_DIR}/notes-made-${width}.png` });
      // `+ new note` is the empty note again; it makes nothing either.
      const count = notes().length;
      if (width < 1024) await page.locator('[data-surface=app-top] a.side-link[href="#/"]').evaluate((a) => a.click());
      await eventually("the list", async () => (await screen.getAttribute("data-drawer")) === "open", 3_000);
      await list.locator("[data-action=new]").click();
      await blank.waitFor();
      await page.waitForTimeout(500);
      assert(notes().length === count && (await hash()) === "#/", "+ new note opens the empty note and makes none");
    } finally {
      if (made) sy("notes", "delete", "--id", made);
      sy("notes", "delete", "--id", id);
      await context.close();
    }
  });
};

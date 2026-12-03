// NOTES-21, NOTES-22: any file into a note, the media page's upload, the picker, a tar looked into, a note
// made public and private, and (MENGER_PREVIEW_BROWSER set) the picture of its slot.
import { spawnSync } from "node:child_process";
import zlib from "node:zlib";

function tar(files) {
  const out = [];
  for (const [name, body] of files) {
    const b = Buffer.from(body), h = Buffer.alloc(512);
    h.write(name, 0); h.write("0000644\0", 100); h.write("0000000\0", 108); h.write("0000000\0", 116);
    h.write(b.length.toString(8).padStart(11, "0") + "\0", 124); h.write("00000000000\0", 136); h.write("        ", 148);
    h.write("0", 156); h.write("ustar\0" + "00", 257);
    h.write(h.reduce((a, x) => a + x, 0).toString(8).padStart(6, "0") + "\0 ", 148);
    out.push(h, b, Buffer.alloc((512 - (b.length % 512)) % 512));
  }
  return Buffer.concat([...out, Buffer.alloc(1024)]);
}

export default async (ctx) => {
  const { test, assert, eventually, openPage, sy, server } = ctx;
  const archive = zlib.gzipSync(tar([["site/a.txt", "hello from the tar"], ["site/deep/page.html", "<script>window.__ran = 1</script>"], ["top.bin", Buffer.from([0, 1, 2])]]));
  const note = (title, body = "words") => sy("notes", "create", "--title", title, "--body", body).find((e) => e.type === "created").note.id;

  await test("sharing_the_media_page_uploads_any_file_and_looks_inside_a_tar", async () => {
    const { context, page } = await openPage("#/media");
    try {
      const root = page.locator(".page-media");
      await root.locator("input.pick").setInputFiles([{ name: "site.tar.gz", mimeType: "application/gzip", buffer: archive }, { name: "odd.xyz", mimeType: "", buffer: Buffer.from("odd") }]);
      const tile = root.locator("[data-media-grid] [data-hash]", { hasText: "site.tar.gz" });
      await eventually("both files listed", async () => (await tile.count()) === 1 && (await root.locator("[data-media-grid]", { hasText: "odd.xyz" }).count()) === 1, 10_000);
      assert((await tile.textContent()).includes("only you"), "mine alone");
      await tile.locator("[data-action=tar-open]").click();
      await eventually("the tree", async () => (await tile.locator("[data-tar]").getAttribute("data-state")) === "read", 10_000);
      await tile.locator("summary", { hasText: "site/" }).click();
      await tile.locator('[data-tar-file="site/a.txt"] .name').click();
      await eventually("the text", async () => (await tile.locator("[data-tar] pre").textContent().catch(() => "")) === "hello from the tar", 5_000);
      await tile.locator("summary", { hasText: "deep/" }).click();
      await tile.locator('[data-tar-file="site/deep/page.html"] .name').click();
      await eventually("a page as its text", async () => (await tile.locator("[data-tar] pre").textContent()).includes("<script>"), 5_000);
      assert((await page.evaluate(() => window.__ran)) === undefined, "nothing inside runs");
      const down = page.waitForEvent("download");
      await tile.locator('[data-tar-file="top.bin"] [data-action=tar-download]').click();
      assert((await down).suggestedFilename() === "top.bin", "one file downloaded");
      // Not an archive, whatever its name says.
      await root.locator("input.pick").setInputFiles([{ name: "broken.tar", mimeType: "", buffer: Buffer.alloc(2048, 65) }]);
      const bad = root.locator("[data-media-grid] [data-hash]", { hasText: "broken.tar" });
      await eventually("the broken one", async () => (await bad.count()) === 1, 10_000);
      await bad.locator("[data-action=tar-open]").click();
      await eventually("it says so", async () => (await bad.locator("[data-refused]").count()) === 1, 5_000);
    } finally { await context.close(); }
  });

  await test("sharing_a_note_takes_any_file_and_the_picker_adds_a_kept_one", async () => {
    const id = note("Files here");
    const { context, page } = await openPage(`#/note/${id}`);
    try {
      const ed = page.locator(`[data-surface=editor-body][data-ticket="${id}"]`);
      await eventually("the editor", async () => (await ed.locator("input.file").count()) === 1, 10_000);
      await ed.locator("input.file").setInputFiles([{ name: "data.csv", mimeType: "text/csv", buffer: Buffer.from("a,b") }]);
      const body = () => sy("notes", "get", "--id", id).find((e) => e.type === "note").note.body;
      await eventually("the file's link", async () => /\[data\.csv\]\(media:[0-9a-f]{64}\)/.test(body()), 10_000);
      await ed.locator("[data-action=media]").click();
      const pick = page.locator("[data-surface=media-picker]");
      await eventually("the picker", async () => (await pick.locator("[data-pick]").count()) >= 2, 10_000);
      await pick.locator("[data-field=find]").fill("site.tar");
      await pick.locator("[data-pick]").first().click();
      await eventually("the picked file", async () => /\[site\.tar\.gz\]\(media:[0-9a-f]{64}\)/.test(body()), 10_000);
      assert((await pick.count()) === 0, "the picker closed");
      const kept = sy("media", "list").find((e) => e.name === "site.tar.gz");
      assert(kept.notes.includes(id), "attached to the note");
      await eventually("drawn with a look inside", async () => (await ed.locator("[data-tar] [data-action=tar-open]").count()) === 1, 10_000);
      await ed.locator("[data-action=tar-open]").click();
      await eventually("read in the note", async () => (await ed.locator("[data-tar]").getAttribute("data-state")) === "read", 10_000);
    } finally { await context.close(); }
  });

  await test("sharing_a_note_is_made_public_and_private_on_its_page", async () => {
    const id = note("Shared", "Read **me**.");
    const { context, page } = await openPage(`#/note/${id}`);
    try {
      assert(await page.evaluate(() => document.querySelector("link[rel=icon]")?.getAttribute("href")) === "/favicon.svg", "the tab icon");
      const s = page.locator("[data-surface=share-control]");
      await eventually("the control", async () => (await s.count()) === 1, 10_000);
      const at = () => fetch(`${server.origin}/n/${id}`, { redirect: "manual" });
      assert((await at()).status === 303, "private");
      await s.locator("[data-action=share]").click();
      await s.locator("[data-action=publish]").click();
      await eventually("public", async () => (await s.getAttribute("data-public")) === "", 5_000);
      const html = await (await at()).text();
      assert(html.includes("<strong>me</strong>") && html.includes("og:title"), html.slice(0, 300));
      assert((await s.locator(".link input").inputValue()).endsWith(`/n/${id}`), "its link");
      await s.locator("[data-action=unpublish]").click();
      await eventually("private again", async () => (await at()).status === 303, 5_000);
    } finally { await context.close(); }
  });

  if (process.env.SHARING_DEBUG) server.child.stderr.on("data", (d) => /preview/i.test(d) && console.log(String(d)));
  if (process.env.MENGER_PREVIEW_BROWSER) await test("sharing_a_public_notes_preview_is_a_picture_of_its_slot", async () => {
    const id = note("With a slot", "Look right.");
    const version = sy("ui", "versions", "--live", "true").find((e) => e.type === "version").hash;
    const filled = sy("notes", "fill", "--id", id, "--component", "menger-tile", "--version", version);
    assert(filled.some((e) => e.type === "slot" || e.type === "filled"), JSON.stringify(filled).slice(0, 300));
    sy("shares", "publish", "--note", id);
    let src = null;
    await eventually("the picture", async () => {
      const html = await (await fetch(`${server.origin}/n/${id}`, { redirect: "manual" })).text();
      src = /og:image" content="[^"]*?(\/n\/[^"]+)"/.exec(html)?.[1] ?? null;
      return src != null;
    }, 60_000);
    const png = Buffer.from(await (await fetch(server.origin + src)).arrayBuffer());
    assert(png.subarray(1, 4).toString() === "PNG" && png.readUInt32BE(16) === 1200 && png.readUInt32BE(20) === 630, `a 1200×630 PNG: ${png.length} bytes`);
    if (process.env.SHARING_SHOT) ctx.fs.writeFileSync(process.env.SHARING_SHOT, png);
    sy("shares", "unpublish", "--note", id);
    assert((await fetch(server.origin + src, { redirect: "manual" })).status === 404, "gone with the note");

    // A component written for a note: its version holds no engine of its own.
    const other = note("Written here");
    const params = ctx.path.join(server.work, "pic-check.json");
    ctx.fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name: "pic-check", profile: "svelte/1", source: '<script module>\n  export const uses = [];\n</script>\n\n<h1>Built beside the note</h1>\n' }] }));
    const asked = spawnSync("synapse", ["--no-hold", "--token-file", ctx.session, "-j", "-p", `@${params}`, "-P", String(server.ws), "menger", "ui", "author"], { env: { ...process.env, XDG_CACHE_HOME: ctx.path.join(server.work, "cache") }, encoding: "utf8" });
    const authored = (asked.stdout ?? "").split("\n").filter(Boolean).map((l) => JSON.parse(l).content).filter(Boolean);
    const made = authored.find((e) => e.type === "authored");
    assert(made, JSON.stringify(authored).slice(0, 300));
    sy("notes", "fill", "--id", other, "--component", "pic-check", "--version", made.version);
    sy("shares", "publish", "--note", other);
    await eventually("the picture of a component written here", async () => /og:image" content/.test(await (await fetch(`${server.origin}/n/${other}`, { redirect: "manual" })).text()), 60_000);
    if (process.env.SHARING_SHOT) ctx.fs.writeFileSync(process.env.SHARING_SHOT, Buffer.from(await (await fetch(`${server.origin}/n/${other}/picture.png`)).arrayBuffer()));
  });
};

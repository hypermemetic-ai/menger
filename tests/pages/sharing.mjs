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
    // A long note: share is found without scrolling to its end.
    const id = note("Shared", "Read **me**.\n\n" + Array.from({ length: 40 }, (_, i) => `## Part ${i + 1}\n\nWords for part ${i + 1}, enough of them to fill a line of the page or two.`).join("\n\n"));
    const { context, page } = await openPage(`#/note/${id}`);
    try {
      assert(await page.evaluate(() => document.querySelector("link[rel=icon]")?.getAttribute("href")) === "/favicon.svg", "the tab icon");
      const s = page.locator("[data-surface=share-control]");
      await eventually("the control", async () => (await s.count()) === 1, 10_000);
      // At the top of the note, whatever its length: on the screen as the page opens, nothing over it.
      const seen = () => page.evaluate(() => {
        const el = document.querySelector("[data-surface=share-control] [data-action=share]"), r = el.getBoundingClientRect();
        return { y: Math.round(r.y), shown: r.y >= 0 && r.bottom <= innerHeight && document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2) === el };
      });
      assert((await seen()).shown, `share is on the screen: ${JSON.stringify(await seen())}`);
      const at = () => fetch(`${server.origin}/n/${id}`, { redirect: "manual" });
      assert((await at()).status === 303, "private");
      await s.locator("[data-action=share]").click();
      // The whole card is on the page: none of it under the sidebar, wherever the page puts the button.
      const card = await s.locator(".card").boundingBox(), within = await page.evaluate(() => {
        const r = document.querySelector("[data-slot=page]")?.getBoundingClientRect();
        return { left: Math.max(0, r?.left ?? 0), right: Math.min(innerWidth, r?.right ?? innerWidth) };
      });
      assert(card.x >= within.left - 1 && card.x + card.width <= within.right + 1, `the card inside the page: ${JSON.stringify({ card, within })}`);
      await s.locator("[data-action=publish]").click();
      await eventually("public", async () => (await s.getAttribute("data-public")) === "", 5_000);
      const html = await (await at()).text();
      assert(html.includes("<strong>me</strong>") && html.includes("og:title"), html.slice(0, 300));
      assert(html.includes("engine.js") && !html.includes('name="plexus-login"'), "the app's page, with no sign-in in it");
      assert((await s.locator(".link input").inputValue()).endsWith(`/n/${id}`), "its link");
      await s.locator("[data-action=unpublish]").click();
      await eventually("private again", async () => (await at()).status === 303, 5_000);
    } finally { await context.close(); }
  });

  // NOTES-24: a visitor, signed out, on the real page.
  const visitor = async (path, opts) => {
    const context = await ctx.browser.newContext({ viewport: { width: 1400, height: 900 }, ...opts });
    const page = await context.newPage();
    const asked = [], frames = [];
    page.on("request", (r) => asked.push(new URL(r.url()).pathname));
    page.on("console", (m) => process.env.SHARING_DEBUG && console.log("console", m.type(), m.text().slice(0, 300)));
    page.on("pageerror", (e) => process.env.SHARING_DEBUG && console.log("pageerror", String(e).slice(0, 300)));
    page.on("websocket", (w) => w.on("framesent", (f) => frames.push(String(f.payload))));
    await page.goto(server.origin + path);
    return { context, page, asked, frames };
  };
  const author = (name, source) => {
    const params = ctx.path.join(server.work, name + ".json");
    ctx.fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name, profile: "svelte/1", source }] }));
    const r = spawnSync("synapse", ["--no-hold", "--token-file", ctx.session, "-j", "-p", `@${params}`, "-P", String(server.ws), "menger", "ui", "author"], { env: { ...process.env, XDG_CACHE_HOME: ctx.path.join(server.work, "cache") }, encoding: "utf8" });
    const made = (r.stdout ?? "").split("\n").filter(Boolean).map((l) => JSON.parse(l).content).find((e) => e?.type === "authored");
    assert(made, r.stdout + r.stderr);
    return made.version;
  };

  await test("sharing_a_visitor_gets_the_real_page_with_its_live_slot", async () => {
    const secret = note("Secret", "hidden words");
    // A body that opens with its own title as a heading: the visitor's page says it once.
    const id = note("Seen", "# Seen\n\nRead **me**.\n\n[the board](#/board)");
    const version = author("visit-check", `<script module>
  export const uses = ["notes.get", "notes.slot", "notes.watch", "notes.list", "notes.save", "tickets.list"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { note, props } = $props();
  const b = bus();
  let out = $state({}), n = $state(0), heard = $state("");
  const say = async (k, asked) => { const r = await asked; out[k] = r.ok ? "ok " + JSON.stringify(r.events) : "no"; };
  say("own", b.call("notes.get", { id: note }));
  say("slot", b.call("notes.slot", { id: note }));
  say("other", b.call("notes.get", { id: "${secret}" }));
  say("list", b.call("notes.list", {}));
  say("save", b.call("notes.save", { id: note, body: "taken" }));
  say("tickets", b.call("tickets.list", {}));
  b.stream("notes.watch", { id: note, text: true }, (i) => { if (i?.content?.type === "text") heard = i.content.body; });
</script>

<button onclick={() => n++}>pressed {n}</button>
<pre data-field="out">{JSON.stringify(out)}</pre>
<p data-field="heard">{heard}</p>
<p data-field="props">{props}</p>
`);
    sy("notes", "fill", "--id", id, "--component", "visit-check", "--version", version);
    sy("shares", "publish", "--note", id);
    const { context, page, asked, frames } = await visitor(`/n/${id}`);
    try {
      const root = page.locator("[data-surface=shared-thing]");
      await eventually("the note", async () => (await root.getAttribute("data-state")) === "shown", 15_000);
      assert(new URL(page.url()).pathname === `/n/${id}`, page.url());
      assert((await page.title()) === "Seen", await page.title());
      assert((await root.locator("[data-field=words] strong").textContent()) === "me", "its words");
      const slot = page.frameLocator("[data-field=fill] iframe");
      const button = slot.locator("button");
      await eventually("the live slot", async () => (await button.count()) === 1, 15_000);
      // The notes page's own slot (note-slot), handed the slot: no versions to open, no list of fills.
      assert((await root.locator("[data-slot=note-slot] [data-field=slot]").count()) === 1, "drawn by note-slot");
      assert((await root.locator("[data-field=capsule], [data-field=fills]").count()) === 0, "no versions to open");
      const said = await root.locator("[data-field=words]").evaluate((w) => [...w.querySelectorAll("h1, h2, h3")].filter((h) => h.textContent.trim() === "Seen").length);
      assert(said === 1, `the title said once: ${said}`);
      // The frame's own boot script is never drawn as text (the fill layout makes every body child a box).
      const scripts = await slot.locator("body > script").evaluateAll((all) => all.map((s) => ({ display: getComputedStyle(s).display, h: s.getBoundingClientRect().height })));
      assert(scripts.length > 0 && scripts.every((s) => s.display === "none" && s.h === 0), `no script shown in the frame: ${JSON.stringify(scripts)}`);
      const shown = await slot.locator("body").evaluate((b) => b.innerText);
      assert(!/plexus|postMessage|function|=>/.test(shown), `no code as text in the frame: ${shown.slice(0, 200)}`);
      for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: width === 390 ? 844 : 900 });
        if (width === 390) await root.getByRole("tab", { name: "slot" }).click();
        const column = await root.locator(".slot-col").boundingBox();
        const frame = await root.locator("[data-field=fill] iframe").boundingBox();
        assert(column && frame && ["x", "y", "width", "height"].every(k => Math.abs(column[k] - frame[k]) <= 0.5),
          `the shared frame fills its column at ${width}: ${JSON.stringify({ column, frame })}`);
      }
      await page.setViewportSize({ width: 1440, height: 900 });
      await button.click();
      await eventually("it runs", async () => (await button.textContent()) === "pressed 1", 5_000);
      const out = async () => JSON.parse(await slot.locator("[data-field=out]").textContent());
      await eventually("every call answered", async () => Object.keys(await out()).length === 6, 10_000).catch(async (e) => { throw new Error(e.message + " " + JSON.stringify(await out()) + " sent " + frames.filter((f) => /notes|tickets/.test(f)).join(" ").slice(0, 600)); });
      const o = await out();
      assert(o.own.startsWith("ok") && o.own.includes("Read **me**") && o.slot.startsWith("ok"), JSON.stringify(o));
      for (const k of ["other", "list", "save", "tickets"]) assert(o[k] === "no", `${k}: ${o[k]}`);
      assert(!frames.some((f) => /notes\.|tickets\./.test(f)), "nothing of the frame's went to the socket");
      assert(!asked.some((p) => p.startsWith("/login")), "never sent to sign in");
      if (process.env.SHARING_SHOT) await page.screenshot({ path: process.env.SHARING_SHOT + ".visitor.png" });
      // What is written shows, here and in the slot; a patch of the slot's props reaches it in place.
      sy("notes", "save", "--id", id, "--body", "Read **more**.\n\n[the board](#/board)");
      await eventually("the new words", async () => (await root.locator("[data-field=words] strong").textContent()) === "more", 10_000);
      await eventually("heard in the slot", async () => (await slot.locator("[data-field=heard]").textContent()).includes("more"), 10_000);
      sy("notes", "props", "--id", id, "--patch", JSON.stringify({ a: 1 }));
      await eventually("the new props", async () => (await slot.locator("[data-field=props]").textContent()).includes('"a":1'), 10_000).catch(async (e) => { throw new Error(e.message + " " + (await slot.locator("[data-field=props]").textContent()) + " data " + (await (await fetch(`${server.origin}/n/${id}/data`)).text()).slice(0, 700) + " " + JSON.stringify(sy("notes", "slot", "--id", id)).slice(0, 500)); });
      assert((await button.textContent()) === "pressed 1", "in place");
      // Private: the open page ends and holds nothing.
      sy("shares", "unpublish", "--note", id);
      await eventually("ended", async () => (await root.getAttribute("data-state")) === "gone", 10_000);
      assert((await page.locator("iframe").count()) === 0 && !(await page.content()).includes("more"), "nothing of it stays");
      await page.reload();
      assert(new URL(page.url()).pathname === "/login", page.url());
    } finally { await context.close(); }
  });

  await test("sharing_a_visitors_links_files_and_phone", async () => {
    const id = note("Files for all", "words");
    const png = ctx.path.join(server.work, "dot.png");
    ctx.fs.writeFileSync(png, Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR42mP8z8DwnwEJMAIAKQgD/2zM2wkAAAAASUVORK5CYII=", "base64"));
    const put = sy("media", "put", "--data", ctx.fs.readFileSync(png).toString("base64"), "--name", "dot.png", "--note", id).find((e) => e.hash);
    sy("notes", "save", "--id", id, "--body", `![dot](media:${put.hash})\n\n[the board](#/board)`);
    sy("shares", "publish", "--note", id);
    const { context, page } = await visitor(`/n/${id}`, { viewport: { width: 390, height: 844 } });
    try {
      const img = page.locator("[data-field=words] img");
      await eventually("its image", async () => (await img.count()) === 1 && (await img.evaluate((e) => e.naturalWidth)) === 2, 15_000);
      assert((await img.getAttribute("src")).endsWith(`/n/${id}/media/${put.hash}`), "by the note's address");
      assert((await page.evaluate(() => document.documentElement.scrollWidth)) <= 390, "no sideways scroll");
      await page.locator("[data-field=words] a", { hasText: "the board" }).click();
      await eventually("the app's sign-in", async () => new URL(page.url()).pathname === "/login", 10_000);
    } finally { await context.close(); }
    const plain = await visitor(`/n/${id}`, { javaScriptEnabled: false });
    try { assert((await plain.page.locator("main h1").textContent()) === "Files for all", "the words with no script"); } finally { await plain.context.close(); }
  });

  // NOTES-24: the slot's component draws files its props name, not its words; a visitor gets the note's own alone.
  await test("sharing_a_visitors_slot_reads_the_files_its_props_name", async () => {
    const id = note("Pictures", "words with no file in them");
    const elsewhere = note("Not shared", "words");
    const dot = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR42mP8z8DwnwEJMAIAKQgD/2zM2wkAAAAASUVORK5CYII=", "base64");
    const put = (bytes, name, on) => sy("media", "put", "--data", bytes.toString("base64"), "--name", name, "--note", on).find((e) => e.hash).hash;
    const mine = put(dot, "dot.png", id);
    const theirs = put(Buffer.concat([dot, Buffer.from([0])]), "other.png", elsewhere);
    const version = author("props-files", `<script module>
  export const uses = ["media.get"];
</script>

<script>
  import { bus } from "plexus-ui/host";
  let { props } = $props();
  const b = bus();
  let out = $state({});
  for (const it of JSON.parse(props).items ?? []) {
    b.stream("media.get", { hash: it.hash }, (i) => { const c = i?.content; if (c?.type) out[it.name] = c.type === "media" ? "media " + c.data.length : c.type; });
  }
</script>

<pre data-field="out">{JSON.stringify(out)}</pre>
`);
    sy("notes", "fill", "--id", id, "--component", "props-files", "--version", version);
    sy("notes", "props", "--id", id, "--patch", JSON.stringify({ items: [{ name: "mine", hash: mine }, { name: "theirs", hash: theirs }] }));
    sy("shares", "publish", "--note", id);
    const data = await (await fetch(`${server.origin}/n/${id}/data`)).json();
    assert(data.files[mine] && !data.files[theirs], `its own file listed alone: ${Object.keys(data.files)}`);
    assert((await fetch(`${server.origin}/n/${id}/media/${mine}`)).status === 200, "its own file served");
    assert((await fetch(`${server.origin}/n/${id}/media/${theirs}`)).status === 404, "another note's file is not, though the props name it");
    const { context, page, frames } = await visitor(`/n/${id}`);
    try {
      const out = page.frameLocator("[data-field=fill] iframe").locator("[data-field=out]");
      const read = async () => JSON.parse((await out.textContent().catch(() => "{}")) || "{}");
      await eventually("both answered", async () => Object.keys(await read()).length === 2, 15_000).catch(async (e) => { throw new Error(e.message + " " + JSON.stringify(await read())); });
      const o = await read();
      assert(o.mine === "media " + dot.toString("base64").length && o.theirs === "not_found", JSON.stringify(o));
      assert(!frames.some((f) => /media\./.test(f)), "nothing of the frame's went to the socket");
      if (process.env.SHARING_SHOT) await page.screenshot({ path: process.env.SHARING_SHOT + ".props-files.png" });
    } finally { await context.close(); }
  });

  await test("sharing_a_visitor_gets_a_tickets_real_page", async () => {
    sy("tickets", "create", "--epic", "SHR", "--title", "Shared ticket", "--kind", "scope", "--body", "Ticket **words**.");
    const uid = sy("tickets", "get", "--id", "SHR-1").find((e) => e.type === "ticket").ticket.uid;
    sy("shares", "publish", "--ticket", "SHR-1");
    const { context, page } = await visitor(`/t/${uid}/SHR-1-shared-ticket`);
    try {
      const root = page.locator("[data-surface=shared-thing][data-kind=ticket]");
      await eventually("the ticket", async () => (await root.count()) === 1, 15_000);
      assert((await root.locator("[data-field=words] strong").first().textContent()) === "words" && (await root.locator(".id").textContent()) === "SHR-1", await root.textContent());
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

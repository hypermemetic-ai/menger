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
      const said = await root.locator("[data-field=words]").evaluate((w) => [...w.querySelectorAll("h1, h2, h3")].filter((h) => h.textContent.trim() === "Seen" && h.getBoundingClientRect().height > 0).length);
      assert(said === 1, `the title said once: ${said}`);
      // The frame's own boot script is never drawn as text (the fill layout makes every body child a box).
      const scripts = await slot.locator("body > script").evaluateAll((all) => all.map((s) => ({ display: getComputedStyle(s).display, h: s.getBoundingClientRect().height })));
      assert(scripts.length > 0 && scripts.every((s) => s.display === "none" && s.h === 0), `no script shown in the frame: ${JSON.stringify(scripts)}`);
      const shown = await slot.locator("body").evaluate((b) => b.innerText);
      assert(!/plexus|postMessage|function|=>/.test(shown), `no code as text in the frame: ${shown.slice(0, 200)}`);
      for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: width === 390 ? 844 : 900 });
        // On a phone a filled note opens on its slot, as the notes page does (APP-125).
        // (Once the page has heard the width: the notes page moves to one column on `matchMedia`'s change.)
        let column = null, frame = null;
        const fills = () => column && frame && ["x", "y", "width", "height"].every(k => Math.abs(column[k] - frame[k]) <= 0.5);
        await eventually(`the shared frame fills its column at ${width}`, async () => {
          column = await root.locator(".slot-col").boundingBox();
          frame = await root.locator("[data-field=fill] iframe").boundingBox();
          return fills();
        }, 5_000).catch(() => {});
        assert(fills(), `the shared frame fills its column at ${width}: ${JSON.stringify({ column, frame })}`);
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

  // The owner, 2026-12-09 (thread bdk5yypv): "the share page … should be EXACTLY the same [as the notes page]. Only
  // difference is the side bar only has the open tab that we are in … and the ability to log in". The two pages of
  // one note, measured against each other at a desk's width and a phone's.
  await test("sharing_a_visitors_page_is_the_notes_page", async () => {
    const id = note("Twin", "# Twin\n\nThe same **words** on both pages.\n\n## A part\n\nMore words, enough of them to wrap a line of the page or two at a phone's width.");
    const version = author("twin-check", `<script module>
  export const uses = [];
</script>

<h1 style="margin:0;padding:24px">the slot</h1>
`);
    sy("notes", "fill", "--id", id, "--component", "twin-check", "--version", version);
    sy("shares", "publish", "--note", id);
    const watch = (page) => {
      const bad = [];
      // (Firefox says of the page's own embedded faces, on every page of the app, "downloadable font: … Table discarded": not this page's.)
      page.on("console", (m) => { if (m.type() === "error" && !/downloadable font:/.test(m.text())) bad.push("console: " + m.text().slice(0, 200)); });
      page.on("pageerror", (e) => bad.push("pageerror: " + String(e).slice(0, 200)));
      page.on("requestfailed", (r) => bad.push("failed: " + r.url()));
      page.on("response", (r) => { if (r.status() >= 400) bad.push(r.status() + ": " + r.url()); });
      return bad;
    };
    const measure = (page) => page.evaluate(() => {
      const box = (sel) => { const el = [...document.querySelectorAll(sel)].find((e) => e.getBoundingClientRect().height > 0); if (!el) return null; const r = el.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }; };
      const here = document.querySelector("[data-surface=editor-body] [data-field=present]");
      const font = (sel) => { const el = document.querySelector(sel); if (!el) return null; const c = getComputedStyle(el); return [c.fontFamily, c.fontSize, c.fontWeight, c.lineHeight].join(" "); };
      return {
        // "who is here": the signed-in page names its reader above the words, a visitor is nobody's to name.
        present: here ? Math.round(here.getBoundingClientRect().height + parseFloat(getComputedStyle(here).marginBottom)) : 0,
        sidebar: box(".app-top"), page: box("[data-surface=editor-screen] .page"), note: box("[data-col=note]"), slot: box("[data-col=slot]"),
        divider: box("[data-field=divider]"), fill: box("[data-field=fill]"), toSlot: box("[data-action=to-slot]"), tabs: box("[data-surface=editor-screen] .tabs"),
        title: box("[data-surface=editor-body] .blk-in h1"), words: box("[data-surface=editor-body] .blk-in p"),
        titleFont: font("[data-surface=editor-body] .blk-in h1"), wordsFont: font("[data-surface=editor-body] .blk-in p"),
        showing: document.querySelector("[data-surface=editor-screen] .page")?.dataset.tab ?? null,
        links: [...document.querySelectorAll(".app-top .side-main .side-link")].filter((a) => a.getBoundingClientRect().width > 0).map((a) => a.getAttribute("href") + (a.getAttribute("aria-current") === "page" ? " (here)" : "")),
      };
    });
    const shots = process.env.SHARING_SHOT;
    for (const [width, height] of [[1440, 900], [390, 844]]) {
      const owner = await openPage(`#/note/${id}`);
      const ownerBad = watch(owner.page);
      await owner.page.setViewportSize({ width, height });
      const guest = await visitor(`/n/${id}`, { viewport: { width, height } });
      const guestBad = watch(guest.page);
      try {
        for (const p of [owner.page, guest.page]) {
          await eventually(`the note's words at ${width}`, async () => (await p.locator("[data-surface=editor-body] .blk-in h1").count()) > 0 || (await p.locator("[data-action=to-slot]").count()) > 0, 20_000);
          await eventually(`the slot drawn at ${width}`, async () => (await p.locator("[data-field=fill][data-frame=drawn]").count()) === 1, 20_000);
        }
        await owner.page.waitForTimeout(600);
        await guest.page.waitForTimeout(600);
        const a = await measure(owner.page), b = await measure(guest.page);
        const near = (p, q, k) => (p == null && q == null) || (p && q && Math.abs(p[k] - q[k]) <= 1);
        const same = (name, keys = ["x", "y", "w", "h"]) => assert(keys.every((k) => near(a[name], b[name], k)), `${name} at ${width}: the notes page ${JSON.stringify(a[name])}, the shared ${JSON.stringify(b[name])}`);
        for (const n of ["sidebar", "page", "note", "slot", "divider", "fill", "toSlot", "tabs"]) same(n);
        assert(a.showing === b.showing, `the side shown first at ${width}: ${a.showing} and ${b.showing}`);
        if (width === 1440) {
          // The words: where they are, at the visitor's lower by nothing but the reader's own name above them.
          for (const n of ["title", "words"]) {
            assert(near(a[n], b[n], "x") && near(a[n], b[n], "w") && near(a[n], b[n], "h"), `${n} at ${width}: ${JSON.stringify(a[n])} and ${JSON.stringify(b[n])}`);
            assert(Math.abs(a[n].y - a.present - b[n].y) <= 1, `${n}'s top at ${width}: ${a[n].y} (less ${a.present}) and ${b[n].y}`);
          }
          assert(a.titleFont === b.titleFont && a.wordsFont === b.wordsFont, `the same type: ${a.titleFont} / ${a.wordsFont} and ${b.titleFont} / ${b.wordsFont}`);
        }
        // The sidebar holds the one place the visitor is, and a way to sign in.
        assert(JSON.stringify(b.links) === JSON.stringify(["#/ (here)", `/login?next=${encodeURIComponent("/n/" + id)}`]), `the visitor's sidebar at ${width}: ${JSON.stringify(b.links)}`);
        assert(a.links.length > 2, `the app's sidebar: ${JSON.stringify(a.links)}`);
        // Nothing of the writer's: no list of notes, no share, no line of state, no search.
        assert((await guest.page.locator("[data-field=notes], [data-surface=share-control], [data-field=write-state], .top-search, [data-pages]").count()) === 0, "nothing a visitor cannot use");
        if (shots) {
          await owner.page.screenshot({ path: `${shots}.twin-${width}.notes.png` });
          await guest.page.screenshot({ path: `${shots}.twin-${width}.shared.png` });
        }
        // Known, the server's (src/public.rs, the page's head as index.html has it): two of its preloads,
        // `/app/<version>/engine.wasm` and `components.json`, are refused a visitor (404) and the page boots without
        // them. Named here, so that any other failure is still one.
        const known = (l) => /^404: .*\/app\/[0-9a-f]{64}\/(engine\.wasm|components\.json)$/.test(l) || l === "console: Failed to load resource: the server responded with a status of 404 (Not Found)";
        const preloads = guestBad.filter((l) => l.startsWith("404: ") && known(l)).length;
        assert(guestBad.filter((l) => !known(l)).length === 0 && guestBad.filter((l) => l.startsWith("console: Failed to load")).length <= preloads, `the visitor's page at ${width}: ${guestBad.join(" | ")}`);
        assert(!guest.frames.some((f) => /notes\.|tickets\.|members\.|media\./.test(f)), "nothing asked on the socket");
      } finally { await owner.context.close(); await guest.context.close(); }
    }
    // Sign in: the sign-in page, coming back to this address.
    const guest = await visitor(`/n/${id}`);
    try {
      const signin = guest.page.locator(".app-top [data-action=sign-in]");
      await eventually("the sign-in", async () => (await signin.count()) === 1, 15_000);
      await signin.click();
      await eventually("the app's sign-in", async () => new URL(guest.page.url()).pathname === "/login", 10_000);
    } finally { await guest.context.close(); }
  });

  // APP-149, the owner, 2026-12-09, of the visitor's page: "the menger sidebar doesn't actually close". Its fold is
  // the app's: the same widths open and folded, kept in this browser as the app keeps it, a key press as a click.
  // A shot in the dark theme (SHARING_SHOT), the light one put back after.
  const darkShot = async (page, file) => {
    await page.evaluate(() => { document.documentElement.dataset.theme = "dark"; });
    await page.waitForTimeout(300);
    await page.screenshot({ path: file });
    await page.evaluate(() => { delete document.documentElement.dataset.theme; });
  };
  await test("sharing_a_visitors_sidebar_folds_as_the_apps", async () => {
    const id = note("Folding", "# Folding\n\nWords under a sidebar that folds.");
    sy("shares", "publish", "--note", id);
    const owner = await openPage(`#/note/${id}`);
    const guest = await visitor(`/n/${id}`, { viewport: { width: 1440, height: 900 } });
    await owner.page.setViewportSize({ width: 1440, height: 900 });
    const widths = (page) => page.evaluate(() => {
      const w = (sel) => { const el = document.querySelector(sel); return el ? Math.round(el.getBoundingClientRect().width) : null; };
      const x = (sel) => { const el = document.querySelector(sel); return el ? Math.round(el.getBoundingClientRect().x) : null; };
      return { side: w(".app-top"), page: x("[data-surface=editor-screen] .page"), open: document.querySelector(".side-fold")?.getAttribute("aria-expanded") };
    });
    // Measured once it has stopped moving (the width slides).
    const settled = async (page, what, want) => {
      let last = null, now = null;
      await eventually(what, async () => { last = now; now = await widths(page); return want(now) && JSON.stringify(last) === JSON.stringify(now); }, 8_000)
        .catch(() => { throw new Error(`${what}: ${JSON.stringify(now)}`); });
      return now;
    };
    try {
      for (const p of [owner.page, guest.page]) await eventually("the sidebar", async () => (await p.locator(".app-top .side-fold").count()) === 1 && (await p.locator("[data-col=note]").count()) === 1, 20_000);
      const openA = await settled(owner.page, "the app open", (m) => m.side > 100), openB = await settled(guest.page, "the visitor's open", (m) => m.side > 100);
      assert(openA.side === openB.side && openA.page === openB.page && openB.open === "true", `open: the app ${JSON.stringify(openA)}, the visitor's ${JSON.stringify(openB)}`);
      if (process.env.SHARING_SHOT) await darkShot(guest.page, `${process.env.SHARING_SHOT}.fold-open.png`);
      await owner.page.locator(".app-top .side-fold").click();
      await guest.page.locator(".app-top .side-fold").click();
      const thinA = await settled(owner.page, "the app folded", (m) => m.side < 100), thinB = await settled(guest.page, "the visitor's folded", (m) => m.side < 100);
      assert(thinA.side === thinB.side && thinA.page === thinB.page && thinB.open === "false", `folded: the app ${JSON.stringify(thinA)}, the visitor's ${JSON.stringify(thinB)}`);
      assert(thinB.page < openB.page, `the page takes the width given back: ${openB.page} → ${thinB.page}`);
      if (process.env.SHARING_SHOT) await darkShot(guest.page, `${process.env.SHARING_SHOT}.fold-thin.png`);
      // Kept in this browser, as the app keeps it: a reload opens folded.
      await guest.page.reload();
      await eventually("the visitor's page again", async () => (await guest.page.locator("[data-col=note]").count()) === 1, 20_000);
      await settled(guest.page, "still folded after a reload", (m) => m.side === thinA.side && m.open === "false");
      // The keyboard: the button is a button.
      await guest.page.locator(".app-top .side-fold").focus();
      await guest.page.keyboard.press("Enter");
      const again = await settled(guest.page, "open again by a key", (m) => m.side > 100);
      assert(again.side === openA.side && again.page === openA.page && again.open === "true", `open again: ${JSON.stringify(again)}, the app's ${JSON.stringify(openA)}`);
      // A phone has no fold on either page: the sidebar is the bar at the foot.
      for (const p of [owner.page, guest.page]) await p.setViewportSize({ width: 390, height: 844 });
      for (const p of [owner.page, guest.page]) await eventually("no fold at 390", async () => (await p.locator(".app-top .side-fold").isVisible()) === false, 5_000);
    } finally { await owner.context.close(); await guest.context.close(); }
  });

  // APP-149, the same page: a note whose slot a visitor cannot be shown (none filled, or a canvas of live pages, which
  // the public address does not carry) said "slot empty · Nothing is built here yet …" and offered "copy for an
  // agent": the author's words. A visitor gets no slot column, and the note the width a text-only note has.
  await test("sharing_a_visitor_is_shown_no_empty_slot", async () => {
    const plain = note("No slot", "# No slot\n\nWords alone.");
    const canvas = note("Live pages", "# Live pages\n\nPages on a desk beside these words.");
    sy("notes", "props", "--id", canvas, "--patch", JSON.stringify({ "menger.canvas": { frames: [] } }));
    const text = note("Text only", "# Text only\n\nWords alone.");
    sy("notes", "props", "--id", text, "--patch", JSON.stringify({ "menger.noteLayout": "text" }));
    for (const id of [plain, canvas]) sy("shares", "publish", "--note", id);
    const author = ["Nothing is built here yet", "An agent that listens", "copy for an agent", `note ${plain}`, `note ${canvas}`];
    for (const [width, height] of [[1440, 900], [390, 844]]) {
      // The notes page's own width for a note with its slot closed.
      const owner = await openPage(`#/note/${text}`);
      await owner.page.setViewportSize({ width, height });
      const box = (page, sel) => page.evaluate((s) => { const el = [...document.querySelectorAll(s)].find((e) => e.getBoundingClientRect().height > 0); if (!el) return null; const r = el.getBoundingClientRect(); return { x: Math.round(r.x), w: Math.round(r.width) }; }, sel);
      let want = null;
      try {
        await eventually(`the text-only note at ${width}`, async () => (await owner.page.locator("[data-surface=editor-body] .blk-in h1").count()) > 0 && (await owner.page.locator("[data-field=slot][data-text-only]").count()) === 1, 20_000);
        await owner.page.waitForTimeout(600);
        want = await box(owner.page, "[data-col=note]");
      } finally { await owner.context.close(); }
      for (const id of [plain, canvas]) {
        const guest = await visitor(`/n/${id}`, { viewport: { width, height } });
        const bad = [];
        guest.page.on("console", (m) => { if (m.type() === "error" && !/downloadable font:|Failed to load resource: the server responded with a status of 404/.test(m.text())) bad.push("console: " + m.text().slice(0, 200)); });
        guest.page.on("pageerror", (e) => bad.push("pageerror: " + String(e).slice(0, 200)));
        try {
          await eventually(`the visitor's words at ${width}`, async () => (await guest.page.locator("[data-surface=editor-body] .blk-in h1").count()) > 0, 20_000);
          await guest.page.waitForTimeout(800);
          const words = await guest.page.locator("body").innerText();
          for (const w of author) assert(!words.includes(w), `${id} at ${width}: the visitor is shown "${w}"`);
          assert((await guest.page.locator("[data-col=slot], [data-slot=note-slot], [data-field=divider], [data-surface=editor-screen] .tabs, [data-action=copy], [data-field=note-id]").count()) === 0, `${id} at ${width}: no slot column`);
          const got = await box(guest.page, "[data-col=note]");
          assert(want && got && Math.abs(want.x - got.x) <= 1 && Math.abs(want.w - got.w) <= 1, `${id} at ${width}: the note ${JSON.stringify(got)}, a text-only note's ${JSON.stringify(want)}`);
          assert(bad.length === 0, `${id} at ${width}: ${bad.join(" | ")}`);
          if (process.env.SHARING_SHOT && id === canvas) await darkShot(guest.page, `${process.env.SHARING_SHOT}.no-slot-${width}.png`);
        } finally { await guest.context.close(); }
      }
    }
  });

  await test("sharing_a_visitors_links_files_and_phone", async () => {
    const id = note("Files for all", "words");
    const png = ctx.path.join(server.work, "dot.png");
    // A whole PNG: the one before carried a broken zlib stream, which Firefox draws or not as its decode happens to run.
    ctx.fs.writeFileSync(png, Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAADklEQVR4nGNgYGD4DwIADvoE/EWwHYsAAAAASUVORK5CYII=", "base64"));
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

  // NOTES-28: a visitor of a shared note with pages sees the row of pages, moves between them, and is shown no
  // control that changes them; a break is drawn nowhere (the page, and its server-drawn preview).
  await test("sharing_a_visitor_moves_between_a_notes_pages", async () => {
    const U = (n) => `${String(n).repeat(8)}-${String(n).repeat(4)}-4${String(n).repeat(3)}-8${String(n).repeat(3)}-${String(n).repeat(12)}`;
    const body = `First observation\n<!-- menger-page ${U(2)} Second visit -->\nSecond observation`;
    const f = ctx.path.join(ctx.path.dirname(ctx.session), "sharing-pages.md");
    ctx.fs.writeFileSync(f, body);
    const id = sy("notes", "create", "--title", "Paged", "--body", `@${f}`).find((e) => e.type === "created").note.id;
    sy("shares", "publish", "--note", id);
    const html = await (await fetch(`${server.origin}/n/${id}`)).text();
    const seenText = html.replace(/<!--[\s\S]*?-->/g, "").replace(/<script[\s\S]*?<\/script>/g, "");
    assert(!seenText.includes("menger-page"), `the server's page draws no break: ${seenText.slice(0, 400)}`);
    const shots = process.env.NOTES28_SHOTS;
    for (const [width, height] of [[1440, 900], [390, 844]]) {
      const { context, page } = await visitor(`/n/${id}`, { viewport: { width, height } });
      try {
        const ed = page.locator("[data-surface=editor-body]");
        const nav = ed.getByRole("navigation", { name: "Note pages" });
        await nav.getByRole("button", { name: "Second visit" }).waitFor({ timeout: 20_000 });
        const names = await nav.getByRole("button").allInnerTexts();
        assert(JSON.stringify(names) === JSON.stringify(["Page 1", "Second visit"]), `${width}: the row: ${names}`);
        assert((await nav.locator("[aria-current=page]").innerText()) === "Page 1", `${width}: the first page drawn`);
        const text = () => ed.locator(".cm-content").innerText();
        assert((await text()).includes("First observation") && !(await text()).includes("Second observation"), `${width}: one page drawn`);
        assert(!(await page.locator("body").innerText()).includes("menger-page"), `${width}: no break drawn`);
        if (shots) { ctx.fs.mkdirSync(shots, { recursive: true }); await page.screenshot({ path: ctx.path.join(shots, `shared-${width}.png`) }); }
        await nav.getByRole("button", { name: "Second visit" }).click();
        await eventually(`${width}: the second page drawn`, async () => (await text()).includes("Second observation") && !(await text()).includes("First observation"), 5_000);
        assert((await nav.locator("[aria-current=page]").innerText()) === "Second visit", `${width}: marked current`);
        for (const name of ["Add page", "Rename page", "Remove page", "Move page earlier", "Move page later"]) assert((await page.getByRole("button", { name, exact: true }).count()) === 0, `${width}: no "${name}" for a visitor`);
      } finally { await context.close(); }
    }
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

// The Studio's comment box on a phone. The owner, 2026-12-09: "the mobile studio comment box I mean; even that
// one should be the actual mobile thread ui too." A comment in the Studio (`#/studio`) is begun from the page's
// menu (a right click, or a long press on a phone, which the browser sends as a `contextmenu`); on a phone,
// Add comment… opens comment-thread, the window the canvas's chat is, with the shared composer at its foot,
// and its first Send creates the page's thread, which the same window then holds. At 1440 the composer stays
// in the menu, as it was. The Studio's screens are wider than a phone: page-studio holds them to the window, so
// the page never scrolls sideways and the bottom navigation stays at the bottom edge.
//
// Run by `node tests/pages_browser.mjs --group studio-comment [--browser firefox]`; with STUDIO_TAR naming a built
// plexus-studio bundle (`dist/studio.tar`) the Studio itself is installed and commented on, else `#/studio` as a
// server without one draws it. SHOTS_DIR keeps a picture of each step.
import { execFileSync } from "node:child_process";
import { browserSession } from "../../scripts/throwaway-login.mjs";

export default async (ctx) => {
  const { test, assert, eventually, browser, server, sy, session, fs, path } = ctx;
  const engine = browser.browserType().name();
  const studio = !!process.env.STUDIO_TAR;
  let installed = false;
  function install() {
    if (installed || !studio) return;
    const work = path.dirname(session), tar = process.env.STUDIO_TAR;
    const manifest = path.join(work, "studio-comment-manifest.json"), bundle = path.join(work, "studio-comment.b64");
    fs.writeFileSync(manifest, execFileSync("tar", ["-xOf", tar, "manifest.json"]));
    fs.writeFileSync(bundle, fs.readFileSync(tar).toString("base64"));
    const signature = execFileSync("scripts/plexus-ui", ["sign", path.join(work, "signer.key"), tar], { encoding: "utf8" }).trim();
    const [push] = sy("ui", "push", "--bundle", "@" + bundle, "--manifest", "@" + manifest, "--signature", signature, "--live", "false");
    assert(push.type === "pushed", JSON.stringify(push));
    installed = true;
  }
  const shot = async (page, name) => { if (process.env.SHOTS_DIR) await page.screenshot({ path: path.join(process.env.SHOTS_DIR, `studio-comment-${engine}-${name}.png`) }); };

  async function open(width, height) {
    install();
    const touch = width < 800;
    const context = await browser.newContext({ viewport: { width, height }, hasTouch: touch, isMobile: touch && engine === "chromium" });
    await context.addCookies((await browserSession(server.origin, "owner")).cookies);
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(`${server.origin}/app/#/studio`);
    await page.locator("[data-surface=app-top]").waitFor({ state: "attached", timeout: 30_000 });
    if (studio) await page.locator("studio-canvas [data-canvas]").waitFor({ state: "attached", timeout: 30_000 });
    else await page.locator(".studio-page > p:not([role=status])").waitFor({ timeout: 30_000 });
    await page.waitForTimeout(800);
    return { context, page, errors, touch };
  }
  /** How far the page is wider than its window: more than nothing, and it scrolls sideways. */
  const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  /** The page's menu at a point of the Studio: a right click, or what a phone's browser sends after a long press. */
  async function menuAt(page, touch) {
    const { x, y } = await page.evaluate(() => ({ x: Math.round(innerWidth / 4), y: Math.round(innerHeight / 3) }));
    if (touch) await page.evaluate(([x, y]) => document.elementFromPoint(x, y).dispatchEvent(new MouseEvent("contextmenu",
      { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, button: 2 })), [x, y]);
    else await page.mouse.click(x, y, { button: "right" });
    const item = page.locator("[data-ticket-menu] [data-menu-item=comment]");
    await item.waitFor();
    return item;
  }
  /** Whether `selector`'s centre is that element itself, in the window: on screen and under nothing. */
  const reachable = (page, selector) => page.locator(selector).evaluate((el) => {
    const r = el.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
    const hit = document.elementFromPoint(x, y);
    return { box: [r.left, r.top, r.right, r.bottom].map(Math.round), on: r.left >= 0 && r.top >= 0 && r.right <= innerWidth + .5 && r.bottom <= innerHeight + .5, top: el === hit || el.contains(hit) };
  });

  for (const [width, height] of [[390, 844], [440, 956]]) await test(`studio_comment_box_is_the_phone_thread_window_${width}`, async () => {
    const { context, page, errors, touch } = await open(width, height);
    const text = `A comment on the Studio from a ${width} px phone`;
    try {
      assert(await sideways(page) <= 0, `the Studio does not scroll sideways at ${width}: ${await sideways(page)} px over`);
      const bar = await page.locator("[data-surface=app-top]").boundingBox();
      assert(bar.width > 200 && bar.y + bar.height <= height + .5 && bar.y > height / 2, `the bottom navigation is at the bottom edge: ${JSON.stringify(bar)}`);
      await shot(page, `${width}-studio`);
      const item = await menuAt(page, touch);
      await shot(page, `${width}-menu`);
      await item.tap();
      await page.locator("[data-ticket-menu]").waitFor({ state: "detached" });
      // The window the canvas's chat is: comment-thread, the whole window, its composer the shared one.
      const chat = page.locator("[data-comment-chat]");
      await chat.waitFor();
      await chat.evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
      assert(await page.locator("comment-thread [data-comment-chat][data-phone]").count() === 1, "it is comment-thread in its phone case");
      const frame = await chat.boundingBox();
      assert(Math.abs(frame.x) < 1 && Math.abs(frame.y) < 1 && Math.abs(frame.width - width) < 1 && Math.abs(frame.height - height) < 1, `it is the whole window: ${JSON.stringify(frame)}`);
      assert(await chat.locator("[data-comment-new]").count() === 1, "it says it is a new comment");
      const composer = chat.locator("footer [data-comment-composer]");
      const field = composer.getByRole("textbox", { name: "Comment" }), post = composer.getByRole("button", { name: "Post comment" });
      assert(await composer.count() === 1 && await field.count() === 1, "its field is the shared composer");
      await field.tap();
      assert(await field.evaluate((el) => document.activeElement === el), "a tap focuses the field");
      await field.pressSequentially(text);
      await shot(page, `${width}-written`);
      for (const sel of ["[data-comment-chat] footer textarea", "[data-comment-chat] footer [data-comment-post]", "[data-comment-chat] footer .file"]) {
        const r = await reachable(page, sel);
        assert(r.on && r.top, `${sel} is on screen and under nothing (not the bottom navigation): ${JSON.stringify(r)}`);
      }
      const size = await post.boundingBox();
      assert(size.width >= 43.9 && size.height >= 43.9, `Send is a thumb's size: ${JSON.stringify(size)}`);
      assert(await sideways(page) <= 0, "nothing scrolls sideways with the comment open");
      await post.tap();
      // A tapped Send keeps what was written: it is the thread's first message, on the Studio's route.
      await eventually("the comment is a thread on the Studio", async () =>
        sy("threads", "list", "--route", "#/studio").some((e) => e.thread?.text === text), 10_000);
      const thread = sy("threads", "list", "--route", "#/studio").find((e) => e.thread?.text === text).thread;
      await eventually("the same window holds the thread, its words drawn", async () =>
        await chat.locator("[data-comment-new]").count() === 0 && (await chat.locator("[data-chat-words]").innerText().catch(() => "")).includes(text), 10_000);
      assert(await page.locator("[data-comment-chat]").count() === 1, "one window, now the thread's");
      const reply = chat.locator("footer [data-comment-composer] textarea");
      assert(await reply.inputValue() === "", "the field is empty for an answer");
      await shot(page, `${width}-sent`);
      // An answer goes the same way, by a tapped Send.
      await reply.tap();
      await reply.pressSequentially("And an answer");
      await chat.getByRole("button", { name: "Send response" }).tap();
      await eventually("the answer is kept", async () => sy("threads", "get", "--id", thread.id).some((e) => e.type === "message" && e.message.text === "And an answer"), 10_000);
      await eventually("the answer is drawn", async () => (await chat.locator("[data-reply-text]").count()) === 1);
      await chat.getByRole("button", { name: "Close comment" }).tap();
      await chat.waitFor({ state: "detached" });
      assert(await sideways(page) <= 0, "nothing scrolls sideways after");
      assert(!errors.length, `no page errors: ${errors.join(" | ")}`);
      sy("threads", "resolve", "--id", thread.id);
    } finally { await context.close(); }
  });

  await test("studio_comment_box_stays_in_the_menu_at_1440", async () => {
    const { context, page, errors } = await open(1440, 900);
    const text = "A comment on the Studio from a desktop";
    try {
      assert(await sideways(page) <= 0, "the Studio does not scroll sideways at 1440");
      const item = await menuAt(page, false);
      await item.click();
      const field = page.locator("[data-ticket-menu] [data-comment-composer] textarea");
      await field.waitFor();
      assert(await page.locator("[data-comment-chat]").count() === 0, "no thread window on a desktop: the composer is the menu's");
      await field.fill(text);
      await shot(page, "1440-written");
      await field.press("Enter");
      await page.locator("[data-ticket-menu]").waitFor({ state: "detached" });
      await eventually("the comment is a thread on the Studio", async () => sy("threads", "list", "--route", "#/studio").some((e) => e.thread?.text === text), 10_000);
      assert(!errors.length, `no page errors: ${errors.join(" | ")}`);
      sy("threads", "resolve", "--id", sy("threads", "list", "--route", "#/studio").find((e) => e.thread?.text === text).thread.id);
    } finally { await context.close(); }
  });
};

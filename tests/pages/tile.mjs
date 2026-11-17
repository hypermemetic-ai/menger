// UI-20: menger's loading tile (menger-tile, option A "the descent", its
// hand-off "lens opens" at calm pace), in the `tile` section of the ticket's
// page, the board and the notes page (ui/slots.json). Each page is reached as
// a click in the nav reaches it — the hash moved on a page already up — and a
// cold load is made by holding the page's main read back in the page itself
// (the socket's send of that method delayed, as nav-open's case does). The
// tile waits 200 ms, so a warm load never sees it; a cold one sees it after
// 200 ms, and once the page is ready the page is whole within the hand-off's
// time (1.9 s calm) and the tile's canvas is gone. Reduced motion is a still
// frame and a 0.2 s cross-fade; with no WebGL it draws the flat tile; at 390
// px it fits. Run alone by `node tests/pages_browser.mjs --group tile`;
// TILE_SHOTS=DIR (default /tmp/kayo/tile-shots) takes its screenshots.
//
// Marks: menger-tile's `[data-tile][data-state=idle|shown|leaving|done]`
// (`[data-mode=webgl|flat]`), `.mt-cover`, `.mt-host` (the lens),
// `[data-tile-flat]`, `[data-tile-still]` (reduced motion's frame).
import { INIT } from "../../scripts/ui-throwaway.mjs";
import { browserSession } from "../../scripts/throwaway-login.mjs";

/** In the page before the engine: every tile's state as it moves, stamped on the page's clock; whether a
 *  cover was ever drawn; WebGL asked for; and `__hold`, a method whose sends wait `ms` before they leave. */
const WATCH = () => {
  const T = (window.__tile = { log: [], covers: 0, webgl: 0 });
  window.__hold = null;
  const send = WebSocket.prototype.send;
  WebSocket.prototype.send = function (d) {
    const h = window.__hold;
    if (h && typeof d === "string" && d.includes(`"${h.method}"`)) { setTimeout(() => send.call(this, d), h.ms); return; }
    return send.call(this, d);
  };
  const get = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (kind, ...a) {
    if (/webgl/.test(kind) && this.closest?.("[data-tile]")) T.webgl++;
    return get.call(this, kind, ...a);
  };
  const seen = new WeakMap();
  const look = () => {
    const now = performance.now();
    for (const el of document.querySelectorAll("[data-tile]")) {
      const s = el.getAttribute("data-state");
      if (seen.get(el) !== s) { seen.set(el, s); T.log.push([now, s]); }
    }
    if (document.querySelector("[data-tile] .mt-cover")) T.covers++;
  };
  new MutationObserver(look).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
};

/** No WebGL in this page. */
const NO_WEBGL = () => {
  const get = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (kind, ...a) { return /webgl/.test(kind) ? null : get.call(this, kind, ...a); };
};

export default async (ctx) => {
  const { test, assert, eventually, sleep, sy, summaries, server, browser, fs, path } = ctx;
  const SHOTS = process.env.TILE_SHOTS || "/tmp/kayo/tile-shots";
  fs.mkdirSync(SHOTS, { recursive: true });
  const ids = summaries("--limit", "12").map((s) => s.id);
  assert(ids.length >= 8, `tickets to open: ${ids.length}`);
  const noteId = sy("notes", "create", "--title", "The tile's note", "--body", "A note behind the tile.").find((e) => e.type === "created").note.id;

  /** A page signed in, watched, at `route` once its top is drawn. */
  async function open(route, { width = 1440, height = 900, scheme = "light", reduced = false, webgl = true } = {}) {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, reducedMotion: reduced ? "reduce" : "no-preference" });
    await context.addCookies((await browserSession(server.origin, "owner")).cookies); // KEEL-48: the owner's browser
    await context.addInitScript(INIT);
    await context.addInitScript(WATCH);
    if (!webgl) await context.addInitScript(NO_WEBGL);
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(`${server.origin}/app/${route}`);
    await page.locator("[data-surface=app-top]").first().waitFor({ timeout: 20_000 });
    return { page, context, errors };
  }
  const tiles = (page) => page.locator("[data-tile]");
  /** Move to `route` as a nav click does, `hold` (a method) held back `ms`: the time it moved, on the page's clock. */
  const go = (page, route, hold = null, ms = 0) =>
    page.evaluate(([r, m, t]) => { window.__tile.log = []; window.__tile.covers = 0; window.__tile.webgl = 0; window.__hold = m ? { method: m, ms: t } : null; const at = performance.now(); location.hash = r; return at; }, [route, hold, ms]);
  const log = (page) => page.evaluate(() => window.__tile);
  /** When the page's tile first reached `state`, ms after `t0`. */
  const when = async (page, t0, state, ms = 15_000) => {
    let at = null;
    await eventually(`the tile ${state}`, async () => { const l = await log(page); at = l.log.find(([, s]) => s === state)?.[0] ?? null; return at != null; }, ms);
    return at - t0;
  };
  /** The board's rows drawn, then a pause, so what the next route moves is the only thing loading. */
  const settledOn = async (page, what) => { await eventually(what, async () => (await page.locator("[data-tile][data-state=done]").count()) >= 1, 20_000); await sleep(400); };

  /** A cold load of ticket `id` from the board: the tile shown after 200 ms, and on ready the page whole and the
   *  canvas gone within the hand-off's time. Answers what it measured. */
  async function cold(page, id, { mode = "webgl", shot = null, handoffShot = null } = {}) {
    const t0 = await go(page, `#/ticket/${id}`, "tickets.get", 1600);
    await sleep(110);
    const early = await log(page);
    assert(early.covers === 0 && early.webgl === 0, `nothing drawn and no WebGL asked before 200 ms: ${JSON.stringify(early)}`);
    const shown = await when(page, t0, "shown");
    assert(shown >= 195 && shown < 600, `shown after 200 ms: at ${shown.toFixed(0)} ms`);
    await eventually("the lens drawn", async () => (await page.locator("[data-tile] .mt-host").count()) === 1 && (await tiles(page).first().getAttribute("data-mode")) != null, 3_000);
    const drawnMode = await page.locator("[data-tile][data-mode]").getAttribute("data-mode");
    assert(drawnMode === mode, `drawn as ${mode}: ${drawnMode}`);
    // The page under it is mounted and loading as it would be: the ticket's article is there.
    assert((await page.locator("[data-surface=ticket-page]").count()) === 1, "the ticket's page is mounted under the tile");
    if (shot) { await sleep(700); await page.screenshot({ path: path.join(SHOTS, shot) }); }
    const leaving = await when(page, t0, "leaving", 10_000);
    if (handoffShot) { await sleep(1300); await page.screenshot({ path: path.join(SHOTS, handoffShot) }); }
    const done = await when(page, t0, "done", 6_000);
    const handoff = done - leaving;
    const after = await page.evaluate(() => ({ canvases: document.querySelectorAll("[data-tile] canvas").length, covers: document.querySelectorAll("[data-tile] .mt-cover").length }));
    assert(after.canvases === 0 && after.covers === 0, `the tile's canvas and cover gone: ${JSON.stringify(after)}`);
    // The page is whole: its title drawn, and what is under the lens's middle is the page's, not the tile's.
    await eventually("the ticket's title", async () => (await page.locator("[data-surface=ticket-page] h1, [data-surface=ticket-page] [data-field=title]").first().textContent({ timeout: 500 }).catch(() => ""))?.trim().length > 0, 3_000);
    const hit = await page.evaluate(() => { const e = document.elementFromPoint(innerWidth / 2, innerHeight / 2); return e?.closest("[data-tile]") ? "tile" : "page"; });
    assert(hit === "page", "the middle of the window is the page's");
    return { shown, leaving, done, handoff };
  }

  await test("a_warm_load_never_shows_the_tile", async () => {
    const { page, context, errors } = await open("#/board");
    try {
      await settledOn(page, "the board's tile done");
      // Each page once (its modules then in hand), back to the board, then the warm loads as clicks in the nav.
      await go(page, `#/ticket/${ids[0]}`);
      await eventually("the ticket's tile done", async () => (await page.locator("[data-surface=ticket-page]").count()) === 1 && (await page.locator("[data-tile][data-state=done]").count()) === 1, 15_000);
      for (const [route, what] of [[`#/ticket/${ids[1]}`, "a ticket"], [`#/ticket/${ids[2]}`, "another ticket"], ["#/board", "the board"]]) {
        await sleep(300);
        const t0 = await go(page, route);
        const done = await when(page, t0, "done", 10_000);
        await sleep(250);
        const l = await log(page);
        assert(done < 200, `${what}: ready within 200 ms (${done.toFixed(0)} ms)`);
        assert(!l.log.some(([, s]) => s === "shown") && l.covers === 0 && l.webgl === 0, `${what}: the tile never shown, no WebGL asked: ${JSON.stringify(l)}`);
      }
      assert(errors.length === 0, `no page errors: ${errors.join(" | ")}`);
    } finally { await context.close(); }
  });

  await test("a_cold_load_shows_the_tile_after_200_ms_and_opens_the_page_from_the_lens", async () => {
    const { page, context, errors } = await open("#/board");
    try {
      await settledOn(page, "the board's tile done");
      const m = await cold(page, ids[3], { shot: "tile-1440-light.png", handoffShot: "tile-handoff-1440-light.png" });
      // Calm: the page starts at 1.0 s and is whole at 1.9 s; never instant, never held past it.
      assert(m.handoff >= 1700 && m.handoff <= 2400, `the hand-off took ${m.handoff.toFixed(0)} ms (1.9 s calm)`);
      console.log(`     shown at ${m.shown.toFixed(0)} ms, ready at ${m.leaving.toFixed(0)} ms, whole ${m.handoff.toFixed(0)} ms later`);
      assert(errors.length === 0, `no page errors: ${errors.join(" | ")}`);
    } finally { await context.close(); }
  });

  await test("a_part_that_never_says_ready_is_uncovered_after_15_s_and_not_covered_again", async () => {
    const { page, context, errors } = await open("#/board");
    try {
      await settledOn(page, "the board's tile done");
      // The ticket's read held 21 s: the tile is shown, and hands off at 15 s with the read still out.
      const t0 = await go(page, `#/ticket/${ids[5]}`, "tickets.get", 21_000);
      const shown = await when(page, t0, "shown");
      assert(shown >= 195 && shown < 600, `shown after 200 ms: at ${shown.toFixed(0)} ms`);
      const leaving = await when(page, t0, "leaving", 19_000);
      assert(leaving >= 15_000 && leaving < 16_500, `it hands off at 15 s, the read still out: at ${leaving.toFixed(0)} ms`);
      const done = await when(page, t0, "done", 6_000);
      assert(done < 19_500, `uncovered before the read answers: ${done.toFixed(0)} ms`);
      const after = await page.evaluate(() => ({ covers: document.querySelectorAll("[data-tile] .mt-cover").length, state: document.querySelector("[data-tile]")?.getAttribute("data-state") }));
      assert(after.covers === 0 && after.state === "done", `no cover over the page while it still waits: ${JSON.stringify(after)}`);
      // The read answers at 21 s: the page draws, and the tile is not shown a second time for it.
      await eventually("the ticket's title", async () => (await page.locator("[data-surface=ticket-page] h1, [data-surface=ticket-page] [data-field=title]").first().textContent({ timeout: 500 }).catch(() => ""))?.trim().length > 0, 12_000);
      await sleep(600);
      const l = await log(page);
      assert(l.log.filter(([, s]) => s === "shown").length === 1, `shown once: ${JSON.stringify(l.log.map(([t, s]) => [Math.round(t - t0), s]))}`);
      // Ready once, it covers the next cold load as before.
      const m = await cold(page, ids[6]);
      assert(m.shown >= 195, `the next cold load is covered again: shown at ${m.shown.toFixed(0)} ms`);
      assert(errors.length === 0, `no page errors: ${errors.join(" | ")}`);
    } finally { await context.close(); }
  });

  await test("the_tile_draws_nothing_while_the_tab_is_hidden_and_a_frame_is_cheap", async () => {
    const { page, context } = await open("#/board");
    try {
      await settledOn(page, "the board's tile done");
      const t0 = await go(page, `#/ticket/${ids[4]}`, "tickets.get", 6000);
      await when(page, t0, "shown");
      await eventually("drawn in WebGL", async () => (await page.locator("[data-tile] canvas").count()) === 1, 3_000);
      const cost = await page.evaluate(async () => {
        const cv = document.querySelector("[data-tile] canvas");
        const gl = cv.getContext("webgl");
        let draws = 0;
        const draw = gl.drawArrays.bind(gl);
        gl.drawArrays = (...a) => { draws++; return draw(...a); };
        const px = new Uint8Array(4), times = [];
        for (let i = 0; i < 15; i++) { const t = performance.now(); draw(gl.TRIANGLE_STRIP, 0, 4); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); times.push(performance.now() - t); }
        times.sort((a, b) => a - b);
        const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
        await sleep(500);
        const visible = draws;
        Object.defineProperty(document, "hidden", { configurable: true, get: () => true });
        document.dispatchEvent(new Event("visibilitychange"));
        await sleep(100);
        const before = draws;
        await sleep(600);
        const hidden = draws - before;
        delete document.hidden;
        document.dispatchEvent(new Event("visibilitychange"));
        await sleep(400);
        return { median: times[7], size: cv.width, visible, hidden, again: draws - before - hidden };
      });
      console.log(`     a frame: ${cost.median.toFixed(2)} ms at ${cost.size} px square (SwiftShader, forced sync); ${cost.visible} draws in 0.5 s shown, ${cost.hidden} in 0.6 s hidden, ${cost.again} after`);
      assert(cost.visible >= 10, `it draws while shown: ${cost.visible}`);
      assert(cost.hidden === 0, `nothing drawn while the tab is hidden: ${cost.hidden}`);
      assert(cost.again >= 5, `it draws again once shown: ${cost.again}`);
    } finally { await context.close(); }
  });

  await test("reduced_motion_is_a_still_frame_and_a_plain_cross_fade", async () => {
    const { page, context } = await open("#/board", { reduced: true });
    try {
      await settledOn(page, "the board's tile done");
      const t0 = await go(page, `#/ticket/${ids[5]}`, "tickets.get", 1500);
      await when(page, t0, "shown");
      await eventually("a still frame, its context let go", async () => (await page.locator("[data-tile] [data-tile-still]").count()) === 1 && (await page.locator("[data-tile] canvas").count()) === 0, 3_000);
      const leaving = await when(page, t0, "leaving", 10_000);
      const fade = await page.evaluate(() => { const c = document.querySelector("[data-tile] .mt-cover"); return c ? getComputedStyle(c).transition : null; });
      const done = await when(page, t0, "done", 3_000);
      assert(fade && /opacity 0\.2s linear/.test(fade), `a 0.2 s cross-fade: ${fade}`);
      assert(done - leaving >= 190 && done - leaving < 500, `the cross-fade took ${(done - leaving).toFixed(0)} ms`);
      assert((await page.locator("[data-tile] .mt-cover, [data-tile] canvas, [data-tile] img").count()) === 0, "nothing of the tile left");
    } finally { await context.close(); }
  });

  await test("with_no_webgl_the_tile_is_drawn_flat", async () => {
    const { page, context } = await open("#/board", { webgl: false, scheme: "dark" });
    try {
      await settledOn(page, "the board's tile done");
      const t0 = await go(page, `#/ticket/${ids[6]}`, "tickets.get", 1500);
      await when(page, t0, "shown");
      await eventually("the flat lens", async () => (await page.locator("[data-tile] [data-tile-flat] rect").count()) > 20, 3_000);
      assert((await page.locator("[data-tile] canvas").count()) === 0, "no canvas");
      await sleep(700);
      await page.screenshot({ path: path.join(SHOTS, "tile-flat-1440-dark.png") });
      const leaving = await when(page, t0, "leaving", 10_000);
      const done = await when(page, t0, "done", 4_000);
      assert(done - leaving >= 1200 && done - leaving < 1900, `flat: the page opened from the lens in ${(done - leaving).toFixed(0)} ms (1.4 s)`);
    } finally { await context.close(); }
  });

  await test("the_tile_mid_load_light_and_dark_at_1440_and_390_and_it_fits", async () => {
    for (const width of [1440, 390]) {
      for (const scheme of ["light", "dark"]) {
        const { page, context } = await open("#/board", { width, height: width < 800 ? 844 : 900, scheme });
        try {
          await settledOn(page, "the board's tile done");
          const t0 = await go(page, `#/ticket/${ids[7]}`, "tickets.get", 2500);
          await when(page, t0, "shown");
          await eventually("the lens drawn", async () => (await page.locator("[data-tile][data-mode]").count()) === 1, 3_000);
          await sleep(800);
          const fit = await page.evaluate(() => {
            const h = document.querySelector("[data-tile] .mt-host").getBoundingClientRect();
            return { left: h.left, right: h.right, top: h.top, bottom: h.bottom, w: innerWidth, hgt: innerHeight, scroll: document.scrollingElement.scrollWidth };
          });
          assert(fit.left >= 0 && fit.right <= fit.w && fit.top >= 0 && fit.bottom <= fit.hgt, `${width} ${scheme}: the lens in the window: ${JSON.stringify(fit)}`);
          assert(fit.scroll <= fit.w, `${width} ${scheme}: nothing scrolls sideways: ${JSON.stringify(fit)}`);
          await page.screenshot({ path: path.join(SHOTS, `tile-${width}-${scheme}.png`) });
          await when(page, t0, "done", 10_000);
        } finally { await context.close(); }
      }
    }
    console.log(`     screenshots in ${SHOTS}`);
  });

  await test("the_board_and_the_notes_page_cold_show_the_tile_until_drawn", async () => {
    const { page, context, errors } = await open(`#/ticket/${ids[0]}`);
    try {
      await settledOn(page, "the ticket's tile done");
      // The board from the ticket: its rows held back (the nav's shortcodes are the ticket page's nav's, kept).
      let t0 = await go(page, "#/board", "tickets.list", 1500);
      let shown = await when(page, t0, "shown");
      assert(await page.locator("[data-layout=board-frame][data-slot=tile] [data-tile]").count() === 1, "the board's own tile");
      let leaving = await when(page, t0, "leaving", 10_000);
      await when(page, t0, "done", 4_000);
      assert(shown >= 195 && leaving >= 1400, `the board: shown at ${shown.toFixed(0)}, ready at ${leaving.toFixed(0)} ms`);
      await sleep(400);
      // A note from the board: its read held back.
      t0 = await go(page, `#/note/${noteId}`, "notes.get", 1500);
      shown = await when(page, t0, "shown");
      assert(await page.locator("[data-layout=page-editor][data-slot=tile] [data-tile]").count() === 1, "the notes page's own tile");
      leaving = await when(page, t0, "leaving", 10_000);
      await when(page, t0, "done", 4_000);
      assert(shown >= 195 && leaving >= 1400, `the note: shown at ${shown.toFixed(0)}, ready at ${leaving.toFixed(0)} ms`);
      await eventually("the note's editor", async () => (await page.locator("[data-surface=editor-body] .cm-content").count()) === 1, 5_000);
      assert(await page.evaluate(() => !document.querySelector("[data-tile] canvas, [data-tile] .mt-cover")), "nothing of the tile left");
      assert(errors.length === 0, `no page errors: ${errors.join(" | ")}`);
    } finally { await context.close(); }
  });
};

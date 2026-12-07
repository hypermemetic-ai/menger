// Page indicators on a slow ticket, board or note. Delay the real RPC in the browser
// so the content and indicator can be inspected before and after readiness.
import { INIT } from "../../scripts/ui-throwaway.mjs";
import { browserSession } from "../../scripts/throwaway-login.mjs";

/** In the page before the engine: every tile's state as it moves, stamped on the page's clock; whether a
 *  cover was ever drawn; WebGL asked for; and `__hold`, a method whose sends wait `ms` before they leave. */
const WATCH = () => {
  const T = (window.__tile = { log: [], covers: 0, webgl: 0, readyAt: null });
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
    if (T.readyAt == null && document.querySelector("[data-slot=tile][data-ready=true] [data-tile]")) T.readyAt = now;
    if (document.querySelector("[data-tile] .cover")) T.covers++;
  };
  new MutationObserver(look).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state", "data-ready"] });
};

export default async (ctx) => {
  const { test, assert, eventually, sleep, sy, summaries, server, browser, fs, path } = ctx;
  const SHOTS = process.env.TILE_SHOTS || "/tmp/kayo/tile-shots";
  fs.mkdirSync(SHOTS, { recursive: true });
  const ids = summaries("--limit", "12").map((s) => s.id);
  assert(ids.length >= 8, `tickets to open: ${ids.length}`);
  const noteId = sy("notes", "create", "--title", "The tile's note", "--body", "A note behind the tile.").find((e) => e.type === "created").note.id;

  /** A page signed in, watched, at `route` once its top is drawn. */
  async function open(route, { width = 1440, height = 900, scheme = "light", reduced = false } = {}) {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, reducedMotion: reduced ? "reduce" : "no-preference" });
    await context.addCookies((await browserSession(server.origin, "owner")).cookies); // KEEL-48: the owner's browser
    await context.addInitScript(INIT);
    await context.addInitScript(WATCH);
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(`${server.origin}/app/${route}`);
    await page.locator("[data-surface=app-top]").first().waitFor({ timeout: 20_000 });
    return { page, context, errors };
  }
  /** Move to `route` as a nav click does, `hold` (a method) held back `ms`: the time it moved, on the page's clock. */
  const go = (page, route, hold = null, ms = 0) =>
    page.evaluate(([r, m, t]) => { window.__tile.readyAt = null; window.__tile.log = []; window.__tile.covers = 0; window.__tile.webgl = 0; window.__hold = m ? { method: m, ms: t } : null; const at = performance.now(); location.hash = r; return at; }, [route, hold, ms]);
  const log = (page) => page.evaluate(() => window.__tile);
  /** When the page's tile first reached `state`, ms after `t0`. */
  const when = async (page, t0, state, ms = 15_000) => {
    let at = null;
    await eventually(`the tile ${state}`, async () => { const l = await log(page); at = l.log.find(([, s]) => s === state)?.[0] ?? null; return at != null; }, ms);
    return at - t0;
  };
  /** The board's rows drawn, then a pause, so what the next route moves is the only thing loading. */
  const settledOn = async (page, what) => { await eventually(what, async () => (await page.locator("[data-tile][data-state=done]").count()) >= 1, 20_000); await sleep(400); };

  /** The margin redesign's loading mark (9300f657, "a flat loading mark", which took the quiet rule's place): over
   *  the part that waits, Menger's square of eight in the theme's ink with the word "Loading", hidden from a reader of
   *  the page (`aria-hidden`), filled one square after another unless the reader asks for less motion; no canvas. */
  async function waiting(page, reduced) {
    const cover = page.locator("[data-tile][data-state=shown] .cover").first();
    await cover.waitFor();
    const appearance = await cover.evaluate((el) => {
      const tile = el.closest("[data-tile]"), mark = el.querySelector(".mark"), square = mark?.querySelector("i");
      const over = el.getBoundingClientRect(), under = tile.offsetParent?.getBoundingClientRect();
      return { hidden: tile.getAttribute("aria-hidden"), squares: mark?.querySelectorAll("i").length ?? 0, mark: mark?.getBoundingClientRect().width ?? 0,
        word: el.querySelector(".word")?.textContent ?? "", motion: square ? getComputedStyle(square).animationName : null,
        covers: !!under && Math.abs(over.width - under.width) <= 1 && Math.abs(over.height - under.height) <= 1, canvas: tile.querySelectorAll("canvas").length,
        scroll: document.scrollingElement.scrollWidth - innerWidth };
    });
    assert(appearance.squares === 8 && appearance.mark >= 56 && appearance.mark <= 92 && /^(Still loading|Loading)$/.test(appearance.word.trim()), `the square of eight and its word: ${JSON.stringify(appearance)}`);
    assert(appearance.hidden === "true" && appearance.covers && appearance.canvas === 0 && appearance.scroll <= 0, `it covers the part that waits, unread, no canvas, nothing sideways: ${JSON.stringify(appearance)}`);
    assert((appearance.motion === "none") === reduced, `animation follows the reader’s motion preference: ${appearance.motion}`);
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

  await test("a_cold_page_shows_a_nonblocking_rule_and_clears_as_soon_as_ready", async () => {
    for (const [width, scheme, reduced] of [[1440, "light", false], [390, "dark", true]]) {
      const { page, context, errors } = await open("#/board", { width, scheme, reduced });
      try {
        await settledOn(page, "the board drawn");
        const t0 = await go(page, `#/ticket/${ids[3]}`, "tickets.get", 1600);
        const shown = await when(page, t0, "shown");
        assert(shown >= 195, "a fast load never flashes the indicator");
        await waiting(page, reduced);
        await page.screenshot({ path: path.join(SHOTS, `tile-${width}-${scheme}.png`) });
        const done = await when(page, t0, "done");
        const l = await log(page);
        // Ready, the mark fades over the page in .32 s (menger-tile's `leave`, --m-small) and is done: the page is not held longer.
        assert(l.readyAt != null && Math.abs((t0 + done) - l.readyAt - 320) < 150, `the page is handed off in the mark's .32 s fade: done ${(t0 + done - l.readyAt).toFixed(0)} ms after ready`);
        assert(l.webgl === 0, "no WebGL context");
        assert(await page.locator("[data-tile] .cover").count() === 0, "ready, the mark is gone from over the page");
        assert(errors.length === 0, errors.join(" | "));
      } finally { await context.close(); }
    }
  });

  await test("a_part_that_never_says_ready_is_uncovered_after_15_s_and_not_covered_again", async () => {
    const { page, context, errors } = await open("#/board");
    try {
      await settledOn(page, "the board's tile done");
      // The ticket's read held 21 s: the tile is shown, and hands off at 15 s with the read still out.
      const t0 = await go(page, `#/ticket/${ids[5]}`, "tickets.get", 21_000);
      const shown = await when(page, t0, "shown");
      assert(shown >= 195 && shown < 600, `shown after 200 ms: at ${shown.toFixed(0)} ms`);
      const done = await when(page, t0, "done", 19_000);
      assert(done >= 15_000 && done < 17_500, `indicator retired at ${done.toFixed(0)} ms`);
      const after = await page.evaluate(() => ({ covers: document.querySelectorAll("[data-tile] .cover").length, state: document.querySelector("[data-tile]")?.getAttribute("data-state") }));
      assert(after.covers === 0 && after.state === "done", `no cover over the page while it still waits: ${JSON.stringify(after)}`);
      // The read answers at 21 s: the page draws, and the tile is not shown a second time for it.
      await eventually("the ticket's title", async () => (await page.locator("[data-surface=ticket-page] h1, [data-surface=ticket-page] [data-field=title]").first().textContent({ timeout: 500 }).catch(() => ""))?.trim().length > 0, 12_000);
      await sleep(600);
      const l = await log(page);
      assert(l.log.filter(([, s]) => s === "shown").length === 1, `shown once: ${JSON.stringify(l.log.map(([t, s]) => [Math.round(t - t0), s]))}`);
      assert(errors.length === 0, `no page errors: ${errors.join(" | ")}`);
    } finally { await context.close(); }
  });

  await test("the_board_and_the_notes_page_cold_show_the_tile_until_drawn", async () => {
    const { page, context, errors } = await open(`#/ticket/${ids[0]}`);
    try {
      await settledOn(page, "the ticket's tile done");
      // The board from the ticket: its rows held back (the nav's shortcodes are the ticket page's nav's, kept).
      let t0 = await go(page, "#/board", "tickets.list", 1500);
      let shown = await when(page, t0, "shown");
      assert(await page.locator("[data-layout=board-frame][data-slot=tile] [data-tile]").count() === 1, "the board's own tile");
      await waiting(page, false);
      let done = await when(page, t0, "done", 10_000);
      assert(shown >= 195 && done >= 1400, `the board: shown at ${shown.toFixed(0)}, ready at ${done.toFixed(0)} ms`);
      await sleep(400);
      // A note from the board: its read held back.
      t0 = await go(page, `#/note/${noteId}`, "notes.get", 1500);
      shown = await when(page, t0, "shown");
      assert(await page.locator("[data-layout=page-editor][data-slot=tile] [data-tile]").count() === 1, "the notes page's own tile");
      await waiting(page, false);
      done = await when(page, t0, "done", 10_000);
      assert(shown >= 195 && done >= 1400, `the note: shown at ${shown.toFixed(0)}, ready at ${done.toFixed(0)} ms`);
      await eventually("the note's editor", async () => (await page.locator("[data-surface=editor-body] .cm-content").count()) === 1, 5_000);
      assert(await page.evaluate(() => !document.querySelector("[data-tile] canvas, [data-tile] .cover")), "nothing of the tile left");
      assert(errors.length === 0, `no page errors: ${errors.join(" | ")}`);
    } finally { await context.close(); }
  });
};

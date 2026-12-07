// EDITOR-14: full pages in a body draw as sandboxed, interactive frames again.
// The owner, 2026-11-05: "we currently don't support the same level of tickets
// rendering full iframes. full pages inside. we need to support that".
// Bodies in each form the tracker stores (synthetic pages: the repository
// keeps no tracker data) — v1's `<m-mockup widths>…page…</m-mockup>` inside an
// `<m-step>` of an `<m-status>` (APP-32's shape), a ```mockup fence with
// `widths`, `title` and `description` (APP-110's), ```html marked as a page,
// a plain ```html (code, not a page), `<m-mockup ref>`, a `live` fence, and a
// body that is a whole `<!doctype html>` page with `menger-widths` (APP-31's) —
// drawn on the ticket page and in the editor. In each frame: its script ran,
// its height is the content's (said by the frame, only to its own
// `contentWindow` on its channel), its controls work, and it cannot read a
// cookie, storage, `parent.document`, move `top`, fetch or open a socket. A
// message forged from outside the frame is ignored. The caret entering the
// frame's block shows its source; leaving draws it again. At 390 the page has
// no horizontal scroll and a 1440 page is scaled into the column.
// `FRAMES_REAL=DIR`: each `*.md` there (real bodies, kept outside the
// repository) is filed and must draw a frame per page, at 390 without scroll.
// COMPS-2: the frames are plexus-ui's (the engine's `bus.frame`, the service's
// `/frame`); EDITOR-15: a raw body's script reads the tracker through the
// bridge (`plexus.call("tickets.get")`, as the reader) and a write through it
// is refused naming `uses`, and a ```mermaid fence in it draws an svg inside
// the frame.
// Run alone by `node tests/pages_browser.mjs --group frames`.
//
// Marks: `[data-surface=page-frame]` (`data-kind=page|live|ref`,
// `data-state=loading|drawn|failed|note`, `data-width`), `[data-action=width]`
// (`data-width`, `aria-pressed`), `[data-field=label|description|note]`,
// `[data-page]` on a drawn block.

const EPIC = "FRAM";

const PAGE = (title, extra = "") => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title}</title>
<style>
  body { margin: 0; font: 16px/1.5 system-ui, sans-serif; background: #f6f3ec; color: #1d1b16; }

  header { padding: 24px; border-bottom: 2px solid #b4441c; }
  main { display: grid; gap: 16px; padding: 24px; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); }
  .card { border: 1px solid currentColor; padding: 16px; border-radius: 6px; height: 120px; }
</style>
</head>
<body>
<header><h1>${title}</h1></header>

<main>
  <div class="card">Blank lines survive.</div>

  <div class="card">Scripts run: <span id="ran">not yet</span>.</div>
  <div class="card"><button id="more" type="button">more</button> <span id="count">0</span></div>
  <div class="card"><form id="f"><input id="q" value="cone 6"><button id="go">go</button></form> <span id="said"></span></div>
  <div class="card"><a id="jump" href="#below">below</a></div>
  <div class="card"><form id="real" action="https://example.com/away"><button id="realgo">leave</button></form></div>
  <div class="card" id="below">the end</div>
</main>
<script>
  document.getElementById("ran").textContent = "yes, at " + window.innerWidth + "px";
  document.getElementById("more").addEventListener("click", function () { var c = document.getElementById("count"); c.textContent = String(Number(c.textContent) + 1); });
  document.getElementById("f").addEventListener("submit", function (e) { e.preventDefault(); document.getElementById("said").textContent = "said " + document.getElementById("q").value; });
</script>
${extra}
</body>
</html>`;

const BODY = `The kiln's mockups, in every form a body keeps them.

<m-status data-field="status">

<m-step date="2026-11-05T06:00Z" status="In Review" by="builder">

The element itself:

<m-mockup widths="390,1440" title="The element" description="v1's form, as stored.">
${PAGE("The page sits in the ticket")}
</m-mockup>

</m-step>

</m-status>

## A fence

\`\`\`mockup widths=1440 title="The fence at 1440" description="One view, scaled into the column."
${PAGE("The fence")}
\`\`\`

## Marked html

\`\`\`html label="Marked html" height=300
<p id="marked">a fragment page</p><script>document.getElementById("marked").textContent = "a fragment page, run";</script>
\`\`\`

## Plain html is code

\`\`\`html
<p>only code</p>
\`\`\`

## A reference and a live view

<m-mockup ref="KILN-9"></m-mockup>

\`\`\`live route="#/board" widths=390,1440 title="the board on test"
\`\`\`

The last paragraph.
`;

const WHOLE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="menger-view" content="mockup">
<meta name="menger-widths" content="390, 768, 1440">
<title>A whole page</title>
<style>body { margin: 0; font: 14px system-ui; } .tall { height: 1400px; background: linear-gradient(#fff, #ddd); }</style>
</head>
<body><p id="ran">not yet</p><div class="tall"></div><script>document.getElementById("ran").textContent = "whole, run";</script></body>
</html>
`;

// The owner, 2026-11-05: "also you know that v1 could just host raw html inside a frame right?" — a body
// holding raw HTML the page cannot draw is one frame, its markdown around the HTML.
const RAW = `A body with raw HTML in it.

<div class="demo" style="padding: 8px; border: 1px solid">
<button id="b" type="button" onclick="var n = document.getElementById('n'); n.textContent = String(Number(n.textContent) + 1)">count</button> <span id="n">0</span>
</div>

**Markdown** around it still renders, and [a link](https://example.com/away) opens a tab.

<script>document.getElementById("n").dataset.ran = "yes";</script>

<p id="got">…</p><p id="wrote">…</p>

<script>
plexus.call("tickets.get", { id: "@ROOT@" }).then(function (ev) { var t = ev.find(function (e) { return e.ticket; }); document.getElementById("got").textContent = ev.ok && t ? "read " + t.ticket.title : "unread: " + ev.message; });
plexus.call("tickets.amend", { id: "@ROOT@", body: "overwritten" }).then(function (ev) { document.getElementById("wrote").textContent = (ev.ok ? "written" : "refused: ") + ev.message; });
</script>

\`\`\`mermaid
graph TD
  A[kiln] --> B[cone 6]
\`\`\`

<m-status data-field="status">

<m-step date="2026-11-05T06:00Z" status="Coding" by="builder">a step</m-step>

</m-status>

\`\`\`mockup title="nested" height=200
<p id="nested">nested page</p><script>document.getElementById("nested").textContent = "nested, run";</script>
\`\`\`

The end.
`;

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, fs, path, session, ticketAt } = ctx;
  const scratch = path.dirname(session);
  let n = 0;
  const file = (text) => { const f = path.join(scratch, `frames-${++n}.md`); fs.writeFileSync(f, text); return `@${f}`; };
  const made = (title, body, parent) => {
    const flags = parent ? ["--parent", parent] : ["--kind", "scope"];
    const [m] = sy("tickets", "create", "--epic", EPIC, ...flags, "--title", title, ...(body ? ["--body", file(body)] : []));
    assert(m?.ticket?.id, `made ${title}: ${JSON.stringify(m)}`);
    return m.ticket.id;
  };
  const root = made("the kiln's frames");
  const tid = made("every form of a page", BODY, root);
  const wid = made("a whole page", WHOLE, root);
  const rawBody = RAW.replaceAll("@ROOT@", root);
  const rid = made("raw html", rawBody, root);

  const PF = "[data-surface=page-frame]";
  /** The page frames under `scope`, each drawn (its page said its height), `count` of them. */
  const drawn = (page, scope, count) => eventually(`${count} frames drawn in ${scope}`, async () => (await page.locator(`${scope} ${PF}[data-kind=page][data-state=drawn]`).count()) >= count, 15_000);
  /** The Playwright frame of the `k`th page frame under `scope`. */
  // A page's frame is sandboxed without the app's origin, so Chromium may draw it in a process of its own (an
  // out-of-process frame), which Playwright attaches a moment after the element is there: until then
  // `contentFrame()` is null. Asked again until it is attached.
  const inner = async (page, scope, k) => {
    let frame = null;
    await eventually(`the ${k}th page's frame is attached`, async () => {
      const el = await page.locator(`${scope} ${PF}[data-kind=page] iframe`).nth(k).elementHandle({ timeout: 1000 }).catch(() => null);
      frame = (await el?.contentFrame()) ?? null;
      return frame != null;
    }, 10_000);
    return frame;
  };
  // Select a single device for cases that inspect its viewport or edit its controls.
  async function phoneOnly(page, scope) {
    const pf = page.locator(scope + " " + PF + "[data-kind=page]").first();
    await pf.locator("[data-action=width][data-width='390']").click();
    await eventually("single phone drawn", async () => (await pf.locator("[data-field=side]").count()) === 0 &&
      await pf.getAttribute("data-state") === "drawn" && (await pf.locator("iframe[data-buffer=shown]").count()) === 1);
  }
  const BODYSEL = "[data-surface=editor-body] [data-field=body]";
  const noSideways = async (page, what) => {
    const o = await page.evaluate(() => ({ page: document.scrollingElement.scrollWidth, vw: document.documentElement.clientWidth,
      past: [...document.querySelectorAll("[data-surface=page-frame], [data-surface=page-frame] *")].filter((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && (r.right > document.documentElement.clientWidth + 1 || r.left < -1); }).map((e) => e.localName) }));
    assert(o.page === o.vw, `${what}: the page is ${o.page} wide at ${o.vw}`);
    assert(o.past.length === 0, `${what}: nothing of a frame stands past the edge (${o.past})`);
  };

  await test("a_body_draws_every_form_of_a_page_as_a_sandboxed_frame", async () => {
    const { context, page, seen } = await openPage(`#/ticket/${tid}`);
    const S = "[data-surface=ticket-page]";
    try {
      await drawn(page, S, 3);
      await phoneOnly(page, S);
      const frames = await page.locator(`${S} ${PF}`).evaluateAll((els) => els.map((e) => ({
        kind: e.dataset.kind, state: e.dataset.state, width: e.dataset.width ?? null,
        label: e.querySelector("[data-field=label]")?.textContent ?? null, about: e.querySelector("[data-field=description]")?.textContent ?? null,
        note: e.querySelector("[data-field=note]")?.textContent ?? null,
        sandbox: e.querySelector("iframe")?.getAttribute("sandbox") ?? null, src: e.querySelector("iframe")?.getAttribute("src") ?? null,
        srcdoc: e.querySelector("iframe")?.hasAttribute("srcdoc") ?? false,
        headAbove: (() => { const h = e.querySelector("figcaption"), f = e.querySelector("iframe"); return !h || !f || h.getBoundingClientRect().bottom <= f.getBoundingClientRect().top + 1; })(),
        widths: [...e.querySelectorAll("[data-action=width]")].map((b) => b.dataset.width),
      })));
      // The element, the fence, the marked html, the reference, the live view: five, in the body's order.
      assert(frames.length === 5, `five page blocks: ${JSON.stringify(frames)}`);
      const [el, fence, marked, ref, live] = frames;
      for (const f of [el, fence, marked]) {
        assert(f.kind === "page" && f.state === "drawn", `a page drawn: ${JSON.stringify(f)}`);
        assert(f.sandbox === "allow-scripts allow-forms", `sandboxed: scripts and forms (a real submit refused by form-action), never allow-same-origin: ${f.sandbox}`);
        assert(/^\/frame#f[0-9a-z]+$/.test(f.src) && !f.srcdoc, `handed over from /frame, not a srcdoc: ${f.src}`);
        assert(f.headAbove, `the label above the frame, never inside it: ${JSON.stringify(f)}`);
      }
      assert(el.label === "The element" && el.about === "v1's form, as stored." && JSON.stringify(el.widths) === '["390","1440"]' && el.width === "390", `the element's head and widths: ${JSON.stringify(el)}`);
      assert(fence.label === "The fence at 1440" && fence.width === "1440" && fence.widths.length === 0, `the fence: ${JSON.stringify(fence)}`);
      assert(marked.label === "Marked html", `the marked html: ${JSON.stringify(marked)}`);
      assert(ref.kind === "ref" && ref.note.includes("KILN-9"), `a reference is a link: ${JSON.stringify(ref)}`);
      assert(live.kind === "live" && live.state === "note" && /live origin/.test(live.note), `a live view with no --live-origin says so: ${JSON.stringify(live)}`);
      // Plain ```html stays code.
      assert((await page.locator(`${S} [data-surface=code-card]`).count()) === 1, "a plain html fence is a code card");
      assert(!(await page.locator(`${S} [data-ticket-body]`).innerText()).includes("Blank lines survive"), "no page's text leaks into the body as markdown");

      // Inside the element's page: its script ran at 390, its controls work, a link moves within the frame.
      const f0 = await inner(page, S, 0);
      assert((await f0.locator("#ran").textContent()) === "yes, at 390px", `the script ran at the device's width: ${await f0.locator("#ran").textContent()}`);
      await f0.locator("#more").click();
      await f0.locator("#more").click();
      assert((await f0.locator("#count").textContent()) === "2", "a button works");
      await f0.locator("#go").click();
      assert((await f0.locator("#said").textContent()) === "said cone 6", "a form a script handles works");
      await f0.locator("#jump").click();
      await sleep(200);
      assert((await f0.evaluate(() => location.hash)) === "#below", "a link moves within the frame");
      assert((await f0.locator("#ran").count()) === 1, "the frame still holds its page after the link");
      // The marked html fragment ran too.
      const f2 = await inner(page, S, 2);
      assert((await f2.locator("#marked").textContent()) === "a fragment page, run", "the fragment's script ran");

      // COMPS-17: a named width is a device — its screen's height, however long the page, drawn inside the device; the fixed one kept its own.
      const h = await page.locator(`${S} ${PF}[data-kind=page]`).evaluateAll((els) => els.map((e) => ({ box: e.querySelector(".pf-box").getBoundingClientRect().height, frame: e.querySelector("iframe").getBoundingClientRect().height })));
      const doc0 = await f0.evaluate(() => document.documentElement.scrollHeight);
      assert(Math.abs(h[0].frame - 844) <= 2 && doc0 > 844, `the element's frame is a phone's screen, its page longer and scrolling inside (${h[0].frame} for ${doc0})`);
      const dev = await page.locator(`${S} ${PF}[data-kind=page]`).evaluateAll((els) => els.map((e) => e.dataset.device ?? null));
      assert(dev[0] === "phone" && dev[1] === "screen" && dev[2] === null, `a 390 is a phone, a 1440 a screen, no width no device: ${JSON.stringify(dev)}`);
      assert(Math.abs(h[2].frame - 300) <= 2, `height=300 is kept (${h[2].frame})`);

      // The sandbox: an opaque origin, nothing of the app's reachable.
      const probe = await f0.evaluate(async () => {
        const tryIt = (fn) => { try { const v = fn(); return `ok:${String(v).slice(0, 40)}`; } catch (e) { return `refused:${e.name}`; } };
        const out = {
          origin: String(window.origin),
          cookie: tryIt(() => document.cookie),
          storage: tryIt(() => localStorage.length),
          parentDoc: tryIt(() => parent.document.title),
          parentLocation: tryIt(() => parent.location.href),
          top: tryIt(() => { top.location.href = "https://example.com/"; return "moved"; }),
        };
        out.fetch = await fetch("/app/").then((r) => `ok:${r.status}`, (e) => `refused:${e.name}`);
        out.socket = await new Promise((res) => { try { const w = new WebSocket(`ws://${location.host || "127.0.0.1"}/ws`); w.onopen = () => res("open"); w.onerror = () => res("refused:error"); setTimeout(() => res("refused:timeout"), 3000); } catch (e) { res(`refused:${e.name}`); } });
        return out;
      });
      assert(probe.origin === "null", `an opaque origin: ${probe.origin}`);
      for (const k of ["cookie", "storage", "parentDoc", "parentLocation", "top", "fetch", "socket"]) assert(probe[k].startsWith("refused"), `${k} is refused in the frame: ${JSON.stringify(probe)}`);
      assert(ticketAt(new URL(page.url()).hash, tid), `the app was not moved: ${page.url()}`);

      // A height said from anywhere but the frame's own window is ignored, its channel or not.
      const forged = await page.evaluate(() => {
        const f = document.querySelector("[data-surface=page-frame][data-kind=page] iframe");
        const channel = f.getAttribute("src").split("#")[1];
        const before = f.getBoundingClientRect().height;
        window.postMessage({ type: "plexus:size", channel, height: 1999 }, "*");
        window.postMessage({ type: "plexus:call", channel, id: "p99", method: "tickets.get", params: { id: "X-1" } }, "*");
        return new Promise((r) => setTimeout(() => r({ before, after: f.getBoundingClientRect().height }), 400));
      });
      assert(forged.after === forged.before, `a forged height is ignored: ${JSON.stringify(forged)}`);

      // A real submission never leaves: nothing is sent to its action (form-action 'none'), the app stays put.
      const sent = [];
      await context.route("https://example.com/**", (r) => { sent.push(r.request().url()); return r.fulfill({ contentType: "text/html", body: "<p>away</p>" }); });
      await f0.locator("#realgo").click();
      await sleep(600);
      const where = (await inner(page, S, 0)).url();
      console.log(`    after a real submit the frame is at ${where}`);
      assert(sent.length === 0 && !where.startsWith("https://example.com"), `a real submission went nowhere: ${JSON.stringify({ sent, where })}`);
      assert(ticketAt(new URL(page.url()).hash, tid), `the app was not moved: ${page.url()}`);

      // The width switch: 1440, scaled into the column, its script now at 1440.
      const elPf = page.locator(`${S} ${PF}`).first();
      await elPf.locator("[data-action=width][data-width='1440']").click();
      // The page loads again at 1440 behind the one on screen, which stays until the new one says its height.
      const swap = [];
      for (let k = 0; k < 20; k++) { swap.push(await elPf.locator("iframe[data-buffer=shown]").count()); await sleep(50); }
      assert(swap.every((c) => c === 1), `a frame on screen all through the switch: ${swap}`);
      await eventually("drawn at 1440", async () => (await elPf.getAttribute("data-width")) === "1440" && (await elPf.locator("iframe").count()) === 1, 8_000);
      const at1440 = await elPf.evaluate((e) => ({ col: e.querySelector(".pf-stage").getBoundingClientRect().width, box: e.querySelector(".pf-box").getBoundingClientRect().width, frame: e.querySelector("iframe").offsetWidth, pressed: e.querySelector("[data-action=width][data-width='1440']").getAttribute("aria-pressed") }));
      assert(at1440.frame === 1440 && at1440.box <= at1440.col + 1 && at1440.pressed === "true", `1440 scaled into the column: ${JSON.stringify(at1440)}`);
      const f0b = await inner(page, S, 0);
      await eventually("the page ran again at 1440", async () => (await f0b.locator("#ran").textContent()) === "yes, at 1440px", 8_000);
      await noSideways(page, "the ticket at 1440");
      // The probe's own refusals (a fetch, a socket, a real submit) are expected; nothing else may be refused.
      const csp = seen.console.filter((l) => /Content Security Policy/i.test(l) && !/connect-src|Refused to connect|Fetch API cannot load|form-action|Refused to send form|Framing 'https:\/\/example\.com/.test(l));
      assert(csp.length === 0, `no policy refused a page's own script or style: ${csp.join("\n")}`);
    } finally {
      await context.close();
    }
  });

  // COMPS-19: a mockup is a window — its bar hidden until the pointer is over it, its viewport set by hand past a screen's height.
  await test("a_mockup_is_a_window_sized_by_hand", async () => {
    const { context, page } = await openPage(`#/ticket/${tid}`);
    try {
      const S = "[data-surface=ticket-page]";
      await drawn(page, S, 3);
      await phoneOnly(page, S);
      const pf = page.locator(`${S} ${PF}[data-kind=page]`).first();
      const win = pf.locator("[data-field=window]");
      await pf.locator("[data-action=width][data-width='390']").blur();
      await page.mouse.move(2, 2);
      assert((await win.evaluate((e) => getComputedStyle(e).opacity)) === "0", "the window's bar is not drawn at rest");
      await pf.hover();
      assert((await win.evaluate((e) => getComputedStyle(e).opacity)) === "1", "the bar is drawn under the pointer");
      assert((await win.locator("[data-field=h]").inputValue()) === "844", "it says the viewport's height");
      await win.locator("[data-field=h]").fill("1300");
      await win.locator("[data-field=h]").press("Enter");
      await eventually("the frame is 1300 high", async () => Math.abs((await pf.locator("iframe[data-buffer=shown]").evaluate((e) => e.getBoundingClientRect().height / (e.getBoundingClientRect().width / e.offsetWidth))) - 1300) <= 3, 5_000);
      // The corner drags it; the page takes the new viewport when the drag ends.
      await pf.locator("[data-action=resize]").scrollIntoViewIfNeeded();
      const grip = await pf.locator("[data-action=resize]").boundingBox();
      await page.mouse.move(grip.x + 9, grip.y + 9);
      await page.mouse.down();
      await page.mouse.move(grip.x + 9 + 120, grip.y + 9 + 60, { steps: 4 });
      await page.mouse.up();
      await eventually("the drag set both", async () => (await win.locator("[data-field=w]").inputValue()) === "510" && (await win.locator("[data-field=h]").inputValue()) === "1360", 5_000);
      await eventually("the page sees its new width", async () => (await (await inner(page, S, 0)).evaluate(() => window.innerWidth).catch(() => 0)) === 510, 5_000);
      await win.locator("[data-action=reset-size]").click();
      await eventually("reset: the size the body names", async () => (await win.locator("[data-field=h]").inputValue()) === "844" && (await win.locator("[data-field=w]").inputValue()) === "390", 5_000);
    } finally {
      await context.close();
    }
  });

  // COMPS-24: reload — the frame is thrown away and the same page drawn again from its first moment, at the size it had.
  await test("a_mockup_reloads", async () => {
    const { context, page } = await openPage(`#/ticket/${tid}`);
    try {
      const S = "[data-surface=ticket-page]";
      await drawn(page, S, 3);
      await phoneOnly(page, S);
      const pf = page.locator(`${S} ${PF}[data-kind=page]`).first();
      await (await inner(page, S, 0)).evaluate(() => { window.__before = true; });
      await pf.hover();
      await pf.locator("[data-field=window] [data-action=reload]").click();
      await eventually("a new page, drawn", async () => (await pf.getAttribute("data-state")) === "drawn" && (await (await inner(page, S, 0)).evaluate(() => window.__before === undefined && document.readyState === "complete").catch(() => false)), 8_000);
      assert((await pf.locator("iframe[data-buffer=shown]").count()) === 1, "one frame, not two");
      assert((await pf.locator("[data-field=w]").inputValue()) === "390" && (await pf.locator("[data-field=h]").inputValue()) === "844", "at the size it had");
    } finally {
      await context.close();
    }
  });

  // COMPS-20: every size side by side at one scale, and a mockup alone over the whole screen.
  await test("a_mockup_side_by_side_and_full_screen", async () => {
    const { context, page } = await openPage(`#/ticket/${tid}`);
    try {
      const S = "[data-surface=ticket-page]";
      await drawn(page, S, 3);
      const pf = page.locator(`${S} ${PF}[data-kind=page]`).first();
      await eventually("comparison opens by default", async () => (await pf.locator("[data-action=side]").getAttribute("aria-pressed")) === "true");
      await eventually("a pane a size, each drawn", async () => (await pf.locator(`[data-field=side] ${PF}[data-state=drawn]`).count()) === 2, 8_000);
      const panes = await pf.locator(`[data-field=side] ${PF}`).evaluateAll((els) => els.map((e) => { const b = e.querySelector(".pf-box").getBoundingClientRect(), f = e.querySelector("iframe"); return { dev: e.dataset.device, w: b.width, h: b.height, k: f.getBoundingClientRect().width / f.offsetWidth }; }));
      const row = await pf.locator("[data-field=side]").evaluate((e) => e.getBoundingClientRect().width);
      assert(panes[0].dev === "phone" && panes[1].dev === "screen", `a phone beside a screen: ${JSON.stringify(panes)}`);
      assert(panes[0].w + panes[1].w <= row + 1 && Math.abs(panes[0].k - panes[1].k) < 0.02, `both in the row, at one scale: ${JSON.stringify(panes)} in ${row}`);
      assert(Math.abs(panes[0].h / panes[0].w - (844 + 2 * 15.67) / (390 + 2 * (15.83 + 4))) < 0.03, `the phone keeps its shape, the iPhone 18 Pro's: ${JSON.stringify(panes[0])}`);
      await pf.locator("[data-action=side]").click();
      await eventually("one frame again", async () => (await pf.locator(`[data-field=side]`).count()) === 0 && (await pf.locator("iframe[data-buffer=shown]").count()) === 1, 8_000);
      // Full screen: the page alone at the screen's size; Escape returns.
      await pf.hover();
      await pf.locator("[data-action=full]").click();
      const vp = page.viewportSize();
      await eventually("the page fills the screen", async () => { const b = await pf.locator(".pf-box").boundingBox(); return !!b && b.x === 0 && b.y === 0 && Math.abs(b.width - vp.width) <= 1 && Math.abs(b.height - vp.height) <= 1; }, 8_000);
      await eventually("and sees the screen's width", async () => (await (await inner(page, S, 0)).evaluate(() => window.innerWidth).catch(() => 0)) === vp.width, 8_000);
      assert((await pf.getAttribute("data-device")) === null, "no device around it");
      await pf.locator("[data-action=close-full]").click();
      await eventually("back in its phone", async () => (await pf.getAttribute("data-device")) === "phone" && (await pf.locator("[data-field=w]").inputValue()) === "390", 8_000);
    } finally {
      await context.close();
    }
  });

  // COMPS-21: several pages in one mockup, a link turning to another inside the same frame.
  await test("a_mockup_of_several_pages_links_inside_one_frame", async () => {
    const pg = (name, to) => `<!-- page: ${name} -->\n<!doctype html><html><head><title>${name}</title></head><body><h1 id="here">${name}</h1><a id="go" href="page:${to}">to ${to}</a><script>document.body.dataset.ran = "yes";</scr` + `ipt></body></html>`;
    const mid = made("two pages", "A site of two pages.\n\n```mockup widths=390x500 title=\"Two pages\"\n" + pg("home", "about") + "\n" + pg("about", "home") + "\n```\n", root);
    const { context, page } = await openPage(`#/ticket/${mid}`);
    try {
      const S = "[data-surface=ticket-page]";
      await drawn(page, S, 1);
      const pf = page.locator(`${S} ${PF}[data-kind=page]`).first();
      assert(JSON.stringify(await pf.locator("[data-action=page]").evaluateAll((b) => b.map((e) => e.dataset.page))) === '["home","about"]', "a button a page");
      const here = async () => { const outer = await inner(page, S, 0); const f = outer?.childFrames()[0]; return f ? await f.locator("#here").textContent({ timeout: 500 }).catch(() => null) : null; };
      await eventually("it opens on the first page", async () => (await here()) === "home", 8_000);
      const current = () => pf.locator("[data-action=page][aria-pressed=true]").getAttribute("data-page");
      assert((await current()) === "home", "first page is selected");
      const shown = await pf.locator("iframe[data-buffer=shown]").elementHandle();
      await (await inner(page, S, 0)).childFrames()[0].locator("#go").click();
      await eventually("the link turned the page", async () => (await here()) === "about" && (await current()) === "about", 8_000);
      assert((await pf.locator("iframe[data-buffer=shown]").evaluate((e, was) => e === was, shown)), "in the same frame");
      assert((await (await inner(page, S, 0)).childFrames()[0].evaluate(() => document.body.dataset.ran)) === "yes", "the page's script ran");
      await (await inner(page, S, 0)).childFrames()[0].locator("#go").click();
      await eventually("and back", async () => (await here()) === "home", 8_000);
      await pf.locator("[data-action=page][data-page=about]").click();
      await eventually("the head opens a page", async () => (await here()) === "about" && (await current()) === "about", 8_000);
    } finally {
      await context.close();
    }
  });

  await test("a_selected_mockup_variant_is_marked_and_drawn_in_both_devices", async () => {
    const body = '<m-mockup variants widths="390,1280">\n<!-- page: Tray -->\n<h1>Tray</h1>\n<!-- page: Pill -->\n<h1>Pill</h1>\n</m-mockup>';
    const id = made("two dock variants", body, root);
    const { context, page } = await openPage(`#/ticket/${id}`);
    try {
      const group = page.getByRole("group", { name: "Variant", exact: true });
      const frame = page.locator("[data-field=side] iframe[data-buffer=shown]");
      for (const name of ["Tray", "Pill"]) {
        if (name === "Pill") await group.getByRole("button", { name, exact: true }).click();
        assert(await group.getByRole("button", { pressed: true }).getAttribute("data-page") === name, "selected variant");
        await eventually("both devices show " + name, async () => (await frame.count()) === 2 &&
          (await Promise.all([0, 1].map(i => frame.nth(i).contentFrame().getByRole("heading", { name, exact: true }).isVisible()))).every(Boolean));
      }
      assert((await page.locator("[data-field=side] .pf-win [data-action=resize]").count()) === 2 &&
        (await page.locator("[data-field=side] .pf-box [data-action=resize]").count()) === 0, "resize controls sit outside both preview screens");
    } finally { await context.close(); }
  });

  await test("a_whole_page_body_is_one_frame", async () => {
    const { context, page } = await openPage(`#/ticket/${wid}`);
    const S = "[data-surface=ticket-page]";
    try {
      await drawn(page, S, 1);
      await phoneOnly(page, S);
      const f = await page.locator(`${S} ${PF}`).evaluateAll((els) => els.map((e) => ({ label: e.querySelector("[data-field=label]")?.textContent, widths: [...e.querySelectorAll("[data-action=width]")].map((b) => b.dataset.width), h: e.querySelector("iframe").getBoundingClientRect().height })));
      assert(f.length === 1 && f[0].label === "A whole page" && JSON.stringify(f[0].widths) === '["390","768","1440"]', `one frame, its title and widths: ${JSON.stringify(f)}`);
      const fr = await inner(page, S, 0);
      assert((await fr.locator("#ran").textContent()) === "whole, run", "its script ran");
      // COMPS-17: it names widths, so it is a device — a phone's screen at its first, the 1,400px page scrolling inside.
      assert(Math.abs(f[0].h - 844) <= 2, `a phone's screen at 390, the page scrolling inside: ${f[0].h}`);
    } finally {
      await context.close();
    }
  });

  // COMPS-27: a phone's width is drawn in a real phone — the newest iPhone, unless the mockup names another or the bar chooses one.
  await test("a_phone_mockup_is_drawn_in_a_real_phone", async () => {
    const body = '<m-mockup widths="390" label="in a phone"><!doctype html><title>p</title><p id="p">a page</p></m-mockup>\n\n'
      + '<m-mockup widths="412" device="Pixel 10" color="indigo" label="in a pixel"><!doctype html><title>q</title><p>another</p></m-mockup>';
    const id = made("phones", body, root);
    const { context, page } = await openPage(`#/ticket/${id}`);
    try {
      const S = "[data-surface=ticket-page]";
      await drawn(page, S, 2);
      const first = page.locator(`${S} ${PF}[data-mockup]`).nth(0), second = page.locator(`${S} ${PF}[data-mockup]`).nth(1);
      /** A phone as drawn: its art's class, its body, screen and frame in the page's own pixels, whether its island shows. */
      const shape = (pf) => pf.locator("[data-surface=phone-frame]").evaluate((e) => {
        const f = e.shadowRoot?.querySelector(".mockframe");
        if (!f) return null;
        const k = f.getBoundingClientRect().width / f.offsetWidth, size = (x) => { const b = x.getBoundingClientRect(); return [b.width / k, b.height / k]; };
        const island = f.querySelector(":scope > .dynamic-island");
        return { id: e.dataset.phone, art: e.dataset.art, cls: f.className, body: size(f), screen: size(f.querySelector(".screen")), frame: size(e.querySelector("iframe")), island: !island.hidden && island.getBoundingClientRect().width > 0 };
      });
      const near = (a, b) => Math.abs(a - b) < 1;
      // With no phone named: the newest iPhone, the page its screen.
      await eventually("the phone's art is drawn", async () => (await shape(first))?.art === "");
      const a = await shape(first);
      assert((await first.getAttribute("data-device")) === "phone" && (await first.getAttribute("data-phone")) === "iphone-18-pro" && a.id === "iphone-18-pro" && a.cls === "mockframe iphone18pro silver", `the newest iPhone by default: ${JSON.stringify(a)}`);
      assert(near(a.screen[0], 390) && near(a.screen[1], 844) && near(a.frame[0], 390) && near(a.frame[1], 844) && near(a.body[0], 390 + 2 * 15.83) && near(a.body[1], 844 + 2 * 15.67) && a.island, `the page is its screen, its bezel around it: ${JSON.stringify(a)}`);
      assert((await (await inner(page, S, 0)).evaluate(() => window.innerWidth)) === 390, "the page sees the screen's width");
      // Named by the mockup: another maker's, in the colour it names.
      const b = await shape(second);
      assert((await second.getAttribute("data-phone")) === "pixel-10" && b.cls === "mockframe pixel10 indigo" && !b.island && near(b.screen[0], 412) && near(b.body[0], 412 + 2 * 21.5), `the phone the mockup names: ${JSON.stringify(b)}`);
      // Chosen in the bar: the page stays as it was, in another phone.
      await (await inner(page, S, 0)).evaluate(() => { window.__kept = true; });
      await first.hover();
      assert(JSON.stringify(await first.locator("[data-field=phone] option").evaluateAll((o) => o.map((e) => e.value))) === '["iphone-18-pro","iphone-17","pixel-10","galaxy-s25"]', "the bar offers every phone, the newest iPhone first");
      await first.locator("[data-field=phone]").selectOption("galaxy-s25");
      await eventually("the Galaxy", async () => (await first.getAttribute("data-phone")) === "galaxy-s25" && (await shape(first)).cls === "mockframe galaxy-s25 silver-shadow");
      assert((await (await inner(page, S, 0)).evaluate(() => window.__kept)) === true, "the page was not loaded again");
      // Full screen has no phone around it; back, it is in its phone again.
      await first.hover();
      await first.locator("[data-action=full]").click();
      await eventually("no phone at full screen", async () => (await first.getAttribute("data-phone")) === null && (await first.locator("[data-surface=phone-frame]").getAttribute("data-art")) === null);
      await first.locator("[data-action=close-full]").click();
      await eventually("in its phone again", async () => (await first.getAttribute("data-phone")) === "galaxy-s25" && (await shape(first))?.art === "");
    } finally {
      await context.close();
    }
  });

  // COMPS-26: a mockup as a site — the page alone in the tab, at an address of its own.
  await test("a_mockup_opens_as_a_site_at_an_address_of_its_own", async () => {
    // The address is the link: opened with `?site`, the page fills the tab from the start.
    const { context, page } = await openPage(`#/ticket/${wid}?site`);
    const S = "[data-surface=ticket-page]";
    try {
      const pf = page.locator(`${S} ${PF}[data-mockup]`).first();
      const vp = page.viewportSize();
      const fills = async () => { const b = await pf.locator(".pf-box").first().boundingBox().catch(() => null); return !!b && b.x === 0 && b.y === 0 && Math.abs(b.width - vp.width) <= 1 && Math.abs(b.height - vp.height) <= 1; };
      const hash = () => page.evaluate(() => location.hash);
      const panes = () => pf.locator(`[data-field=side] ${PF}[data-state=drawn]`).count();
      await eventually("the page fills the tab", async () => (await pf.getAttribute("data-site")) === "" && await fills(), 15_000);
      await eventually("and sees the tab's width", async () => (await (await inner(page, S, 0)).evaluate(() => window.innerWidth).catch(() => 0)) === vp.width, 8_000);
      assert((await pf.locator(PF).count()) === 0 && (await pf.getAttribute("data-device")) === null, "one frame, in no device");
      assert((await (await inner(page, S, 0)).locator("#ran").textContent()) === "whole, run", "its script ran");
      assert((await page.title()) === "A whole page", `the tab is named for the page: ${await page.title()}`);
      assert(!(await page.evaluate(() => !!document.fullscreenElement)), "the browser's own full screen is not asked for");
      // Its two controls stand at the foot, clear of the page's own bar.
      const close = await pf.locator("[data-action=close-full]").boundingBox();
      assert(close && close.y > vp.height - 60, `close is at the foot: ${JSON.stringify(close)}`);
      // close returns to the ticket: the address loses `?site`, the sizes are side by side again.
      await pf.locator("[data-action=close-full]").click();
      await eventually("back on the ticket", async () => !(await hash()).includes("site") && (await pf.getAttribute("data-site")) === null && (await panes()) === 3, 8_000);
      assert((await page.title()) !== "A whole page", "the tab has the app's name again");
      // From a pane's bar, and back with the browser's Back.
      const pane = pf.locator(`[data-field=side] ${PF}`).first();
      await pane.hover();
      await pane.locator("[data-action=site]").click();
      await eventually("the address says it, and the page fills the tab", async () => (await hash()).endsWith("?site") && await fills(), 8_000);
      await page.goBack();
      await eventually("Back returns to the ticket", async () => (await pf.getAttribute("data-site")) === null && (await panes()) === 3, 8_000);
      // Another mockup's number opens nothing here.
      await page.evaluate(() => { location.hash += "?site=2"; });
      await sleep(500);
      assert((await pf.getAttribute("data-site")) === null && (await pf.locator("[data-field=side]").count()) === 1, "?site=2 is not this page's one mockup");
    } finally {
      await context.close();
    }
  });

  // COMPS-28 (the owner: "esc should take me back to the ticket if I loaded it from the ticket. generally it
  // should load in the previous page but should have a way to go into the ticket from it"): close and Escape
  // go back to the page the reader was on before the site, adding no step to the tab's history; Escape is heard
  // from inside the page; `[data-action=host]` opens the page the mockup is on.
  await test("leaving_a_site_goes_back_to_where_it_was_opened_from", async () => {
    const { context, page } = await openPage("#/board");
    const S = "[data-surface=ticket-page]";
    try {
      const pf = page.locator(`${S} ${PF}[data-mockup]`).first();
      const vp = page.viewportSize();
      const hash = () => page.evaluate(() => location.hash);
      const go = (h) => page.evaluate((x) => { location.hash = x; }, h);
      const panes = () => pf.locator(`[data-field=side] ${PF}[data-state=drawn]`).count();
      const onBoard = (what) => eventually(what, async () => (await page.locator("[data-board-layout]").count()) === 1 && (await page.locator(S).count()) === 0 && !(await hash()).includes("site"), 10_000);
      const onTicket = (what) => eventually(what, async () => !(await hash()).includes("site") && (await pf.getAttribute("data-site")) === null && (await panes()) === 3, 10_000).catch(async (e) => { throw new Error(`${e.message}; at ${await hash()}, site ${await pf.getAttribute("data-site", { timeout: 500 }).catch(() => "?")}, panes ${await pf.locator(`[data-field=side] ${PF}`).evaluateAll((l) => l.map((x) => x.getAttribute("data-state")).join(",")).catch(() => "?")}, ticket pages ${await page.locator(S).count()}`); });
      const isSite = (what) => eventually(what, async () => (await hash()).includes("?site") && (await pf.getAttribute("data-site")) === "", 15_000);
      const asSite = async () => { const pane = pf.locator(`[data-field=side] ${PF}`).first(); await pane.hover(); await pane.locator("[data-action=site]").click(); await isSite("the site is open"); };
      await onBoard("the board draws");
      // Opened from the ticket: Escape is back on the ticket, and Back from there is the board, not the site.
      await go(`#/ticket/${wid}`);
      await onTicket("the ticket draws its mockup");
      await asSite();
      await page.keyboard.press("Escape");
      await onTicket("Escape is back on the ticket");
      await page.goBack();
      await onBoard("Back from the ticket is the board: leaving the site added no step");
      // Followed from another page: close is back on that page.
      await go(`#/ticket/${wid}?site`);
      await isSite("the address followed from the board opens the site");
      await pf.locator("[data-action=close-full]").click();
      await onBoard("close is back on the board it was followed from");
      // Escape pressed inside the page is heard.
      await go(`#/ticket/${wid}`);
      await onTicket("the ticket again");
      await asSite();
      const within = await inner(page, S, 0);
      await within.locator("#ran").click();
      await eventually("the caret is inside the page", async () => page.evaluate(() => document.activeElement?.tagName === "IFRAME"), 5_000);
      await page.keyboard.press("Escape");
      await onTicket("Escape pressed inside the page leaves the site");
      // The third control, at the foot, opens the page the mockup is on; that is a step forward.
      await asSite();
      const host = pf.locator("[data-action=host]");
      assert((await host.textContent()) === "ticket", `the control is named for what holds the page: ${await host.textContent()}`);
      const [hb, rb] = [await host.boundingBox(), await pf.locator("[data-action=reload].pf-close").boundingBox()];
      assert(hb && rb && hb.y > vp.height - 60 && hb.x + hb.width <= rb.x, `it stands at the foot, left of reload: ${JSON.stringify([hb, rb])}`);
      if (process.env.SITE_SHOTS) { await host.hover(); await page.screenshot({ path: `${process.env.SITE_SHOTS}/site-foot.png` }); }
      await host.click();
      await onTicket("the ticket the mockup is in");
      await page.goBack();
      await isSite("Back from there is the site again");
      await page.keyboard.press("Escape");
      await onTicket("and Escape leaves it for the ticket it was opened from");
    } finally {
      await context.close();
    }
    // A page that takes Escape for itself keeps the site.
    const KEEPS = `<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><meta name="menger-view" content="mockup"><title>Keeps Escape</title></head>\n<body><p id="said">no key yet</p><script>addEventListener("keydown", function (e) { if (e.key === "Escape") { e.preventDefault(); document.getElementById("said").textContent = "kept"; } });</script></body></html>`;
    const kid = made("a page that keeps escape", KEEPS, root);
    const kept = await openPage(`#/ticket/${kid}?site`);
    try {
      const pf = kept.page.locator(`${S} ${PF}[data-mockup]`).first();
      await eventually("its site is open", async () => (await pf.getAttribute("data-site")) === "", 15_000);
      const within = await inner(kept.page, S, 0);
      await within.locator("#said").click();
      await kept.page.keyboard.press("Escape");
      await eventually("the page took the key", async () => (await within.locator("#said").textContent()) === "kept", 5_000);
      await sleep(500);
      assert((await pf.getAttribute("data-site")) === "", "a key the page took does not leave the site");
      // Nothing before it: close goes to the ticket the mockup is in.
      await pf.locator("[data-action=close-full]").click();
      await eventually("close, with no page before the site, is the ticket", async () => !(await kept.page.evaluate(() => location.hash)).includes("site") && (await pf.getAttribute("data-site")) === null, 8_000);
    } finally {
      await kept.context.close();
    }
  });

  await test("in_the_editor_a_page_is_a_widget_and_the_caret_shows_its_source", async () => {
    const { context, page } = await openPage(`#/edit/${tid}`);
    const S = "[data-surface=editor-screen]";
    try {
      // Tall, so CodeMirror draws every block at once (it draws its viewport and a margin).
      await page.setViewportSize({ width: 1440, height: 6000 });
      await eventually("the editor", async () => (await page.locator(`${BODYSEL} .cm-content`).count()) === 1, 10_000);
      await page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODYSEL);
      await drawn(page, S, 3);
      const f0 = await inner(page, S, 0);
      await eventually("the element's script ran in the editor", async () => (await f0.locator("#ran").textContent()) === "yes, at 390px", 8_000);
      await f0.locator("#more").click();
      assert((await f0.locator("#count").textContent()) === "1", "its controls work in the editor");
      const text = await page.evaluate((s) => document.querySelector(s).editorView.state.doc.toString(), BODYSEL);
      assert(text === BODY, "the document is the body, byte for byte");
      // The caret into the element's page: its source shows, the frame goes; out again: drawn again.
      const at = text.indexOf("Blank lines survive");
      await page.evaluate(({ s, at }) => { const v = document.querySelector(s).editorView; v.focus(); v.dispatch({ selection: { anchor: at }, scrollIntoView: true }); }, { s: BODYSEL, at });
      await eventually("the page's source shows", async () => page.evaluate(() => [...document.querySelectorAll(".cm-line")].some((l) => l.textContent.includes("Blank lines survive")) && [...document.querySelectorAll(".cm-line")].some((l) => l.textContent.startsWith("<m-mockup widths"))), 5_000);
      const frames = await page.locator(`${S} ${PF}[data-kind=page]`).count();
      assert(frames === 2, `the caret's page shows as source, the other two drawn (${frames})`);
      // Typing in it changes the page, and leaving draws the new one.
      await page.keyboard.type(" Edited.");
      const end = text.indexOf("The last paragraph");
      await page.evaluate(({ s, at }) => { const v = document.querySelector(s).editorView; v.dispatch({ selection: { anchor: at } }); }, { s: BODYSEL, at: end + 8 });
      await drawn(page, S, 3);
      const f0b = await inner(page, S, 0);
      await eventually("the edited page drawn", async () => (await f0b.locator("main .card").first().textContent()).includes("Edited."), 8_000);
      // A click on the frame's label enters its source; on the width switch it does not.
      await page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODYSEL);
      await sleep(200);
      await page.locator(`${S} ${PF} [data-action=width][data-width='1440']`).first().click();
      await eventually("1440 in the editor", async () => (await page.locator(`${S} ${PF}`).first().getAttribute("data-width")) === "1440", 5_000);
      await noSideways(page, "the editor at 1440");
    } finally {
      await context.close();
    }
  });

  for (const w of [390, 320]) await test(`at_${w}_a_page_fits_the_column`, async () => {
    for (const [route, S] of [[`#/ticket/${tid}`, "[data-surface=ticket-page]"], [`#/edit/${tid}`, "[data-surface=editor-screen]"], [`#/ticket/${wid}`, "[data-surface=ticket-page]"]]) {
      const { context, page } = await openPage(route);
      try {
        await page.setViewportSize({ width: w, height: 4000 });
        if (route.startsWith("#/edit/")) {
          await eventually("the editor", async () => (await page.locator(`${BODYSEL} .cm-content`).count()) === 1, 10_000);
          await page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODYSEL);
        }
        await drawn(page, S, route.includes(wid) ? 1 : 3);
        await sleep(300);
        await noSideways(page, `${route} at ${w}`);
        const fit = await page.locator(`${S} ${PF}[data-kind=page]`).evaluateAll((els) => els.map((e) => ({ col: e.querySelector(".pf-stage").getBoundingClientRect().width, box: e.querySelector(".pf-box").getBoundingClientRect().width, width: e.dataset.width })));
        for (const f of fit) assert(f.box <= f.col + 1, `${route} at ${w}: a frame fits its column: ${JSON.stringify(f)}`);
        const wide = route.includes(wid) ? { box: 0 } : fit.find((f) => f.width === "1440");
        assert(wide && wide.box < 400, `${route} at ${w}: a 1440 page scaled down: ${JSON.stringify(fit)}`);
      } finally {
        await context.close();
      }
    }
  });

  await test("a_body_holding_raw_html_is_one_frame_with_its_markdown_around_it", async () => {
    for (const [route, S] of [[`#/ticket/${rid}`, "[data-surface=ticket-page]"], [`#/edit/${rid}`, "[data-surface=editor-screen]"]]) {
      const { context, page } = await openPage(route);
      try {
        if (route.startsWith("#/edit/")) {
          await eventually("the editor", async () => (await page.locator(`${BODYSEL} .cm-content`).count()) === 1, 10_000);
          await page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODYSEL);
        }
        await eventually("the body framed", async () => (await page.locator(`${S} ${PF}[data-kind=body][data-state=drawn]`).count()) === 1, 15_000);
        assert((await page.locator(`${S} ${PF}`).count()) === 1, `${route}: one frame, the whole body`);
        const sandbox = await page.locator(`${S} ${PF} iframe`).getAttribute("sandbox");
        assert(sandbox === "allow-scripts allow-forms allow-popups allow-popups-to-escape-sandbox", `${route}: a body's sandbox, never same-origin: ${sandbox}`);
        const el = await page.locator(`${S} ${PF} iframe`).elementHandle();
        const fr = await el.contentFrame();
        await eventually("its script ran", async () => (await fr.locator("#n").getAttribute("data-ran")) === "yes", 5_000);
        await fr.locator("#b").click();
        // EDITOR-15, COMPS-2: the bridge reads as the reader; a write through it is refused, named; a diagram drawn inside.
        await eventually("the bridge answered", async () => (await fr.locator("#got").textContent()) !== "…" && (await fr.locator("#wrote").textContent()) !== "…", 8_000);
        const got = await fr.locator("#got").textContent(), wrote = await fr.locator("#wrote").textContent();
        assert(got === "read the kiln's frames", `${route}: plexus.call("tickets.get") read the root: ${got}`);
        assert(wrote.startsWith("refused: ") && wrote.includes("tickets.amend") && wrote.includes("uses"), `${route}: a write through the bridge is refused, named: ${wrote}`);
        assert((await sy("tickets", "get", "--id", root))[0]?.ticket?.body !== "overwritten", `${route}: nothing was written`);
        await eventually("the diagram drawn in the frame", async () => (await fr.locator(".m-diagram svg").count()) === 1, 10_000);
        assert((await fr.locator("code.language-mermaid").count()) === 0, `${route}: the fence is the diagram, not its source`);
        assert((await fr.locator("#n").textContent()) === "1", `${route}: an inline handler works`);
        const look = await fr.evaluate(() => ({
          strong: document.querySelector("strong")?.textContent, link: document.querySelector("a[href='https://example.com/away']")?.textContent,
          base: document.querySelector("base")?.getAttribute("target"), step: !!document.querySelector("m-step[status=Coding]"),
          ink: getComputedStyle(document.documentElement).getPropertyValue("--ink").trim(),
          cookie: (() => { try { return document.cookie; } catch (e) { return `refused:${e.name}`; } })(), demo: getComputedStyle(document.querySelector(".demo")).paddingTop,
        }));
        const appInk = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--ink").trim());
        assert(look.strong === "Markdown" && look.link === "a link" && look.base === "_blank" && look.step && look.demo === "8px", `${route}: markdown around the raw HTML, its own style kept: ${JSON.stringify(look)}`);
        assert(look.ink && look.ink === appInk, `${route}: the app's tokens in the frame (${look.ink} / ${appInk})`);
        assert(look.cookie.startsWith("refused"), `${route}: no cookie: ${look.cookie}`);
        // The nested page ran in its own frame inside.
        const kid = fr.childFrames()[0];
        assert(kid, `${route}: the page block is a nested frame`);
        await eventually("the nested page ran", async () => (await kid.locator("#nested").textContent()) === "nested, run", 5_000);
        // The theme flips: the frame takes the new tokens without a reload.
        const flipped = await page.evaluate(() => { const d = document.documentElement; const was = getComputedStyle(d).getPropertyValue("--bg").trim(); d.dataset.theme = d.dataset.theme === "dark" ? "light" : "dark"; return { was, now: getComputedStyle(d).getPropertyValue("--bg").trim() }; });
        assert(flipped.was !== flipped.now, `the app's theme flipped: ${JSON.stringify(flipped)}`);
        await eventually("the frame re-themed", async () => (await fr.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--bg").trim())) === flipped.now, 3_000);
        assert((await fr.locator("#n").textContent()) === "1", `${route}: re-themed in place, not reloaded`);
        if (route.startsWith("#/edit/")) {
          // One widget; the caret in it shows the body's source.
          await page.evaluate(({ s, at }) => { const v = document.querySelector(s).editorView; v.focus(); v.dispatch({ selection: { anchor: at } }); }, { s: BODYSEL, at: RAW.indexOf("Markdown") });
          await eventually("the source shows", async () => page.evaluate(() => [...document.querySelectorAll(".cm-line")].some((l) => l.textContent.includes('<button id="b"'))), 5_000);
          assert((await page.locator(`${S} ${PF}`).count()) === 0, "the caret's body is its source");
        } else {
          // A link opens a tab (its `<base target="_blank">`); the app stays where it is.
          await context.route("https://example.com/**", (r) => r.fulfill({ contentType: "text/html", body: "<p>away</p>" }));
          const [tab] = await Promise.all([context.waitForEvent("page", { timeout: 5000 }), fr.locator("a[href='https://example.com/away']").click()]);
          await tab.waitForLoadState().catch(() => {});
          assert(tab.url().startsWith("https://example.com/away"), `the link opened a tab: ${tab.url()}`);
          assert(new RegExp(`^#/(?:ticket/|edit/|t/[0-9a-z]{8}/)${rid}(?:-[a-z0-9-]*)?(?:/edit)?$`).test(new URL(page.url()).hash), `the app was not moved: ${page.url()}`);
          await tab.close();
          // An amend reloads it behind the one on screen: never no frame.
          sy("tickets", "amend", "--id", rid, "--body", file(rawBody.replace("The end.", "The end, amended.")));
          const seenShown = [];
          for (let k = 0; k < 30; k++) { seenShown.push(await page.locator(`${S} ${PF} iframe[data-buffer=shown]`).count()); await sleep(50); }
          assert(seenShown.every((c) => c === 1), `a frame on screen through the amend: ${seenShown}`);
          await eventually("the amended body drawn", async () => {
            const f = await (await page.locator(`${S} ${PF} iframe[data-buffer=shown]`).elementHandle()).contentFrame();
            return (await f.locator("body").textContent()).includes("The end, amended.");
          }, 8_000);
          sy("tickets", "amend", "--id", rid, "--body", file(rawBody));
        }
      } finally {
        await context.close();
      }
    }
  });

  // PAGES_SHOTS=DIR: the ticket page with its frames, and the raw body, at 390 and 1440, light and dark.
  if (process.env.PAGES_SHOTS) await test("shots", async () => {
    for (const [name, id, n] of [["forms", tid, 3], ["raw", rid, 0]]) for (const w of [390, 1440]) for (const theme of ["light", "dark"]) {
      const { context, page } = await openPage(`#/ticket/${id}`);
      const S = "[data-surface=ticket-page]";
      try {
        await page.setViewportSize({ width: w, height: w < 641 ? 844 : 900 });
        await page.evaluate((th) => (document.documentElement.dataset.theme = th), theme);
        if (n) await drawn(page, S, n); else await eventually("framed", async () => (await page.locator(`${S} ${PF}[data-state=drawn]`).count()) === 1, 15_000);
        await page.locator(`${S} ${PF}`).first().evaluate((e) => e.scrollIntoView({ block: "start" }));
        await page.evaluate(() => window.scrollBy(0, -60));
        await sleep(500);
        await page.screenshot({ path: path.join(process.env.PAGES_SHOTS, `frames-${name}-${w}-${theme}.png`) });
      } finally {
        await context.close();
      }
    }
  });

  // FRAMES_REAL=DIR: real bodies, as stored, kept outside the repository.
  const real = process.env.FRAMES_REAL;
  if (real) for (const name of fs.readdirSync(real).filter((f) => f.endsWith(".md")).sort()) await test(`a_real_body_draws_its_pages_${name.replace(/\W+/g, "_")}`, async () => {
    const src = fs.readFileSync(path.join(real, name), "utf8");
    const id = made(`real ${name}`, src, root);
    for (const [route, S, width] of [[`#/ticket/${id}`, "[data-surface=ticket-page]", 1440], [`#/ticket/${id}`, "[data-surface=ticket-page]", 390], [`#/edit/${id}`, "[data-surface=editor-screen]", 390]]) {
      const { context, page } = await openPage(route);
      try {
        await page.setViewportSize({ width, height: 4000 });
        if (route.startsWith("#/edit/")) {
          await eventually("the editor", async () => (await page.locator(`${BODYSEL} .cm-content`).count()) === 1, 10_000);
          await page.evaluate((s) => document.querySelector(s).editorView.contentDOM.blur(), BODYSEL);
        }
        await eventually(`${name}: a frame`, async () => (await page.locator(`${S} ${PF}[data-kind=page]`).count()) >= 1, 15_000);
        const total = await page.locator(`${S} ${PF}[data-kind=page]`).count();
        await drawn(page, S, total);
        await sleep(300);
        await noSideways(page, `${name} ${route} at ${width}`);
        console.log(`    ${name}: ${total} page(s) drawn on ${route} at ${width}`);
      } finally {
        await context.close();
      }
    }
  });
};

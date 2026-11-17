// STUDIO-37: a component's drafts — `<ui-variants of tag ticket input widths>` in
// a ticket's body (ui/src/ui-variants.svelte), drawn natively by its tag. Two
// drafts of `app-top` are kept on the throwaway as an agent keeps them: the
// app's bundle built with app-top changed (each visibly its own: a line of
// its own in its own colour), pushed not live (`ui push --live false`) and
// tagged `variant` and the ticket's id (`ui tag`). The view draws the live
// app-top first, then the drafts oldest to newest, each in a frame of its
// own (plexus-ui's `bus.frame`, by the version's hash) at 1440 and 390,
// named; a version tagged while the page is open appears; *try in the app*
// previews the draft (`ui.preview`) and *stop* clears it; a viewer sees every
// draft and *try* disabled, saying whose it is; *choose this* and both asks
// answer the ticket's text input (read back, and an agent's `await_reply`
// returns); a tag nothing holds says so with the live one drawn; at 390 wide
// nothing scrolls sideways. Run alone by
// `node tests/pages_browser.mjs --group variants`.
//
// Marks: `[data-surface=ui-variants]`, a version `[data-variant=<hash>]`
// (`[data-live]`, `[data-field=label|kept|about|whose]`), a frame's pane
// `[data-width][data-state=loading|drawn|failed][data-scale]`, the actions
// `[data-action=try|stop|choose|ask|another]`, an answer `[data-said]`, a
// refusal `[data-refused]`, `[data-empty]`.
import { spawn } from "node:child_process";
import { makeKey, sessionCookies, writeSession } from "../../scripts/throwaway-login.mjs";
import { TOOL, bundle, run, sentCalls } from "../../scripts/ui-throwaway.mjs";

const EPIC = "VARS";
const INPUT = "topbar-say";

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, marked, sameDocument, sy, server, session, v1, v2, fs, path } = ctx;
  const work = path.dirname(session);
  const ok = (events, type) => events.find((e) => e.type === type);
  const text = async (loc) => String(await loc.first().textContent({ timeout: 1000 })).trim();

  /** The app's bundle with app-top drawing one line more, `mark` its own words and colour: a draft. */
  const draftBundle = (name, mark, colour) =>
    bundle(work, name, {
      engine: v1.engine,
      edit: (ui) => fs.appendFileSync(path.join(ui, "src", "app-top.svelte"), `\n<p class="vx-draft" data-vx="${mark}" style="margin:0;padding:6px 12px;background:${colour};color:#fff">draft ${mark}</p>\n`),
    });
  /** A bundle kept and made live by nothing (`ui push --live false`): its version. */
  function keep(b) {
    const stem = b.tar.replace(/\.tar$/, "");
    fs.writeFileSync(`${stem}.b64`, fs.readFileSync(b.tar).toString("base64"));
    fs.writeFileSync(`${stem}.sig`, run(TOOL, ["sign", path.join(work, "signer.key"), b.tar]).trim());
    fs.writeFileSync(`${stem}.manifest.json`, b.manifest);
    const [a] = sy("ui", "push", "--bundle", `@${stem}.b64`, "--manifest", `@${stem}.manifest.json`, "--signature", `@${stem}.sig`, "--live", "false");
    assert(a?.type === "pushed" && a.live === false && a.version === b.version, `kept, not live: ${JSON.stringify(a)}`);
    return a.version;
  }
  const liveNow = () => sy("ui", "versions", "--live", "true").find((e) => e.type === "version")?.hash;

  // The ticket the drafts belong to: its body declares the text input and places the view.
  const created = (out) => {
    const c = out.find((e) => e.type === "created");
    if (!c) throw new Error(`create: ${JSON.stringify(out)}`);
    return c.ticket.id;
  };
  const root = created(sy("tickets", "create", "--epic", EPIC, "--kind", "scope", "--title", "the drafts"));
  const withBody = (title, body) => {
    const id = created(sy("tickets", "create", "--epic", EPIC, "--parent", root, "--title", title));
    const file = path.join(work, `variants-${id}.md`);
    fs.writeFileSync(file, body(id));
    const a = sy("tickets", "amend", "--id", id, "--body", `@${file}`);
    assert(!a.some((e) => e.type === "error"), `amend ${id}: ${JSON.stringify(a)}`);
    return id;
  };
  const viewOf = (id, tag = id) => `The top bar, three ways.

<m-input id="${INPUT}" kind="text"><m-question>Which top bar, or what else?</m-question></m-input>

<ui-variants of="app-top" tag="${tag}" ticket="${id}" input="${INPUT}" widths="1440 390"></ui-variants>
`;
  const id = withBody("the top bar's drafts", (x) => viewOf(x));
  const tag = id.toLowerCase();

  const a = draftBundle("vx-a", "a", "#2a6f4f");
  const va = keep(a);
  await sleep(1100); // pushed_at is in seconds: the second kept a second later, so the order is theirs
  const b = draftBundle("vx-b", "b", "#8a2b62");
  const vb = keep(b);
  assert(liveNow() === v2.version, "v2 stays live");
  assert(ok(sy("ui", "tag", "--version", va, "--label", "quiet bar", "--tags", `variant,${tag}`), "tagged"), "draft a tagged");
  assert(ok(sy("ui", "tag", "--version", vb, "--label", "loud bar", "--tags", `variant,${tag}`), "tagged"), "draft b tagged");

  const view = (page) => page.locator("[data-surface=ui-variants]");
  const variants = (page) => view(page).locator("[data-variant]");
  const drawnPanes = async (page, hash) => view(page).locator(`[data-variant="${hash}"] [data-width][data-state=drawn]`).count();
  /** The frame on screen in `hash`'s pane at `w`: its Frame. */
  const frameOf = async (page, hash, w) => (await view(page).locator(`[data-variant="${hash}"] [data-width="${w}"] iframe[data-buffer=shown]`).elementHandle({ timeout: 2000 })).contentFrame();
  const allDrawn = (page, hashes) => eventually(`every pane drawn: ${hashes.map((h) => h.slice(0, 8)).join(", ")}`, async () => {
    for (const h of hashes) if ((await drawnPanes(page, h)) !== 2) return false;
    return true;
  }, 30_000);
  const inputNow = () => sy("tickets", "inputs", "list", "--ticket", id).map((e) => e.input ?? e).find((i) => i?.id === INPUT);

  /** A session of another key: `{ token, principal }`, `role` granted on `*`. */
  async function another(name, role) {
    const keyFile = path.join(work, `${name}.key`);
    const principal = makeKey(keyFile);
    const g = sy("members", "grant", "--principal", principal, "--scope", "*", "--role", role);
    assert(ok(g, "grant"), `${role} granted to ${name}: ${JSON.stringify(g)}`);
    const s = await writeSession(`ws://127.0.0.1:${server.ws}`, keyFile, path.join(work, `${name}.session`), name);
    return { token: s.token, principal };
  }

  await test("the_live_one_and_two_drafts_each_at_two_widths_named_and_their_own", async () => {
    const { page, context } = await openPage(`#/ticket/${id}`);
    try {
      await eventually("three versions", async () => (await variants(page).count()) === 3, 15_000);
      const order = await variants(page).evaluateAll((els) => els.map((e) => [e.getAttribute("data-variant"), e.getAttribute("data-live")]));
      assert(JSON.stringify(order) === JSON.stringify([[v2.version, "true"], [va, "false"], [vb, "false"]]), `the live one, then the drafts oldest first: ${JSON.stringify(order)}`);
      const names = await view(page).locator("[data-variant] [data-field=label]").allTextContents();
      assert(JSON.stringify(names.map((n) => n.trim())) === JSON.stringify(["live", "quiet bar", "loud bar"]), `each named: ${JSON.stringify(names)}`);
      assert((await text(view(page).locator(`[data-variant="${va}"] [data-field=kept]`))).startsWith("kept "), "when it was kept, said");
      await allDrawn(page, [v2.version, va, vb]);
      for (const [h, mark] of [[v2.version, null], [va, "a"], [vb, "b"]]) {
        for (const w of [1440, 390]) {
          const f = await frameOf(page, h, w);
          await eventually(`${h.slice(0, 8)} at ${w}: app-top drawn in its frame`, async () => (await f.locator("app-top").count()) === 1, 15_000);
          const own = await f.locator(".vx-draft").evaluateAll((els) => els.map((e) => e.getAttribute("data-vx")));
          assert(JSON.stringify(own) === JSON.stringify(mark ? [mark] : []), `${h.slice(0, 8)} at ${w} draws its own version: ${JSON.stringify(own)}`);
          const inner = await f.evaluate(() => document.documentElement.clientWidth);
          assert(inner === w, `${h.slice(0, 8)} drawn ${w} wide: ${inner}`);
        }
      }
      // The two drafts look different: their own colour, in their own frame.
      const colours = [];
      for (const h of [va, vb]) colours.push(await (await frameOf(page, h, 1440)).locator(".vx-draft").evaluate((e) => getComputedStyle(e).backgroundColor));
      assert(colours[0] !== colours[1], `visibly different: ${JSON.stringify(colours)}`);
      // 1440 is wider than its pane: scaled down to fit, the box inside the pane.
      const wide = view(page).locator(`[data-variant="${va}"] [data-width="1440"]`);
      const scale = Number(await wide.getAttribute("data-scale"));
      assert(scale > 0 && scale < 1, `1440 scaled to its pane: ${scale}`);
      const fits = await wide.evaluate((p) => p.querySelector(".box").getBoundingClientRect().width <= p.getBoundingClientRect().width + 1);
      assert(fits, "the scaled box fits its pane");
      // No draft's code in the page: the page's own app-top is the live one, alone.
      assert((await page.locator(".vx-draft").count()) === 0, "no draft drawn in the page itself");
    } finally {
      await context.close();
    }
  });

  await test("a_version_tagged_while_the_page_is_open_appears", async () => {
    const { page, context } = await openPage(`#/ticket/${id}`);
    try {
      await eventually("three versions", async () => (await variants(page).count()) === 3, 15_000);
      const origin = await marked(page);
      assert(ok(sy("ui", "tag", "--version", v1.version, "--label", "the older app", "--tags", `variant,${tag}`), "tagged"), "v1 tagged");
      await eventually("v1 appears", async () => (await view(page).locator(`[data-variant="${v1.version}"]`).count()) === 1, 10_000);
      assert((await text(view(page).locator(`[data-variant="${v1.version}"] [data-field=label]`))) === "the older app", "named");
      await allDrawn(page, [v1.version]);
      // Taken off, it goes.
      sy("ui", "tag", "--version", v1.version, "--untag", "variant");
      await eventually("v1 goes", async () => (await view(page).locator(`[data-variant="${v1.version}"]`).count()) === 0, 10_000);
      await sameDocument(page, origin, "the tags");
    } finally {
      await context.close();
      sy("ui", "tag", "--version", v1.version, "--untag", `variant,${tag}`, "--label", "");
    }
  });

  await test("try_in_the_app_previews_the_draft_and_stop_clears_it", async () => {
    const { page, context } = await openPage(`#/ticket/${id}`);
    const served = () => page.evaluate(() => fetch("/app/").then((r) => r.text()));
    try {
      const row = view(page).locator(`[data-variant="${va}"]`);
      await eventually("try offered", async () => (await row.locator("[data-action=try]:not([disabled])").count()) === 1, 15_000);
      await row.locator("[data-action=try]").click();
      await eventually("the link to /app/", async () => (await row.locator("[data-said=try] a[href='/app/']").count()) === 1, 5_000);
      const calls = (await sentCalls(page)).filter((c) => c.method === "ui.preview");
      assert(calls.length === 1 && calls[0].params.version === va, `ui.preview with the draft's version: ${JSON.stringify(calls)}`);
      await eventually("/app/ serves the draft to the owner", async () => (await served()).includes(va), 5_000);
      assert(liveNow() === v2.version, "nobody else's app: the pointer stays");
      await row.locator("[data-action=stop]").click();
      await eventually("stopped", async () => (await row.locator("[data-said=stopped]").count()) === 1, 5_000);
      const after = (await sentCalls(page)).filter((c) => c.method === "ui.preview");
      assert(after.length === 2 && Object.keys(after[1].params).length === 0, `stop clears it: ${JSON.stringify(after)}`);
      await eventually("/app/ serves the live one again", async () => (await served()).includes(v2.version), 5_000);
    } finally {
      await context.close();
      sy("ui", "preview");
    }
  });

  await test("a_viewer_sees_every_draft_and_try_says_whose", async () => {
    const viewer = await another("vx-viewer", "viewer");
    const { page, context } = await openPage("", { signedIn: false });
    try {
      await context.clearCookies();
      await context.addCookies(sessionCookies(server.origin, viewer.token));
      await page.goto(`${server.origin}/app/#/ticket/${id}`);
      await eventually("three versions", async () => (await variants(page).count()) === 3, 15_000);
      await allDrawn(page, [v2.version, va, vb]);
      for (const h of [va, vb]) {
        const row = view(page).locator(`[data-variant="${h}"]`);
        await eventually("try disabled", async () => (await row.locator("[data-action=try][disabled]").count()) === 1, 5_000);
        await eventually("whose it is, said", async () => /admin/.test(await text(row.locator("[data-field=whose]")).catch(() => "")), 5_000);
        assert(/admin/.test(await row.locator("[data-action=try]").getAttribute("title")), "and on the button");
      }
    } finally {
      await context.close();
      sy("members", "revoke", "--principal", viewer.principal, "--scope", "*");
    }
  });

  await test("choose_and_both_asks_answer_the_tickets_input", async () => {
    // An agent waiting on the input hears the first answer.
    const waiting = spawn("synapse", ["--no-hold", "--token-file", session, "-j", "-P", String(server.ws), "menger", "tickets", "await_reply", "--id", id, "--input", INPUT, "--timeout-minutes", "2"],
      { env: { ...process.env, XDG_CACHE_HOME: path.join(server.work, "cache") }, stdio: ["ignore", "pipe", "pipe"] });
    let heard = "";
    waiting.stdout.on("data", (d) => (heard += d));
    const ended = new Promise((r) => waiting.on("exit", r));
    const { page, context } = await openPage(`#/ticket/${id}`);
    try {
      await sleep(1500); // the wait is open before the answer
      const rowB = view(page).locator(`[data-variant="${vb}"]`);
      await eventually("choose offered", async () => (await rowB.locator("[data-action=choose]").count()) === 1, 15_000);
      await rowB.locator("[data-action=choose]").click();
      const choice = `use loud bar (${vb.slice(0, 12)})`;
      await eventually("said under the button", async () => (await text(rowB.locator("[data-said=choose]")).catch(() => "")) === `answered: ${choice}`, 5_000);
      assert(inputNow()?.answer?.value?.text === choice, `the input holds the choice: ${JSON.stringify(inputNow())}`);
      const code = await Promise.race([ended, sleep(10_000).then(() => "timeout")]);
      assert(code !== "timeout" && heard.includes(choice), `the agent's await_reply returned with it (${code}): ${heard.slice(0, 400)}`);

      const rowA = view(page).locator(`[data-variant="${va}"]`);
      await rowA.locator("input[name=change]").fill("make it quieter still");
      await rowA.locator("[data-action=ask]").click();
      await eventually("the ask said", async () => (await text(rowA.locator("[data-said=ask]")).catch(() => "")) === "answered: quiet bar: make it quieter still", 5_000);
      assert(inputNow()?.answer?.value?.text === "quiet bar: make it quieter still", `the input holds the ask: ${JSON.stringify(inputNow()?.answer)}`);

      const below = view(page).locator(".another");
      await below.locator("input[name=another]").fill("one with the search on the left");
      await below.locator("[data-action=another]").click();
      await eventually("another said", async () => (await text(below.locator("[data-said=another]")).catch(() => "")) === "answered: another: one with the search on the left", 5_000);
      assert(inputNow()?.answer?.value?.text === "another: one with the search on the left", `the input holds another: ${JSON.stringify(inputNow()?.answer)}`);
    } finally {
      waiting.kill();
      await context.close();
    }
  });

  await test("no_drafts_says_so_with_the_live_one_drawn", async () => {
    const none = withBody("nothing drafted", (x) => viewOf(x, `${x}-none`));
    const { page, context } = await openPage(`#/ticket/${none}`);
    try {
      await eventually("said", async () => (await text(view(page).locator("[data-empty]")).catch(() => "")) === `no drafts tagged variant and ${none.toLowerCase()}-none yet`, 15_000);
      assert((await variants(page).count()) === 1, "the live one alone");
      await allDrawn(page, [v2.version]);
      assert((await view(page).locator("[data-action=choose]").count()) === 0, "nothing to choose");
      assert((await view(page).locator("[data-action=another]").count()) === 1, "another may still be asked");
    } finally {
      await context.close();
    }
  });

  await test("at_390_nothing_scrolls_sideways", async () => {
    const { page, context } = await openPage(`#/ticket/${id}`);
    try {
      await page.setViewportSize({ width: 390, height: 844 });
      await eventually("three versions", async () => (await variants(page).count()) === 3, 15_000);
      await allDrawn(page, [v2.version, va, vb]);
      const wide = await page.evaluate(() => ({ doc: document.documentElement.scrollWidth, view: document.documentElement.clientWidth, body: document.body.scrollWidth }));
      assert(wide.doc <= wide.view && wide.body <= wide.view, `nothing scrolls sideways: ${JSON.stringify(wide)}`);
      const over = await view(page).evaluate((root) => {
        const edge = root.getBoundingClientRect().right + 1;
        return [...root.querySelectorAll(".box, .ctl, [data-said], .label-line")].filter((e) => e.getBoundingClientRect().right > edge).map((e) => e.className);
      });
      assert(over.length === 0, `everything inside the view: ${JSON.stringify(over)}`);
      for (const w of [1440, 390]) {
        const s = Number(await view(page).locator(`[data-variant="${va}"] [data-width="${w}"]`).getAttribute("data-scale"));
        assert(s > 0 && s < 1, `${w} scaled to the column: ${s}`);
      }
    } finally {
      await context.close();
    }
  });

  // Left as found: no tag of this group's on v1, nothing previewed, v2 live.
  sy("ui", "preview");
  if (liveNow() !== v2.version) sy("ui", "rollback", "--to", v2.version);
};

// LAYERS-35: a project kept as one file — a tar, or any file, put with `media put` and named `media:<hash>` —
// read by code-ide (`files`) and by flow-trace, which draws one intention carried out two ways, hop by hop,
// with the code each hop runs. Run alone by `node tests/pages_browser.mjs --group flow-trace` (`--seed 200`
// is plenty).
//
// Marks: code-ide's `[data-surface=code-ide]` (`data-state`, `data-kept`), `[data-file]`, `[data-field=commit]`,
// `[data-action=github]`, `[data-notice][data-reason]`; flow-trace's `[data-surface=flow-trace]` (`data-origin`,
// `data-steps`), `[data-lane]`, `[data-step]` (`aria-current`, `data-same`, `data-twin`), `[data-detail]`,
// `[data-field=intention|recorded|title|carried|path|none]`; code-ide-view's `.cm-line` (`.cm-marked`).
import { spawnSync } from "node:child_process";
import { sentCalls } from "../../scripts/ui-throwaway.mjs";

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, server, path, fs } = ctx;
  const EPIC = "FLOWTRACE";
  let k = 0;
  const file = (name, bytes) => {
    const f = path.join(server.work, `flow-trace-${++k}-${name}`);
    fs.writeFileSync(f, bytes);
    return f;
  };
  const make = (title, ...flags) => {
    const out = sy("tickets", "create", "--epic", EPIC, "--title", title, ...flags);
    const c = out.find((e) => e.type === "created");
    if (!c) throw new Error(`create ${title}: ${JSON.stringify(out)}`);
    return c.ticket.id;
  };
  const root = make("traces in bodies", "--kind", "scope");
  const withBody = (title, body) => {
    const id = make(title, "--parent", root, "--kind", "build");
    const out = sy("tickets", "amend", "--id", id, "--body", `@${file("body.md", body)}`);
    assert(out.some((e) => e.type === "amended" || e.changed), `amend ${id}: ${JSON.stringify(out).slice(0, 300)}`);
    return id;
  };
  /** A file kept for the ticket: what `media put` answered, `media:<hash>`. */
  const keep = (id, name, bytes) => {
    const [stored] = sy("media", "put", "--ticket", id, "--name", name, "--data", `@${file(`${name}.b64`, bytes.toString("base64"))}`);
    assert(stored?.type === "stored" && /^[0-9a-f]{64}$/.test(stored.hash ?? ""), `media put ${name}: ${JSON.stringify(stored)}`);
    return `media:${stored.hash}`;
  };

  // The project: a kiln's two files, as `tar` writes them (ustar), and the same gzipped.
  const KILN = ["// a kiln fires to a cone", "const cones = { 5: 1186, 6: 1222 };", "", "// the firing: up to the cone's heat, then a hold",
    "export function fire(cone) {", "  const heat = cones[cone];", "  return { cone, heat, held: 15 };", "}", "", "export const cool = () => ({ heat: 20 });", ""].join("\n");
  const dir = path.join(server.work, "flow-trace-project");
  fs.mkdirSync(path.join(dir, "src"), { recursive: true });
  fs.writeFileSync(path.join(dir, "src", "kiln.js"), KILN);
  fs.writeFileSync(path.join(dir, "README.md"), "# kiln\n\nFires to a cone.\n");
  const tarOf = (...flags) => {
    const r = spawnSync("tar", ["--format=ustar", ...flags, "-cf", "-", "-C", dir, "."], { maxBuffer: 1 << 24 });
    if (r.status !== 0) throw new Error(`tar: ${r.stderr}`);
    return r.stdout;
  };

  const ide = (page) => page.locator("[data-surface=tag-component][data-name=code-ide] [data-surface=code-ide]").first();
  const trace = (page) => page.locator("[data-surface=tag-component][data-name=flow-trace] [data-surface=flow-trace]").first();
  const state = (loc) => loc.getAttribute("data-state", { timeout: 1000 }).catch(() => null);
  const shownText = (loc) => loc.locator("[data-surface=code-ide-view] .cm-content").first().textContent({ timeout: 1000 }).catch(() => "");
  const markedLines = (loc) => loc.locator("[data-surface=code-ide-view] .cm-line.cm-marked").count();
  const calls = async (page, method) => (await sentCalls(page)).filter((c) => (method.endsWith(".") ? c.method?.startsWith(method) : c.method === method));
  const failing = (seen) => seen.console.filter((l) => l.startsWith("pageerror"));

  // ── code-ide: a kept project ────────────────────────────────────────────
  await test("code_ide_reads_a_project_kept_as_one_file", async () => {
    const id = make("a kept project", "--parent", root, "--kind", "build");
    const files = keep(id, "kiln.tar", tarOf());
    sy("tickets", "amend", "--id", id, "--body", `@${file("body.md", `The kiln, kept.\n\n<code-ide files="${files}" open="src/kiln.js#L5-L7"></code-ide>\n`)}`);
    const { context, page, seen } = await openPage(`#/ticket/${id}`);
    try {
      const c = ide(page);
      await eventually("the kept project is read", async () => (await state(c)) === "ready", 30_000);
      assert((await c.getAttribute("data-kept")) === "true", "marked as kept");
      await eventually("its file is drawn at its lines", async () => (await shownText(c)).includes("export function fire(cone)") && (await markedLines(c)) === 3);
      assert((await c.locator("[data-file='src/kiln.js']").count()) === 1 && (await c.locator("[data-file='README.md']").count()) === 1, "the tar's files are the tree");
      assert(/kiln/.test(await c.locator("[data-field=repo]").textContent()), "named after the kept file");
      assert(/kept/.test(await c.locator("[data-field=commit]").textContent()), "the pill says it is kept");
      assert((await c.locator("[data-action=github]").count()) === 0, "nothing of it is on GitHub");
      await c.locator("[data-file='README.md']").click();
      await eventually("another file of it opens", async () => (await shownText(c)).includes("Fires to a cone."));
      await sleep(300);
      assert((await calls(page, "code.")).length === 0, `the code service is asked nothing: ${(await calls(page, "code.")).map((x) => x.method).join(", ")}`);
      assert((await calls(page, "media.get")).length === 1, "the kept file is read once");
      assert(!failing(seen).length, `no page error: ${failing(seen).join("; ")}`);
    } finally { await context.close(); }
  });

  await test("code_ide_a_kept_script_is_a_project_of_one_file_and_a_gzipped_tar_is_read", async () => {
    const id = make("a kept script", "--parent", root, "--kind", "build");
    const script = keep(id, "fire.sh", Buffer.from("#!/bin/sh\n# fire the kiln to cone 6\nkiln fire --cone 6\n"));
    const gz = keep(id, "kiln.tar.gz", tarOf("-z"));
    sy("tickets", "amend", "--id", id, "--body", `@${file("body.md", `A script.\n\n<code-ide files="${script}" open="fire.sh"></code-ide>\n\nAnd the project, gzipped.\n\n<code-ide files="${gz}" open="src/kiln.js"></code-ide>\n`)}`);
    const { context, page, seen } = await openPage(`#/ticket/${id}`);
    try {
      const all = page.locator("[data-surface=tag-component][data-name=code-ide] [data-surface=code-ide]");
      await eventually("both are read", async () => (await all.count()) === 2 && (await state(all.nth(0))) === "ready" && (await state(all.nth(1))) === "ready", 30_000);
      await eventually("the script is its one file", async () => (await shownText(all.nth(0))).includes("kiln fire --cone 6"));
      assert((await all.nth(0).locator("[data-file]").count()) === 1 && (await all.nth(0).locator("[data-file='fire.sh']").count()) === 1, "a file that is no tar is a project of one file, under its name");
      await eventually("the gzipped tar is its tree", async () => (await shownText(all.nth(1))).includes("export function fire(cone)"));
      assert(/kiln/.test(await all.nth(1).locator("[data-field=repo]").textContent()), "named without .tar.gz");
      assert(!failing(seen).length, `no page error: ${failing(seen).join("; ")}`);
    } finally { await context.close(); }
  });

  await test("code_ide_a_hash_nobody_kept_says_so", async () => {
    const id = withBody("a hash nobody kept", `Nothing has this hash.\n\n<code-ide files="media:${"0".repeat(64)}"></code-ide>\n`);
    const { context, page } = await openPage(`#/ticket/${id}`);
    try {
      const c = ide(page);
      await eventually("it says it is not kept", async () => (await c.locator("[data-notice=refused][data-reason=not_kept_file]").count()) === 1, 30_000);
      assert(/No kept file has this hash/.test(await c.locator("[data-notice=refused]").textContent()), "in words");
      assert((await calls(page, "code.")).length === 0, "the code service is asked nothing");
    } finally { await context.close(); }
  });

  // ── flow-trace ──────────────────────────────────────────────────────────
  const TRACE = (files, more = "") => `<flow-trace intention="Fire the kiln to cone 6" files="${files}" recorded="kiln@abc1234"${more}>
<flow-step lane="person" at="person" label="presses Fire" ms="0">presses the button named Fire</flow-step>
<flow-step lane="person" at="component" label="fire(6)" ms="1.5" code="src/kiln.js#L5-L7" same="fire">the panel calls fire

{"cone":6}</flow-step>
<flow-step lane="person" at="backend" ms="12" wire="page → server" code="src/kiln.js#L2">the kiln answers its heat

{"heat":1222}</flow-step>
<flow-step lane="agent" at="agent" label="kiln.act" ms="0" wire="agent → server">asks the server to fire it</flow-step>
<flow-step lane="agent" at="surface" ms="3" code="README.md">the surface finds the button</flow-step>
<flow-step lane="agent" at="component" label="fire(6)" ms="4" code="src/kiln.js#L5-L7" same="fire">the panel calls fire

{"cone":6}</flow-step>
<flow-step lane="agent" at="page" ms="5" code="src/absent.js#L1">a hop whose file is not kept</flow-step>
</flow-trace>`;

  await test("flow_trace_draws_two_lanes_and_the_code_of_the_chosen_hop", async () => {
    const id = make("a trace", "--parent", root, "--kind", "build");
    const files = keep(id, "kiln.tar", tarOf());
    sy("tickets", "amend", "--id", id, "--body", `@${file("body.md", `One intention, two ways.\n\n${TRACE(files)}\n\n<code-ide files="${files}" open="README.md"></code-ide>\n`)}`);
    const { context, page, seen } = await openPage(`#/ticket/${id}`);
    try {
      const t = trace(page);
      await eventually("the trace is drawn", async () => (await t.getAttribute("data-steps", { timeout: 1000 }).catch(() => null)) === "7", 30_000);
      assert((await t.getAttribute("data-origin")) === "recorded", "recorded, not proposed");
      assert((await t.locator("[data-field=intention]").textContent()) === "Fire the kiln to cone 6", "the intention is its heading");
      assert(/kiln@abc1234/.test(await t.locator("[data-field=recorded]").textContent()), "and what was recorded");
      assert((await t.locator("[data-lane=person] [data-step]").count()) === 3 && (await t.locator("[data-lane=agent] [data-step]").count()) === 4, "a lane a way of doing it");
      assert((await t.locator("[data-step='0']").getAttribute("aria-current")) === "step", "the first hop is chosen");
      assert((await t.locator("[data-step='1']").textContent()).includes("fire(6)"), "a row says the hop's label");

      // The hop both lanes share: its words, what it carried, its file at its lines, and its twin marked.
      await t.locator("[data-step='1']").click();
      await eventually("its code is drawn at its lines", async () => (await markedLines(t)) === 3 && (await shownText(t)).includes("export function fire(cone)"));
      assert((await t.locator("[data-field=title]").textContent()).includes("the panel calls fire"), "the detail says the step's own words");
      assert(/"cone": 6/.test(await t.locator("[data-field=carried]").textContent()), "what it carried, laid out");
      assert(/src\/kiln\.js.*lines 5–7/.test(await t.locator("[data-field=path]").textContent()), "the path and its lines");
      assert((await t.locator("[data-step='5']").getAttribute("data-twin")) === "true", "the same hop in the other lane is marked");
      assert(/Both ways reach this hop/.test(await t.locator("[data-detail]").textContent()), "and said");

      // Keys: down along the lane, across to the hop they share.
      await t.locator("[data-step='1']").focus();
      await page.keyboard.press("ArrowDown");
      await eventually("down is the next hop of the lane", async () => (await t.locator("[data-step='2']").getAttribute("aria-current")) === "step");
      await eventually("its one line is marked", async () => (await markedLines(t)) === 1);
      assert(/page → server/.test(await t.locator("[data-detail]").textContent()), "the wire it crossed is said");
      await page.keyboard.press("ArrowUp");
      await page.keyboard.press("ArrowRight");
      await eventually("right crosses to the shared hop", async () => (await t.locator("[data-step='5']").getAttribute("aria-current")) === "step");

      // A hop with no code is words alone; a file the project lacks says so.
      await t.locator("[data-step='3']").click();
      await eventually("no code pane", async () => (await t.locator("[data-field=path]").count()) === 0);
      await t.locator("[data-step='6']").click();
      await eventually("a missing file says so", async () => /not in the kept project/.test(await t.locator("[data-field=none]").textContent({ timeout: 500 }).catch(() => "")));

      await sleep(300);
      assert((await calls(page, "media.get")).length === 1, "the kept project is read once a page, by the trace and the IDE both");
      assert(!failing(seen).length, `no page error: ${failing(seen).join("; ")}`);
    } finally { await context.close(); }
  });

  await test("flow_trace_says_what_is_expected_and_not_built", async () => {
    const id = make("a proposed trace", "--parent", root, "--kind", "build");
    const files = keep(id, "kiln.tar", tarOf());
    sy("tickets", "amend", "--id", id, "--body", `@${file("body.md", `Expected.\n\n${TRACE(files, ' proposed="true" person="Today" agent="Proposed"')}\n`)}`);
    const { context, page } = await openPage(`#/ticket/${id}`);
    try {
      const t = trace(page);
      await eventually("the trace is drawn", async () => (await t.getAttribute("data-origin", { timeout: 1000 }).catch(() => null)) === "proposed", 30_000);
      assert(/expected · not built/.test(await t.locator("[data-field=recorded]").textContent()), "marked as expected");
      assert(/^Today/.test(await t.locator("[data-lane=person]").textContent()) && /^Proposed/.test(await t.locator("[data-lane=agent]").textContent()), "the lanes take the names given");
    } finally { await context.close(); }
  });

  await test("flow_trace_on_a_phone_opens_the_hop_where_it_is", async () => {
    const id = make("a trace on a phone", "--parent", root, "--kind", "build");
    const files = keep(id, "kiln.tar", tarOf());
    sy("tickets", "amend", "--id", id, "--body", `@${file("body.md", `On a phone.\n\n${TRACE(files)}\n`)}`);
    const { context, page } = await openPage(`#/ticket/${id}`);
    try {
      await page.setViewportSize({ width: 390, height: 844 });
      const t = trace(page);
      await eventually("the trace is drawn", async () => (await t.getAttribute("data-steps", { timeout: 1000 }).catch(() => null)) === "7", 30_000);
      const under = (n) => t.locator(`li:has(> [data-step='${n}']) > [data-detail]`);
      await eventually("the chosen hop's detail is under it", async () => (await under(0).count()) === 1);
      await t.locator("[data-step='5']").click();
      await eventually("another hop opens where it is", async () => (await under(5).count()) === 1 && (await t.locator("[data-detail]").count()) === 1);
      await eventually("with its code", async () => (await markedLines(t)) === 3);
      const wide = await t.evaluate((el) => el.scrollWidth > el.clientWidth + 1);
      assert(!wide, "nothing runs off the side");
      await t.locator("[data-step='5']").click();
      await eventually("pressed again, it closes", async () => (await t.locator("[data-detail]").count()) === 0);
    } finally { await context.close(); }
  });
};

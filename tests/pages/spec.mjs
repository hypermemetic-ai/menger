// `<spec-outline>` in a ticket's body (spec-outline.svelte). Written empty it draws the body's outline, read as
// an OpenSpec change: the counts, the sections as links, each group of requirements a line that opens, a
// requirement with no scenario marked, the open questions; a click scrolls the body to the heading; an amend
// redraws it. Holding the spec between its open and close lines it is the spec: its sections as tabs, a
// requirement opening to its statement, its code and its scenarios' steps, nothing of it drawn outside; a
// click in it stays in it, and `edit source` shows its markdown. Run alone by
// `node tests/pages_browser.mjs --group spec`.
//
// Marks: `[data-surface=spec-outline]` (`[data-holds]`), `[data-stat=requirements|scenarios|tasks|questions]`,
// `[data-section]` (`[aria-selected]`), `[data-panel]`, `[data-group=<name>]` (`[aria-expanded]`),
// `[data-req=<name>]` (`[aria-expanded]`, `[data-bare]`), `[data-req-body]`, `[data-scenario]`, `[data-step]`,
// `[data-question]`, `[data-edit]`.

const EPIC = "SPEC";

export default async (ctx) => {
  const { test, assert: ok, eventually, openPage, sy, fs, path, session } = ctx;
  const same = (got, want, what = "") => ok(JSON.stringify(got) === JSON.stringify(want), `${what || "got"} ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`);
  const assert = { equal: same, deepEqual: same, match: (got, re) => ok(re.test(got), `${JSON.stringify(got)} does not match ${re}`) };
  const bodyFile = (name, text) => { const f = path.join(path.dirname(session), `spec-${name}.md`); fs.writeFileSync(f, text); return `@${f}`; };
  const createdId = (out, what) => {
    const c = out.find((e) => e.type === "created" || e.ticket?.id);
    if (!c) throw new Error(`create ${what}: ${JSON.stringify(out)}`);
    return c.ticket.id;
  };
  const filler = Array.from({ length: 40 }, (_, i) => `Line ${i + 1} of the reasons.`).join("\n\n");
  const BODY = (tasks) => `<spec-outline></spec-outline>

# The kiln

## Why

${filler}

## Requirements

### firing

#### Requirement: A firing can be paused

The kiln SHALL hold its temperature when a firing is paused.

##### Scenario: paused at the hold
- **WHEN** a firing is paused at 1040
- **THEN** it holds 1040

##### Scenario: resumed
- **WHEN** it is resumed
- **THEN** the schedule carries on

#### Requirement: A firing is logged

Every firing SHALL be logged.

### glazes

#### Requirement: A glaze names its cone

A glaze SHALL name the cone it matures at.

##### Scenario: cone six
- **WHEN** a glaze is added with cone 6
- **THEN** it is listed under cone 6

## Design

\`\`\`md
#### Requirement: Inside a fence, never counted
- [ ] nor this
\`\`\`

### Open Questions

1. **Gas or electric.** Which kiln first?
2. Who loads the shelves?

## Tasks

${tasks}
`;
  const root = createdId(sy("tickets", "create", "--epic", EPIC, "--kind", "scope", "--title", "the kiln's spec", "--body", bodyFile("a", BODY("- [x] 1. Wire the kiln\n- [ ] 2. Fire it\n- [ ] 3. Unload"))), "root");
  const S = "[data-surface=ticket-body] [data-surface=spec-outline]";
  const open = async () => {
    const opened = await openPage(`#/ticket/${root}`);
    await eventually("the outline is drawn", async () => (await opened.page.locator(S).count()) === 1, 15_000);
    return opened;
  };
  const stat = (page, name) => page.locator(`${S} [data-stat=${name}] b`).innerText();

  await test("spec_outline_counts_what_the_body_holds", async () => {
    const { context, page } = await open();
    try {
      assert.equal(await stat(page, "requirements"), "3");
      assert.equal(await stat(page, "scenarios"), "3");
      assert.equal(await stat(page, "tasks"), "1/3");
      assert.equal(await stat(page, "questions"), "2");
      assert.deepEqual(await page.locator(`${S} [data-section]`).allInnerTexts(), ["Why", "Requirements", "Design", "Tasks"]);
      assert.deepEqual(await page.locator(`${S} [data-group]`).evaluateAll((els) => els.map((e) => e.dataset.group)), ["firing", "glazes"]);
      assert.deepEqual(await page.locator(`${S} [data-question]`).allInnerTexts(), ["Gas or electric", "Who loads the shelves?"]);
    } finally { await context.close(); }
  });

  await test("spec_outline_a_group_opens_and_a_requirement_scrolls_to_its_heading", async () => {
    const { context, page } = await open();
    try {
      const firing = page.locator(`${S} [data-group=firing]`);
      assert.equal(await firing.getAttribute("aria-expanded"), "false");
      assert.match(await firing.innerText(), /1 with no scenario/);
      assert.equal(await page.locator(`${S} [data-req]`).count(), 0);
      await firing.click();
      assert.equal(await firing.getAttribute("aria-expanded"), "true");
      assert.deepEqual(await page.locator(`${S} [data-req]`).evaluateAll((els) => els.map((e) => [e.dataset.req, e.dataset.bare != null])),
        [["A firing can be paused", false], ["A firing is logged", true]]);
      const heading = page.locator("[data-surface=ticket-body] :is(h1, h2, h3, h4, h5, h6)", { hasText: "Requirement: A firing is logged" });
      const inView = () => heading.evaluate((h) => { const r = h.getBoundingClientRect(); return r.top >= 0 && r.bottom <= innerHeight; });
      assert.equal(await inView(), false, "the heading starts below the fold");
      await page.locator(`${S} [data-req="A firing is logged"]`).click();
      await eventually("the heading is scrolled into view", inView, 5_000);
    } finally { await context.close(); }
  });

  await test("spec_outline_follows_an_amend", async () => {
    const { context, page } = await open();
    try {
      sy("tickets", "amend", "--id", root, "--body", bodyFile("b", BODY("- [x] 1. Wire the kiln\n- [x] 2. Fire it\n- [ ] 3. Unload\n- [ ] 4. Sort")));
      await eventually("the tasks count moves", async () => (await stat(page, "tasks")) === "2/4", 10_000);
    } finally { await context.close(); }
  });

  // ── holding the spec ─────────────────────────────────────────────────────
  const HELD = `An overview, outside the spec.

${filler}

<spec-outline>
# The kiln

## Why

Because pots crack when a firing cannot wait.

## Requirements

### firing

#### Requirement: A firing can be paused

The kiln SHALL hold its temperature when a firing is paused. **Built by:** BUILTBY

\`\`\`rust
fn pause(&self) -> Box<dyn Kiln> { todo!() }
\`\`\`

##### Scenario: paused at the hold
- **WHEN** a firing is paused at \`1040\`
- **THEN** it holds 1040

#### Requirement: A firing is logged

Every firing SHALL be logged.

## Design

### Open Questions

<m-decision data-field="decision" id="fuel">

<m-question data-field="question">Gas or electric?</m-question>

<m-option data-field="option" name="Gas" value="gas" recommended></m-option>

<m-option data-field="option" name="Electric" value="electric"></m-option>

</m-decision>

## Tasks

- [x] 1. Wire the kiln
- [ ] 2. Fire it
</spec-outline>
`;
  const held = createdId(sy("tickets", "create", "--epic", EPIC, "--kind", "build", "--parent", root, "--title", "the kiln's spec, held", "--body", bodyFile("h", HELD)), "held");
  // Two tickets under it: one a requirement names as what builds it, one no requirement names.
  const kidA = createdId(sy("tickets", "create", "--epic", EPIC, "--kind", "build", "--parent", held, "--title", "the pause switch"), "kid a");
  const kidB = createdId(sy("tickets", "create", "--epic", EPIC, "--kind", "build", "--parent", held, "--title", "a shelf nobody asked for"), "kid b");
  sy("tickets", "amend", "--id", held, "--body", bodyFile("h2", HELD.replace("BUILTBY", kidA)));
  const H = "[data-surface=spec-outline][data-holds]";
  const openHeld = async () => {
    const opened = await openPage(`#/ticket/${held}`);
    await eventually("the spec is drawn", async () => (await opened.page.locator(H).count()) === 1, 15_000);
    return opened;
  };

  await test("spec_outline_holds_the_spec_and_draws_it", async () => {
    const { context, page } = await openHeld();
    try {
      assert.equal(await page.locator(`${H} .spec-title`).innerText(), "The kiln");
      assert.equal(await page.locator(`${H} [data-stat=requirements] b`).innerText(), "2");
      assert.equal(await page.locator(`${H} [data-stat=tasks] b`).innerText(), "1/2");
      assert.deepEqual(await page.locator(`${H} [data-section]`).evaluateAll((els) => els.map((e) => [e.dataset.section, e.getAttribute("aria-selected")])),
        [["Why", "true"], ["Requirements", "false"], ["Design", "false"], ["Tasks", "false"]]);
      assert.match(await page.locator(`${H} [data-panel=Why]`).innerText(), /pots crack/);
      // Nothing of the spec is drawn outside it: the one heading on the page beyond the component is none of its.
      assert.equal(await page.evaluate((sel) => [...document.querySelectorAll("h1, h2, h3, h4, h5, h6")].filter((h) => !h.closest(sel) && /Requirement:|The kiln$|^Why$/.test(h.textContent.trim())).length, H), 0);
      await page.locator(`${H} [data-section=Requirements]`).click();
      assert.deepEqual(await page.locator(`${H} [data-group]`).evaluateAll((els) => els.map((e) => e.dataset.group)), ["firing"]);
      const req = page.locator(`${H} [data-req="A firing can be paused"]`);
      assert.equal(await req.getAttribute("aria-expanded"), "false");
      assert.equal(await page.locator(`${H} [data-req="A firing is logged"]`).getAttribute("data-bare"), "");
      await req.click();
      const bodyOf = page.locator(`${H} [data-req-body]`);
      // APP-137: a body is drawn by body-renderer, its fence a code card (code-card) as on a ticket's page.
      await eventually("the requirement's code is a card", async () => (await bodyOf.locator("[data-surface=code-card]").count()) === 1, 10_000);
      const said = await bodyOf.innerText();
      assert.match(said, /SHALL hold its temperature/);
      assert.match(said, /Box<dyn Kiln>/);
      assert.deepEqual(await bodyOf.locator("[data-scenario] [data-step]").evaluateAll((els) => els.map((e) => [e.dataset.step, e.querySelector("dd").textContent.trim()])),
        [["WHEN", "a firing is paused at 1040"], ["THEN", "it holds 1040"]]);
      // A question is an input of the body: listed while open, it goes to its section, and is answered there.
      await eventually("the question is counted", async () => (await page.locator(`${H} [data-stat=questions] b`).count()) === 1 && (await page.locator(`${H} [data-stat=questions] b`).innerText()) === "1", 10_000);
      assert.equal(await page.locator(`${H} [data-question]`).count(), 0, "a question with a card is not said again under the counts");
      await page.locator(`${H} [data-stat=questions]`).click();
      await eventually("the design tab is chosen", async () => (await page.locator(`${H} [data-section=Design]`).getAttribute("aria-selected")) === "true", 5_000);
      const q = page.locator(`${H} [data-input=fuel]`);
      assert.equal(await q.getAttribute("data-state"), "open");
      assert.deepEqual(await q.locator("[data-option]").evaluateAll((els) => els.map((e) => [e.dataset.option, e.dataset.recommended])), [["gas", "true"], ["electric", "false"]]);
      await q.locator("[data-option=electric]").click();
      await eventually("the answer is kept and said", async () => (await q.getAttribute("data-state")) === "answered" && /electric/.test(await q.locator("[data-field=answer]").innerText()), 10_000);
      const kept = sy("tickets", "inputs", "list", "--ticket", held).flatMap((e) => e.items ?? [e.input ?? e]).find((i) => i?.id === "fuel");
      assert.equal(kept?.answer?.value?.option, "electric", "the service's answer");
      await eventually("no question is left open", async () => (await page.locator(`${H} [data-stat=questions]`).count()) === 0, 10_000);
      await q.locator("[data-action='tickets.inputs.clear']").click();
      await eventually("cleared, it is open again", async () => (await q.getAttribute("data-state")) === "open", 10_000);
    } finally { await context.close(); }
  });

  await test("spec_outline_a_click_stays_in_it_and_edit_source_shows_its_markdown", async () => {
    const { context, page } = await openHeld();
    try {
      await page.locator(`${H} [data-panel=Why]`).click();
      await page.waitForTimeout(300);
      assert.equal(await page.locator(H).count(), 1, "a click on its words leaves it drawn");
      const edit = page.locator(`${H} [data-edit]`);
      if (await edit.count()) {
        await edit.click();
        let seen = "";
        try {
          await eventually("its markdown is shown", async () => { seen = `${await page.locator(H).count()} drawn; ${(await page.locator("[data-field=body-source]").innerText()).slice(0, 400)}`; return /^0 drawn/.test(seen) && /Requirement: A firing is logged/.test(await page.locator("[data-field=body-source]").innerText()); }, 8_000);
        } catch (e) { throw new Error(`${e.message}: ${JSON.stringify(seen)}`); }
      }
    } finally { await context.close(); }
  });

  await test("spec_outline_a_click_in_it_leaves_the_page_where_it_was", async () => {
    const { context, page } = await openHeld();
    try {
      const top = () => page.locator(H).evaluate((e) => Math.round(e.getBoundingClientRect().top));
      const settle = async (what, sel) => {
        // Its top a little down the window, clear of the page's own bar, so the click itself scrolls nothing.
        await page.locator(H).evaluate((e) => { e.scrollIntoView({ block: "start" }); (document.scrollingElement ?? document.documentElement).scrollTop -= 160; });
        await page.waitForTimeout(200);
        const before = await top();
        await page.locator(sel).first().click();
        await page.waitForTimeout(500);
        const after = await top();
        ok(Math.abs(after - before) <= 2, `${what}: the spec moved from ${before} to ${after}`);
      };
      await settle("a tab", `${H} [data-section=Requirements]`);
      await settle("a requirement", `${H} [data-req]`);
      await settle("its words", `${H} [data-req-body] .spec-md`);
      await settle("the title", `${H} .spec-title`);
    } finally { await context.close(); }
  });

  await test("spec_outline_names_what_builds_it", async () => {
    const { context, page } = await openHeld();
    try {
      await eventually("its children are listed", async () => (await page.locator(`${H} [data-kids] [data-kid]`).count()) === 2, 10_000);
      same(await page.locator(`${H} [data-kids] [data-kid]`).evaluateAll((els) => els.map((e) => [e.dataset.kid, e.dataset.untied != null])), [[kidA, false], [kidB, true]]);
      assert.match(await page.locator(`${H} [data-kid="${kidB}"]`).innerText(), /tied to no requirement/);
      await page.locator(`${H} [data-section=Requirements]`).click();
      const chip = page.locator(`${H} .spec-req-line`, { has: page.locator('[data-req="A firing can be paused"]') }).locator("[data-built]");
      // EDITOR-27: `[data-built]` holds the ticket's pill (ticket-pills'), which carries the status and the link.
      await eventually("what builds it is a pill", async () => (await chip.locator("a.tpill[data-pill]").count()) === 1, 10_000);
      same(await chip.evaluateAll((els) => els.map((e) => [e.dataset.built, e.querySelector("a.tpill[data-pill]")?.dataset.status])), [[kidA, "Draft"]]);
      assert.match(await chip.locator("a.tpill").getAttribute("href"), new RegExp(kidA));
      // The statement is drawn without the line that names them.
      await page.locator(`${H} [data-req="A firing can be paused"]`).click();
      ok(!/Built by/.test(await page.locator(`${H} [data-req-body] [data-unit=requirement]`).innerText()), "the statement repeats what builds it");
    } finally { await context.close(); }
  });

  // EDITOR-27: the labels of what builds a spec are the app's ticket pill (ticket-pills' `a.tpill[data-pill]`, the
  // one an id in a body is), one line high at any width; a narrow row keeps its pills whole and stays in its box.
  await test("spec_outline_labels_are_the_ticket_pill_and_never_wrap", async () => {
    const A = "ACCOUNT";
    const long = "a building ticket whose title runs on well past the width of any phone that draws it";
    const top = createdId(sy("tickets", "create", "--epic", A, "--kind", "scope", "--title", "the account spec"), "account spec");
    const kids = [];
    for (const [i, st] of [[1, "Complete"], [2, "In Review"], [3, "Complete"]]) {
      const k = createdId(sy("tickets", "create", "--epic", A, "--kind", "build", "--parent", top, "--title", `${long} (${i})`), `account kid ${i}`);
      sy("tickets", "set_status", "--id", k, "--status", st);
      kids.push(k);
    }
    sy("tickets", "amend", "--id", top, "--body", bodyFile("acct", `Built first: ${kids[0]}.\n\n<spec-outline>\n# Accounts\n\n## Requirements\n\n### sign in\n\n#### Requirement: An account signs in\n\nAn account SHALL sign in. **Built by:** ${kids.join(", ")}\n\n##### Scenario: signed in\n- **WHEN** it signs in\n- **THEN** it is in\n</spec-outline>\n`));
    const { context, page } = await openPage(`#/ticket/${top}`);
    try {
      await page.evaluate(() => (document.documentElement.dataset.theme = "dark"));
      await eventually("the spec is drawn", async () => (await page.locator(H).count()) === 1, 15_000);
      await page.locator(`${H} [data-section=Requirements]`).click();
      const body = `[data-surface=ticket-body] [data-ticket-body] a.tpill[data-pill="${kids[0]}"]`;
      const labels = `${H} :is([data-kid], [data-built])`;
      const outside = () => page.locator(body).evaluateAll((els, h) => els.filter((e) => !e.closest(h)).length, H);
      await eventually("the body's id and every label are pills", async () => (await outside()) === 1
        && (await page.locator(`${H} [data-kid] a.tpill[data-pill]`).count()) === 3 && (await page.locator(`${H} [data-built] a.tpill[data-pill]`).count()) === 3, 15_000);
      for (const [w, h] of [[390, 844], [1280, 900]]) {
        await page.setViewportSize({ width: w, height: h });
        await page.waitForTimeout(300);
        const got = await page.evaluate(([body, labels, H]) => {
          const look = (e) => { const s = getComputedStyle(e); return [s.fontFamily, s.fontSize, s.lineHeight, s.whiteSpace, s.paddingLeft, s.borderTopLeftRadius, s.color, s.backgroundColor, s.textDecorationLine].join("|"); };
          const marks = (e) => [e.localName, e.className, ...[...e.attributes].map((a) => a.name).filter((n) => n !== "class").sort()].join(" ");
          const ref = [...document.querySelectorAll(body)].find((e) => !e.closest(H));
          const row = (e) => e.closest("[data-kid], .spec-req-line");
          const out = { w: innerWidth, sideways: document.documentElement.scrollWidth - document.documentElement.clientWidth, ref: { h: ref.getBoundingClientRect().height, marks: marks(ref), look: look(ref) }, labels: [] };
          for (const l of document.querySelectorAll(labels)) {
            const a = l.matches("a") ? l : l.querySelector("a");
            const r = a.getBoundingClientRect(), rr = row(l).getBoundingClientRect();
            out.labels.push({ id: l.dataset.kid ?? l.dataset.built, h: r.height, w: r.width, left: r.left, right: r.right, rowLeft: rr.left, rowRight: rr.right, marks: marks(a), stage: a.dataset.stage, look: look(a), text: a.textContent });
          }
          const kidRows = [...document.querySelectorAll("[data-kid]")].map((k) => { const r = k.getBoundingClientRect(), p = k.parentElement.getBoundingClientRect(); return [r.left - p.left, p.right - r.right]; });
          out.rowsIn = kidRows.every(([l, r]) => l >= -0.5 && r >= -0.5);
          return out;
        }, [body, labels, H]);
        console.log(`  EDITOR-27 at ${w}: body pill ${got.ref.h}px high; labels ${JSON.stringify(got.labels.map((l) => [l.id, Math.round(l.h * 10) / 10, Math.round(l.w)]))}`);
        ok(got.sideways <= 0, `at ${w} the page scrolls sideways by ${got.sideways}px`);
        ok(got.rowsIn, `at ${w} a row stands past the list's edge`);
        ok(got.labels.length === 6, `at ${w} six labels, got ${got.labels.length}`);
        for (const l of got.labels) {
          ok(l.marks === got.ref.marks, `at ${w} ${l.id}'s label is not the body's pill: ${l.marks} vs ${got.ref.marks}`);
          ok(l.text === l.id, `at ${w} ${l.id}'s pill says ${JSON.stringify(l.text)}`);
          ok(Math.abs(l.h - got.ref.h) < 0.5, `at ${w} ${l.id}'s pill is ${l.h}px high, a one-line pill ${got.ref.h}px`);
          ok(l.left >= l.rowLeft - 0.5 && l.right <= l.rowRight + 0.5, `at ${w} ${l.id}'s pill stands past its row: ${JSON.stringify(l)}`);
          if (l.id === kids[0]) ok(l.look === got.ref.look, `at ${w} ${l.id}'s pill is drawn unlike the body's: ${l.look} vs ${got.ref.look}`);
        }
        if (process.env.E27_SHOTS) {
          await page.locator(`${H} [data-kids]`).evaluate((e) => e.scrollIntoView({ block: "center" }));
          await page.waitForTimeout(300);
          await page.locator(H).screenshot({ path: path.join(process.env.E27_SHOTS, `e27-${process.env.E27_TAG ?? "after"}-${w}.png`) });
        }
      }
    } finally { await context.close(); }
  });

  await test("spec_outline_a_part_is_edited_where_it_is_and_a_task_is_ticked", async () => {
    const { context, page } = await openHeld();
    const bodyNow = () => sy("tickets", "get", "--id", held).find((e) => e.ticket)?.ticket?.body ?? "";
    try {
      await page.locator(`${H} [data-section=Requirements]`).click();
      await page.locator(`${H} [data-req="A firing can be paused"]`).click();
      await page.locator(`${H} [data-unit=requirement] [data-edit-unit]`).click();
      const box = page.locator(`${H} [data-editing] textarea`);
      const had = await box.inputValue();
      assert.match(had, /^#### Requirement: A firing can be paused\n/);
      await box.fill(had.replace("SHALL hold its temperature", "SHALL keep its heat"));
      await page.locator(`${H} [data-editing] [data-save]`).click();
      await eventually("the part is drawn again, changed", async () => (await page.locator(`${H} [data-editing]`).count()) === 0 && /SHALL keep its heat/.test(await page.locator(`${H} [data-req-body]`).innerText()), 15_000);
      await eventually("the body holds it, and the rest as it was", async () => { const b = bodyNow(); return /SHALL keep its heat/.test(b) && /Every firing SHALL be logged\./.test(b) && /^An overview, outside the spec\./.test(b) && b.includes("</spec-outline>"); }, 15_000);
      // Escape leaves a part as it was.
      await page.locator(`${H} [data-unit=scenario] [data-edit-unit]`).first().click();
      await page.locator(`${H} [data-editing] textarea`).fill("##### Scenario: gone\n- **WHEN** never\n- **THEN** nothing");
      await page.locator(`${H} [data-editing] textarea`).press("Escape");
      same(await page.locator(`${H} [data-scenario]`).evaluateAll((els) => els.map((e) => e.dataset.scenario)), ["paused at the hold"]);
      // A task is ticked in place, by its own component.
      await page.locator(`${H} [data-section=Tasks]`).click();
      const tasks = page.locator(`${H} [data-surface=spec-tasks]`);
      same(await tasks.locator("[data-task]").evaluateAll((els) => els.map((e) => e.getAttribute("aria-checked"))), ["true", "false"]);
      await tasks.locator("[data-task][aria-checked=false]").click();
      await eventually("both are done", async () => (await page.locator(`${H} [data-stat=tasks] b`).innerText()) === "2/2", 15_000);
      await eventually("the body holds the tick", async () => /- \[x\] 2\. Fire it/.test(bodyNow()), 15_000);
    } finally { await context.close(); }
  });
};


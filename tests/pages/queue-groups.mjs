// APP-123: the queue groups its questions by ticket and note, and opens one at a time.
//
// A ticket or note that asks is one row — `[data-id]` when it is queued, `[data-group]` when it is
// not — saying how many (`[data-field=asks]`, the row's toggle). A press opens it in place:
// `[data-panel]` holds one question (`[data-field=question]`, `[data-field=step]` "1 of 3"), its
// answer (`[data-option]`, `[data-action='tickets.inputs.answer']`; a note's `notes.reply` and
// `notes.resolve`), `[data-action=next]` and `[data-action=before]`. At 820 px or less a closed row
// shows no action; an opened one's (`[data-field=actions]`) are one line of 44 px controls.
import { devPrincipal } from "../../scripts/throwaway-login.mjs";

const BODY = `<m-decision id="cone"><m-question>Which cone?</m-question><m-option name="Six" value="6" recommended></m-option><m-option name="Five" value="5"></m-option></m-decision>

<m-input id="checks" kind="multi"><m-question>Which ran?</m-question><m-choice value="unit">Unit</m-choice><m-choice value="wire">Wire</m-choice></m-input>

<m-input id="notes" kind="text"><m-question>Anything else?</m-question></m-input>
`;

export default async function ({ test, assert, eventually, sy, openPage, session, fs, path }) {
  const body = path.join(path.dirname(session), "queue-groups-body.md");
  fs.writeFileSync(body, BODY);
  const created = (out, what) => {
    const c = out.find((e) => e.ticket);
    if (!c) throw new Error(`create ${what}: ${JSON.stringify(out)}`);
    return c.ticket.id;
  };
  // A reader who sees one scope alone, so the queue holds what the case made and nothing else.
  function scope(code) {
    const reader = code.toLowerCase() + "-reader";
    const parent = created(sy("tickets", "create", "--epic", code, "--kind", "scope", "--title", code), "scope");
    sy("members", "grant", "--principal", devPrincipal(reader), "--scope", code, "--role", "editor");
    return { reader, make: (title, ...flags) => created(sy("tickets", "create", "--epic", code, "--parent", parent, "--title", title, ...flags), title) };
  }
  const box = (l) => l.evaluate((e) => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, r: r.right, b: r.bottom }; });
  const state = (id) => Object.fromEntries(sy("tickets", "inputs", "list", "--ticket", id).filter((e) => e.input).map((e) => [e.input.id, e.input]));

  for (const width of [1440, 390]) {
    await test("a_ticket_with_three_questions_is_one_row_and_answered_in_place_" + width, async () => {
      const { reader, make } = scope(width === 390 ? "GPHONE" : "GDESK");
      const id = make("Firing schedule", "--body", `@${body}`);
      const { context, page } = await openPage("#/queue", { signedIn: true, as: reader });
      try {
        await page.setViewportSize({ width, height: 844 });
        const queue = page.locator("[data-surface=queue-page]");
        const row = queue.locator(`[data-group="t:${id}"]`);
        await row.waitFor();
        // Scenario: a ticket with three questions.
        await eventually("it says 3", async () => (await row.locator("[data-field=asks]").innerText()).startsWith("3"));
        assert((await queue.locator("[data-group]").count()) === 1, "the ticket is shown once");
        assert((await row.innerText()).includes("Firing schedule") && (await row.locator("a.q-id").innerText()) === id, "its id and title");
        assert((await queue.locator("[data-field=count]").innerText()) === "0 queued · 3 open questions", "the head");
        assert((await queue.locator("[data-panel]").count()) === 0, "closed until pressed");
        await row.locator("[data-field=title]").click();
        const panel = row.locator("[data-panel]");
        await panel.waitFor();
        const shown = async () => `${await panel.locator("[data-field=step]").innerText()} ${await panel.locator("[data-field=question]").innerText()}`;
        assert((await queue.locator("[data-field=question]").count()) === 1, "the first question alone");
        const first = await shown();
        assert(first === "1 of 3 Which ran?", `the first of three: ${first}`);
        assert(await panel.locator("[data-action=before]").isDisabled(), "nothing before the first");
        await panel.locator("[data-action=next]").click();
        assert((await shown()) === "2 of 3 Which cone?", `a way to the second: ${await shown()}`);
        await panel.locator("[data-action=before]").click();
        assert((await shown()) === first, "and back");
        // By the keys: n and p step, o closes and opens.
        await page.keyboard.press("n");
        assert((await shown()) === "2 of 3 Which cone?", "n: the next");
        await page.keyboard.press("p");
        assert((await shown()) === first, "p: the one before");
        await page.keyboard.press("o");
        await panel.waitFor({ state: "detached" });
        await page.keyboard.press("o");
        await panel.waitFor();
        if (width === 390) {
          const nav = await box(panel.locator("[data-action=next]"));
          assert(nav.w >= 44 && nav.h >= 44, `the step control is 44 px: ${JSON.stringify(nav)}`);
          assert(await queue.locator("[data-field=rows]").evaluate((e) => e.scrollWidth <= e.clientWidth), "nothing runs off the side");
        }
        // Scenario: answered in place — a multi, a decision, a text.
        await panel.locator("[data-option=unit]").check();
        await panel.locator("[data-action='tickets.inputs.answer']").click();
        await eventually("the next is shown and the count falls", async () => (await shown()) === "1 of 2 Which cone?" && (await row.locator("[data-field=asks]").innerText()).startsWith("2"));
        assert((await queue.locator("[data-field=count]").innerText()) === "0 queued · 2 open questions", "the head falls");
        await panel.locator("[data-option='6']").click();
        await eventually("the last is shown", async () => (await shown()) === "1 of 1 Anything else?");
        assert((await panel.locator("[data-action=next]").count()) === 0, "one left: no way on");
        await panel.locator("textarea").fill("Nothing");
        await panel.locator("[data-action='tickets.inputs.answer']").click();
        await row.waitFor({ state: "detached" });
        await eventually("the queue is empty again", async () => (await queue.locator("[data-field=count]").innerText()) === "0");
        const now = state(id);
        assert(now.checks.state === "answered" && JSON.stringify(now.checks.answer.value.options) === '["unit"]', `the multi kept: ${JSON.stringify(now.checks.answer)}`);
        assert(now.cone.answer?.value?.option === "6" && now.notes.answer?.value?.text === "Nothing", "the decision and the reply kept");
        assert((await queue.locator("[data-refused]").count()) === 0, "nothing refused");
      } finally {
        await context.close();
      }
    });
  }

  await test("a_queued_ticket_carries_its_questions_and_a_refusal_is_said", async () => {
    const { reader, make } = scope("GQUEUED");
    const id = make("Glaze order", "--body", `@${body}`);
    const plain = make("No questions here");
    sy("tickets", "queue", "--id", id, "--urgency", "now", "--reason", "Please decide", "--input", "cone");
    sy("tickets", "queue", "--id", plain, "--urgency", "today", "--reason", "Look at it");
    const { context, page } = await openPage("#/queue", { signedIn: true, as: reader });
    try {
      const queue = page.locator("[data-surface=queue-page]");
      const row = queue.locator(`[data-id="${id}"]`);
      await row.waitFor();
      await eventually("its three open questions, not the one its entry names", async () => (await row.locator("[data-field=asks]").innerText()).startsWith("3"));
      assert((await queue.locator("[data-group]").count()) === 0 && (await queue.locator("[data-open-questions]").count()) === 0, "queued: not listed again below");
      assert((await queue.locator("[data-field=count]").innerText()) === "2", "the head is what is queued");
      // On a desk a row with no question has nothing to open, and its actions are on it.
      const other = queue.locator(`[data-id="${plain}"]`);
      assert(!(await other.locator("[data-field=asks]").isVisible()), "no count on a row that asks nothing");
      await other.locator("[data-field=title]").click();
      assert((await other.getAttribute("data-open")) === "false" && (await other.getAttribute("data-selected")) === "true", "a press selects it and opens nothing");
      const [act, link] = [await box(row.locator("[data-action='tickets.snooze']")), await box(row.locator("a.q-id"))];
      assert(Math.abs(act.y + act.h / 2 - (link.y + link.h / 2)) < 6, "on a desk the actions are on the row's line");
      // The toggle is a control of its own.
      await row.locator("[data-field=asks]").click();
      const panel = row.locator("[data-panel]");
      await panel.waitFor();
      assert((await row.locator("[data-field=asks]").getAttribute("aria-expanded")) === "true", "said open");
      assert((await panel.locator("[data-field=step]").innerText()) === "1 of 3", "one at a time");
      // One row open at a time.
      await page.keyboard.press("j");
      // A blank reply is the service's refusal, said on the page; the question stays.
      await panel.locator("[data-action=next]").click();
      await panel.locator("[data-action=next]").click();
      assert((await panel.locator("[data-field=question]").innerText()) === "Anything else?", "the third");
      await panel.locator("[data-action='tickets.inputs.answer']").click();
      await queue.locator("[data-refused]").waitFor();
      assert((await panel.locator("[data-field=step]").innerText()) === "3 of 3", "refused: still asked");
      // Answered: the entry stays, its count falls.
      await panel.locator("textarea").fill("Ship it");
      await panel.locator("textarea").press("Control+Enter");
      await eventually("ctrl+enter answers", async () => (await row.locator("[data-field=asks]").innerText()).startsWith("2"));
      assert((await queue.locator("[data-refused]").count()) === 0, "the refusal cleared");
      assert((await queue.locator(`[data-id="${id}"]`).count()) === 1, "still queued");
    } finally {
      await context.close();
    }
  });

  await test("the_queue_on_a_phone_keeps_its_actions_in_the_opened_row", async () => {
    const { reader, make } = scope("GTOUCH");
    const id = make("OpenSpec in menger: requirements as records tied to the lines that build them", "--body", `@${body}`);
    const plain = make("A queued ticket that asks nothing");
    sy("tickets", "queue", "--id", id, "--urgency", "now", "--reason", "Three decisions hold the build");
    sy("tickets", "queue", "--id", plain, "--urgency", "whenever", "--reason", "When there is time");
    const { context, page } = await openPage("#/queue", { signedIn: true, as: reader });
    try {
      await page.setViewportSize({ width: 390, height: 844 });
      const queue = page.locator("[data-surface=queue-page]");
      const row = queue.locator(`[data-id="${id}"]`);
      await row.waitFor();
      await eventually("it says 3", async () => (await row.locator("[data-field=asks]").innerText()).startsWith("3"));
      // Closed: no action on the row; the id and the title each have their own line, the title the row's width.
      assert(!(await row.locator("[data-field=actions]").isVisible()), "a closed row shows no action");
      const [whole, link, title, asks] = [await box(row), await box(row.locator("a.q-id")), await box(row.locator("[data-field=title]")), await box(row.locator("[data-field=asks]"))];
      assert(link.b <= title.y + 1, `the id is above the title, not beside it: ${JSON.stringify([link, title])}`);
      assert(title.w >= whole.w * 0.85, `the title has the row's width: ${title.w} of ${whole.w}`);
      assert(asks.x >= link.r + 8, `the count is clear of the id: ${JSON.stringify([link, asks])}`);
      assert(whole.h <= 110, `a closed row is short: ${whole.h}`);
      // Opened: one question, and the actions on one line of 44 px controls, under a third of the row.
      await row.locator("[data-field=title]").click();
      await row.locator("[data-panel]").waitFor();
      const acts = row.locator("[data-field=actions] button");
      assert((await acts.count()) === 3, "snooze, done, changes");
      const boxes = [];
      for (let i = 0; i < 3; i++) boxes.push(await box(acts.nth(i)));
      assert(boxes.every((b) => Math.abs(b.y - boxes[0].y) < 1), `on one line: ${JSON.stringify(boxes)}`);
      assert(boxes.every((b) => b.h >= 44 && b.h <= 48 && b.w >= 44), `44 px controls: ${JSON.stringify(boxes)}`);
      const [line, opened] = [await box(row.locator("[data-field=actions]")), await box(row)];
      assert(line.h < opened.h / 3, `the actions take under a third of the row: ${line.h} of ${opened.h}`);
      assert(await queue.locator("[data-field=rows]").evaluate((e) => e.scrollWidth <= e.clientWidth), "nothing runs off the side");
      // A row that asks nothing opens to its actions alone; the first closes.
      const other = queue.locator(`[data-id="${plain}"]`);
      await other.locator("[data-field=title]").click();
      await row.locator("[data-panel]").waitFor({ state: "detached" });
      assert((await other.locator("[data-panel]").count()) === 0 && (await other.locator("[data-field=actions]").isVisible()), "its actions, no question");
      assert(!(await row.locator("[data-field=actions]").isVisible()), "one row open at a time");
      await other.locator("[data-action='tickets.snooze']").click();
      await eventually("snoozed from the opened row", async () => (await other.getAttribute("data-snoozed")) === "true");
      await other.locator("[data-action='tickets.unqueue']").click();
      await other.waitFor({ state: "detached" });
    } finally {
      await context.close();
    }
  });

  await test("a_notes_questions_are_one_row_replied_to_and_resolved", async () => {
    const reader = "gnote-reader", principal = devPrincipal(reader);
    sy("members", "grant", "--principal", principal, "--scope", "GNOTE", "--role", "viewer");
    const org = sy("orgs", "list").find((e) => e.org?.owner === principal).org.name;
    const note = sy("notes", "create", "--org", org, "--title", "Glaze notebook", "--body", "Test the blue glaze").find((e) => e.note).note.id;
    const ask = (text) => sy("notes", "ask", "--id", note, "--from", "0", "--to", "4", "--text", text, "--to-whom", reader).find((e) => e.thread).thread.thread;
    const [one, two] = [ask("Which blue?"), ask("How thick?")];
    const { context, page } = await openPage("#/queue", { signedIn: true, as: reader });
    try {
      const queue = page.locator("[data-surface=queue-page]");
      const row = queue.locator(`[data-group="n:${note}"]`);
      await row.waitFor();
      assert((await queue.locator("[data-group]").count()) === 1 && (await row.locator("[data-field=asks]").innerText()).startsWith("2"), "the note once, saying 2");
      assert((await row.innerText()).includes("Glaze notebook"), "the note's title");
      await row.locator("[data-field=title]").click();
      const panel = row.locator("[data-panel]");
      await panel.waitFor();
      assert((await panel.locator("[data-field=question]").innerText()) === "Which blue?" && (await panel.locator("[data-field=step]").innerText()) === "1 of 2", "the first, alone");
      await panel.locator("textarea").fill("The cobalt");
      await panel.locator("[data-action='notes.reply']").click();
      await eventually("the reply is in its thread", () => JSON.stringify(sy("notes", "threads", "--id", note)).includes("The cobalt"));
      assert((await panel.locator("textarea").inputValue()) === "", "the box is empty again");
      assert((await panel.locator("[data-field=question]").innerText()) === "Which blue?", "replied: still asked until it is resolved");
      await panel.locator("[data-action='notes.resolve']").click();
      await eventually("resolved: the other is shown, the count falls", async () =>
        (await panel.locator("[data-field=question]").innerText()) === "How thick?" && (await row.locator("[data-field=asks]").innerText()).startsWith("1"));
      const threads = sy("notes", "threads", "--id", note).filter((e) => e.thread).map((e) => e.thread);
      assert(threads.find((t) => t.thread === one)?.resolved && !threads.find((t) => t.thread === two)?.resolved, `the first resolved alone: ${JSON.stringify(threads.map((t) => [t.thread, t.resolved]))}`);
      await panel.locator("[data-action='notes.resolve']").click();
      await row.waitFor({ state: "detached" });
      assert((await queue.locator("[data-open-questions]").count()) === 0, "the section goes with its last row");
    } finally {
      await context.close();
    }
  });
}

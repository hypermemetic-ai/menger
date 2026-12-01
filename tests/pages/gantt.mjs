// APP-118: the Gantt chart — gantt-chart, placed by page-gantt at #/gantt and
// #/gantt/:filter. Run alone by `node tests/pages_browser.mjs --group gantt`.
//
// Marks: `[data-surface=gantt-chart][data-state=pending|live|refused|offline]`,
// `[data-field=count]`, rows `.g-row[data-row=ID]` with their label
// `.g-label[data-id]` and segments `[data-seg][data-status][data-running]`,
// `[data-field=refused]`, `[data-field=none]`, the zoom
// `[data-zoom=days|weeks|months][aria-pressed]` (`[data-zoom-now]` on the
// root), the card `[data-card]` (`[data-field=when|lasted|by|message]`);
// page-gantt's filter line `.page-gantt [data-field=filter]`.
//
// The data is synthetic, made here in shortcodes of the cases' own.
export default async (ctx) => {
  const { test, assert, eventually, openPage, sy } = ctx;

  const made = (ev) => {
    const t = ev.find((e) => e.type === "created")?.ticket;
    if (!t) throw new Error(`create: ${JSON.stringify(ev)}`);
    return t.id;
  };
  const create = (epic, title, ...more) => made(sy("tickets", "create", "--epic", epic, "--title", title, ...more));
  // A shortcode starts with its scope: each case's builds hang under one.
  const roots = {};
  const build = (epic, title) => {
    roots[epic] ??= create(epic, `the ${epic} probe`, "--kind", "scope");
    return create(epic, title, "--kind", "build", "--parent", roots[epic]);
  };
  const status = (id, s, message = null) => {
    const ev = sy("tickets", "set_status", "--id", id, "--status", s, ...(message ? ["--message", message] : []));
    if (ev.some((e) => e.type === "error" || e.type === "refused")) throw new Error(`set_status ${id} ${s}: ${JSON.stringify(ev)}`);
  };
  const enc = (s) => encodeURIComponent(s);
  const rowIds = (G) => G.locator(".g-row[data-row]").evaluateAll((els) => els.map((e) => e.getAttribute("data-row")));
  const segsOf = (G, id) => G.locator(`.g-row[data-row="${id}"] [data-seg]`).evaluateAll((els) =>
    els.map((e) => ({ status: e.getAttribute("data-status"), running: e.hasAttribute("data-running"), left: parseFloat(e.style.left) })));

  await test("gantt_rows_are_the_filters_tickets", async () => {
    const root = create("GNTA", "the gantt probe", "--kind", "scope");
    const a = create("GNTA", "a coding build", "--kind", "build", "--parent", root);
    const b = create("GNTA", "a build still in draft", "--kind", "build", "--parent", root);
    const done = create("GNTA", "a finished build", "--kind", "build", "--parent", root);
    const other = build("GNTB", "a ticket of another shortcode");
    status(a, "Coding");
    status(done, "Complete");
    const filter = "in GNTA and not category done";
    const want = sy("tickets", "list", "--filter", filter, "--summary", "true", "--fields", "id").filter((e) => e.type === "summary").map((e) => e.summary.id);
    const { page, context } = await openPage(`#/gantt/${enc(filter)}`);
    try {
      const G = page.locator("[data-surface=gantt-chart]");
      await eventually("the chart is live", async () => (await G.getAttribute("data-state")) === "live", 15_000);
      await eventually("a row for each ticket the filter admits", async () => (await rowIds(G)).length === want.length, 10_000);
      const got = await rowIds(G);
      assert(JSON.stringify(got) === JSON.stringify(want), `the rows are the filter's, in its order: ${got} vs ${want}`);
      assert(got.includes(a) && got.includes(b) && !got.includes(done) && !got.includes(other), `only the filter's: ${got}`);
      assert((await G.locator("[data-field=count]").textContent()).trim() === String(want.length), "the count says how many");
      const label = G.locator(`.g-label[data-id="${a}"]`);
      assert((await label.textContent()).includes("a coding build"), "the row's title at its left");
      assert(((await label.getAttribute("href")) ?? "").includes(a), `the row opens its ticket: ${await label.getAttribute("href")}`);
      assert((await page.locator(".page-gantt [data-field=filter]").inputValue()) === filter, "the filter line says the route's filter");
      await page.goto(page.url().replace(/#.*$/, "#/gantt"));
      await eventually("#/gantt: the board's default on the line", async () => (await page.locator(".page-gantt [data-field=filter]").inputValue()) === "changed within 24h · order changed", 10_000);
    } finally {
      await context.close();
    }
  });

  await test("gantt_a_row_is_its_statuses_over_time", async () => {
    const t = build("GNTC", "a ticket that went back");
    status(t, "Coding", "started");
    status(t, "In Review", "committed");
    status(t, "Coding", "changes asked: the cone is wrong");
    status(t, "In Review", "fixed forward");
    const { page, context } = await openPage(`#/gantt/${enc("in GNTC and kind build")}`);
    try {
      const G = page.locator("[data-surface=gantt-chart]");
      await eventually("its row's segments", async () => (await segsOf(G, t)).length === 5, 15_000);
      const s = await segsOf(G, t);
      assert(JSON.stringify(s.map((x) => x.status)) === JSON.stringify(["Draft", "Coding", "In Review", "Coding", "In Review"]), `each stay its own segment, in order: ${JSON.stringify(s)}`);
      assert(s.map((x) => x.running).join() === "false,false,false,false,true", `only the last runs to now: ${JSON.stringify(s)}`);
      assert(s.every((x, i) => i === 0 || x.left >= s[i - 1].left), `end to end, left to right: ${JSON.stringify(s)}`);
      // The card: on the pointer, and on the focus. (Made seconds apart, the segments are each a few
      // pixels wide and overlap: the pointer reaches the last, the keyboard every one.)
      const card = G.locator("[data-card]");
      await G.locator(`.g-row[data-row="${t}"] [data-seg]`).nth(4).hover();
      await eventually("the card on the pointer", async () => (await card.count()) === 1, 5_000);
      const text = await card.textContent();
      assert(text.includes("In Review") && text.includes("fixed forward") && text.includes("now"), `the card says the status, the message, to now: ${text}`);
      assert((await card.locator("[data-field=by]").count()) === 1 && (await card.locator("[data-field=when]").count()) === 1 && (await card.locator("[data-field=lasted]").count()) === 1, "who, when and how long");
      await page.mouse.move(2, 2);
      await eventually("the card goes with the pointer", async () => (await card.count()) === 0, 5_000);
      await G.locator(`.g-row[data-row="${t}"] [data-seg]`).nth(3).focus();
      await eventually("the card on the focus", async () => ((await card.textContent({ timeout: 500 }).catch(() => "")) ?? "").includes("changes asked: the cone is wrong"), 5_000);
      await page.keyboard.press("Escape");
      // The zoom: every segment kept, the axis named in weeks.
      await G.locator("[data-zoom=weeks]").click();
      await eventually("weeks", async () => (await G.getAttribute("data-zoom-now")) === "weeks" && (await G.locator("[data-zoom=weeks]").getAttribute("aria-pressed")) === "true", 5_000);
      assert((await segsOf(G, t)).length === 5, "every segment kept at weeks");
    } finally {
      await context.close();
    }
  });

  await test("gantt_follows_the_tracker", async () => {
    const t = build("GNTD", "a ticket moved while the chart is open");
    status(t, "Coding");
    const filter = "in GNTD and kind build and not category done";
    const { page, context } = await openPage(`#/gantt/${enc(filter)}`);
    try {
      const G = page.locator("[data-surface=gantt-chart]");
      await eventually("its row", async () => (await segsOf(G, t)).length === 2, 15_000);
      status(t, "In Review", "ready for a look");
      await eventually("the running segment ends and In Review begins", async () => {
        const s = await segsOf(G, t);
        return s.length === 3 && s[1].status === "Coding" && !s[1].running && s[2].status === "In Review" && s[2].running;
      }, 10_000);
      assert((await G.locator(`.g-label[data-id="${t}"] .g-chip`).textContent()).trim() === "In Review", "the status at its left moved too");
      const n = build("GNTD", "a ticket that enters");
      await eventually("a ticket that enters the filter appears", async () => (await rowIds(G)).includes(n), 10_000);
      status(t, "Complete");
      await eventually("a ticket that leaves the filter goes", async () => !(await rowIds(G)).includes(t), 10_000);
      assert((await G.locator("[data-field=count]").textContent()).trim() === "1", "the count follows");
    } finally {
      await context.close();
    }
  });

  await test("gantt_a_refused_filter_says_so", async () => {
    build("GNTE", "a ticket for the line");
    const { page, context } = await openPage(`#/gantt/${enc("in GNTE and kind build")}`);
    try {
      const G = page.locator("[data-surface=gantt-chart]");
      await eventually("its row", async () => (await rowIds(G)).length === 1, 15_000);
      const line = page.locator(".page-gantt [data-field=filter]");
      await line.fill("status Nope");
      await line.press("Enter");
      await eventually("the address follows the line", async () => page.url().endsWith("#/gantt/" + enc("status Nope")), 5_000);
      await eventually("the refusal, in the service's words", async () => (await G.getAttribute("data-state")) === "refused", 10_000);
      const said = await G.locator("[data-field=refused]").textContent();
      assert(/Nope/.test(said) && /status/i.test(said), `what the service said: ${said}`);
      assert((await rowIds(G)).length === 0, "no row");
      // A filter that admits nothing: said, the axis and no row.
      await line.fill("in GNTE and status Superseded");
      await line.press("Enter");
      await eventually("none said", async () => (await G.locator("[data-field=none]").count()) === 1, 10_000);
      assert((await G.locator(".g-axis .g-tick").count()) > 0, "the axis is drawn");
      assert((await rowIds(G)).length === 0, "no row");
    } finally {
      await context.close();
    }
  });
};

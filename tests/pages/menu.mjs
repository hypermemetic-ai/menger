// SHELL.176-8: menger's own right-click menu (ticket-menu, placed by app-top's bound mark). A right
// click on a drawn ticket — a nav row, a board row, the ticket page's head — opens its menu: Open,
// Open in new tab, Copy id, Copy link, then the writes the person holds (Status, Kind, Labels,
// Archive or Restore); on a section, for whoever holds ui.slots.set, the section, what fills it,
// its default and "back to default". The browser keeps its own menu in a field; the engine's
// section menu is on Alt + right click alone. Run alone by
// `node tests/pages_browser.mjs --group menu`; MENU_SHOTS=DIR keeps a screenshot of each case.
//
// Marks: `[data-ticket-menu]` (`data-for`, `data-keyboard`), `[data-menu-item=…]`,
// `[data-status-to=S]`, `[data-kind-to=K]`, `[data-label-off=L]`, `input[data-label-add]`,
// `[data-menu-section]` with `[data-section-name]`, `[data-section-component]`,
// `[data-section-default]`, `[data-refused]`; on the ticket elements `[data-menu-ticket=<id>]`.
import { sentCalls } from "../../scripts/ui-throwaway.mjs";
import { devPrincipal } from "../../scripts/throwaway-login.mjs";

/** In the page before the engine: each right click's fate, read once its dispatch is over —
 *  whether something prevented the browser's menu. */
const SEEN = () => {
  window.__menu = [];
  addEventListener("contextmenu", (e) => {
    setTimeout(() => window.__menu.push({ prevented: e.defaultPrevented, tag: e.target?.tagName ?? null }), 0);
  }, true);
};

export default async (ctx) => {
  const { test, assert, eventually, sleep, openPage, sy, groupsNow, server, path } = ctx;
  const shots = process.env.MENU_SHOTS || null;
  const shoot = async (page, name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.png` }); };
  const g = groupsNow().filter((x) => x.root && !x.shortcode.startsWith("AAA")).at(-1);
  let n = 0;
  const make = (title) => {
    const [m] = sy("tickets", "create", "--epic", g.epic, "--parent", g.root, "--title", `${title} ${++n}`);
    assert(m?.ticket?.id, `made "${title}": ${JSON.stringify(m)}`);
    return m.ticket.id;
  };
  const got = (id) => sy("tickets", "get", "--id", id).find((e) => e.type === "ticket")?.ticket;
  const menu = (page) => page.locator("[data-ticket-menu]");
  const engineMenu = (page) => page.locator("[data-engine-menu]");
  // APP-120: the nav is the sidebar's tree (app-top's), opened by Tickets pressed again on a ticket's page.
  const navRow = (page, id) => page.locator(`[data-surface=app-top] [data-surface=tree] .nav-row[data-menu-ticket="${id}"]`);
  const setCalls = async (page, from, method) => (await sentCalls(page)).slice(from).filter((c) => c.method === method);
  /** Whether the open menu's box is inside the window. */
  const inside = (page) => menu(page).evaluate((el) => {
    const r = el.getBoundingClientRect();
    return r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight && r.width > 0;
  });
  async function open(route, opts = {}) {
    const o = await openPage(route, opts);
    await o.context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: server.origin }).catch(() => {});
    await o.page.addInitScript(SEEN);
    await o.page.reload();
    await o.page.locator("[data-surface=app-top]").first().waitFor({ timeout: 20_000 });
    return o;
  }
  async function ticketPage(id, opts) {
    const o = await open(`#/ticket/${id}`, opts);
    const tickets = o.page.locator('[data-surface=app-top] a.side-link[href="#/board"]');
    await eventually("Tickets offers the tree", async () => (await tickets.getAttribute("aria-expanded")) === "false", 20_000);
    await tickets.click();
    await eventually(`${id}'s nav row`, async () => (await navRow(o.page, id).count()) === 1, 20_000);
    await eventually(`${id}'s head`, async () => (await o.page.locator(`.ticket-head[data-menu-ticket="${id}"]`).count()) === 1, 20_000);
    return o;
  }
  // The ticket's part: every item but the field's, the link's, the image's and the page's own, which any spot has.
  const items = (page) => menu(page).locator("[role^=menuitem]").evaluateAll((els) => els.filter((e) => !e.closest("[data-menu-part]")).map((e) => e.getAttribute("data-menu-item")));
  const part = (page, name) => menu(page).locator(`[data-menu-part=${name}] [role^=menuitem]`).evaluateAll((els) => els.map((e) => e.getAttribute("data-menu-item")));
  const PAGE = ["show-comment-marks", "back", "forward", "reload", "copy-page-link"];

  await test("menu_sets_a_status_from_a_nav_row", async () => {
    const id = make("the glaze kiln");
    const { page, context } = await ticketPage(id);
    try {
      const from = (await sentCalls(page)).length;
      await navRow(page, id).locator("a.link").click({ button: "right" });
      await eventually("the menu opens on the row's ticket", async () => (await menu(page).getAttribute("data-for")) === id, 5_000);
      const first = await items(page);
      assert(JSON.stringify(first.slice(0, 4)) === JSON.stringify(["open", "open-tab", "copy-id", "copy-link"]), `the four reads first: ${first}`);
      await eventually("Status is offered to the admin", async () => (await menu(page).locator("[data-menu-item=status]").count()) === 1, 5_000);
      for (const w of ["kind", "labels", "archive"]) assert((await menu(page).locator(`[data-menu-item=${w}]`).count()) === 1, `${w} is offered`);
      assert(await inside(page), "the menu is inside the window");
      assert((await engineMenu(page).count()) === 0, "the engine's menu did not open");
      await menu(page).locator("[data-menu-item=status]").click();
      assert((await menu(page).locator(`[data-status-to="${got(id).status}"]`).getAttribute("aria-checked")) === "true", "the current status is marked");
      await shoot(page, "nav-status");
      await menu(page).locator('[data-status-to="Ready"]').click();
      await eventually("the menu closes", async () => (await menu(page).count()) === 0, 5_000);
      await eventually("the row shows Ready", async () => (await navRow(page, id).locator(".tag").textContent()) === "Ready", 5_000);
      const calls = await setCalls(page, from, "tickets.set_status");
      assert(calls.length === 1 && calls[0].params.id === id && calls[0].params.status === "Ready", `one set_status: ${JSON.stringify(calls)}`);
      assert(got(id).status === "Ready", "the store holds Ready");
      const ctx = await page.evaluate(() => window.__menu.at(-1));
      assert(ctx?.prevented === true, "the browser's menu was kept from opening");
    } finally { await context.close(); }
  });

  await test("menu_on_a_board_row_stays_in_the_window_and_writes", async () => {
    const { page, context } = await open("#/board");
    try {
      const row = page.locator(".board-row[data-menu-ticket]").first();
      await row.waitFor({ timeout: 20_000 });
      const id = await row.getAttribute("data-menu-ticket");
      const box = await row.boundingBox();
      // At the row's right end, near the window's edge: the menu is moved left to fit.
      await row.click({ button: "right", position: { x: box.width - 4, y: box.height / 2 } });
      await eventually("the menu opens on the board row", async () => (await menu(page).getAttribute("data-for")) === id, 5_000);
      await eventually("its writes are offered", async () => (await menu(page).locator("[data-menu-item=kind]").count()) === 1, 5_000);
      assert(await inside(page), "the menu is inside the window at the right edge");
      // Copy id: the clipboard holds the id.
      await menu(page).locator("[data-menu-item=copy-id]").click();
      await eventually("Copy id closes the menu", async () => (await menu(page).count()) === 0, 5_000);
      const clip = await page.evaluate(() => navigator.clipboard.readText()).catch(() => null);
      assert(clip === null || clip === id, `the clipboard holds ${id}: ${clip}`);
      // A status, from the board.
      const before = got(id).status;
      const to = before === "Blocked" ? "Ready" : "Blocked";
      const from = (await sentCalls(page)).length;
      await row.click({ button: "right" });
      await eventually("the menu again", async () => (await menu(page).locator("[data-menu-item=status]").count()) === 1, 5_000);
      await menu(page).locator("[data-menu-item=status]").click();
      await menu(page).locator(`[data-status-to="${to}"]`).click();
      await eventually(`the board row shows ${to}`, async () => (await page.locator(`.board-row[data-menu-ticket="${id}"] [data-field=status]`).textContent()) === to, 5_000);
      assert((await setCalls(page, from, "tickets.set_status")).length === 1, "one set_status");
      await shoot(page, "board");
    } finally { await context.close(); }
  });

  await test("menu_on_the_ticket_head_sets_kind_and_labels", async () => {
    const id = make("the head's kiln");
    const { page, context } = await ticketPage(id);
    try {
      const head = page.locator(`.ticket-head[data-menu-ticket="${id}"] h1`);
      // APP-120: the open tree's scrim covers the page; Escape closes the tree.
      await page.keyboard.press("Escape");
      await eventually("the tree closed", async () => (await page.locator("[data-surface=app-top] [data-surface=tree]").count()) === 0, 5_000);
      await head.click({ button: "right" });
      await eventually("Kind is offered", async () => (await menu(page).locator("[data-menu-item=kind]").count()) === 1, 5_000);
      await menu(page).locator("[data-menu-item=kind]").click();
      const kind = got(id).kind;
      assert((await menu(page).locator(`[data-kind-to="${kind}"]`).getAttribute("aria-checked")) === "true", "the current kind is marked");
      const to = kind === "gap" ? "spike" : "gap";
      await menu(page).locator(`[data-kind-to="${to}"]`).click();
      await eventually(`the head shows ${to}`, async () => (await page.locator("[data-ticket-kind]").textContent()) === to, 5_000);
      // A label, added by typing, then taken off.
      await head.click({ button: "right" });
      await eventually("Labels is offered", async () => (await menu(page).locator("[data-menu-item=labels]").count()) === 1, 5_000);
      await menu(page).locator("[data-menu-item=labels]").click();
      await menu(page).locator("input[data-label-add]").fill("kiln-hot");
      await menu(page).locator("input[data-label-add]").press("Enter");
      await eventually("the head shows the label", async () => (await page.locator('.ticket-head [data-label="kiln-hot"]').count()) === 1, 5_000);
      await head.click({ button: "right" });
      await eventually("Labels again", async () => (await menu(page).locator("[data-menu-item=labels]").count()) === 1, 5_000);
      await menu(page).locator("[data-menu-item=labels]").click();
      await menu(page).locator('[data-label-off="kiln-hot"]').click();
      await eventually("the label is gone", async () => (await page.locator('.ticket-head [data-label="kiln-hot"]').count()) === 0, 5_000);
      // A refusal is said in the menu: Complete over an open child.
      const [kid] = sy("tickets", "create", "--epic", g.epic, "--parent", id, "--title", "an open child");
      assert(kid?.ticket?.id, "a child made");
      await head.click({ button: "right" });
      await eventually("Status", async () => (await menu(page).locator("[data-menu-item=status]").count()) === 1, 5_000);
      await menu(page).locator("[data-menu-item=status]").click();
      await menu(page).locator('[data-status-to="Complete"]').click();
      await eventually("the refusal is said in the menu", async () => (await menu(page).locator("[data-refused]").count()) === 1, 5_000);
      assert((await menu(page).locator("[data-refused]").textContent()).trim().length > 0, "in the service's words");
      await shoot(page, "refused");
      await page.keyboard.press("Escape");
      await eventually("Escape closes it", async () => (await menu(page).count()) === 0, 5_000);
    } finally { await context.close(); }
  });

  await test("menu_offers_a_viewer_the_four_reads_alone", async () => {
    // KEEL-48: a dev user, its browser signed in for real (openPage's `as`).
    const principal = devPrincipal("menu-viewer");
    const gr = sy("members", "grant", "--principal", principal, "--scope", "*", "--role", "viewer");
    assert(gr.some((e) => e.type === "grant"), `viewer granted: ${JSON.stringify(gr)}`);
    const { page, context } = await open("#/board", { as: "menu-viewer" });
    try {
      const row = page.locator(".board-row[data-menu-ticket]").first();
      await row.waitFor({ timeout: 20_000 });
      await row.click({ button: "right" });
      await eventually("the menu opens", async () => (await menu(page).count()) === 1, 5_000);
      await eventually("the ticket is read", async () => (await menu(page).locator("[data-menu-item=copy-link]").isEnabled()), 5_000);
      await sleep(1_500);
      const all = await items(page);
      assert(JSON.stringify(all) === JSON.stringify(["open", "open-tab", "copy-id", "copy-link"]), `the four reads alone: ${all}`);
      assert((await menu(page).locator("[data-menu-section]").count()) === 0, "no section part for a viewer");
      await shoot(page, "viewer");
      // No ticket and no section a viewer may set: still menger's menu (owner, 2026-12-06: "I click all over
      // and still get the native right click"), the page's own part alone; never the browser's.
      await page.keyboard.press("Escape");
      await page.locator(".board-head").first().click({ button: "right" });
      await eventually("menger's menu opens anywhere", async () => (await menu(page).count()) === 1, 3_000);
      assert(JSON.stringify(await items(page)) === "[]", "no ticket part off a ticket");
      assert(JSON.stringify(await part(page, "page")) === JSON.stringify(PAGE), `the page's own: ${await part(page, "page")}`);
      const last = await page.evaluate(() => window.__menu.at(-1));
      assert(last?.prevented === true, "and the browser's menu was kept from opening");
      assert((await engineMenu(page).count()) === 0, "nor the engine's");
      await page.keyboard.press("Escape");
      // With Shift held, the browser's.
      await page.locator(".board-head").first().click({ button: "right", modifiers: ["Shift"] });
      await sleep(300);
      assert((await menu(page).count()) === 0, "Shift + right click: menger's menu stays shut");
      assert((await page.evaluate(() => window.__menu.at(-1)))?.prevented === false, "Shift + right click is the browser's");
    } finally {
      await context.close();
      sy("members", "revoke", "--principal", principal, "--scope", "*");
    }
  });

  await test("menu_by_the_keyboard", async () => {
    const id = make("the keyed kiln");
    const { page, context } = await ticketPage(id);
    try {
      const link = navRow(page, id).locator("a.link");
      await link.focus();
      await page.keyboard.press("ContextMenu");
      await eventually("the menu key opens it", async () => (await menu(page).getAttribute("data-for")) === id && (await menu(page).getAttribute("data-keyboard")) === "", 5_000);
      await eventually("focus on its first item", async () => (await page.evaluate(() => document.activeElement?.getAttribute("data-menu-item"))) === "open", 3_000);
      const r = await navRow(page, id).boundingBox(), m = await menu(page).boundingBox(); // the ticket's element, the row
      // At the element: below it, or moved up as far as the window needs.
      assert(Math.abs(m.x - (r.x + 8)) < 4 && m.y <= r.y + r.height + 4 && m.y + m.height >= r.y, `opened at the element: menu ${JSON.stringify(m)}, row ${JSON.stringify(r)}`);
      await page.keyboard.press("ArrowDown");
      assert((await page.evaluate(() => document.activeElement?.getAttribute("data-menu-item"))) === "open-tab", "ArrowDown moves");
      await page.keyboard.press("ArrowUp");
      assert((await page.evaluate(() => document.activeElement?.getAttribute("data-menu-item"))) === "open", "ArrowUp moves back");
      await page.keyboard.press("Escape");
      await eventually("Escape closes it", async () => (await menu(page).count()) === 0, 3_000);
      assert(await link.evaluate((e) => e === document.activeElement), "focus is back on the row");

      // Shift+F10, the arrows to Status, Enter, the arrows to Pending, Enter.
      const from = (await sentCalls(page)).length;
      await page.keyboard.press("Shift+F10");
      await eventually("Shift+F10 opens it", async () => (await menu(page).getAttribute("data-for")) === id, 5_000);
      await eventually("Status offered", async () => (await menu(page).locator("[data-menu-item=status]").count()) === 1, 5_000);
      const at = () => page.evaluate(() => document.activeElement?.getAttribute("data-menu-item") ?? document.activeElement?.getAttribute("data-status-to"));
      for (let i = 0; i < 8 && (await at()) !== "status"; i++) await page.keyboard.press("ArrowDown");
      assert((await at()) === "status", `the arrows reach Status: ${await at()}`);
      await page.keyboard.press("Enter");
      await eventually("Enter opens the status group", async () => (await menu(page).locator("[data-status-to]").count()) > 0, 3_000);
      for (let i = 0; i < 12 && (await at()) !== "Pending"; i++) await page.keyboard.press("ArrowDown");
      assert((await at()) === "Pending", `the arrows reach Pending: ${await at()}`);
      await page.keyboard.press("Enter");
      await eventually("Enter chooses: the menu closes", async () => (await menu(page).count()) === 0, 5_000);
      await eventually("the row shows Pending", async () => (await navRow(page, id).locator(".tag").textContent()) === "Pending", 5_000);
      assert((await setCalls(page, from, "tickets.set_status")).length === 1, "one set_status");
      assert(await link.evaluate((e) => e === document.activeElement), "focus is back on the row after the choice");
    } finally { await context.close(); }
  });

  await test("menu_stays_open_on_scroll_and_closes_on_click_escape_or_route", async () => {
    const { page, context } = await open("#/board");
    try {
      const row = page.locator(".board-head").first();
      const reopen = async (why) => {
        await row.click({ button: "right" });
        await eventually(`open (${why})`, async () => (await menu(page).count()) === 1, 5_000);
      };
      await reopen("escape");
      await page.keyboard.press("Escape");
      await eventually("Escape closes it", async () => (await menu(page).count()) === 0, 3_000);
      await reopen("outside");
      await page.mouse.click(700, 20);
      await eventually("a press outside closes it", async () => (await menu(page).count()) === 0, 3_000);
      await reopen("scroll");
      // The page scrolling by itself (the nav moving to the open ticket) is not the person's: it stays open.
      await page.evaluate(() => document.querySelector("[data-surface=app-top] [data-surface=tree]")?.dispatchEvent(new Event("scroll")));
      await sleep(150);
      assert((await menu(page).count()) === 1, "a scroll that is not the person's leaves it open");
      const position = () => menu(page).evaluate(el => [el.offsetLeft, el.offsetTop]);
      await menu(page).evaluate(el => Promise.all(el.getAnimations().map(a => a.finished.catch(() => {}))));
      const before = await position();
      await page.mouse.move(700, 20);
      await page.mouse.wheel(0, 180);
      await page.evaluate(() => document.body.dispatchEvent(new Event("touchmove", { bubbles: true })));
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const after = await position();
      assert(after.every((v, i) => v === before[i]), `wheel and touch scrolling keep the menu at its point: ${before} -> ${after}`);
      assert(await menu(page).getByRole("menuitem", { name: "Add comment…" }).count() === 1, "the menu offers one comment action");
      await page.evaluate(() => { location.hash = "#/search/kiln"; });
      await eventually("a route change closes it", async () => (await menu(page).count()) === 0, 3_000);
    } finally { await context.close(); }
  });

  await test("a_click_in_the_note_or_its_component_dismisses_the_menu", async () => {
    const note = sy("notes", "create", "--title", "Menu dismissal", "--body", "Click in this note.").find(e => e.note).note;
    const {page, context} = await open("#/note/" + note.id);
    try {
      const opener = page.locator("[data-surface=app-top] .brand").first();
      await opener.click({button:"right"});
      await menu(page).waitFor();
      await page.locator(".cm-content").first().click();
      await menu(page).waitFor({state:"detached"});

      const version = sy("ui", "history", "--limit", "1").find(e => e.version).version;
      assert(sy("notes", "fill", "--id", note.id, "--component", "m-details", "--version", version).some(e => e.type === "filled"));
      const disclosure = page.frameLocator("[data-fill-component=m-details] iframe").locator("button[aria-expanded]").first();
      await disclosure.waitFor();
      await opener.click({button:"right"});
      await menu(page).waitFor();
      await disclosure.click();
      await menu(page).waitFor({state:"detached"});
      assert(await disclosure.getAttribute("aria-expanded") === "true", "the first click activated the note component");
      await disclosure.click({button:"right"});
      await menu(page).getByRole("menuitem",{name:"Add comment…"}).waitFor();
      assert(await menu(page).getAttribute("data-menu-frame")==="m-details", "a sandboxed component opens the host menu");
      assert(await menu(page).getAttribute("data-menu-handler")==="Menger", "the host records who handled the click");
    } finally { await context.close(); }
  });

  for (const width of [1440,390]) await test("page_comment_composer_posts_once_"+width, async()=>{
    const {page,context}=await open("#/board");
    try {
      await page.setViewportSize({width,height:844});
      await page.locator(".board-head").first().click({button:"right"});
      await menu(page).getByRole("menuitem",{name:"Add comment…"}).click();
      // On a phone the comment is written in the thread's own window, comment-thread, the canvas chat's (owner,
      // 2026-12-09: "even that one should be the actual mobile thread ui too"); at 1440 in the menu.
      const phone=width===390, box=phone ? page.locator("[data-comment-chat]") : menu(page);
      if(phone){await menu(page).waitFor({state:"detached"});await box.waitFor();}
      const composer=box.locator("[data-comment-composer]");
      const field=composer.locator("textarea"), post=composer.getByRole("button",{name:"Post comment"});
      const from=(await sentCalls(page)).length;
      assert(await post.isDisabled(),"blank disabled");
      await field.press("Enter");
      assert((await setCalls(page,from,"threads.create")).length===0,"blank Enter posts nothing");
      await eventually("the draft gets focus",()=>field.evaluate(el=>document.activeElement===el),2_000);
      await field.fill("First line");
      await field.press("Shift+Enter");
      await field.pressSequentially("Second line");
      assert(await field.inputValue()==="First line\nSecond line","Shift+Enter preserves a newline");
      await field.evaluate(el=>el.dispatchEvent(new KeyboardEvent("keydown",{key:"Enter",isComposing:true,bubbles:true,cancelable:true})));
      assert((await setCalls(page,from,"threads.create")).length===0,"IME Enter posts nothing");
      const positions=await composer.evaluate(el=>{
        const a=el.querySelector("[data-chat-file]").getBoundingClientRect(), b=el.querySelector("[data-comment-post]").getBoundingClientRect();
        return {sameLine:Math.abs((a.top+a.bottom)-(b.top+b.bottom))<4, fits:el.scrollWidth<=el.clientWidth};
      });
      const within=phone ? await composer.evaluate(el=>{const r=el.getBoundingClientRect();return r.left>=0 && r.right<=innerWidth && r.bottom<=innerHeight;}) : await inside(page);
      assert(positions.sameLine && positions.fits && within,"attachment and Post share a line inside the "+(phone ? "window" : "menu"));
      await page.evaluate(()=>{
        const send=WebSocket.prototype.send, held=[];
        WebSocket.prototype.send=function(data){
          if(typeof data==="string" && (data.includes('"media.put"') || data.includes('"threads.create"')))held.push([this,data]);
          else send.call(this,data);
        };
        window.commentHeld=held;
        window.releaseComment=method=>{
          for(const [socket,data] of held.splice(0).filter((v)=>v[1].includes('"'+method+'"')))send.call(socket,data);
        };
      });
      await field.evaluate(el=>{
        const files=new DataTransfer(), png=Uint8Array.from(atob("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=="),c=>c.charCodeAt(0));
        files.items.add(new File([png],"paste.png",{type:"image/png"}));
        el.dispatchEvent(new ClipboardEvent("paste",{clipboardData:files,bubbles:true,cancelable:true}));
      });
      await (phone ? box.locator("[data-chat-sending]") : composer.getByRole("status")).waitFor();
      assert(await post.isDisabled(),"an upload blocks Post");
      await field.press("Enter");
      assert(await page.evaluate(()=>window.commentHeld.every(([,d])=>!d.includes('"threads.create"'))),"upload-in-flight Enter posts nothing");
      await page.evaluate(()=>releaseComment("media.put"));
      // The owner (thread qbd4fcw9): the pasted picture is a preview above the field, and its media: text is not shown.
      const attached=composer.locator("[data-comment-attached]");
      await eventually("pasted image is previewed above the field",async()=>(await attached.count())===1);
      assert(await field.inputValue()==="First line\nSecond line","the field shows the words alone, no media: link");
      const hash=await attached.getAttribute("data-comment-attached");
      assert((await attached.boundingBox()).y+(await attached.boundingBox()).height<=(await field.boundingBox()).y+1,"the preview is above the field");
      assert(await attached.locator("img").evaluate(img=>img.complete && img.naturalWidth>0),"the preview draws the stored picture");
      const text="First line\nSecond line\n\n![paste](media:"+hash+")";
      await field.press("Control+Enter");
      assert(await field.inputValue()==="First line\nSecond line\n","Ctrl+Enter makes a new line and sends nothing");
      await field.press("Backspace");
      if(width===390)await post.click();else await field.press("Enter");
      await eventually("post request held",()=>page.evaluate(()=>commentHeld.some(([,d])=>d.includes('"threads.create"'))));
      assert(await post.isDisabled(),"a pending send disables the pointer action");
      await field.press("Enter");
      assert(await page.evaluate(()=>commentHeld.filter(([,d])=>d.includes('"threads.create"')).length===1),"repeat Enter cannot produce a second write");
      await page.evaluate(()=>releaseComment("threads.create"));
      await menu(page).waitFor({state:"detached"});
      const writes=await setCalls(page,from,"threads.create");
      assert(writes.length===1 && writes[0].params.text===text,"first message and attachment are written once");
      if(phone){
        // The same window then holds the thread, and the picture is attached to it.
        await eventually("the window holds the new thread",async()=>await box.locator("[data-comment-new]").count()===0 && await box.locator("[data-chat-words]").count()===1);
        await eventually("the picture is attached to the thread",async()=>(await setCalls(page,from,"media.attach")).some(c=>c.params.hash===hash));
        await box.getByRole("button",{name:"Close comment"}).click();
      }
      const thread=sy("threads","list","--route",writes[0].params.anchor.route).find(e=>e.thread?.text===text)?.thread;
      assert(thread,"the same text is stored");
      sy("threads","resolve","--id",thread.id);
    } finally {await context.close();}
  });

  await test("the_page_menu_restores_a_thread_at_the_clicked_element", async () => {
    const { page, context } = await open("#/board");
    try {
      await page.locator(".board-head").first().click({ button: "right" });
      const hash = await page.evaluate(() => location.hash);
      await menu(page).getByRole("menuitem", { name: "Add comment…" }).click();
      const text = "Kiln board comment " + Date.now();
      await menu(page).getByRole("textbox").fill(text);
      const from = (await sentCalls(page)).length;
      await menu(page).getByRole("button", { name: "Post comment" }).click();
      await eventually("the comment was posted", async () => (await menu(page).count()) === 0, 5_000);
      const writes=await setCalls(page,from,"threads.create");
      assert(writes.length===1 && writes[0].params.text===text && writes[0].params.anchor.route===hash,"the first message belongs to its source route");
      assert(!(await setCalls(page,from,"notes.create")).length,"commenting creates no note");
      const pin=page.getByRole("link",{name:"Open comment: "+text,exact:true});
      await pin.waitFor();
      const href=await pin.getAttribute("href");
      const toggle=async()=>{
        await page.locator(".board-head").first().click({button:"right",position:{x:12,y:8}});
        await menu(page).getByRole("menuitemcheckbox",{name:"Show comment marks"}).click();
        await page.keyboard.press("Escape");
      };
      await toggle();
      await pin.waitFor({state:"detached"});
      await page.reload();
      await page.locator(".board-head").first().waitFor();
      await toggle();
      await pin.waitFor();
      await page.evaluate(()=>location.hash="#/queue");
      const row=page.locator('[data-group="page:'+hash+'"]');
      await row.locator("[data-field=title]").click();
      await row.locator("[data-panel] [data-field=question]").filter({hasText:text}).waitFor();
      await page.goBack();
      await pin.waitFor();
      await pin.click();
      const dialog=page.getByRole("dialog",{name:"Comment thread"});await dialog.getByText(text,{exact:true}).waitFor();
      await dialog.getByRole("textbox",{name:"Reply"}).fill("Returned to this thread");
      await dialog.getByRole("button",{name:"Send reply",exact:true}).click();
      await dialog.getByText("Returned to this thread",{exact:true}).waitFor();
      const threadId=href.split("discussion=")[1];
      assert(sy("threads","get","--id",threadId).some(e=>e.message?.text==="Returned to this thread"),"a reply persists under the same server thread");
    } finally { await context.close(); }
  });

  await test("menu_in_a_field_cuts_copies_pastes_and_selects_all", async () => {
    const { page, context } = await open("#/board");
    try {
      await context.grantPermissions(["clipboard-read", "clipboard-write"]);
      const field = page.locator("[data-form=search] input").first();
      await field.fill("kiln glaze");
      await field.evaluate((el) => el.setSelectionRange(0, 10));
      // A right press on the selected words keeps them selected (one beside them moves the caret).
      const fb = await field.boundingBox();
      await page.mouse.click(fb.x + 24, fb.y + fb.height / 2, { button: "right" });
      await eventually("menger's menu opens in a field", async () => (await menu(page).count()) === 1, 3_000);
      // (The menu opens only after the browser's is prevented: the handler prevents it first.)
      assert(JSON.stringify(await part(page, "field")) === JSON.stringify(["cut", "copy", "paste", "select-all"]), `the field's part: ${await part(page, "field")}`);
      assert((await engineMenu(page).count()) === 0, "nor the engine's");
      // The right click moved no selection: Cut takes what was selected.
      const sel = await field.evaluate((el) => [el.selectionStart, el.selectionEnd]);
      assert(sel[0] === 0 && sel[1] === 10, `the selection stayed: ${sel}`);
      await menu(page).locator("[data-menu-item=cut]").click();
      await eventually("Cut takes the selection", async () => (await field.inputValue()) === "", 3_000);
      assert((await page.evaluate(() => navigator.clipboard.readText())) === "kiln glaze", "and puts it on the clipboard");
      await field.click({ button: "right" });
      await menu(page).locator("[data-menu-item=paste]").click();
      await eventually("Paste puts it back", async () => (await field.inputValue()) === "kiln glaze", 3_000);
      await field.click({ button: "right" });
      await menu(page).locator("[data-menu-item=select-all]").click();
      await eventually("Select all selects the field", async () => (await field.evaluate((el) => el.selectionEnd - el.selectionStart)) === (await field.inputValue()).length, 3_000);
    } finally { await context.close(); }
  });

  await test("menu_the_engines_menu_is_on_alt", async () => {
    const { page, context } = await open("#/board");
    try {
      const row = page.locator(".board-row[data-menu-ticket]").first();
      await row.waitFor({ timeout: 20_000 });
      await row.click({ button: "right" });
      await eventually("menger's menu opens", async () => (await menu(page).count()) === 1, 5_000);
      await sleep(1_000);
      assert((await engineMenu(page).count()) === 0, "a plain right click opens no engine menu");
      await page.keyboard.press("Escape");
      await eventually("closed", async () => (await menu(page).count()) === 0, 3_000);
      await row.click({ button: "right", modifiers: ["Alt"] });
      await eventually("Alt + right click opens the engine's menu", async () => (await engineMenu(page).count()) === 1, 10_000);
      assert((await menu(page).count()) === 0, "and not menger's");
    } finally { await context.close(); }
  });

  // APP-120: the ticket's page has no `nav` section (the tree is app-top's); the board's frame keeps sections of its
  // own, `facets` (nav-facets by default) among them: put another component there, and the menu puts it back.
  await test("menu_puts_a_section_back_to_its_default", async () => {
    const set = sy("ui", "slots", "set", "--layout", "board-frame", "--slot", "facets", "--component", "nav-counts");
    assert(set.some((e) => e.type === "set"), `facets set to nav-counts: ${JSON.stringify(set)}`);
    const { page, context } = await open(`#/f/${encodeURIComponent("· order code")}`);
    try {
      const sec = page.locator("[data-layout=board-frame][data-slot=facets]");
      await eventually("the facets' section is filled by nav-counts", async () => (await sec.locator("nav-counts [data-surface=nav-counts]").count()) === 1, 20_000);
      const from = (await sentCalls(page)).length;
      await sec.locator("[data-surface=nav-counts]").click({ button: "right" });
      await eventually("the section's part", async () => (await menu(page).locator("[data-menu-section]").count()) === 1, 5_000);
      assert((await menu(page).locator("[data-section-name]").textContent()).includes("board-frame · facets"), "it names the section");
      assert((await menu(page).locator("[data-section-component]").textContent()) === "nav-counts", "nav-counts fills it");
      assert((await menu(page).locator("[data-section-default]").textContent()) === "nav-facets", "nav-facets is its default");
      await shoot(page, "section");
      await menu(page).locator("[data-menu-item=section-default]").click();
      await eventually("the facets return", async () => (await sec.locator("nav-facets").count()) === 1, 10_000);
      assert((await setCalls(page, from, "ui.slots.clear")).length === 1, "one ui.slots.clear");
      await eventually("the menu closes", async () => (await menu(page).count()) === 0, 3_000);
      // At its default, the part says so and offers no way back.
      await eventually("the facets' chips drawn again", async () => (await sec.locator("[data-surface=nav-facets] [data-facet]").count()) > 0, 10_000);
      await sec.locator("[data-surface=nav-facets]").click({ button: "right", position: { x: 6, y: 6 } });
      await eventually("the section's part again", async () => (await menu(page).locator("[data-menu-section]").count()) === 1, 5_000);
      assert((await menu(page).locator("[data-section-default]").textContent()) === "nav-facets", "its default");
      assert((await menu(page).locator("[data-menu-item=section-default]").count()) === 0, "no back to default at the default");
    } finally {
      await context.close();
      sy("ui", "slots", "clear", "--layout", "board-frame", "--slot", "facets");
    }
  });
};

// SURFACE-9: the admin pages — organizations (#/orgs) and the releases
// (#/releases). V2-25: the epics page (#/epics) and the me page (#/me) went
// with the `epics` activation and the owner's call on `session`'s page. Run
// alone by `node tests/pages_browser.mjs --group admin`.
//
// Marks: every page's root `[data-surface=orgs-list|ui-versions]`; rows
// `[data-id]` (an organization's name, a version's hash); fields
// `[data-field=…]`; actions `[data-action=ui.rollback|ui.preview|ui.tag|
// ui.undo|ui.redo]`; FRAME-52: a row's `[data-field=label]` and
// `[data-tag]`s, its `[data-tag-editor]`; the history's
// `[data-move][data-how]`; a refusal `[data-refused]`; `[data-empty]`.
//
// The owner's session (`token`) is an admin on the throwaway; every case
// leaves the owner where it found it — nothing previewed, v2 live, no
// section set — so the groups after this one see the board as the runner
// made it.
import path from "node:path";
import { browserSession, devPrincipal, keyCall, makeKey } from "../../scripts/throwaway-login.mjs";
import { TOOL, bundle, push, run, sentCalls, synapse } from "../../scripts/ui-throwaway.mjs";

export default async (ctx) => {
  const { test, assert, eventually, openPage, sy, server, session, v1, v2, fs } = ctx;
  const work = path.dirname(session);
  const text = async (loc) => String(await loc.first().textContent({ timeout: 1000 })).trim();
  const ok = (events, type) => events.find((e) => e.type === type);
  /** KEEL-48: another person — a dev user, its browser signed in for real — `{ token,
   *  principal, cookies }`, `role` granted on `*` when named. */
  async function another(name, role) {
    const principal = devPrincipal(name);
    if (role) {
      const g = sy("members", "grant", "--principal", principal, "--scope", "*", "--role", role);
      assert(ok(g, "grant"), `${role} granted to ${name}: ${JSON.stringify(g)}`);
    }
    const s = await browserSession(server.origin, name);
    return { token: s.id, principal, cookies: s.cookies };
  }
  /** A page signed in as `who` (another()) rather than the owner; `sent` every frame its sockets send. */
  async function openAs(who, route) {
    const { context, page, seen } = await openPage("", { signedIn: false });
    await context.clearCookies();
    await context.addCookies(who.cookies);
    const sent = [];
    page.on("websocket", (ws) => ws.on("framesent", (f) => sent.push(String(f.payload))));
    await page.goto(`${server.origin}/app/${route}`);
    return { context, page, seen, sent };
  }
  /** Revokes `principal`'s grant on `scope`. */
  const revoke = (principal, scope) => sy("members", "revoke", "--principal", principal, "--scope", scope);
  /** ACCESS-74: the users page's rows, and the directory they are checked against. */
  const users = {
    /** An organization with a shortcode that roots a ticket (a dev user's own organization has none). */
    org: () => ctx.groupsNow().find((g) => g.root).address.split(":")[0],
    code: (org) => ctx.groupsNow().find((g) => g.root && g.address.startsWith(org + ":")),
    /** The directory's entries now, read as the owner. */
    dir: () => sy("members", "directory").filter((e) => e.type === "entry"),
    /** The member ids holding `role` on `scope`. */
    holding: (scope, role) => new Set(users.dir().filter((e) => e.scope === scope && e.role === role).map((e) => e.member)),
    /** One member's grants as the directory says them, `{ scope: role }` as sorted JSON (a dev user holds its own organization too). */
    of: (member) => JSON.stringify(Object.fromEntries(users.dir().filter((e) => e.member === member).map((e) => [e.scope, e.role]).sort())),
    /** `grants` (`{ scope: role }`, a null role for none) laid over `before` (of()'s), as of() would say it. */
    with: (before, grants) => JSON.stringify(Object.fromEntries(Object.entries({ ...JSON.parse(before), ...grants }).filter(([, r]) => r).sort())),
    /** Picks `text` in the search-select labelled `label` inside `within`. */
    async choose(page, within, label, text) {
      const field = within.getByRole("combobox", { name: label, exact: true });
      await field.click();
      await field.fill(text);
      // A search-select's list, not a native select's options.
      await page.getByRole("listbox").getByRole("option", { name: text, exact: true }).waitFor();
      await field.press("Enter");
    },
    /** How many members.set_access calls the page has sent. */
    writes: async (page) => (await sentCalls(page)).filter((c) => c.method === "members.set_access").length,
    /** Whether anything runs off the side. */
    fits: (page) => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
    /** ACCESS-75: a member's row opens their panel, where what they hold is changed; the panel. */
    async opened(page, member) {
      const panel = page.locator(`[data-surface=users-panel][data-panel-member="${member}"]`);
      if (!(await panel.count())) await page.locator(`[data-surface=users-list] [data-member="${member}"] [data-field=name]`).click();
      await panel.waitFor();
      return panel;
    },
  };

  await test("permission_keys_are_only_fetched_on_reveal", async () => {
    const { page, context } = await openPage("", { signedIn: false });
    const operator = sy("members", "list").find(e => e.grant?.granted_by === "--admin" && e.grant.principal.startsWith("key:")).grant.principal;
    const scope = "hypermemetic:";
    assert(ok(sy("members", "grant", "--principal", operator, "--scope", scope, "--role", "viewer"), "grant"), "second grant on the same key");
    try {
      await context.addCookies((await browserSession(server.origin, "owner")).cookies);
      const received = [];
      page.on("websocket", ws => ws.on("framereceived", f => received.push(String(f.payload))));
      await page.goto(server.origin + "/app/#/permissions");
      const panel = page.locator('[data-surface="permissions"]');
      const member = panel.locator("[data-member]").filter({ has: page.getByRole("combobox", { name: "Role on " + scope, exact: true }) })
        .filter({ has: page.getByRole("button", { name: "Show public key" }) });
      await member.waitFor();
      assert(await member.locator("tbody tr").count() >= 2, "both scopes on one member");
      // The sidebar (app-top, on every page of app-frame's, APP-120) reads the newest move of `ui.history` for the live
      // version's pages, and a move names who made it (`by`, here the operator, who pushed the bundles): that is the
      // framework's history, not the permissions page's members. Every other frame stays free of the key.
      const leaked = received.filter((f) => f.includes(operator) && !f.includes('"content_type":"ui.history"'));
      assert(leaked.length === 0, `operator key absent before reveal: ${leaked.map((f) => f.slice(0, 300)).join(" | ")}`);
      // Keep the locator valid after the button changes its name.
      const entry = panel.locator(`[data-member="${await member.getAttribute("data-member")}"]`);
      await entry.getByRole("button", { name: "Show public key" }).click();
      await eventually("one key revealed", async () => await panel.locator("code").count() === 1 && await entry.locator("code").textContent() === operator);
      await entry.getByRole("button", { name: "Hide public key" }).click();
      assert(await panel.locator("code").count() === 0, "key hidden on every grant");
      const role = entry.getByRole("combobox", { name: "Role on " + scope, exact: true });
      const choose = async (field, text) => {
        await field.click();
        await field.fill(text);
        await page.getByRole("option", { name: text, exact: true }).waitFor();
        await field.press("Enter");
      };
      await role.click();
      await role.fill("agent_user");
      assert(await entry.getByRole("option", { name: "agent_user", exact: true }).isVisible(), "private agent role is selectable");
      await role.fill("no such role");
      assert(await entry.getByText("No matches", { exact: true }).isVisible(), "empty search");
      await role.press("Escape");
      assert(await role.inputValue() === "viewer", "dismissing a search leaves the grant alone");
      await choose(role, "editor");
      await eventually("edited role confirmed", async () => await role.inputValue() === "editor");
      const row = entry.getByRole("row").filter({ has: page.getByRole("combobox", { name: "Role on " + scope, exact: true }) });
      await row.getByRole("button", { name: "Revoke" }).click();
      await eventually("grant removed", async () => await role.count() === 0);
      await entry.getByRole("button", { name: "Add scope" }).click();
      const save = entry.getByRole("button", { name: "Save grant" });
      assert(!await save.isEnabled(), "no grant destination selected");
      await choose(entry.getByRole("combobox", { name: "Organization", exact: true }), "hypermemetic");
      await choose(entry.getByRole("combobox", { name: "Applies to" }), "Ticket and descendants");
      assert(!await save.isEnabled(), "ticket subtree requires a ticket");
      await choose(entry.getByRole("combobox", { name: "Organization", exact: true }), "All organizations (*)");
      assert(await entry.locator("output").innerText() === "*", "global scope shown explicitly");
      await choose(entry.getByRole("combobox", { name: "Organization", exact: true }), "hypermemetic");
      assert(await entry.locator("output").innerText() === scope, "org switch clears earlier target");
      await save.click();
      await eventually("org grant saved", async () => await role.inputValue() === "viewer");
      const tree = ctx.groupsNow().find(g => g.root && g.address.startsWith(scope));
      assert(tree, "a seeded ticket in the organization");
      const shortcode = scope + tree.shortcode;
      const target = "under " + tree.root;
      try {
        await row.getByRole("button", { name: "Edit", exact: true }).click();
        const form = entry.getByRole("form", { name: "Edit permission on " + scope, exact: true });
        const saveEdit = form.getByRole("button", { name: "Save changes" });
        await eventually("existing scope prefilled", async () => await form.locator("output").innerText() === scope);
        assert(await form.getByLabel("Role", { exact: true }).inputValue() === "viewer", "existing role prefilled");
        await choose(form.getByLabel("Organization", { exact: true }), "All organizations (*)");
        await saveEdit.click();
        await eventually("existing destination protected", async () => (await panel.getByRole("alert").innerText()).includes("already has a grant"));
        await form.getByRole("button", { name: "Cancel" }).click();
        assert(await role.inputValue() === "viewer", "original grant kept after cancel");
        await row.getByRole("button", { name: "Edit", exact: true }).click();
        await choose(form.getByLabel("Applies to", { exact: true }), "Shortcode");
        await choose(form.getByLabel("Shortcode", { exact: true }), tree.address.slice(scope.length));
        await saveEdit.click();
        const codeRow = entry.getByRole("row").filter({ has: page.getByRole("combobox", { name: "Role on " + shortcode, exact: true }) });
        const editScope = codeRow.getByRole("button", { name: "Edit scope " + shortcode, exact: true });
        await editScope.focus();
        await editScope.press("Enter");
        const codeForm = entry.getByRole("form", { name: "Edit permission on " + shortcode, exact: true });
        await eventually("shortcode prefilled", async () => await codeForm.getByLabel("Shortcode", { exact: true }).inputValue() === tree.address.slice(scope.length));
        assert(await codeForm.getByLabel("Shortcode", { exact: true }).evaluate(el => el === document.activeElement), "scope opens on the current shortcode");
        await choose(codeForm.getByLabel("Applies to", { exact: true }), "Ticket and descendants");
        await codeForm.getByLabel("Find a ticket", { exact: true }).fill(tree.root);
        await codeForm.locator(`[data-pick="${tree.root}"]`).click();
        await choose(codeForm.getByLabel("Role", { exact: true }), "editor");
        await codeForm.getByRole("button", { name: "Save changes" }).click();
        const movedRole = entry.getByRole("combobox", { name: "Role on " + target, exact: true });
        await eventually("scope and role replaced", async () => await role.count() === 0 && await movedRole.inputValue() === "editor");
        await page.reload();
        const movedRow = entry.getByRole("row").filter({ has: page.getByRole("combobox", { name: "Role on " + target, exact: true }) });
        await movedRow.getByRole("button", { name: "Edit", exact: true }).click();
        const ticketForm = entry.getByRole("form", { name: "Edit permission on " + target, exact: true });
        await eventually("stored ticket scope reopened", async () => (await ticketForm.locator("output").innerText()).startsWith("under " + scope));
        await choose(ticketForm.getByLabel("Role", { exact: true }), "viewer");
        await ticketForm.getByRole("button", { name: "Save changes" }).click();
        await eventually("same ticket scope still held", async () => await movedRole.inputValue() === "viewer" && await ticketForm.count() === 0);
      } finally { revoke(operator, target); revoke(operator, shortcode); }
    } finally {
      revoke(operator, scope);
      await context.close();
    }
  });

  // ACCESS-69: a person's row says how they sign in, as the directory answers it from their own
  // sign-in; a key's row does not. The person is a dev user signed in for real, so what the page
  // shows is what the throwaway's login said of them, read back over the wire and compared.
  await test("permissions_say_how_a_person_signs_in", async () => {
    const ada = await another("ada-signs-in", "viewer");
    const hers = await openAs(ada, "#/board");
    const { page, context } = await openPage("", { signedIn: false });
    try {
      // Her own verified call is what the service notes her sign-in from.
      await eventually("her page has called", async () => hers.sent.some((f) => f.includes("tickets.")));
      let entry;
      await eventually("the directory says how she signs in", async () => {
        entry = sy("members", "directory").find((e) => e.type === "entry" && e.identity && !e.has_key);
        return !!entry;
      });
      const said = entry.identity;
      assert(said.provider || said.method, `the login named a provider or a method: ${JSON.stringify(said)}`);
      const keys = sy("members", "directory").filter((e) => e.type === "entry" && e.has_key);
      assert(keys.length > 0 && keys.every((e) => !("identity" in e)), "a key's entry carries no identity");

      await context.addCookies((await browserSession(server.origin, "owner")).cookies);
      await page.goto(server.origin + "/app/#/permissions");
      const panel = page.locator('[data-surface="permissions"]');
      const row = panel.locator(`[data-member="${entry.member}"]`);
      await row.waitFor();
      const who = row.locator('[data-surface="member-sign-in"]');
      await who.waitFor();
      const shown = async (field) => ((await who.locator(`[data-field="${field}"]`).count()) ? text(who.locator(`[data-field="${field}"]`)) : null);
      if (said.email) assert((await shown("email")) === said.email, `her email is shown: ${await shown("email")}`);
      else assert((await shown("email")) === null, "no email answered, none shown");
      const how = await shown("sign-in");
      assert(how && how.length > 0, "how she signs in is shown");
      if (said.method === "githuboauth") assert(how.startsWith("GitHub"), `GitHub in words: ${how}`);
      // A username that is the row's own heading, or the email beside it, is not said twice.
      const named = said.username === (entry.names[0] ?? "Unnamed member") || said.username === said.email;
      assert((await text(row.locator("h2"))) === (entry.names[0] ?? "Unnamed member"), "the row is headed by her name");
      assert(((await shown("username")) !== null) === (!!said.username && !named), "the username is shown when it says something new");
      // A key's row keeps its button and says nothing of a sign-in.
      const key = panel.locator("[data-member]").filter({ has: page.getByRole("button", { name: "Show public key" }) }).first();
      await key.waitFor();
      assert((await key.locator('[data-surface="member-sign-in"]').count()) === 0, "a key's row has no sign-in line");
      assert((await row.getByRole("button", { name: "Show public key" }).count()) === 0, "a person's row has no key to show");
    } finally {
      revoke(ada.principal, "*");
      await hers.context.close();
      await context.close();
    }
  });

  // ACCESS-71: the users page (#/users, users-list) — one row a member, what the directory said of
  // them, a find field, a row that opens the permissions page on its member, and Waiting. The
  // people are dev users signed in for real, so a row is checked against the directory's answer.
  await test("users_one_row_a_member_found_and_opened", async () => {
    const ivy = await another("ivy-users-page", "viewer");
    assert(ok(sy("members", "grant", "--principal", ivy.principal, "--scope", "hypermemetic:", "--role", "editor"), "grant"), "a second grant for her");
    const hers = await openAs(ivy, "#/board");
    const { page, context } = await openPage("#/users");
    try {
      await eventually("her page has called", async () => hers.sent.some((f) => f.includes("tickets.")));
      let dir, entry;
      await eventually("the directory says who she is", async () => {
        dir = sy("members", "directory").filter((e) => e.type === "entry");
        const mine = new Set(dir.filter((e) => e.identity && !e.has_key && e.scope === "hypermemetic:" && e.role === "editor").map((e) => e.member));
        entry = dir.find((e) => mine.has(e.member) && e.scope === "*");
        return !!entry;
      });
      const members = new Set(dir.map((e) => e.member));
      const list = page.locator("[data-surface=users-list]");
      await eventually("every member is one row", async () => (await list.locator("[data-member]").count()) === members.size);
      const row = list.locator(`[data-member="${entry.member}"]`);
      assert((await row.count()) === 1, "a member with two grants is one row");
      const holds = await text(row.locator("[data-field=holds]"));
      assert(holds.includes("viewer") && holds.includes("editor") && holds.includes("hypermemetic:"), `both grants said: ${holds}`);
      assert((await text(row.locator("[data-field=name]"))) === (entry.names[0] ?? "Unnamed member"), "her name heads the row");
      const said = entry.identity;
      const field = async (f) => ((await row.locator(`[data-field=${f}]`).count()) ? text(row.locator(`[data-field=${f}]`)) : null);
      if (said.email) assert((await field("email")) === said.email, `her email is shown: ${await field("email")}`);
      else assert((await field("email")) === null, "no email answered, none shown");
      assert(((await field("sign-in")) ?? "").length > 0, "how she signs in is said");
      // Counts: people first, keys after; a key's row offers its public key and says it is a key.
      const kinds = await list.locator("[data-member]").evaluateAll((rows) => rows.map((r) => r.dataset.kind));
      const order = ["person", "key", "team", "everyone"];
      assert(kinds.every((k, i) => i === 0 || order.indexOf(kinds[i - 1]) <= order.indexOf(k)), `people, then keys, then teams and everyone: ${kinds}`);
      const key = list.locator("[data-member][data-kind=key]").first();
      if (await key.count()) {
        assert((await text(key.locator("[data-field=sign-in]"))) === "A key", "a key's row says it is a key");
        // ACCESS-75: its public key is shown in its panel, on asking.
        const keyPanel = await users.opened(page, await key.getAttribute("data-member"));
        await keyPanel.getByRole("button", { name: "Show public key" }).click();
        await eventually("its public key shown", async () => (await keyPanel.locator("[data-field=public-key]").count()) === 1);
        assert((await text(keyPanel.locator("[data-field=public-key]"))).startsWith("key:"), "the key's principal");
        await page.keyboard.press("Escape");
        await eventually("the panel closed", async () => (await keyPanel.count()) === 0);
      }
      // Typing narrows: part of her email (else her name), whatever its case.
      const part = (said.email ? said.email.split("@")[0] : entry.names[0]).slice(0, 8).toUpperCase();
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await list.evaluate(el => el.style.setProperty("--m-small", "1500ms"));
      await list.locator("[data-field=find]").fill(part);
      const departing = list.locator("tr[data-member][inert]").first();
      await departing.waitFor({ state: "attached" });
      const phases = await departing.evaluate(async el => {
        const animation = el.getAnimations().find(a => a.effect.getKeyframes().some(f => "--flow-content" in f));
        if (!animation) throw Error("the departing directory row has no layout transition");
        animation.pause();
        const sample = async fraction => {
          animation.currentTime = animation.effect.getTiming().duration * fraction;
          await new Promise(requestAnimationFrame);
          return { height: el.getBoundingClientRect().height, opacity: Number(getComputedStyle(el).opacity) };
        };
        const phases = [await sample(0), await sample(0.25), await sample(0.8)];
        animation.finish();
        return phases;
      });
      const [start, fading, closing] = phases;
      assert(fading.opacity < start.opacity && Math.abs(fading.height - start.height) <= 1, "the row fades in its original space");
      assert(closing.opacity === 0 && closing.height < fading.height && closing.height > 0, "the gap closes after the row disappears");
      await list.evaluate(el => el.style.removeProperty("--m-small"));
      await eventually("only matching rows remain", async () =>
        (await list.locator("[data-member][inert]").count()) === 0 && (await list.locator("[data-member]").count()) < members.size && (await row.count()) === 1);
      await list.locator("[data-field=find]").fill("zz-nobody-zz");
      await eventually("nobody matches, said", async () => (await list.locator("[data-empty]").count()) === 1 && (await list.locator("[data-member]").count()) === 0);
      await list.locator("[data-field=find]").fill(part);
      // A row opens the member; their panel opens the permissions page at their card, marked (ACCESS-75).
      await (await users.opened(page, entry.member)).locator("[data-action=permissions]").click();
      await eventually("the address names her", async () => page.url().includes(`#/permissions?member=${entry.member}`));
      const card = page.locator(`[data-surface=permissions] [data-member="${entry.member}"]`);
      await card.waitFor();
      await eventually("her card is marked and in view", async () => (await card.getAttribute("data-marked")) !== null && (await card.isVisible())
        && (await card.evaluate((e) => { const r = e.getBoundingClientRect(); return r.top >= -1 && r.top < innerHeight; })));
      assert((await page.locator("[data-surface=permissions] [data-marked]").count()) === 1, "one card marked");
      // And the permissions page links back.
      await page.locator("[data-surface=permissions] nav").getByRole("link", { name: "Users" }).click();
      await eventually("back on the users page", async () => (await page.locator("[data-surface=users-list] [data-member]").count()) === members.size);
    } finally {
      revoke(ivy.principal, "*");
      revoke(ivy.principal, "hypermemetic:");
      await hers.context.close();
      await context.close();
    }
  });

  // ACCESS-77: a member's panel says their own organization apart from what they were given ("Holds"
  // reads no direct grants when it is all they hold), and draws their usage and history in place for
  // an admin of `*` — asked by member id, so no principal is sent or drawn — with the usage page a link away.
  await test("users_panel_shows_the_own_organization_and_the_usage_in_place", async () => {
    const jo = await another("jo-users-usage", null);
    const hers = await openAs(jo, "#/board");
    const { page, context } = await openPage("#/users");
    try {
      let entry;
      // Her first sign-in made it (she holds nothing else); found by asking whose each own organization is.
      await eventually("the directory lists her own organization, marked", async () => {
        entry = sy("members", "directory").filter((e) => e.type === "entry" && e.personal)
          .find((e) => sy("members", "principal_of", "--member", e.member).some((r) => r.principal === jo.principal));
        return !!entry;
      });
      assert(sy("members", "requests").some((w) => w.principal === jo.principal), "she is still waiting");
      const list = page.locator("[data-surface=users-list]");
      const row = list.locator(`[data-member="${entry.member}"]`);
      await row.waitFor();
      assert((await text(row.locator("[data-field=holds]"))).includes("No direct grants"), `her own organization is no grant given: ${await text(row.locator("[data-field=holds]"))}`);
      const panel = await users.opened(page, entry.member);
      const own = entry.scope.replace(/:$/, "");
      assert((await text(panel.locator("[data-field=own-org]"))) === `Own organization: ${own}`, "her own organization said apart");
      const usage = panel.locator("[data-surface=users-usage]");
      await eventually("her usage drawn in place", async () => (await usage.locator("[data-surface=quota-usage][data-member] [data-field=stored]").count()) === 1);
      await eventually("her history drawn in place", async () => (await usage.locator("[data-surface=quota-history][data-whose=member]").count()) === 1
        && (await usage.locator("[data-surface=quota-history] [data-refused]").count()) === 0);
      assert((await usage.locator("[data-action=usage-page]").getAttribute("href")) === "#/usage", "a link to the usage page");
      const asked = (await sentCalls(page)).filter((c) => c.method === "quota.usage" || c.method === "quota.history");
      assert(asked.some((c) => JSON.stringify(c).includes(entry.member)), "asked by her member id");
      assert(!JSON.stringify(await sentCalls(page)).includes(jo.principal) && !(await page.content()).includes(jo.principal), "her principal neither sent nor drawn");
    } finally {
      await hers.context.close();
      await context.close();
    }
  });

  await test("users_waiting_and_someone_who_administers_nothing", async () => {
    // Someone who signed in and holds nothing is waiting: the owner (an admin of `*`) sees them.
    const kit = await another("kit-waits");
    const theirs = await openAs(kit, "#/board");
    const { page, context } = await openPage("#/users");
    const viewer = await another("val-views", "viewer");
    const vals = await openAs(viewer, "#/users");
    try {
      let w;
      await eventually("the service says she waits", async () => {
        w = sy("members", "requests").find((e) => e.type === "waiting" && e.principal === kit.principal);
        return !!w;
      });
      await page.reload();
      const waiting = page.locator("[data-surface=users-waiting]");
      await waiting.waitFor();
      const row = waiting.locator("[data-waiting]").filter({ hasText: w.name ?? "Unnamed" });
      // ACCESS-74: her first role is given in her row — a button, her principal sent and never drawn.
      const grant = row.locator("[data-action=grant]");
      await grant.waitFor();
      assert((await grant.getAttribute("href")) === null, "a button, not a link to the permissions page");
      await grant.click();
      const org = users.org();
      const before = users.holding(org + ":", "viewer");
      const form = page.locator("[data-surface=users-panel]").getByRole("form", { name: "Grant access to " + (w.name ?? "Unnamed") });
      await form.waitFor();
      assert((await form.getByLabel("Principal ID").count()) === 0, "no field shows her principal");
      await users.choose(page, form, "Organization", org);
      await users.choose(page, form, "Role", "viewer");
      await form.locator("[data-action=save-grant]").click();
      await eventually("she leaves Waiting", async () => (await row.count()) === 0);
      assert(!sy("members", "requests").some((e) => e.type === "waiting" && e.principal === kit.principal), "the service no longer says she waits");
      const now = sy("members", "list").filter((e) => e.grant?.principal === kit.principal && e.grant.scope.startsWith(org + ":")).map((e) => e.grant);
      assert(now.length === 1 && now[0].scope === org + ":" && now[0].role === "viewer", `viewer on ${org}: — ${JSON.stringify(now)}`);
      const hers = [...users.holding(org + ":", "viewer")].filter((m) => !before.has(m));
      assert(hers.length === 1, `one member more holds viewer on ${org}: ${JSON.stringify(hers)}`);
      const person = page.locator(`[data-surface=users-list] [data-member="${hers[0]}"][data-kind=person]`);
      await eventually("she is a row among the people, holding viewer there", async () => (await person.locator(`li.u-g[data-scope="${org}:"][data-role=viewer]`).count()) === 1);
      assert(!page.url().includes(encodeURIComponent(kit.principal)) && !page.url().includes(kit.principal), "her principal is not in the address");
      assert(!(await page.content()).includes(kit.principal), "nor anywhere on the page");

      // A viewer administers nothing: told so in the service's words, nobody listed.
      const list = vals.page.locator("[data-surface=users-list]");
      await list.locator("[data-refused]").waitFor();
      const said = await text(list.locator("[data-refused]"));
      assert(said.length > 0 && said !== "Request refused", `the service's refusal: ${said}`);
      assert((await list.locator("[data-member]").count()) === 0 && (await list.locator("[data-waiting]").count()) === 0, "nobody listed");
    } finally {
      revoke(viewer.principal, "*");
      revoke(kit.principal, users.org() + ":");
      await theirs.context.close();
      await vals.context.close();
      await context.close();
    }
  });

  // ACCESS-73: someone who signed in and holds nothing lands on `#/` and is told they wait for an
  // admin, with a field for a note; one over 1 KiB is refused in the service's words and the note
  // before stands; an admin of `*` reads it under Waiting on #/users; their first grant takes it away.
  await test("a_person_who_holds_nothing_leaves_a_note_the_admin_reads", async () => {
    // DOCS-14: the start page — a doc labelled `start-here` that everyone signed in reads — is drawn
    // under her notice, without the line that ties it to its spec.
    const made = (events) => events.find((e) => e.type === "created")?.ticket.id;
    const root = made(sy("tickets", "create", "--epic", "STARTDOC", "--kind", "scope", "--title", "docs for everyone"));
    const start = made(sy("tickets", "create", "--epic", "STARTDOC", "--kind", "doc", "--parent", root, "--title", "Start here",
      "--body", "**Fulfils:** STARTDOC-1 › start › *a first page*\n\n# Start here\n\nThe programs you need, and the shape of a command."));
    assert(root && start, `the start page made: ${root} ${start}`);
    assert(ok(sy("tickets", "label", "--id", start, "--add", "start-here"), "labels_changed"), "labelled");
    assert(ok(sy("members", "grant", "--everyone", "true", "--scope", "STARTDOC", "--role", "viewer"), "grant"), "everyone reads it");
    const nia = await another("nia-waits");
    const hers = await openAs(nia, "");
    const { page, context } = await openPage("#/users");
    const said = "I'm on the kiln team, I need the KILN tickets";
    const listed = () => sy("members", "requests").find((e) => e.type === "waiting" && e.principal === nia.principal);
    try {
      const notice = hers.page.locator("[data-surface=waiting-note]");
      await notice.waitFor();
      assert((await text(notice.locator("h2"))).includes("waiting for access"), "she is told she waits");
      assert((await hers.page.locator("[data-slot=editor-screen]").count()) === 0, "no notes surface under it");
      assert((await text(notice.locator(".wn-say"))).includes("Your own organization is ready"), "she is told her own is hers");
      const first = hers.page.locator("[data-surface=start-here] [data-field=page]");
      await first.waitFor();
      assert((await text(first)).includes("the shape of a command"), `the start page under it: ${await text(first)}`);
      assert(!(await text(first)).includes("Fulfils"), "without the tracker's own line");
      const field = notice.locator("[data-field=note-text]");
      const send = notice.locator("[data-action='members.note']");
      // Over the limit: the service refuses it, naming the limit; nothing kept.
      await field.fill("n".repeat(2048));
      await send.click();
      await notice.locator("[data-refused]").waitFor();
      assert((await text(notice.locator("[data-refused]"))).includes("1024"), `the limit named: ${await text(notice.locator("[data-refused]"))}`);
      assert(!listed()?.note, "nothing kept");
      // Her note: kept, shown back to her, and on the waiting list.
      await field.fill(said);
      await send.click();
      await notice.locator("[data-sent]").waitFor();
      assert((await text(notice.locator("[data-field=kept-note] [data-field=note]"))) === said, "her note shown back");
      // Too long again: refused, and the note before stands.
      await field.fill("m".repeat(2048));
      await send.click();
      await notice.locator("[data-refused]").waitFor();
      assert(listed()?.note === said, `the note before stands: ${JSON.stringify(listed())}`);
      // Her page again: her note, read back from the service.
      await hers.page.reload();
      await eventually("her note after a reload", async () => (await hers.page.locator("[data-surface=waiting-note] [data-field=note]").count()) === 1
        && (await text(hers.page.locator("[data-surface=waiting-note] [data-field=note]"))) === said);

      // The admin of `*`: her row under Waiting carries the note, beside the way to grant her.
      await page.reload();
      // ACCESS-74: the way to grant is a button in the row now, so the row is found by her name.
      const row = page.locator("[data-surface=users-waiting] [data-waiting]").filter({ hasText: listed()?.name ?? "Unnamed" });
      await row.locator("[data-action=grant]").waitFor();
      assert((await text(row.locator("[data-field=note]"))) === said, "the note on her row");

      // Her first grant: no longer waiting, and the note goes with it.
      assert(ok(sy("members", "grant", "--principal", nia.principal, "--scope", "*", "--role", "viewer"), "grant"), "granted");
      await eventually("off the waiting list", async () => !listed());
      await hers.page.reload();
      await eventually("no notice for someone who holds a role", async () => (await hers.page.locator("[data-slot=editor-screen]").count()) === 1);
      assert((await hers.page.locator("[data-surface=waiting-note]").count()) === 0, "no notice");
      // That grant gave her her own organization too, so she never waits again; that the note left
      // the file with it is tests/auth_protocol.rs's (a_newcomer_leaves_a_note_the_admins_read_through_a_restart).
    } finally {
      revoke(nia.principal, "*");
      sy("members", "revoke", "--everyone", "true", "--scope", "STARTDOC");
      await hers.context.close();
      await context.close();
    }
  });

  // ACCESS-80: an agent with a key of its own asks to be connected (`members.pair`: its pairing
  // code, its ask kept); a person who holds nothing but their own organization types the code on
  // the permissions page, sees who shows it, and grants it there — the key never drawn.
  await test("an_agent_asks_to_be_connected_and_its_person_grants_it_by_the_code", async () => {
    const keyFile = path.join(work, "pair-agent.key");
    const agent = makeKey(keyFile);
    const ws = `ws://127.0.0.1:${server.ws}`;
    const asked = (await keyCall(ws, keyFile, "kiln-bot", "members.pair", { note: "kiln-bot on the laptop" })).find((e) => e.type === "pair");
    assert(asked?.code && asked.waiting === true && asked.principal === agent, `asked: ${JSON.stringify(asked)}`);
    const ona = await another("ona-owns");
    const hers = await openAs(ona, "#/permissions");
    try {
      const box = hers.page.locator("[data-surface=agent-connect]");
      await box.waitFor();
      await box.locator("[data-field=code]").fill("AAAA-AAA" + (asked.code.endsWith("A") ? "B" : "A"));
      await box.locator("[data-action='members.pairing']").click();
      await box.locator("[data-none]").waitFor();
      await box.locator("[data-field=code]").fill(asked.code.toLowerCase().replace("-", " "));
      await box.locator("[data-action='members.pairing']").click();
      const found = box.locator("[data-waiting]");
      await found.waitFor();
      assert((await text(found.locator("[data-field=name]"))) === "kiln-bot", "the name it signed in as");
      assert((await text(found.locator("[data-field=note]"))) === "kiln-bot on the laptop", "what it said it is");
      assert(!(await text(box)).includes(agent.slice(4, 20)), "its key is not drawn");
      const mine = sy("orgs", "list").map((e) => e.org).find((o) => o?.owner === ona.principal)?.name;
      assert(mine, "her own organization");
      const form = found.getByRole("form", { name: "Grant access to kiln-bot" });
      await users.choose(hers.page, form, "Organization", mine);
      await users.choose(hers.page, form, "Role", "editor");
      await form.locator("[data-action=save-grant]").click();
      await eventually("the agent holds editor on her organization", async () =>
        sy("members", "list").some((e) => e.grant?.principal === agent && e.grant.role === "editor" && e.grant.scope.startsWith(mine + ":")));
      const again = (await keyCall(ws, keyFile, "kiln-bot", "members.pair", {})).find((e) => e.type === "pair");
      assert(again?.waiting === false, `connected: ${JSON.stringify(again)}`);
    } finally {
      await hers.context.close();
    }
  });

  // ACCESS-74: what a member holds is changed in their row on the users page. The member is a
  // made-up principal granted by the owner; every change is made on the page and read back from the
  // directory afresh. Changing a role, stepping back from a removal, removing, and the operator's grant.
  await test("users_a_role_changed_and_a_grant_removed_in_the_row", async () => {
    const org = users.org();
    const tree = users.code(org);
    assert(tree, `a shortcode in ${org}`);
    const scope = org + ":", code = org + ":" + tree.shortcode;
    const pia = devPrincipal("pia-users-edit");
    assert(ok(sy("members", "grant", "--principal", pia, "--scope", scope, "--role", "viewer"), "grant"), "viewer on the organization");
    assert(ok(sy("members", "grant", "--principal", pia, "--scope", code, "--role", "chatter"), "grant"), "chatter on a shortcode");
    const { page, context } = await openPage("#/users");
    try {
      const [member] = [...users.holding(code, "chatter")];
      assert(member, "pia in the directory");
      const start = users.of(member);
      assert(start === users.with(start, { [scope]: "viewer", [code]: "chatter" }), `her grants: ${start}`);
      const row = await users.opened(page, member);
      const role = (s) => row.getByRole("combobox", { name: "Role on " + s, exact: true });
      await role(scope).waitFor();
      assert((await role(scope).inputValue()) === "viewer" && (await role(code).inputValue()) === "chatter", "each grant's role is its select");

      // Scenario: changing a role — editor picked on the organization's viewer grant.
      await role(scope).selectOption("editor");
      await eventually("the directory says editor", async () => users.of(member) === users.with(start, { [scope]: "editor" }));
      await eventually("and the row", async () => (await role(scope).inputValue()) === "editor" && !(await role(scope).isDisabled()));
      assert((await role(code).inputValue()) === "chatter", "her other grant as it was");

      // Scenario: stepping back from a removal — nothing written, the row unchanged.
      const writes = await users.writes(page);
      const line = row.locator(`li.u-g[data-scope="${code}"]`);
      await line.locator("[data-action=remove]").click();
      const asked = line.getByRole("group", { name: `Remove chatter on ${code}?` });
      await asked.waitFor();
      assert(await role(code).isDisabled(), "the grant is held while the question stands");
      await asked.locator("[data-action=remove-keep]").click();
      await eventually("the question gone", async () => (await asked.count()) === 0);
      assert((await users.writes(page)) === writes, "nothing written");
      assert(users.of(member) === users.with(start, { [scope]: "editor" }), `the directory unchanged: ${users.of(member)}`);
      assert((await role(code).inputValue()) === "chatter" && !(await role(code).isDisabled()), "the row unchanged");

      // Scenario: removing a grant — confirmed in the row; the other grant as it was.
      await line.locator("[data-action=remove]").click();
      await asked.locator("[data-action=remove-confirm]").click();
      await eventually("the grant gone from the row", async () => (await line.count()) === 0);
      assert(users.of(member) === users.with(start, { [scope]: "editor", [code]: null }), `the directory: ${users.of(member)}`);
      assert((await role(scope).inputValue()) === "editor", "her other grant still drawn");
      assert((await users.writes(page)) === writes + 1, "one write");

      // Scenario: the operator's grant — shown, marked, nothing to change or remove.
      const op = users.dir().find((e) => e.operator);
      assert(op, "the directory marks an operator's grant");
      const opLine = page.locator(`[data-surface=users-list] [data-member="${op.member}"] li.u-g[data-operator][data-scope="${op.scope}"]`);
      await opLine.waitFor();
      assert((await text(opLine)).includes("operator"), "marked as the operator's");
      assert((await opLine.locator("select, button").count()) === 0, "no way to change or remove it");
    } finally {
      revoke(pia, scope);
      revoke(pia, code);
      await context.close();
    }
  });

  // ACCESS-74: "Add access" in a row gives a role on another scope; a change the service refuses is
  // said in its words, and the row stays as the directory has it. The refusal is a real one: an admin
  // of the organization alone, signed in for real, asks for a grant on `*`.
  await test("users_access_added_in_the_row_and_a_refusal_said", async () => {
    const org = users.org();
    const tree = users.code(org);
    const scope = org + ":", code = org + ":" + tree.shortcode;
    const quinn = devPrincipal("quinn-users-add");
    assert(ok(sy("members", "grant", "--principal", quinn, "--scope", scope, "--role", "deployer"), "grant"), "deployer on the organization");
    const rae = await another("rae-org-admin", null);
    assert(ok(sy("members", "grant", "--principal", rae.principal, "--scope", scope, "--role", "admin"), "grant"), "admin of the organization alone");
    const { page, context } = await openPage("#/users");
    const hers = await openAs(rae, "#/users");
    try {
      const [member] = [...users.holding(scope, "deployer")];
      assert(member, "quinn in the directory");
      const start = users.of(member);
      const row = await users.opened(page, member);

      // Scenario: a role on another scope — an organization, one of its shortcodes, editor, saved.
      await row.locator("[data-action=add-access]").click();
      const form = row.getByRole("form", { name: /^Add access for / });
      await form.waitFor();
      await users.choose(page, form, "Organization", org);
      await users.choose(page, form, "Applies to", "Shortcode");
      await users.choose(page, form, "Shortcode", tree.address.slice(scope.length));
      await users.choose(page, form, "Role", "editor");
      assert((await text(form.locator("output"))) === code, `the scope said: ${await text(form.locator("output"))}`);
      await form.locator("[data-action=save-grant]").click();
      await eventually("the row shows editor on the shortcode", async () => (await row.getByRole("combobox", { name: "Role on " + code, exact: true }).inputValue().catch(() => "")) === "editor");
      assert((await form.count()) === 0, "the editor closed");
      assert(users.of(member) === users.with(start, { [code]: "editor" }), `the directory: ${users.of(member)}`);

      // Scenario: the service refuses — said in its words, the row as the directory has it.
      await hers.page.locator(`[data-surface=users-list] [data-member="${member}"]`).waitFor();
      const theirs = await users.opened(hers.page, member);
      await theirs.locator("[data-action=add-access]").click();
      const asked = theirs.getByRole("form", { name: /^Add access for / });
      await users.choose(hers.page, asked, "Organization", "All organizations (*)");
      await users.choose(hers.page, asked, "Role", "viewer");
      await asked.locator("[data-action=save-grant]").click();
      const refused = theirs.locator("[data-field=refused]");
      await refused.waitFor();
      const said = await text(refused);
      assert(said.length > 0 && said !== "Request refused" && said !== "The server did not confirm the change. Refresh to check.", `the service's words: ${said}`);
      assert(users.of(member) === users.with(start, { [code]: "editor" }), `nothing granted on *: ${users.of(member)}`);
      assert((await theirs.getByRole("combobox", { name: "Role on *", exact: true }).count()) === 0, "no grant on * drawn");
      assert((await theirs.getByRole("combobox", { name: "Role on " + scope, exact: true }).inputValue()) === "deployer", "the row as the directory has it");
    } finally {
      revoke(quinn, scope);
      revoke(quinn, code);
      revoke(quinn, "*");
      revoke(rae.principal, scope);
      await hers.context.close();
      await context.close();
    }
  });

  // ACCESS-74: on a phone — a role changed, a grant removed and access added at 390 wide, nothing
  // running off the side at any step.
  await test("users_changed_at_390_wide", async () => {
    const org = users.org();
    const tree = users.code(org);
    const scope = org + ":", code = org + ":" + tree.shortcode, under = "under " + tree.root;
    const rex = devPrincipal("rex-on-a-phone");
    assert(ok(sy("members", "grant", "--principal", rex, "--scope", scope, "--role", "viewer"), "grant"), "viewer on the organization");
    assert(ok(sy("members", "grant", "--principal", rex, "--scope", under, "--role", "agent_user"), "grant"), "agent_user under a ticket");
    const { page, context } = await openPage("#/users");
    try {
      await page.setViewportSize({ width: 390, height: 844 });
      const [member] = [...users.holding(under, "agent_user")];
      assert(member, "rex in the directory");
      const start = users.of(member);
      await page.locator(`[data-surface=users-list] [data-member="${member}"]`).scrollIntoViewIfNeeded();
      const row = await users.opened(page, member);
      const role = (s) => row.getByRole("combobox", { name: "Role on " + s, exact: true });
      await role(scope).waitFor();
      assert(await users.fits(page), "the page fits 390");

      await role(scope).selectOption("editor");
      await eventually("editor, said by the directory and the row", async () => users.of(member) === users.with(start, { [scope]: "editor" }) && (await role(scope).inputValue()) === "editor");

      const line = row.locator(`li.u-g[data-scope="${under}"]`);
      await line.locator("[data-action=remove]").click();
      await line.locator("[data-action=remove-confirm]").waitFor();
      assert(await users.fits(page), "the question fits");
      await line.locator("[data-action=remove-confirm]").click();
      await eventually("the grant gone", async () => (await line.count()) === 0 && users.of(member) === users.with(start, { [scope]: "editor", [under]: null }));

      await row.locator("[data-action=add-access]").click();
      const form = row.getByRole("form", { name: /^Add access for / });
      await form.waitFor();
      await users.choose(page, form, "Organization", org);
      await users.choose(page, form, "Applies to", "Shortcode");
      await users.choose(page, form, "Shortcode", tree.address.slice(scope.length));
      assert(await users.fits(page), "the editor fits");
      await form.locator("[data-action=save-grant]").click();
      await eventually("viewer on the shortcode", async () => (await role(code).inputValue().catch(() => "")) === "viewer");
      assert(await users.fits(page), "the page still fits");
      assert(users.of(member) === users.with(start, { [scope]: "editor", [under]: null, [code]: "viewer" }), `the directory: ${users.of(member)}`);
    } finally {
      revoke(rex, scope);
      revoke(rex, under);
      revoke(rex, code);
      await context.close();
    }
  });

  // ACCESS-67: asking an organization for a role on the permissions page, and an admin deciding there.
  // The person is a dev user signed in for real, holding viewer on one shortcode of the organization
  // (a role in it, none on the whole of it); the owner is an admin of `*`. Every request is made,
  // approved, declined and withdrawn through the pages, and read back from the service.
  const asking = {
    org: () => sy("orgs", "list").find((e) => e.type === "org").org.name,
    code: (org) => ctx.groupsNow().find((g) => g.root && g.address.startsWith(org + ":")),
    /** Picks `text` in the search-select labelled `label` inside `within`. */
    async choose(page, within, label, text) {
      const field = within.getByRole("combobox", { name: label, exact: true });
      await field.click();
      await field.fill(text);
      await page.getByRole("option", { name: text, exact: true }).waitFor();
      await field.press("Enter");
    },
    /** Asks `org` for `role` with `note` on the person's page, and the row it answers. */
    async ask(page, org, role, note) {
      const form = page.getByRole("form", { name: "Ask an organization for a role" });
      await asking.choose(page, form, "Organization", org);
      await asking.choose(page, form, "Role", role);
      if (note) await form.locator("[data-field=ask-note]").fill(note);
      await form.locator("[data-action=ask]").click();
      const mine = page.locator("[data-surface=access-mine]");
      const row = mine.locator("tr[data-request]").filter({ has: page.locator(`[data-field=role]:text-is("${role}")`) }).filter({ has: page.locator(`[data-field=org]:text-is("${org}")`) }).first();
      await row.waitFor();
      return row;
    },
    /** The service's own record of the request `id`, read as the owner (an admin of `*`). */
    record: (id, state) => sy("members", "access", "list", "--state", state).find((e) => e.type === "request" && e.request.id === id)?.request,
  };

  await test("access_asked_approved_and_a_held_role_replaced", async () => {
    const org = asking.org();
    const tree = asking.code(org);
    assert(tree, `a shortcode in ${org}`);
    const shortcode = org + ":" + tree.shortcode;
    const ada = await another("ada-asks-a-role", null);
    assert(ok(sy("members", "grant", "--principal", ada.principal, "--scope", shortcode, "--role", "viewer"), "grant"), "viewer on one shortcode");
    const hers = await openAs(ada, "#/permissions");
    const { page, context } = await openPage("", { signedIn: false });
    try {
      // She administers nothing: no grants, no refusal, the way to ask.
      const mine = hers.page.locator("[data-surface=access-mine]");
      await mine.waitFor();
      const perms = hers.page.locator("[data-surface=permissions]");
      assert((await perms.locator("section[data-member]").count()) === 0, "no grants drawn for someone who administers nothing");
      assert((await perms.locator("[data-surface=access-requests]").count()) === 0, "no requests to decide");
      assert((await perms.getByRole("alert").count()) === 0, `no refusal shown: ${await perms.getByRole("alert").allTextContents()}`);

      // Scenario: asked — open in her list, with Withdraw, and kept by the service.
      const row = await asking.ask(hers.page, org, "agent_user", "to attach my laptop");
      assert((await row.getAttribute("data-state")) === "open", "open");
      assert((await text(row.locator("[data-field=note]"))) === "to attach my laptop", "her note");
      assert((await row.locator("[data-action=withdraw]").count()) === 1, "Withdraw offered");
      const id = Number(await row.getAttribute("data-request"));
      const kept = asking.record(id, "open");
      assert(kept && kept.role === "agent_user" && kept.org === org && kept.note === "to attach my laptop", `the service keeps it: ${JSON.stringify(kept)}`);

      // The admin sees it named as the directory names her, and approves it.
      await context.addCookies((await browserSession(server.origin, "owner")).cookies);
      await page.goto(server.origin + "/app/#/permissions");
      const requests = page.locator("[data-surface=access-requests]");
      const req = requests.locator(`tr[data-request="${id}"]`);
      await req.waitFor();
      const dir = sy("members", "directory").filter((e) => e.type === "entry" && e.member === kept.member);
      assert(dir.length > 0, "she is in the directory");
      assert((await text(req.locator("[data-field=name]"))) === (dir[0].names[0] ?? "Unnamed member"), "named as the directory names her");
      assert((await text(req.locator("[data-field=role]"))) === "agent_user" && (await text(req.locator("[data-field=org]"))) === org, "role and organization");
      assert((await text(req.locator("[data-field=note]"))) === "to attach my laptop", "her note");
      assert(!(await requests.innerText()).includes(ada.principal), "no principal on the admin's row");
      await req.locator("[data-action=approve]").click();
      await eventually("the request leaves the list", async () => (await req.count()) === 0);
      const card = page.locator(`[data-surface=permissions] section[data-member="${kept.member}"]`);
      const granted = card.getByRole("combobox", { name: "Role on " + org + ":", exact: true });
      await eventually("she appears among the grants with that role", async () => (await granted.count()) === 1 && (await granted.inputValue()) === "agent_user");
      assert(asking.record(id, "granted")?.granted_scope === org + ":", "the service says granted on the organization");
      await hers.page.reload();
      await eventually("her list says granted", async () => (await mine.locator(`tr[data-request="${id}"]`).getAttribute("data-state")) === "granted");

      // Scenario: a role already held — the refusal names it, and offers to replace it.
      const second = await asking.ask(hers.page, org, "editor", null);
      const id2 = Number(await second.getAttribute("data-request"));
      await page.locator("[data-surface=permissions] header").getByRole("button", { name: "Refresh" }).click();
      const req2 = requests.locator(`tr[data-request="${id2}"]`);
      await req2.waitFor();
      await req2.locator("[data-action=approve]").click();
      const refusal = requests.locator(`[data-sub="${id2}"] [data-held]`);
      await refusal.waitFor();
      const said = await text(refusal.getByRole("alert"));
      assert(said.includes("already holds agent_user on " + org + ":"), `the refusal names the role held: ${said}`);
      assert(asking.record(id2, "open"), "still open on the service");
      assert((await granted.inputValue()) === "agent_user", "nothing replaced yet");
      await refusal.locator("[data-action=replace]").click();
      await eventually("replaced: the row gone, the grant editor", async () => (await req2.count()) === 0 && (await granted.inputValue()) === "editor");
      const now = sy("members", "directory").filter((e) => e.type === "entry" && e.member === kept.member && e.scope === org + ":");
      assert(now.length === 1 && now[0].role === "editor", `one grant on ${org}:, editor: ${JSON.stringify(now)}`);
    } finally {
      revoke(ada.principal, shortcode);
      revoke(ada.principal, org + ":");
      await hers.context.close();
      await context.close();
    }
  });

  await test("access_declined_with_a_note_and_withdrawn", async () => {
    const org = asking.org();
    const shortcode = org + ":" + asking.code(org).shortcode;
    const bo = await another("bo-asks-a-role", null);
    assert(ok(sy("members", "grant", "--principal", bo.principal, "--scope", shortcode, "--role", "viewer"), "grant"), "viewer on one shortcode");
    const his = await openAs(bo, "#/permissions");
    const { page, context } = await openPage("#/permissions");
    try {
      await his.page.locator("[data-surface=access-mine]").waitFor();
      const row = await asking.ask(his.page, org, "deployer", "to run the deploy");
      const id = Number(await row.getAttribute("data-request"));

      // Scenario: declined with a note — his list says declined, and the note.
      await page.reload();
      const req = page.locator(`[data-surface=access-requests] tr[data-request="${id}"]`);
      await req.waitFor();
      await req.locator("[data-action=decline]").click();
      const form = page.locator(`[data-decline="${id}"]`);
      await form.locator("input").fill("not this quarter");
      await form.locator("[data-action=decline-confirm]").click();
      await eventually("the request leaves the admin's list", async () => (await req.count()) === 0);
      assert(asking.record(id, "declined")?.decision_note === "not this quarter", "the service keeps the note");
      await his.page.reload();
      const his1 = his.page.locator(`[data-surface=access-mine] tr[data-request="${id}"]`);
      await eventually("his list says declined", async () => (await his1.getAttribute("data-state")) === "declined");
      assert((await text(his1.locator("[data-field=decision-note]"))) === "not this quarter", "and the note");
      assert((await his1.locator("[data-action=withdraw]").count()) === 0, "nothing to withdraw on a decided one");

      // Scenario: withdrawn — marked so, and the service agrees.
      const other = await asking.ask(his.page, org, "chatter", null);
      const id2 = Number(await other.getAttribute("data-request"));
      await other.locator("[data-action=withdraw]").click();
      await eventually("marked withdrawn", async () => (await other.getAttribute("data-state")) === "withdrawn");
      assert(asking.record(id2, "withdrawn"), "withdrawn on the service");
      assert(!asking.record(id2, "open"), "and no longer open");
    } finally {
      revoke(bo.principal, shortcode);
      await his.context.close();
      await context.close();
    }
  });

  await test("orgs_list", async () => {
    const orgs = sy("orgs", "list").filter((e) => e.type === "org").map((e) => e.org);
    assert(orgs.length > 0, "the owner reads an organization");
    const { page, context } = await openPage("#/orgs");
    const root = page.locator("[data-surface=orgs-list]");
    try {
      await eventually("every organization is a row", async () => (await root.locator("[data-id]").count()) === orgs.length);
      for (const o of orgs) {
        const row = root.locator(`[data-id="${o.name}"]`);
        assert(Number(await text(row.locator("[data-field=tickets]"))) === o.tickets, `${o.name}: ${o.tickets} tickets`);
        assert(Number(await text(row.locator("[data-field=shortcodes]"))) === o.shortcodes, `${o.name}: ${o.shortcodes} shortcodes`);
      }
      // Both schemes are the tokens': the name in the accent, light then dark under the wrapper.
      const accent = () => root.locator("[data-field=name]").first().evaluate((e) => getComputedStyle(e).color);
      const light = await accent();
      await page.locator("orgs-list").evaluate((e) => e.setAttribute("data-plexus-theme", "dark"));
      await eventually("the dark accent", async () => (await accent()) !== light);
      // The token itself, as the wrapper resolves it in dark: the name wears it.
      const token = await page.locator("orgs-list").evaluate((w) => {
        const probe = document.createElement("span");
        probe.style.color = getComputedStyle(w).getPropertyValue("--accent").trim();
        document.body.appendChild(probe);
        const c = getComputedStyle(probe).color;
        probe.remove();
        return c;
      });
      assert((await accent()) === token, `the name wears the dark --accent: ${await accent()} (the token ${token}; light ${light})`);
    } finally {
      await context.close();
    }
  });

  // ACCESS-72: a person renames their own organization (V2-41) on its row — to an email, the old name kept
  // as an alias and the switcher drawing the new name at once; a taken name refused in the service's words;
  // no other row offers it. A dev user's sign-in carries no email, so here the name is given by hand.
  await test("orgs_the_owner_renames_their_own", async () => {
    const who = await another("ren-owns", "viewer");
    const own = () => sy("orgs", "list").filter((e) => e.type === "org").map((e) => e.org).find((o) => o.owner === who.principal);
    const was = own()?.name;
    assert(was, `${who.principal} has an organization of their own`);
    const { page, context } = await openAs(who, "#/orgs");
    const root = page.locator("[data-surface=orgs-list]");
    try {
      const row = root.locator(`[data-id="${was}"]`);
      await row.locator("[data-action=rename]").waitFor();
      assert((await root.locator("[data-action=rename]").count()) === 1, "only their own row offers a rename");
      assert((await row.getAttribute("data-own")) !== null, "their row is marked theirs");
      // A taken name: refused as the service words it, nothing renamed.
      await row.locator("[data-action=rename]").click();
      await row.locator("[data-field=to]").fill("hypermemetic");
      await row.locator("[data-action=save]").click();
      await row.locator("[data-refused]").waitFor();
      const said = await text(row.locator("[data-refused]"));
      assert(said.includes("is taken"), `the service's words: ${said}`);
      assert(own().name === was, "nothing renamed");
      // An email: renamed, the row and the switcher saying it at once.
      await row.locator("[data-field=to]").fill("ren@example.com");
      await row.locator("[data-field=to]").press("Enter");
      const now = root.locator('[data-id="ren@example.com"]');
      await now.locator("[data-field=aliases]").waitFor();
      assert((await text(now.locator("[data-field=aliases]"))) === was, "the old name is its alias");
      const after = own();
      assert(after.name === "ren@example.com" && after.aliases.includes(was), `the service has it: ${JSON.stringify(after)}`);
      const pick = page.getByRole("combobox", { name: "Active organization" });
      await pick.click();
      const option = page.locator('[role=option][data-value="ren@example.com"]');
      await option.waitFor();
      assert((await text(option)) === "ren@example.com (personal)", `the switcher: ${await text(option)}`);
      assert((await page.locator(`[role=option][data-value="${was}"]`).count()) === 0, "the old name is no option");
    } finally {
      revoke(who.principal, "*");
      await context.close();
    }
  });

  await test("releases_list_live_and_rollback_as_admin", async () => {
    const live = () => sy("ui", "versions").find((e) => e.type === "version" && e.live)?.hash;
    assert(live() === v2.version, "v2 is live as the runner left it");
    const tickets = ok(sy("ui", "contract", "--uses", "tickets.list"), "contract").contract;
    // APP-120: board-frame has no `nav` section (the tree is app-top's); its `facets` is one of its own.
    sy("ui", "slots", "set", "--layout", "board-frame", "--slot", "facets", "--component", "nav-flat-sv");
    const { page, context } = await openPage("#/releases");
    const root = page.locator("[data-surface=ui-versions]");
    let v3;
    try {
      await eventually("both versions listed", async () => (await root.locator(`[data-id="${v1.version}"]`).count()) === 1 && (await root.locator(`[data-id="${v2.version}"]`).count()) === 1);
      assert((await root.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 1, "v2 is marked live");
      assert((await root.locator(`[data-id="${v1.version}"][data-live=true]`).count()) === 0, "v1 is not");
      await eventually("the tickets contract", async () => (await text(root.locator("[data-field=contract]"))) === tickets);
      await eventually("the section set is a row", async () => (await text(root.locator("[data-field=slots] [data-id='board-frame/facets'] [data-field=component]"))) === "nav-flat-sv");
      assert((await root.locator("[data-field=routes] [data-id], [data-field=routes] [data-empty]").count()) > 0, "the routes table is drawn");

      // A second push: the list moves, the new one live.
      v3 = bundle(work, "s9-v3", { engine: v1.engine, edit: (ui) => fs.appendFileSync(path.join(ui, "src", "hello-list.svelte"), '<p class="s9-v3">v3</p>\n') });
      const pushed = push(server, session, path.join(work, "signer.key"), v3);
      assert(pushed?.type === "pushed" && pushed.version === v3.version, `v3 pushed: ${JSON.stringify(pushed)}`);
      await eventually("v3 appears, live", async () => (await root.locator(`[data-id="${v3.version}"][data-live=true]`).count()) === 1);
      assert((await root.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 0, "v2 no longer marked live");

      // rollback to v2: a confirm, then the answer.
      const row = root.locator(`[data-id="${v2.version}"]`);
      await row.locator("[data-action='ui.rollback']").click();
      await row.locator("[data-action='ui.rollback'][data-confirm]").click();
      await eventually("v2 live again on the page", async () => (await root.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 1);
      await eventually("and on the server", async () => live() === v2.version);
      await eventually("the answer is said", async () => (await text(root.locator("[data-field=answer]"))).includes(v2.version.slice(0, 8)));

      // Back to v3, a version already moved to: the mark follows (the pointer is the page's own).
      const row3 = root.locator(`[data-id="${v3.version}"]`);
      await row3.locator("[data-action='ui.rollback']").click();
      await row3.locator("[data-action='ui.rollback'][data-confirm]").click();
      await eventually("v3 live again on the page", async () => (await root.locator(`[data-id="${v3.version}"][data-live=true]`).count()) === 1 && (await root.locator("[data-live=true]").count()) === 1);
      await eventually("and on the server", async () => live() === v3.version);
      // And a move made elsewhere, to v2 a second time: heard from the watch.
      sy("ui", "rollback", "--to", v2.version);
      await eventually("the watch's move to v2 marks it", async () => (await root.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 1 && (await root.locator("[data-live=true]").count()) === 1);

      // preview v1: /app/ serves it to this session alone; then cleared.
      const served = () => page.evaluate(() => fetch("/app/").then((r) => r.text()));
      await root.locator(`[data-id="${v1.version}"] [data-action='ui.preview']`).click();
      await eventually("/app/ serves v1 to the owner", async () => (await served()).includes(v1.version));
      assert((await root.locator("[data-field=preview] a[href='/app/']").count()) === 1, "a link to the preview");
      await root.locator("[data-action='ui.preview'][data-clear]").click();
      await eventually("/app/ serves v2 again", async () => (await served()).includes(v2.version));
    } finally {
      await context.close();
      sy("ui", "preview");
      if (live() !== v2.version) sy("ui", "rollback", "--to", v2.version);
      sy("ui", "slots", "clear", "--layout", "board-frame", "--slot", "facets");
    }

    // An admin of one shortcode is offered rollback, and the service refuses it on `*`: said on the row.
    const code = ctx.groupsNow().find((g) => g.root)?.shortcode;
    const shelf = await another("s9-shelf", null);
    const g = sy("members", "grant", "--principal", shelf.principal, "--scope", code, "--role", "admin");
    assert(ok(g, "grant"), `admin on ${code} granted: ${JSON.stringify(g)}`);
    const sa = await openAs(shelf, "#/releases");
    try {
      const r = sa.page.locator("[data-surface=ui-versions]");
      const row = r.locator(`[data-id="${v1.version}"]`);
      await eventually("the shortcode admin's list", async () => (await row.locator("[data-action='ui.rollback']:not([disabled])").count()) === 1);
      await row.locator("[data-action='ui.rollback']").click();
      await row.locator("[data-action='ui.rollback'][data-confirm]").click();
      const said = await eventually("an answer on the row", async () => {
        if ((await row.locator("[data-refused]").count()) === 1) return "refused";
        if ((await row.locator("[data-answer=rolled_back]").count()) === 1) return "rolled";
        return null;
      });
      // FRAME-43: the UI has no scope — a grant on one shortcode moves no pointer, and the row says so.
      if (said === "rolled") sy("ui", "rollback", "--to", v2.version);
      assert(said === "refused", `the service refuses ui.rollback to an admin on ${code} alone (FRAME-43); it answered: ${said}`);
      const words = await text(row.locator("[data-refused]"));
      assert(words.includes("*"), `the refusal names \`*\`: ${words}`);
      assert(live() === v2.version, "the pointer stayed on v2");
      assert((await r.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 1, "and the page's mark with it");
    } finally {
      await sa.context.close();
      revoke(shelf.principal, code);
    }

    // A viewer sees the list and rollback disabled, the role named.
    const viewer = await another("s9-viewer", "viewer");
    const as = await openAs(viewer, "#/releases");
    try {
      const r = as.page.locator("[data-surface=ui-versions]");
      await eventually("the viewer's list", async () => (await r.locator(`[data-id="${v2.version}"]`).count()) === 1);
      await eventually("rollback disabled", async () => (await r.locator(`[data-id="${v1.version}"] [data-action='ui.rollback'][disabled]`).count()) === 1);
      assert((await r.locator(`[data-id="${v1.version}"] [data-action='ui.preview'][disabled]`).count()) === 1, "preview disabled");
      await eventually("the role named", async () => (await text(r.locator("[data-field=needs]"))).includes("admin"));
    } finally {
      await as.context.close();
      revoke(viewer.principal, "*");
    }
  });

  // FRAME-52: the releases page names and tags a version and undoes the last move.
  await test("releases_label_tag_and_undo", async () => {
    const live = () => sy("ui", "versions").find((e) => e.type === "version" && e.live)?.hash;
    assert(live() === v2.version, "v2 is live as the runner left it");
    const { page, context } = await openPage("#/releases");
    const root = page.locator("[data-surface=ui-versions]");
    try {
      const row = root.locator(`[data-id="${v1.version}"]`);
      await eventually("v1 listed, tag offered", async () => (await row.locator("[data-action='ui.tag']:not([disabled])").count()) === 1);
      await row.locator("[data-action='ui.tag']").first().click();
      await row.locator("[data-tag-label]").fill("s52 first");
      await row.locator("[data-tag-tags]").fill("demo, s52");
      await row.locator("[data-action='ui.tag'][data-save]").click();
      await eventually("the label on the row", async () => (await row.locator("[data-field=label]").count()) === 1 && (await text(row.locator("[data-field=label]"))) === "s52 first");
      assert((await row.locator("[data-tag=demo]").count()) === 1 && (await row.locator("[data-tag=s52]").count()) === 1, "the tags on the row");
      const kept = sy("ui", "versions", "--tag", "s52").filter((e) => e.type === "version");
      assert(kept.length === 1 && kept[0].hash === v1.version && kept[0].label === "s52 first", `the server keeps them: ${JSON.stringify(kept)}`);

      // FRAME-52b: a tag made elsewhere (an agent) appears on the row from the watch;
      // the label moved there leaves v1's row.
      sy("ui", "tag", "--version", v2.version, "--label", "s52 first", "--tags", "s52b");
      const row2 = root.locator(`[data-id="${v2.version}"]`);
      await eventually("the agent's tag on v2's row", async () => (await row2.locator("[data-tag=s52b]").count()) === 1 && (await row2.locator("[data-field=label]").count()) === 1);
      await eventually("the label gone from v1's row", async () => (await row.locator("[data-field=label]").count()) === 0);
      sy("ui", "tag", "--version", v1.version, "--label", "s52 first");
      await eventually("and back on v1's", async () => (await row.locator("[data-field=label]").count()) === 1 && (await row2.locator("[data-field=label]").count()) === 0);

      // A move by label from elsewhere: heard, and the history says it.
      const back = sy("ui", "rollback", "--to", "s52 first");
      assert(ok(back, "live")?.version === v1.version, `rollback --to a label: ${JSON.stringify(back)}`);
      const history = root.locator("[data-field=history]");
      await eventually("the rollback heads the history", async () => (await history.locator("[data-move]").first().getAttribute("data-how")) === "rollback");
      await eventually("v1 marked live", async () => (await root.locator(`[data-id="${v1.version}"][data-live=true]`).count()) === 1);

      // Undo: the pointer back to v2, kept as an undo; redo offered.
      await eventually("undo offered", async () => (await history.locator("[data-action='ui.undo']:not([disabled])").count()) === 1);
      await history.locator("[data-action='ui.undo']").click();
      // FRAME-52b: by the seq the page showed — one move undone.
      await eventually("v2 live on the server", async () => live() === v2.version);
      await eventually("and on the page", async () => (await root.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 1 && (await root.locator("[data-live=true]").count()) === 1);
      await eventually("the answer said", async () => (await history.locator("[data-answer=undo]").count()) === 1);
      await eventually("the undo heads the history", async () => (await history.locator("[data-move]").first().getAttribute("data-how")) === "undo");
      const h = sy("ui", "history", "--limit", "2").filter((e) => e.type === "move");
      assert(h[0]?.how === "undo" && h[0].version === v2.version && h[1]?.how === "rollback", `ui.history: ${JSON.stringify(h)}`);
      await eventually("redo offered", async () => (await history.locator("[data-action='ui.redo']:not([disabled])").count()) === 1);
    } finally {
      await context.close();
      sy("ui", "tag", "--version", v1.version, "--untag", "demo,s52", "--label", "");
      sy("ui", "tag", "--version", v2.version, "--untag", "s52b");
      if (live() !== v2.version) sy("ui", "rollback", "--to", v2.version);
    }
  });

  // RELEASES-FAST: past twenty kept versions the page draws the newest twenty and
  // the live one, reads the whole list once (RELEASES-TENS: after the newest page
  // and the live one, `limit` and `live`), and draws every one on "show all".
  // Last of the group: it keeps twenty more versions (pushed not live), so v1 and
  // v2 are no longer among the newest twenty for a case after it.
  await test("releases_newest_twenty_then_all", async () => {
    const live = () => sy("ui", "versions").find((e) => e.type === "version" && e.live)?.hash;
    assert(live() === v2.version, "v2 is live as the runner left it");
    const signer = path.join(work, "signer.key");
    for (let i = 0; i < 20; i++) {
      // v1's bundle with one file more: a version of its own, kept and made live by nothing.
      const dir = path.join(work, `fast-${i}`);
      fs.mkdirSync(dir, { recursive: true });
      fs.writeFileSync(path.join(dir, `fast-${i}.txt`), `kept ${i}\n`);
      const tar = path.join(work, `fast-${i}.tar`);
      fs.copyFileSync(v1.tar, tar);
      run("tar", ["--append", "-f", tar, "-C", dir, `fast-${i}.txt`]);
      fs.writeFileSync(`${tar}.b64`, fs.readFileSync(tar).toString("base64"));
      fs.writeFileSync(`${tar}.sig`, run(TOOL, ["sign", signer, tar]).trim());
      fs.writeFileSync(`${tar}.manifest.json`, v1.manifest);
      const [a] = sy("ui", "push", "--bundle", `@${tar}.b64`, "--manifest", `@${tar}.manifest.json`, "--signature", `@${tar}.sig`, "--live", "false");
      assert(a?.type === "pushed" && a.live === false, `kept, not live: ${JSON.stringify(a)}`);
    }
    const kept = sy("ui", "versions").filter((e) => e.type === "version");
    assert(kept.length >= 22 && live() === v2.version, `${kept.length} kept, v2 still live`);
    const newest = kept.slice(0, 20).map((v) => v.hash);
    assert(!newest.includes(v2.version) && !newest.includes(v1.version), "v1 and v2 are past the newest twenty");

    const { page, context } = await openPage("#/releases");
    const root = page.locator("[data-surface=ui-versions]");
    try {
      await eventually("the count says every version", async () => (await text(root.locator("[data-field=count]"))) === String(kept.length));
      await eventually("twenty-one rows: the newest and the live one", async () => (await root.locator(".tr[data-id]").count()) === 21);
      const drawn = await root.locator(".tr[data-id]").evaluateAll((els) => els.map((e) => e.getAttribute("data-id")));
      assert(JSON.stringify(drawn) === JSON.stringify([...newest, v2.version]), `the newest twenty, then the live one: ${JSON.stringify(drawn)}`);
      assert((await root.locator(`[data-id="${v2.version}"][data-live=true]`).count()) === 1, "v2 drawn, marked live");
      assert((await root.locator(`[data-id="${v1.version}"]`).count()) === 0, "v1 not drawn");
      assert((await text(root.locator("[data-field=shown]"))) === "21", "the shown count said");
      const versionsCalls = await eventually("the whole list read", async () => {
        const sent = (await sentCalls(page)).filter((c) => c.method === "ui.versions");
        return sent.some((c) => Object.keys(c.params).length === 0) ? sent : null;
      });
      const kinds = versionsCalls.map((c) => JSON.stringify(c.params));
      assert(kinds.filter((k) => k === "{}").length === 1, `the whole list read once: ${JSON.stringify(kinds)}`);
      assert(kinds[0] !== "{}" && kinds.every((k) => ["{}", '{"limit":20}', '{"live":true}'].includes(k)), `the rows' reads first, then the whole: ${JSON.stringify(kinds)}`);
      const contracts = (await sentCalls(page)).filter((c) => c.method === "ui.contract" || c.method === "ui.versions");
      assert(contracts.findIndex((c) => c.method === "ui.contract") > contracts.findIndex((c) => c.method === "ui.versions" && Object.keys(c.params).length > 0), "the contracts asked after the rows' reads");

      await root.locator("[data-action=show-all]").click();
      await eventually("every version drawn", async () => (await root.locator(".tr[data-id]").count()) === kept.length);
      assert((await root.locator(`[data-id="${v1.version}"]`).count()) === 1, "v1 drawn");
      await root.locator("[data-action=show-newest]").click();
      await eventually("back to twenty-one", async () => (await root.locator(".tr[data-id]").count()) === 21);
      assert((await sentCalls(page)).filter((c) => c.method === "ui.versions").length === versionsCalls.length, "no read for either");
    } finally {
      await context.close();
      if (live() !== v2.version) sy("ui", "rollback", "--to", v2.version);
    }
  });
};

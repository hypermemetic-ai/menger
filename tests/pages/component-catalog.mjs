// Run with --group component-catalog. STUDIO_TAR also exercises the installed
// plexus-studio bundle in the same browser, through Menger's normal page route.
import { execFileSync } from "node:child_process";

export default async ({ test, assert, openPage, sy, server, session, fs, path, v1, eventually }) => {
  await test("search_component_definitions", async () => {
    const params = path.join(path.dirname(session), "catalog-author.json");
    fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name: "catalog-example", profile: "svelte/1",
      source: '<script module>export const uses = [];</script><p>Catalog example</p>' }] }));
    const reply = execFileSync("synapse", ["--no-hold", "--token-file", session, "-j", "-p", "@" + params, "-P", String(server.ws), "menger", "ui", "author"], { encoding: "utf8" });
    assert(reply.trim().split("\n").map(line => JSON.parse(line)).some(e => e.content?.type === "authored"), reply);
    const { page } = await openPage("#/components");
    const search = page.getByRole("searchbox", { name: /definition location/ });
    await search.fill("SRC/APP-TOP.svelte");
    const row = page.locator(".origin li");
    await eventually("one matching source", async () => await row.count() === 1);
    assert(await row.locator("strong").innerText() === "app-top", "search finds a file path");
    assert((await row.locator("a").getAttribute("href")).endsWith("/src/app-top.svelte"), "the source is versioned");
    await search.fill("no such component here");
    await page.getByText("No components match this search.").waitFor();
    await search.fill("Bundle · notes");
    await eventually("the named notes bundle", async () => await row.count() > 0);
    await search.fill("");
    await eventually("clearing restores the catalog", async () => await row.count() > 1);
    await page.setViewportSize({ width: 390, height: 844 });
    // On a phone the bar's Studio is under More (the margin redesign; owner, 2026-12-04: "search can also be in the ...").
    await page.locator('[data-surface=app-top] [data-action="pages.open"]').click();
    await page.getByRole("link", { name: "Open page components in Studio" }).waitFor({ state: "visible" });
  });

  function install(tar) {
    const work = path.dirname(session);
    const manifest = path.join(work, "studio-manifest.json");
    const bundle = path.join(work, "studio.b64");
    fs.writeFileSync(manifest, execFileSync("tar", ["-xOf", tar, "manifest.json"]));
    fs.writeFileSync(bundle, fs.readFileSync(tar).toString("base64"));
    const signature = execFileSync("scripts/plexus-ui", ["sign", path.join(work, "signer.key"), tar], { encoding: "utf8" }).trim();
    const [push] = sy("ui", "push", "--bundle", "@" + bundle, "--manifest", "@" + manifest, "--signature", signature, "--live", "false");
    assert(push.type === "pushed", JSON.stringify(push));
    return push;
  }

  if (process.env.STUDIO_NOTE_TAR) await test("a_note_hosts_a_shared_bare_studio", async () => {
    const push = install(process.env.STUDIO_NOTE_TAR);
    const [{ note }] = sy("notes", "create", "--title", "Studio sketchbook", "--body", "Try this canvas.");
    const [fill] = sy("notes", "fill", "--id", note.id, "--component", "studio-note-surface", "--version", push.version);
    assert(fill.type === "filled", JSON.stringify(fill));
    const [{ page }, { page: peer }] = await Promise.all([openPage("#/note/" + note.id), openPage("#/note/" + note.id)]);
    const surface = page.locator(".studio-canvas.embedded");
    const canvas = surface.locator("[data-canvas]");
    await canvas.waitFor();
    const bounds = await canvas.boundingBox();
    assert(bounds.width > 240 && bounds.height >= 300, "the bare canvas occupies the note slot");
    assert(!await surface.locator("[data-palette]").count(), "the palette starts collapsed");
    await surface.getByRole("button", { name: "Add component" }).click();
    await surface.locator("[data-palette-search]").fill("ticket-chip-sv");
    await surface.locator('[data-entry="ticket-chip-sv"]').click();
    await surface.locator('[data-place="ticket-chip-sv"]').click();
    const pane = '.embedded .frame [data-component="ticket-chip-sv"]';
    await page.locator(pane).waitFor();
    await peer.locator(pane).waitFor();
    const id = await peer.locator(".embedded .frame").getAttribute("data-frame");
    sy("notes", "props", "--id", note.id, "--patch", JSON.stringify({ ["pane_" + id]: null }));
    await peer.locator(pane).waitFor({ state: "detached" });
    await page.locator(pane).waitFor({ state: "detached" });
  });

  if (process.env.STUDIO_TAR) await test("open_page_components_in_installed_studio", async () => {
    const push = install(process.env.STUDIO_TAR);
    const [assignment] = sy("ui", "slots", "set", "--layout", "board-frame", "--slot", "main", "--component", "board-rows-sv", "--version", v1.version);
    assert(assignment.type === "set", JSON.stringify(assignment));
    try {
      const { page } = await openPage("#/f/ready");
      await page.locator("board-rows-sv").first().waitFor({ state: "attached" });
      await page.getByRole("link", { name: "Open page components in Studio" }).first().click();
      await page.locator("studio-canvas [data-canvas]").waitFor();
      for (const name of ["board-frame", "board-rows-sv", "app-top", "keys-global"]) {
        await page.locator(`studio-canvas [data-frame][aria-label^="${name} "]`).first().waitFor({ state: "attached" });
      }
      await page.locator(`studio-canvas [data-frame][aria-label="board-rows-sv ${v1.version.slice(0, 8)}"]`).first().waitFor({ state: "attached" });
      await page.locator('[data-tab="pages"]').click();
      await page.locator("studio-pages").waitFor({ state: "attached" });
      assert(new URL(page.url()).hash === "#/studio/pages", "Studio navigation stays in Menger");
    } finally {
      sy("ui", "slots", "clear", "--layout", "board-frame", "--slot", "main");
    }
  });
};

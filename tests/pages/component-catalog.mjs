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
    await page.getByRole("link", { name: "Open page components in Studio" }).waitFor({ state: "visible" });
  });

  if (process.env.STUDIO_TAR) await test("open_page_components_in_installed_studio", async () => {
    const work = path.dirname(session);
    const tar = process.env.STUDIO_TAR;
    const manifest = path.join(work, "studio-manifest.json");
    const bundle = path.join(work, "studio.b64");
    fs.writeFileSync(manifest, execFileSync("tar", ["-xOf", tar, "manifest.json"]));
    fs.writeFileSync(bundle, fs.readFileSync(tar).toString("base64"));
    const signature = execFileSync("scripts/plexus-ui", ["sign", path.join(work, "signer.key"), tar], { encoding: "utf8" }).trim();
    const [push] = sy("ui", "push", "--bundle", "@" + bundle, "--manifest", "@" + manifest, "--signature", signature, "--live", "false");
    assert(push.type === "pushed", JSON.stringify(push));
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

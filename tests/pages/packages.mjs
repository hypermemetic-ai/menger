// PKG-7: a component written on the running service imports an npm package, and a note's slot draws
// it — on a throwaway started with `--ui-registry` naming the runner's stand-in for npm's registry
// (tests/npm-registry.mjs; nothing here reaches the internet). Two packages are published there,
// `@kit/frame` and what it imports, `@kit/devices`; `ui packages add` takes both in one call, as who
// may push; a component, kit-phone, is authored into the bundle `notes` importing both by name and a
// subpath nobody asked for (`@kit/devices/extra`, linked as the author's call runs), and the slot is
// filled with it. In the page: it draws what the packages compute; `@kit/devices` is one instance for
// its two importers (the component, and `@kit/frame`); each of a package's modules is asked once, of
// menger's own origin, and the browser asks the registry nothing. Run alone by
// `node tests/pages_browser.mjs --group packages`.
//
// Marks: the component's own `[data-kit][data-frame][data-devices][data-extra][data-loads]`, in the
// page or in a frame of it (a slot's component is drawn by a mark pinned to its version; where that
// mark is drawn is note-slot's).
import { spawn } from "node:child_process";

/** kit-phone: what `@kit/frame` says of a phone, the devices `@kit/devices` holds, a subpath's word,
 *  and how many times `@kit/devices` ran in this document. */
const KIT_PHONE = `<script module>
  export const uses = [];
</script>

<script>
  import { frame } from "@kit/frame";
  import { devices } from "@kit/devices";
  import { extra } from "@kit/devices/extra";
  let { note = "", props = "{}" } = $props();
</script>

<div class="kit" data-kit data-note={note} data-frame={frame("phone")} data-devices={Object.keys(devices).join(",")} data-extra={extra} data-loads={String(globalThis.__kit_devices_loads)}>{frame("phone")}</div>

<style>
  .kit { padding: 12px; color: var(--ink); font: 13px var(--mono); }
</style>
`;

export default async (ctx) => {
  const { test, assert, eventually, openPage, sy, server, session, npm, path, fs } = ctx;

  npm.publish("@kit/devices", "1.0.0", { type: "module", license: "MIT", exports: { ".": "./index.js", "./extra": "./extra.js" } }, {
    "index.js": 'globalThis.__kit_devices_loads = (globalThis.__kit_devices_loads ?? 0) + 1;\nexport const devices = { phone: { name: "Phone 16", w: 393, h: 852 }, tablet: { name: "Tablet 11", w: 834, h: 1194 } };\n',
    "extra.js": 'export const extra = "from a subpath";\n',
  });
  npm.publish("@kit/frame", "1.0.0", { type: "module", license: "MIT", exports: { ".": "./index.js" }, dependencies: { "@kit/devices": "^1.0.0" } }, {
    "index.js": 'import { devices } from "@kit/devices";\nexport const frame = (id) => `${devices[id].name} ${devices[id].w}×${devices[id].h}`;\n',
  });

  /** A call over synapse that does not hold this process still: the registry the service asks
   *  while it runs is this process's own (the runner's `sy` is `spawnSync`, under which it could
   *  not answer). `before` are synapse's own options; the answer is each item's content. */
  function call(before, ...method) {
    return new Promise((done) => {
      const child = spawn("synapse", ["--no-hold", "--token-file", session, "-j", ...before, "-P", String(server.ws), "menger", ...method],
        { env: { ...process.env, XDG_CACHE_HOME: path.join(server.work, "cache") }, stdio: ["ignore", "pipe", "pipe"] });
      let out = "";
      let err = "";
      child.stdout.on("data", (d) => (out += d));
      child.stderr.on("data", (d) => (err += d));
      child.on("close", () => {
        const items = out.split("\n").filter(Boolean).flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } });
        const answer = items.filter((i) => i.type === "data").flatMap((i) => (i.content?.type === "rows" ? i.content.items : [i.content]));
        const failed = items.find((i) => i.type === "error");
        if (failed) answer.push({ type: "error", ...(failed.content ?? failed) });
        done(answer.length ? answer : [{ type: "nothing", said: `${out} ${err}` }]);
      });
    });
  }
  /** `ui author` into the bundle `notes`, its params a file: what the call answered. */
  async function author(name, source) {
    const params = path.join(path.dirname(session), `packages-author-${name}-${Date.now()}.json`);
    fs.writeFileSync(params, JSON.stringify({ bundle: "notes", sources: [{ name, profile: "svelte/1", source }] }));
    const items = await call(["-p", `@${params}`], "ui", "author");
    return items.find((i) => i.type === "authored" || i.type === "refused") ?? items[0];
  }
  const heldNow = () => sy("ui", "packages", "list").filter((e) => e.type === "package").map((e) => `${e.name}@${e.version}`).sort();
  /** kit-phone wherever the slot's mark draws it: in the page, or in a frame of it. */
  async function kit(page) {
    for (const frame of page.frames()) {
      const found = await frame.evaluate(() => { const e = document.querySelector("[data-kit]"); return e ? { ...e.dataset, text: e.textContent } : null; }).catch(() => null);
      if (found) return found;
    }
    return null;
  }

  await test("a_component_that_imports_a_package_nobody_added_is_refused_saying_how", async () => {
    assert(heldNow().length === 0, `nothing is held yet: ${heldNow()}`);
    const no = await author("kit-phone", KIT_PHONE);
    assert(no.type === "refused" && no.reason === "compile_failed" && no.name === "kit-phone", `refused: ${JSON.stringify(no)}`);
    assert(/ui\.packages add --name @kit\//.test(no.message), `it says what adds it: ${no.message}`);
  });

  let version;
  await test("a_package_is_added_with_what_it_imports_and_a_component_authored_with_it", async () => {
    // Over synapse a scope's `@` is written twice (`--flag @x` reads the file x).
    const added = await call([], "ui", "packages", "add", "--name", "@@kit/frame", "--version", "1.0.0");
    const kept = added.filter((e) => e.type === "package_added").map((e) => `${e.name}@${e.version}`).sort();
    assert(JSON.stringify(kept) === JSON.stringify(["@kit/devices@1.0.0", "@kit/frame@1.0.0"]), `both kept by the one call: ${JSON.stringify(added)}`);
    assert(JSON.stringify(heldNow()) === JSON.stringify(kept), `and listed: ${heldNow()}`);

    const made = await author("kit-phone", KIT_PHONE);
    assert(made.type === "authored", `authored: ${JSON.stringify(made)}`);
    version = made.version;
    // The subpath nobody added was linked as the call ran: the package is listed with it.
    const devices = sy("ui", "packages", "list").find((e) => e.type === "package" && e.name === "@kit/devices");
    assert(devices.subpaths.includes("./extra"), `@kit/devices is linked with ./extra: ${JSON.stringify(devices.subpaths)}`);
    assert(JSON.stringify(devices.used_by) === JSON.stringify(["@kit/frame@1.0.0"]), `and says who imports it: ${JSON.stringify(devices.used_by)}`);
  });

  await test("a_notes_slot_draws_the_component_with_its_packages_from_menger_alone", async () => {
    const id = sy("notes", "create", "--title", "A phone", "--body", "Draw the phone's frame.").find((e) => e.type === "created").note.id;
    const filled = sy("notes", "fill", "--id", id, "--component", "kit-phone", "--version", version, "--say", "the phone");
    assert(filled[0]?.type === "filled", `notes fill: ${JSON.stringify(filled)}`);
    const { page, context, seen } = await openPage(`#/note/${id}`);
    try {
      let drawn = null;
      await eventually("the slot draws kit-phone", async () => (drawn = await kit(page)) != null, 20_000);
      assert(drawn.frame === "Phone 16 393×852" && drawn.text === "Phone 16 393×852", `what @kit/frame computes from @kit/devices: ${JSON.stringify(drawn)}`);
      assert(drawn.devices === "phone,tablet", `what @kit/devices exports: ${JSON.stringify(drawn)}`);
      assert(drawn.extra === "from a subpath", `the subpath's word: ${JSON.stringify(drawn)}`);
      assert(drawn.loads === "1", `@kit/devices ran once for its two importers: ${JSON.stringify(drawn)}`);
      assert(drawn.note === id, `its props reach it: ${JSON.stringify(drawn)}`);

      // Each module of a package asked once, of menger's own origin; the registry asked nothing by the page.
      const modules = seen.requests.filter((u) => /\/app\/(p\/|[0-9a-f]{64}\/packages\/)/.test(u));
      const names = modules.map((u) => new URL(u).pathname.split("/").at(-1)).sort();
      assert(JSON.stringify(names) === JSON.stringify(["extra.js", "index.js", "index.js"]), `the three modules of the two packages, each once: ${JSON.stringify(modules)}`);
      assert(new Set(modules).size === modules.length, `no module asked twice: ${JSON.stringify(modules)}`);
      assert(modules.every((u) => u.startsWith(`${server.origin}/`)), `every one of menger's own origin: ${JSON.stringify(modules)}`);
      assert(!seen.requests.some((u) => u.startsWith(npm.base)), "the page asks the registry nothing");
      const errors = seen.console.filter((l) => l.startsWith("pageerror") || (l.startsWith("error") && /packages|kit/.test(l)));
      assert(errors.length === 0, `no error of the page: ${JSON.stringify(errors)}`);
    } finally {
      await context.close();
    }
    // Who asked the registry: the service alone.
    assert(npm.asked.length > 0 && npm.asked.every((a) => a.agent.startsWith("plexus-ui-service/")), `the registry was asked by the ui service alone: ${JSON.stringify(npm.asked.slice(0, 6))}`);
  });
};

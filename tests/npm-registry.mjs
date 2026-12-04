// PKG-7: a stand-in for npm's registry on loopback, for the ui service of a throwaway (its
// `--ui-registry http://127.0.0.1:PORT`; tests/pages_browser.mjs starts it, tests/pages/packages.mjs
// publishes to it) — what tests/wire_ui_packages.rs's `registry()` serves, in Node:
//
//   GET /<name>/<version>     that version's document: `dist.tarball` (under this origin) and
//                             `dist.integrity`, the sha512 of the tarball's bytes; a scope's `/` as `%2f`
//   GET /<name>               every version published, and `dist-tags.latest`
//   GET /-/<file>.tgz         the tarball: a gzip tar, each file under `package/`
//
// What it does not hold answers 404. `publish(name, version, manifest, files)` adds a version;
// `asked` is every request's path and user agent, in order. Nothing here reaches the internet.
import crypto from "node:crypto";
import http from "node:http";
import zlib from "node:zlib";

/** `files` ({ path: text }) as npm packs them: a gzip tar under `package/`. */
function tarball(files) {
  const blocks = [];
  for (const [name, text] of Object.entries(files)) {
    const body = Buffer.from(text);
    const h = Buffer.alloc(512);
    h.write(`package/${name}`, 0, 100);
    h.write("0000644\0", 100);
    h.write("0000000\0", 108);
    h.write("0000000\0", 116);
    h.write(body.length.toString(8).padStart(11, "0") + "\0", 124);
    h.write("00000000000\0", 136);
    h.write("        ", 148); // the checksum's own bytes count as spaces
    h.write("0", 156);
    h.write("ustar\0" + "00", 257);
    let sum = 0;
    for (const b of h) sum += b;
    h.write(sum.toString(8).padStart(6, "0") + "\0 ", 148);
    blocks.push(h, body, Buffer.alloc((512 - (body.length % 512)) % 512));
  }
  blocks.push(Buffer.alloc(1024));
  return zlib.gzipSync(Buffer.concat(blocks));
}

/** The stand-in, listening: `{ base, port, asked, publish, close }`. */
export async function npmStandIn(port = 0) {
  const packages = new Map(); // name → Map(version → { doc, file, tgz })
  const asked = [];
  const json = (res, code, body) => res.writeHead(code, { "content-type": "application/json" }).end(JSON.stringify(body));
  const server = http.createServer((req, res) => {
    const path = new URL(req.url, "http://x").pathname;
    asked.push({ path, agent: req.headers["user-agent"] ?? "" });
    if (path.startsWith("/-/")) {
      for (const versions of packages.values()) for (const v of versions.values()) if (`/-/${v.file}` === path) return res.writeHead(200, { "content-type": "application/octet-stream" }).end(v.tgz);
      return json(res, 404, { error: "no such tarball" });
    }
    // `/<name>` or `/<name>/<version>`, the name's own `/` written `%2f`.
    const [name, version] = path.slice(1).split("/").map(decodeURIComponent);
    const versions = packages.get(name);
    if (!versions) return json(res, 404, { error: "Not found" });
    if (version === undefined) {
      const all = Object.fromEntries([...versions].map(([v, p]) => [v, p.doc]));
      return json(res, 200, { name, "dist-tags": { latest: [...versions.keys()].at(-1) }, versions: all });
    }
    return versions.has(version) ? json(res, 200, versions.get(version).doc) : json(res, 404, { error: `version not found: ${version}` });
  });
  await new Promise((ok) => server.listen(port, "127.0.0.1", ok));
  const base = `http://127.0.0.1:${server.address().port}`;
  return {
    base,
    port: server.address().port,
    asked,
    /** One version: `manifest` is its package.json without the name and version, `files` its other files. */
    publish(name, version, manifest, files) {
      const pkg = { name, version, ...manifest };
      const tgz = tarball({ "package.json": JSON.stringify(pkg), ...files });
      const file = `${name.replace("@", "").replace("/", "-")}-${version}.tgz`;
      const doc = { ...pkg, dist: { tarball: `${base}/-/${file}`, integrity: `sha512-${crypto.createHash("sha512").update(tgz).digest("base64")}` } };
      if (!packages.has(name)) packages.set(name, new Map());
      packages.get(name).set(version, { doc, file, tgz });
    },
    close: () => new Promise((ok) => server.close(ok)),
  };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const r = await npmStandIn(Number(process.argv[2] ?? 0));
  console.log(r.base);
}

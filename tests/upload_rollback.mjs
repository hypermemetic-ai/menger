// Start both releases on the same files. Pass the old and new login binaries.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp } from "node:fs/promises";
import net from "node:net";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { call, connect, keyProof, publicHex } from "../deploy/menger-call.mjs";

const [previous, current] = process.argv.slice(2);
assert(previous && current, "node tests/upload_rollback.mjs OLD_MENGER NEW_MENGER");
const root = resolve("target/dev");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(root + "/upload-rollback-");
const admin = randomBytes(32), editor = randomBytes(32);
const principal = "key:" + publicHex(editor);
const probe = net.createServer();
async function freePort() {
  probe.listen(0, "127.0.0.1");
  await once(probe, "listening");
  const { port } = probe.address();
  await new Promise(resolve => probe.close(resolve));
  assert(port > 4900);
  return port;
}
const port = await freePort();
let shell;
do { shell = await freePort(); } while (shell === port);
const url = `ws://127.0.0.1:${port}`;
async function rpc(seed, method, params = {}) {
  const ws = await connect(url, { Authorization: "Bearer " + keyProof(seed, url, "rollback") });
  const events = [];
  try {
    await call(ws, 1, method, params, item => events.push(item.content ?? item));
    return events;
  } finally {
    ws.close();
  }
}
const mine = async (method, params) => (await rpc(editor, method, params))[0];
const uploads = usage => usage.sources.find(s => s.source === "media.uploads");
async function running(binary, check) {
  const child = spawn(binary, ["start", "--foreground", "--port", String(port), "--shell-port", String(shell),
    "--data-dir", dir, "--db-path", dir + "/tickets.db", "--auth-provider", "key", "--admin", "key:" + publicHex(admin)],
    { env: { PATH: process.env.PATH, HOME: dir, PLEXUS_NO_REGISTRY: "1" }, stdio: ["ignore", "ignore", "inherit"] });
  const closed = once(child, "exit");
  try {
    for (let i = 0; ; i++) {
      try { await rpc(admin, "quota.usage"); break; }
      catch (error) { if (child.exitCode !== null || i === 100) throw error; await delay(50); }
    }
    await check();
  } finally {
    child.kill("SIGTERM");
    await closed;
  }
}
let original;
await running(previous, async () => {
  assert.equal(uploads(await mine("quota.usage")), undefined);
  await rpc(admin, "auth.grant", {principal, role: "editor", scope: "*"});
  const begun = await mine("media.begin", {size: 3, name: "old.txt"});
  assert.equal(begun.type, "upload");
  original = begun.upload;
  assert.equal((await mine("media.chunk", {upload: original, offset: 0, data: "YQ=="})).type, "chunked");
});
await running(current, async () => {
  const line = uploads(await mine("quota.usage"));
  assert.deepEqual([line.used, line.cap, line.from], [1, 2, "default"]);
  const [open] = await rpc(editor, "media.open_uploads");
  assert.equal(open.upload, original);
  assert.equal(open.began, null);
  assert.equal(open.held_until, null);
  assert.deepEqual(await mine("media.cancel", {upload: original}), {type: "canceled", upload: original, principal, received: 1, released: 3});
  const [set] = await rpc(admin, "quota.set", {principal, source: "media.uploads", cap: "8"});
  assert.equal(set.cap, 8);
});
await running(previous, async () => {
  assert.equal(uploads(await mine("quota.usage")), undefined);
  for (let i = 0; i < 2; i++) assert.equal((await mine("media.begin", {size: 1})).type, "upload");
  assert.match((await mine("media.begin", {size: 1})).message, /too_many_at_once:.*at most 2/);
  assert.equal((await rpc(admin, "quota.table")).at(-1).type, "total");
});
console.log("passed: old files migrated, legacy upload canceled, previous release serves usage and table and enforces two uploads");

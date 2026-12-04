#!/usr/bin/env node
// DESIGN-72: the loading tile's cases (landing/tile.js). DIR is landing/, served on a loopback
// port with the Content-Security-Policy menger.sh.caddy declares on every answer; single files
// are held back, refused or made to throw, and the tile is watched through each: a fast load
// never draws it, nor does a slow face alone; a slow script shows the lens from 200 ms, which
// then waits for the face too and opens the page from it; no tile.js, no home.js, a home.js that
// throws, a hidden tab and a face that never comes each hand the page over; reduced motion; no WebGL; nothing refused by the policy.
// Not part of the deploy's gate (it takes a minute; the gate checks that a load leaves no
// cover): run it when tile.js, the cover's rules in home.css or home.js's `menger:built` change.
// Playwright comes from perf/node_modules (PLAYWRIGHT_FROM points elsewhere). Browsers default
// to chromium; SHOTS=dir keeps pictures of the lens (not in WebKit: Playwright's screenshot
// adds a stylesheet there, which the policy refuses and the run would count).
//
//   node deploy/landing-tile.mjs DIR [chromium] [firefox] [webkit]
import { createRequire } from "node:module";
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
const require = createRequire(process.env.PLAYWRIGHT_FROM ? `${process.env.PLAYWRIGHT_FROM.replace(/\/$/, '')}/` : new URL('../perf/', import.meta.url));
const pw = require("playwright");
const [dirArg, ...names] = process.argv.slice(2);
if (!dirArg || !fs.existsSync(path.join(dirArg, "tile.js"))) { console.error("usage: landing-tile.mjs DIR [browser ...]   (DIR holds index.html, tile.js, menger.sh.caddy …)"); process.exit(2); }
const dir = path.resolve(dirArg), out = process.env.SHOTS || null;
const browsers = names.length ? names : ["chromium"];
const csp = /^\s*Content-Security-Policy\s+"([^"]+)"/m.exec(fs.readFileSync(path.join(dir, "menger.sh.caddy"), "utf8"))[1];
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".webp": "image/webp", ".jpg": "image/jpeg", ".png": "image/png" };
// rules: { "home.js": 2000 (ms held), "tile.js": 404, "fonts/archivo-latin.woff2": "never", "home.js": "throws" }
function serve(rules) {
  const hung = [];
  const server = http.createServer((req, res) => {
    let p = decodeURIComponent(req.url.split("?")[0]); if (p.endsWith("/")) p += "index.html";
    const rel = p.slice(1), rule = rules[rel];
    const send = () => {
      const file = path.join(dir, rel);
      if (rule === 404 || !file.startsWith(dir) || !fs.existsSync(file)) { res.writeHead(404, { "Content-Security-Policy": csp }); res.end("no"); return; }
      let body = fs.readFileSync(file);
      if (rule === "throws") body = Buffer.concat([Buffer.from('throw new Error("made to throw");\n'), body]);
      res.writeHead(200, { "Content-Type": TYPES[path.extname(file)] ?? "application/octet-stream", "Content-Security-Policy": csp, "Cache-Control": "no-store" });
      res.end(body);
    };
    if (rule === "never") { hung.push(res); return; }
    if (typeof rule === "number" && rule !== 404) setTimeout(send, rule); else send();
  });
  return new Promise((r) => server.listen(0, "127.0.0.1", () => r({ port: server.address().port, close: () => { hung.forEach((x) => x.destroy()); server.close(); } })));
}
let failed = 0;
const ok = (name, cond, extra = "") => { if (!cond) failed++; console.log(cond ? "ok  " : "FAIL", name, extra); };
const state = (page) => page.evaluate(() => ({ t: Math.round(performance.now()), tile: globalThis.mengerTile ? { shown: mengerTile.shown, state: mengerTile.state } : null, cover: !!document.querySelector(".mt-cover"), mode: document.querySelector(".mt-cover")?.dataset.tileMode ?? null, canvas: document.querySelectorAll(".mt-cover canvas, canvas[data-tile-still]").length, anyCanvas: document.querySelectorAll("canvas").length, still: !!document.querySelector("[data-tile-still]"), flat: !!document.querySelector("[data-tile-flat]"), word: document.querySelector(".mt-word")?.textContent ?? null, lens: Math.round(document.querySelector(".mt-host")?.getBoundingClientRect().width ?? 0), v: document.querySelector("[data-win]")?.dataset.v, js: document.documentElement.classList.contains("js"), cards: document.querySelectorAll(".world figure").length, mask: getComputedStyle(document.querySelector(".mt-cover") ?? document.body).maskImage.slice(0, 15) }));
async function open(b, rules, o = {}) {
  const s = await serve(rules);
  const ctx = await b.newContext({ viewport: { width: o.w ?? 1440, height: o.h ?? 900 }, colorScheme: o.scheme ?? "dark", reducedMotion: o.reduced ? "reduce" : "no-preference" });
  const page = await ctx.newPage();
  const errs = [], refused = [];
  page.on("pageerror", (e) => errs.push("pageerror " + e.message));
  page.on("console", (m) => { if (m.type() === "error" && !/downloadable font/.test(m.text())) errs.push("console " + m.text().slice(0, 140)); });
  await page.addInitScript((init) => {
    window.__refused = [];
    document.addEventListener("securitypolicyviolation", (e) => window.__refused.push(e.violatedDirective + " " + (e.blockedURI || "inline")));
    if (init.noWebgl) { const g = HTMLCanvasElement.prototype.getContext; HTMLCanvasElement.prototype.getContext = function (k, ...a) { return /webgl/.test(k) ? null : g.call(this, k, ...a); }; }
    if (init.hidden) Object.defineProperty(document, "hidden", { get: () => true });
  }, { noWebgl: !!o.noWebgl, hidden: !!o.hidden });
  const nav = page.goto(`http://127.0.0.1:${s.port}/`, { waitUntil: "commit" });
  await nav;
  const t0 = Date.now();
  return { page, errs, at: async (ms) => { await page.waitForTimeout(Math.max(0, ms - (Date.now() - t0))); return state(page); }, refused: () => page.evaluate(() => window.__refused), shot: (n) => (out && b.browserType().name() !== "webkit" ? page.screenshot({ path: `${out}/${n}.png` }).catch(() => {}) : null), close: async () => { await ctx.close(); s.close(); } };
}
for (const name of browsers) {
  const b = await pw[name].launch();
  const T = (s) => `${name}: ${s}`;
  // 1. a fast load: never drawn; the build plays
  { const p = await open(b, {}); const a = await p.at(900);
    ok(T("fast: no lens was drawn, no cover is left"), a.tile && !a.tile.shown && a.tile.state === "done" && !a.cover && a.anyCanvas === 0, JSON.stringify(a.tile));
    const c = await p.at(6000); ok(T("fast: the build is playing"), Number(c.v) >= 1, "v=" + c.v);
    ok(T("fast: the page's own parts are the page's (its state line is not the cover)"), await p.page.evaluate(() => { const e = document.querySelector("[data-state]"); return !!e && !e.classList.contains("mt-cover") && e.isConnected && document.querySelectorAll("[data-tile]").length === 0; }));
    ok(T("fast: nothing refused, no error"), (await p.refused()).length === 0 && p.errs.length === 0, p.errs.join(" | ")); await p.close(); }
  // 2. a slow page script: the lens from 200 ms, then the page opens from it
  for (const [w, h, scheme] of [[1440, 900, "dark"], [390, 844, "light"]]) {
    const p = await open(b, { "home.js": 2200 }, { w, h, scheme }); const tag = T(`slow script ${w} ${scheme}`);
    const a = await p.at(120); ok(`${tag}: covered at once, no lens yet`, a.cover && a.tile.state === "idle" && a.canvas === 0 && !a.flat, JSON.stringify(a.tile));
    const c = await p.at(1200); ok(`${tag}: the lens is drawn, over the word`, c.tile.state === "shown" && (c.mode === "webgl" ? c.canvas === 1 : c.flat) && c.word === "menger" && c.lens === Math.round(Math.max(120, Math.min(440, Math.min(w, h) * .5))), `mode=${c.mode} lens=${c.lens}`);
    ok(`${tag}: the page is not built under it yet`, !c.js && c.cards === 0);
    await p.shot(`${name}-lens-${w}-${scheme}`);
    const d = await p.at(3500); ok(`${tag}: handing off once the script ran`, d.tile.state === "leaving" && d.js && d.cards > 0, d.tile.state + " mask=" + d.mask);
    await p.shot(`${name}-opening-${w}-${scheme}`);
    const e = await p.at(4700); ok(`${tag}: done 1.9 s after ready; no cover or canvas left`, e.tile.state === "done" && !e.cover && e.anyCanvas === 0, JSON.stringify(e.tile) + " canvases=" + e.anyCanvas);
    ok(`${tag}: the build had not started under the tile`, e.v === "0", "v=" + e.v);
    await p.shot(`${name}-after-${w}-${scheme}`);
    const f = await p.at(11000); ok(`${tag}: the build plays after`, Number(f.v) >= 1, "v=" + f.v);
    ok(`${tag}: nothing refused, no error`, (await p.refused()).length === 0 && p.errs.length === 0, p.errs.join(" | ") + (await p.refused()).join(" | ")); await p.close(); }
  // 3. a slow face alone: the page was built in time, so no lens; the face is not waited for
  { const p = await open(b, { "fonts/archivo-latin.woff2": 1500 }); const a = await p.at(700);
    ok(T("slow face alone: no lens, the page is shown at once"), a.tile.state === "done" && !a.tile.shown && !a.cover && a.js, JSON.stringify(a.tile)); await p.close(); }
  // 3b. a slow script and a slower face: the lens, once drawn, waits for the face too
  { const p = await open(b, { "home.js": 1000, "fonts/archivo-latin.woff2": 2600 }); const a = await p.at(1900);
    ok(T("slow script, slower face: built, and still under the lens until the face is in"), a.tile.state === "shown" && a.js && a.cover, a.tile.state);
    const c = await p.at(5000); ok(T("slow script, slower face: done, no cover"), c.tile.state === "done" && !c.cover && c.anyCanvas === 0, c.tile.state); await p.close(); }
  // 4. no tile.js: the page as before
  { const p = await open(b, { "tile.js": 404 }); const a = await p.at(6000);
    ok(T("no tile.js: the page draws and plays"), a.tile === null && !a.cover && a.js && Number(a.v) >= 1 && a.cards > 0, "v=" + a.v); await p.close(); }
  // 5. no home.js: handed over at once
  { const p = await open(b, { "home.js": 404 }); const a = await p.at(600);
    ok(T("no home.js: the cover goes at once, no lens"), a.tile.state === "done" && !a.cover && !a.tile.shown && !a.js, JSON.stringify(a.tile)); await p.close(); }
  // 6. home.js throws: handed over
  { const p = await open(b, { "home.js": "throws" }); const a = await p.at(600);
    ok(T("home.js throws: the cover goes at once"), a.tile.state === "done" && !a.cover, JSON.stringify(a.tile)); await p.close(); }
  // 7. reduced motion: one still frame, a 0.2 s cross-fade
  { const p = await open(b, { "home.js": 1500 }, { reduced: true }); const a = await p.at(900);
    ok(T("reduced: one still frame"), a.tile.state === "shown" && (a.mode === "webgl" ? a.still && a.canvas === 1 : a.flat), `mode=${a.mode} still=${a.still}`);
    await p.shot(`${name}-reduced`);
    const c = await p.at(2100); ok(T("reduced: cross-faded and gone within 0.5 s of ready"), c.tile.state === "done" && !c.cover && c.v === "3", c.tile.state + " v=" + c.v);
    ok(T("reduced: nothing refused"), (await p.refused()).length === 0, (await p.refused()).join(" | ")); await p.close(); }
  // 8. no WebGL: the lens flat, and the page still opens from it
  { const p = await open(b, { "home.js": 1500 }, { noWebgl: true, scheme: "light" }); const a = await p.at(900);
    ok(T("no WebGL: the lens is drawn flat"), a.tile.state === "shown" && a.mode === "flat" && a.flat && a.canvas === 0, `mode=${a.mode}`);
    await p.shot(`${name}-flat`);
    const c = await p.at(3700); ok(T("no WebGL: done, no cover"), c.tile.state === "done" && !c.cover, c.tile.state); await p.close(); }
  // 9. a hidden tab at ready: handed over at once
  { const p = await open(b, { "home.js": 1500 }, { hidden: true }); const a = await p.at(1900);
    ok(T("hidden tab: handed over at once"), a.tile.state === "done" && !a.cover, a.tile.state); await p.close(); }
  // 10. the face never comes: 15 s under the lens, then handed over
  if (name === "chromium") { const p = await open(b, { "home.js": 600, "fonts/archivo-latin.woff2": "never" }); const a = await p.at(14500);
    ok(T("face never comes: still under the lens at 14.5 s"), a.tile.state === "shown" && a.cover, a.tile.state);
    const c = await p.at(17600); ok(T("face never comes: handed over after 15 s"), c.tile.state === "done" && !c.cover && c.anyCanvas === 0, c.tile.state); await p.close(); }
  await b.close();
}
console.log(failed ? `${failed} FAILED` : "all passed");
process.exit(failed ? 1 : 0);

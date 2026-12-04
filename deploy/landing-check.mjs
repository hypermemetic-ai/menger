#!/usr/bin/env node
// DEPLOY-17: the landing page's render gate. DIR is landing/ exported at a
// commit (deploy/pipeline landing makes it; never the working tree). The two
// pages are served from it on a loopback port and loaded in Chromium at 390
// and 1440 px with motion reduced; any console error, page error, failed
// request, answer of 400 or more, horizontal scroll or missing <title> fails
// the gate, each named. Every answer carries the Content-Security-Policy
// menger.sh.caddy declares (DESIGN-70), so a style or a script the site would
// refuse is refused here and fails the gate: an inline style written by a
// script is in no file a grep reads. The home page must also have drawn its
// parts: with motion reduced it shows the slot built, the study's pictures
// loaded, and each of the four notes' apps, and its loading tile (tile.js,
// DESIGN-72) must be done with no cover left over the page. Playwright comes from
// perf/node_modules (PLAYWRIGHT_FROM points elsewhere).
//
//   node deploy/landing-check.mjs DIR
import { createRequire } from 'node:module';
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';

const dir = process.argv[2] ? path.resolve(process.argv[2]) : null;
if (!dir || !fs.existsSync(path.join(dir, 'index.html'))) {
  console.error('usage: landing-check.mjs DIR   (DIR holds index.html, style.css, main.js, guide/ …)');
  process.exit(2);
}
// the site's policy, from the file the edge serves it with
const caddy = path.join(dir, 'menger.sh.caddy');
const csp = fs.existsSync(caddy) ? fs.readFileSync(caddy, 'utf8').match(/^\s*Content-Security-Policy\s+"([^"]+)"/m)?.[1] : null;
if (!csp) {
  console.error('landing-check: no Content-Security-Policy in menger.sh.caddy — the pages are checked under the site\'s own policy');
  process.exit(2);
}
const from = process.env.PLAYWRIGHT_FROM ? `${process.env.PLAYWRIGHT_FROM.replace(/\/$/, '')}/` : new URL('../perf/', import.meta.url);
const { chromium } = createRequire(from)('playwright');

const TYPES = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript',
  '.svg': 'image/svg+xml', '.webp': 'image/webp', '.avif': 'image/avif', '.png': 'image/png', '.jpg': 'image/jpeg',
  '.mp4': 'video/mp4', '.webm': 'video/webm', '.woff2': 'font/woff2', '.json': 'application/json', '.txt': 'text/plain',
};
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  if (p.endsWith('/')) p += 'index.html';
  const f = path.join(dir, p);
  if (!f.startsWith(dir + path.sep) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); res.end(); return; }
  res.writeHead(200, { 'content-type': TYPES[path.extname(f)] || 'application/octet-stream', 'content-security-policy': csp });
  fs.createReadStream(f).pipe(res);
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const port = server.address().port;

const problems = [];
const browser = await chromium.launch();
for (const route of ['/', '/guide/']) {
  for (const width of [390, 1440]) {
    const tag = `${route} at ${width}`;
    const page = await browser.newPage({ viewport: { width, height: 900 }, reducedMotion: 'reduce' });
    page.on('console', (m) => { if (m.type() === 'error') problems.push(`${tag}: console error: ${m.text()}`); });
    page.on('pageerror', (e) => problems.push(`${tag}: page error: ${e.message}`));
    page.on('requestfailed', (r) => problems.push(`${tag}: request failed: ${r.url()} (${r.failure()?.errorText ?? '?'})`));
    page.on('response', (r) => { if (r.status() >= 400) problems.push(`${tag}: ${r.status()} for ${r.url().replace(/^http:\/\/127\.0\.0\.1:\d+/, '')}`); });
    // what the policy refused, by the browser's own event (a console error says it too)
    await page.addInitScript(() => {
      window.__refused = [];
      document.addEventListener('securitypolicyviolation', (e) => window.__refused.push(`${e.violatedDirective} refused ${e.blockedURI || 'inline'}${e.sourceFile ? ` (${e.sourceFile.replace(/^https?:\/\/[^/]+/, '')}:${e.lineNumber})` : ''}`));
    });
    try {
      await page.goto(`http://127.0.0.1:${port}${route}`, { waitUntil: 'load', timeout: 30000 });
      // scroll through, so lazy pictures load and every reveal runs
      await page.evaluate(async () => {
        for (let y = 0; y < document.body.scrollHeight; y += 700) { window.scrollTo(0, y); await new Promise((r) => setTimeout(r, 40)); }
        window.scrollTo(0, 0);
      });
      await new Promise((r) => setTimeout(r, 800));
      const wide = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1);
      if (wide) problems.push(`${tag}: the page scrolls horizontally`);
      if (!(await page.title())) problems.push(`${tag}: no <title>`);
      for (const r of new Set(await page.evaluate(() => window.__refused ?? []))) problems.push(`${tag}: the policy: ${r}`);
      if (route === '/') {
        const home = await page.evaluate(async () => {
          await document.fonts.ready;
          const n = (s) => document.querySelectorAll(s).length;
          const study = [...document.querySelectorAll('.study img')];
          return {
            'the slot built (v3)': document.querySelector('[data-win]')?.dataset.v === '3',
            'the study\'s pictures loaded': study.length > 0 && study.every((i) => i.complete && i.naturalWidth > 0),
            'the design study\'s board': n('.world figure') > 0,
            'the deck\'s card': n('.pile .cardx') > 0,
            'the icon\'s sketch and draft': n('[data-ik-ink] path') > 0 && n('[data-ik-draft] path') > 0,
            'the quiz\'s question': n('[data-ty-body] .opt') > 0,
            'the page\'s face (Archivo)': [...document.fonts].some((f) => f.family.includes('Archivo') && f.status === 'loaded'),
            // DESIGN-72: the loading tile ran, said it is done, and left no cover or canvas over the page
            'the loading tile done, its cover gone': globalThis.mengerTile?.state === 'done' && !document.querySelector('.mt-cover') && !document.querySelector('canvas'),
            // the script finds its parts by attribute, and the tile's cover comes before them in the body: a part it finds must be the page's
            'the note\'s state line is the page\'s own': !!document.querySelector('[data-state]')?.closest('[data-win]'),
          };
        });
        for (const [part, there] of Object.entries(home)) if (!there) problems.push(`${tag}: not drawn: ${part}`);
      }
    } catch (e) {
      problems.push(`${tag}: ${e.message.split('\n')[0]}`);
    }
    await page.close();
  }
}
await browser.close();
server.close();
if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('landing: / and /guide/ render clean under the site\'s policy at 390 and 1440');

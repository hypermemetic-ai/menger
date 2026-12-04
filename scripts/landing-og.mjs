// DESIGN-52, DESIGN-70 — the link preview of menger.sh: landing/media/og-learns.jpg,
// 1200×630, made from the page itself: the promise, and under it the page's own
// notes page, lit on black over the design study, with the component an agent
// built into its slot. Serves landing/ on a loopback port, opens the home page
// in the black theme with motion reduced (so the slot is shown built), keeps
// the bar's wordmark, the promise and the notes page, and takes it. Rerun when
// the promise, the notes page or the look changes, then commit the picture:
//   PLAYWRIGHT_FROM=perf node scripts/landing-og.mjs [OUT]
// A picture that changes takes a new name, and the pages' og:image and
// twitter:image with it: an app that has drawn a card keeps the old picture
// by its address (X for about a week).
import { createRequire } from 'node:module';
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const dir = path.resolve(here, '../landing');
const out = path.resolve(process.argv[2] || path.join(dir, 'media/og-learns.jpg'));
const { chromium } = createRequire(path.resolve(process.env.PLAYWRIGHT_FROM || path.join(here, '../perf')) + '/')('playwright');
const TYPES = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml',
  '.webp': 'image/webp', '.png': 'image/png', '.jpg': 'image/jpeg', '.woff2': 'font/woff2',
};
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  if (p.endsWith('/')) p += 'index.html';
  const f = path.join(dir, p);
  if (!f.startsWith(dir + path.sep) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); res.end(); return; }
  res.writeHead(200, { 'content-type': TYPES[path.extname(f)] || 'application/octet-stream' });
  fs.createReadStream(f).pipe(res);
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1, reducedMotion: 'reduce', colorScheme: 'dark' });
await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: 'networkidle' });
await page.evaluate(() => document.fonts.ready);
const built = await page.evaluate(() => document.querySelector('[data-win]')?.dataset.v);
if (built !== '3') { console.error(`landing-og: the slot is not built (data-v=${built}) — the picture would show it empty`); await browser.close(); server.close(); process.exit(1); }
await page.evaluate(() => {
  // the bar keeps its wordmark and says where; the page below the notes page goes
  const bar = document.querySelector('.bar');
  for (const el of [...bar.children]) if (!el.classList.contains('brand')) el.remove();
  const where = document.createElement('span');
  where.className = 'og-where';
  where.textContent = 'menger.sh';
  bar.append(where);
  for (const el of [...document.body.children]) if (el !== bar && !el.classList.contains('stage')) el.remove();
  document.querySelector('.again')?.remove();
});
await page.addStyleTag({ content: `
  html, body { height: 630px; overflow: hidden; }
  .bar { padding: 34px 56px 0; }
  .brand { font-size: 30px; }
  .og-where { font: 17px var(--mono); color: var(--muted); }
  .stage { height: 630px; margin-top: -64px; padding: 96px 56px 0; }
  .study { opacity: .7; }
  h1 { margin: 0 0 0 -4px; font-size: 76px; line-height: 1; white-space: nowrap; }
  h1 span { display: inline; }
  /* the notes page without the app's sidebar, a little larger, the whole map in the picture and the rest running off the foot */
  .win { grid-template-columns: minmax(0, 38fr) minmax(0, 62fr); width: 971px; height: 470px; margin: 40px 0 0; zoom: 1.12; box-shadow: var(--glow-lit); }
  .wside { display: none; }
` });
await page.waitForFunction(() => [...document.images].every((i) => i.complete && i.naturalWidth > 0));
await page.waitForTimeout(300);
await page.screenshot({ path: out, type: 'jpeg', quality: 90 });
await browser.close();
server.close();
console.log(out, fs.statSync(out).size);

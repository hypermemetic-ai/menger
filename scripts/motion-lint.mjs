#!/usr/bin/env node
// Finds what changes with no motion, from the source alone.
//   node scripts/motion-lint.mjs [DIR…]      (default ui/src; exit 1 when something is found)
// Rules (a file opts a line out with `motion-ok: WHY` on it or the line above; a WHY is required):
//   hover    a :hover look whose own selector moves to it at once (no transition; buttons, links, fields and
//            summaries take the page's, ui/index.html)
//   literal  a time written as a number instead of a token (--m-touch, --m-small, --m-panel, --m-page, --motion-*)
//   off      motion switched off outside prefers-reduced-motion
//   long     a one-off motion over 400 ms
//   still    an element marked data-still (kept out of the page's arrivals) with no reason
import fs from "node:fs"; import path from "node:path";
const dirs = process.argv.slice(2).filter((a) => !a.startsWith("-")); const found = [];
const files = (dirs.length ? dirs : ["ui/src"]).flatMap((d) => fs.readdirSync(d).filter((f) => f.endsWith(".svelte")).map((f) => path.join(d, f)));
const NATIVE = /^(a|button|input|select|textarea|summary|label)$/;
for (const f of files) {
  const text = fs.readFileSync(f, "utf8"), lines = text.split("\n"), at = text.lastIndexOf("<style"); if (at < 0) continue;
  const css = text.slice(at).replace(/\/\*[\s\S]*?\*\//g, (m) => m.replace(/[^\n]/g, " ")), base = text.slice(0, at).split("\n").length - 1, html = text.slice(0, at);
  const say = (rule, i, what) => { const n = base + css.slice(0, i).split("\n").length; if (/motion-ok: \S/.test((lines[n - 1] ?? "") + (lines[n - 2] ?? ""))) return; found.push({ file: f, line: n, rule, what: what.trim().replace(/\s+/g, " ").slice(0, 90) }); };
  const rules = []; const stack = []; let k = 0;
  for (let i = 0; i < css.length; i++) {
    if (css[i] === "{") { stack.push({ sel: css.slice(k, i).trim(), from: i + 1, start: k + (css.slice(k, i).length - css.slice(k, i).trimStart().length) }); k = i + 1; }
    else if (css[i] === "}") { const r = stack.pop(); if (r && !r.sel.startsWith("@")) rules.push({ sel: r.sel, body: css.slice(r.from, i), at: r.start, media: stack.map((s) => s.sel).join(" ") }); k = i + 1; }
    else if (css[i] === ";" && !stack.length) k = i + 1;
  }
  const moves = rules.filter((r) => /\b(transition|animation)\s*:/.test(r.body) && !/:\s*none/.test(r.body)).flatMap((r) => r.sel.split(",").map((s) => s.trim()));
  const tagOf = (cls) => [...html.matchAll(new RegExp(`<([a-z][\\w-]*)[^>]*class="[^"]*\\b${cls}\\b`, "g"))].map((m) => m[1]);
  for (const r of rules) {
    if (/prefers-reduced-motion:\s*reduce/.test(r.media)) continue;
    for (const sel of r.sel.split(",").map((s) => s.trim())) {
      if (!/:hover/.test(sel) || !/(color|background|border|opacity|transform|box-shadow)/.test(r.body)) continue;
      const own = sel.slice(0, sel.indexOf(":hover") ).replace(/:global\(|:not\([^)]*\)?/g, ""), last = own.split(/[\s>+~]+/).pop(), cls = last.match(/\.([\w-]+)/)?.[1], tag = last.match(/^[a-z]+/)?.[0];
      if (NATIVE.test(tag ?? "") || (cls && tagOf(cls).some((t) => NATIVE.test(t)))) continue;
      if (moves.some((m) => m === own || (cls && m.includes("." + cls)))) continue;
      say("hover", r.at, sel);
    }
    for (const d of r.body.matchAll(/\b(transition|animation)(?:-duration)?\s*:([^;]+)/g)) {
      if (/^\s*none/.test(d[2])) { if (!/:(hover|active)|dragging|\[data-drag/.test(r.sel)) say("off", r.at + r.sel.length, r.sel + " " + d[0]); continue; }
      const ts = [...d[2].matchAll(/(?<![\w-])(\d*\.?\d+)(ms|s)\b/g)].map((t) => +t[1] * (t[2] === "s" ? 1000 : 1)).filter((t) => t > 1);
      if (ts.length) say("literal", r.at + r.sel.length, r.sel + " " + d[0]);
      if (ts.some((t) => t > 400) && !/infinite/.test(d[2])) say("long", r.at + r.sel.length, r.sel + " " + d[0]);
    }
  }
  lines.forEach((l, i) => { if (/data-still/.test(l) && !/motion-ok: \S/.test(l + (lines[i - 1] ?? ""))) found.push({ file: f, line: i + 1, rule: "still", what: l.trim().slice(0, 90) }); });
}
const by = {}; for (const x of found) by[x.rule] = (by[x.rule] ?? 0) + 1;
if (process.argv.includes("--json")) console.log(JSON.stringify(found)); else { for (const x of found) console.log(`${x.file}:${x.line}  ${x.rule}  ${x.what}`); }
console.error(`motion-lint: ${files.length} files, ${found.length} found ${JSON.stringify(by)}`); process.exit(found.length ? 1 : 0);

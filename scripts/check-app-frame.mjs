// Run from any directory. Frame routes, plain routes, and the frame's own
// table must agree in both directions, including page-t's nested ticket.
import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";

const ui = new URL("../ui/", import.meta.url);
const read = name => readFile(new URL(name, ui), "utf8");
const routes = JSON.parse(await read("routes.json"));
const slots = JSON.parse(await read("slots.json"));
const source = await read("src/app-frame.svelte");
const table = JSON.parse(source.match(/export const framePages = (\{[^;]+\});/)[1]);
const framed = Object.keys(routes).filter(p => routes[p] === "app-frame").sort();
const plain = Object.keys(routes).filter(p => p.startsWith("#/alone/")).sort();
assert.deepEqual(Object.keys(table).sort(), framed, "frame table differs from routes");
assert.deepEqual(plain, framed.map(p => "#/alone/" + p.slice(2)), "plain route missing or extra");
for (const pattern of framed) {
  const page = table[pattern];
  assert.equal(routes["#/alone/" + pattern.slice(2)], page, pattern);
  for (const p of pattern.split("/").filter(p => p.startsWith(":"))) {
    assert.equal(p, p.toLowerCase(), pattern + " has a parameter that cannot cross a DOM mark");
  }
  await read("src/" + page + ".svelte");
}
const top = Object.keys(slots).filter(name => "top" in slots[name]);
assert.deepEqual(top, ["app-frame"]);
assert.equal(slots["app-frame"].top, "app-top");
for (const file of await readdir(new URL("src/", ui))) {
  if (!file.endsWith(".svelte")) continue;
  assert.equal(/data-slot=["']top["']/.test(await read("src/" + file)), file === "app-frame.svelte", file);
}
console.log(framed.length + " framed patterns, " + plain.length + " plain partners, "
  + new Set(Object.values(table)).size + " page components, one top");

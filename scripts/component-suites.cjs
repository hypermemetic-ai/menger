// Read a component's own module declaration using the same Svelte parser as the build.
const fs = require("node:fs");
const path = require("node:path");
const [modules, directory] = process.argv.slice(2);
const { parse } = require(path.resolve(modules, "svelte/compiler"));
const suites = {};
for (const file of fs.readdirSync(directory).filter(f => f.endsWith(".svelte")).sort()) {
  const source = fs.readFileSync(path.join(directory, file), "utf8");
  if (!source.includes("suite")) continue;
  const ast = parse(source, { modern: true });
  for (const node of ast.module?.content.body ?? []) {
    if (node.type !== "ExportNamedDeclaration") continue;
    for (const d of node.declaration?.declarations ?? []) {
      if (d.id.name !== "suite") continue;
      if (node.declaration.kind !== "const" || typeof d.init?.value !== "string" || !/^[a-z][a-z0-9-]*$/.test(d.init.value))
        throw Error(file + ': expected export const suite = "suite-name"');
      suites[file.slice(0, -7)] = d.init.value;
    }
  }
}
process.stdout.write(JSON.stringify(suites));

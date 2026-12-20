// Node hooks for the G7 member drivers (J105-CG3): run ex-workflow's TypeScript on Node as it is (v26.13, strip-only
// types). Test-only; no domain logic. It is tests/fixtures/b3_closure/node-hooks.mjs with one addition (`export type *`).
// resolve: an extensionless relative specifier -> `<x>.ts` or `<x>/index.ts`; a bare specifier listed in
//   CORPUS_PACKAGES (JSON {name: dir}) -> that dir, then the same probe.
// load: before Node strips types, `export type {..} from "m"` becomes `export {..} from "m"`, `export type * from "m"`
//   becomes `export * from "m"`, and every exported `interface X` / `type X =` gains `export const X = undefined;` when
//   the module declares no value X, so an import of a type without the `type` keyword links (TypeScript elides it;
//   strip-only mode does not).
import { registerHooks } from "node:module";
import { existsSync, statSync, readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import path from "node:path";
const packages = JSON.parse(process.env.CORPUS_PACKAGES ?? "{}");
function probe(base) {
  if (base.endsWith(".ts") && existsSync(base)) return base;
  if (existsSync(base + ".ts")) return base + ".ts";
  if (existsSync(base) && statSync(base).isDirectory() && existsSync(path.join(base, "index.ts"))) return path.join(base, "index.ts");
  return null;
}
registerHooks({
  resolve(specifier, context, next) {
    let target = null;
    if (specifier.startsWith(".") && context.parentURL?.startsWith("file:")) {
      target = probe(path.resolve(path.dirname(fileURLToPath(context.parentURL)), specifier));
    } else if (Object.hasOwn(packages, specifier)) {
      target = probe(packages[specifier]);
    }
    return target ? { url: pathToFileURL(target).href, shortCircuit: true } : next(specifier, context);
  },
  load(url, context, next) {
    if (!url.startsWith("file:") || !url.endsWith(".ts")) return next(url, context);
    let src = readFileSync(fileURLToPath(url), "utf8");
    src = src.replace(/export\s+type\s*(\{[^}]*\}\s*from)/g, "export $1");
    src = src.replace(/export\s+type\s*\*\s*from/g, "export * from");
    const types = new Set();
    for (const m of src.matchAll(/export\s+(?:declare\s+)?(?:interface|type)\s+([A-Za-z_$][\w$]*)/g)) types.add(m[1]);
    const extra = [];
    for (const name of types) {
      const value = new RegExp(`(?:const|let|var|function|class|enum)\\s+${name.replace(/\$/g, "\\$")}\\b`);
      if (!value.test(src)) extra.push(`export const ${name} = undefined;`);
    }
    return { format: "module-typescript", source: src + "\n" + extra.join("\n") + "\n", shortCircuit: true };
  },
});

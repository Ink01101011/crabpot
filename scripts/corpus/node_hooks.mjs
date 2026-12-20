// Node hooks for the G7 member drivers (J105-CG3): run ex-workflow's TypeScript on Node as it is (v26.13, strip-only
// types). Test-only; no domain logic. It is tests/fixtures/b3_closure/node-hooks.mjs with one addition (`export type *`).
// resolve: an extensionless relative specifier -> `<x>.ts` or `<x>/index.ts`; a bare specifier listed in
//   CORPUS_PACKAGES (JSON {name: dir}) -> that dir, then the same probe.
// load: strip-only mode keeps `import { T } from "m"` when T is a type, and then fails to link (TypeScript elides it).
//   A type name is never given a runtime binding (J105-CH1: an `import * as ns` of the module would list a key the
//   module does not have); instead the specifier that imports or re-exports a type-only name is dropped from the
//   importing module's source. A name is type-only in a module when the module declares or re-exports it as
//   `interface`/`type`/`export type {..}` and declares no value of that name (re-exports are followed).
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
const NAME = "[A-Za-z_$][\\w$]*";
const memo = new Map();
function target(from, specifier) {
  if (specifier.startsWith(".")) return probe(path.resolve(path.dirname(from), specifier));
  return Object.hasOwn(packages, specifier) ? probe(packages[specifier]) : null;
}
// `a, b as c, type d` -> [{imported, local, type}]. Comments in the list (`// note`, `/* note */`) are dropped first and a part
// that is not a specifier is skipped (J105-CHX: a commented import list threw a TypeError on a null match).
function specifiers(list) {
  return list.replace(/\/\*[\s\S]*?\*\//g, " ").replace(/\/\/[^\n]*/g, " ").split(",").map((part) => part.trim()).filter(Boolean).flatMap((part) => {
    const type = /^type\s+(?!as\b)/.test(part);
    const m = /^(?:type\s+)?(\S+?)(?:\s+as\s+(\S+))?$/.exec(part);
    return m ? [{ imported: m[1], local: m[2] ?? m[1], type }] : [];
  });
}
function hasValue(src, name) {
  return new RegExp(`(?:const|let|var|function|class|enum)\\s+${name.replace(/\$/g, "\\$")}\\b`).test(src);
}
function typeOnly(file) {
  if (memo.has(file)) return memo.get(file);
  const names = new Set();
  memo.set(file, names);
  const src = readFileSync(file, "utf8");
  for (const m of src.matchAll(new RegExp(`export\\s+(?:declare\\s+)?(?:interface|type)\\s+(${NAME})`, "g"))) {
    if (!hasValue(src, m[1])) names.add(m[1]);
  }
  for (const m of src.matchAll(/export\s+type\s*\{([^}]*)\}/g)) for (const s of specifiers(m[1])) names.add(s.local);
  for (const m of src.matchAll(/export\s+(?:type\s*)?\*\s*from\s*["']([^"']+)["']/g)) {
    const t = target(file, m[1]);
    if (t) for (const n of typeOnly(t)) names.add(n);
  }
  for (const m of src.matchAll(/export\s*\{([^}]*)\}\s*from\s*["']([^"']+)["']/g)) {
    const t = target(file, m[2]);
    if (t) for (const s of specifiers(m[1])) if (typeOnly(t).has(s.imported)) names.add(s.local);
  }
  const imported = new Set();
  for (const m of src.matchAll(/import\s*\{([^}]*)\}\s*from\s*["']([^"']+)["']/g)) {
    const t = target(file, m[2]);
    if (t) for (const s of specifiers(m[1])) if (typeOnly(t).has(s.imported)) imported.add(s.local);
  }
  for (const m of src.matchAll(/export\s*\{([^}]*)\}(?!\s*from)/g)) {
    for (const s of specifiers(m[1])) {
      if (imported.has(s.imported) || (new RegExp(`(?:^|\\n)\\s*(?:declare\\s+)?(?:interface|type)\\s+${s.imported}\\b`).test(src) && !hasValue(src, s.imported))) names.add(s.local);
    }
  }
  return names;
}
function dropTypeSpecifiers(file, src) {
  const dropped = new Set();
  const rewrite = (whole, head, list, quote, specifier, isImport) => {
    const t = target(file, specifier);
    if (!t) return whole;
    const types = typeOnly(t);
    const keep = specifiers(list).filter((s) => !types.has(s.imported));
    const gone = specifiers(list).filter((s) => types.has(s.imported));
    if (!gone.length) return whole;
    if (isImport) for (const s of gone) dropped.add(s.local);
    if (!keep.length) return head.defaultPart ? `import ${head.defaultPart} from ${quote}${specifier}${quote}` : "";
    const text = keep.map((s) => `${s.type ? "type " : ""}${s.imported}${s.local !== s.imported ? ` as ${s.local}` : ""}`).join(", ");
    return `${head.prefix}{ ${text} } from ${quote}${specifier}${quote}`;
  };
  src = src.replace(/import\s+(?:(\w+)\s*,\s*)?\{([^}]*)\}\s*from\s*(["'])([^"']+)\3/g, (whole, def, list, quote, spec) =>
    rewrite(whole, { defaultPart: def, prefix: def ? `import ${def}, ` : "import " }, list, quote, spec, true));
  src = src.replace(/export\s*\{([^}]*)\}\s*from\s*(["'])([^"']+)\2/g, (whole, list, quote, spec) =>
    rewrite(whole, { prefix: "export " }, list, quote, spec, false));
  if (dropped.size) {
    src = src.replace(/export\s*\{([^}]*)\}(?!\s*from)/g, (whole, list) => {
      const keep = specifiers(list).filter((s) => !dropped.has(s.imported));
      return keep.length === specifiers(list).length ? whole : keep.length ? `export { ${keep.map((s) => (s.local !== s.imported ? `${s.imported} as ${s.local}` : s.imported)).join(", ")} }` : "";
    });
  }
  return src;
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
    const file = fileURLToPath(url);
    return { format: "module-typescript", source: dropTypeSpecifiers(file, readFileSync(file, "utf8")), shortCircuit: true };
  },
});

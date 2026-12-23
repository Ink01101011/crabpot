// Node side of the corpus differential harness (scripts/corpus/diff.py).
//
//   node [flags] node_driver.mjs <plan.json>
//
// plan.json: {"cases": [{"key", "file", "call", "args", "new", "program"}]}. For each case this prints one line
//   <key>\t<canonical text>
// or, where the plan has `"answers": <path>`, writes that line to that file (J105-LM2b: `crabpot dict verify`,
// whose cases may write to stdout themselves).
// The canonical text is shared with py_driver.py (same grammar, same escapes); see docs/corpus/README.md. A
// case that throws prints `throw(<class>,"<message>")`.
import { openSync, readFileSync, writeSync } from "node:fs";
import { register } from "node:module";
import { pathToFileURL } from "node:url";

// TypeScript sources import each other as `./x.js` while only `./x.ts` exists (the vendored files are not edited);
// resolve such a specifier to the `.ts` file when the `.js` one is missing, as the compiler's package resolution does.
register(
  "data:text/javascript," +
    encodeURIComponent(`export async function resolve(specifier, context, next) {
  try { return await next(specifier, context); } catch (e) {
    if (e && e.code === "ERR_MODULE_NOT_FOUND" && /\\.js$/.test(specifier)) return next(specifier.slice(0, -3) + ".ts", context);
    throw e;
  }
}`),
  import.meta.url,
);

const plan = JSON.parse(readFileSync(process.argv[2], "utf8"));
const answers = plan.answers ? openSync(plan.answers, "w") : null;

function escape(s) {
  let out = '"';
  for (let i = 0; i < s.length; i++) {
    const c = s.charCodeAt(i);
    if (c === 0x22) out += '\\"';
    else if (c === 0x5c) out += "\\\\";
    else if (c === 0x0a) out += "\\n";
    else if (c === 0x0d) out += "\\r";
    else if (c === 0x09) out += "\\t";
    else if (c < 0x20 || c > 0x7e) out += "\\u" + c.toString(16).padStart(4, "0");
    else out += s[i];
  }
  return out + '"';
}

function num(n) {
  return Object.is(n, -0) ? "-0" : String(n);
}

function canon(v, seen = []) {
  if (v === undefined) return "undefined";
  if (v === null) return "null";
  switch (typeof v) {
    case "boolean": return v ? "true" : "false";
    case "number": return num(v);
    case "bigint": return v + "n";
    case "string": return escape(v);
    case "symbol": return "<symbol>";
    case "function": return "<function>";
  }
  // J105-VR2: the global object, which the subset holds as one opaque value (`_JS_GLOBAL_THIS`).
  if (v === globalThis) return "<globalThis>";
  // J105-NG1: the host objects, each one opaque value (their members are read through `_js_get`).
  if (v === process) return "<process>";
  if (v === process.env) return "<process.env>";
  if (v === globalThis.navigator) return "<navigator>";
  if (v === console) return "<console>";
  if (seen.includes(v)) return "<cycle>";
  seen = [...seen, v];
  if (v instanceof Error) return `Error(${escape(v.name)},${escape(v.message)})`;
  if (Array.isArray(v)) {
    const parts = [];
    for (let i = 0; i < v.length; i++) parts.push(i in v ? canon(v[i], seen) : "<hole>");
    return "[" + parts.join(",") + "]";
  }
  if (v instanceof Map) return "Map[" + [...v].map(([k, x]) => `[${canon(k, seen)},${canon(x, seen)}]`).join(",") + "]";
  if (v instanceof Set) return "Set[" + [...v].map((x) => canon(x, seen)).join(",") + "]";
  if (v instanceof Date) return `Date(${Number.isNaN(v.getTime()) ? "Invalid" : v.toISOString()})`;
  if (v instanceof RegExp) return `RegExp(${escape(String(v))})`;
  if (ArrayBuffer.isView(v)) return `${v.constructor.name}[${Array.from(v, (x) => canon(x)).join(",")}]`;
  const proto = Object.getPrototypeOf(v);
  const tag = proto === null ? "NullProto" : proto === Object.prototype ? "" : (v.constructor && v.constructor.name) || "Object";
  const body = "{" + Object.keys(v).map((k) => `${escape(k)}:${canon(v[k], seen)}`).join(",") + "}";
  return tag + body;
}

function decode(a) {
  if (Array.isArray(a)) return a.map(decode);
  if (a && typeof a === "object") {
    if ("$" in a) {
      switch (a.$) {
        case "undefined": return undefined;
        case "num": return a.v === "-0" ? -0 : Number(a.v);
        case "bigint": return BigInt(a.v);
        case "date": return new Date(typeof a.v === "string" ? Number(a.v) : a.v); // epoch ms ("NaN": Invalid Date)
        case "local": return new Date(...a.v); // [year, monthIndex, day, hours, minutes, seconds, ms] in TZ
        default: throw new Error("corpus harness: unknown tag " + a.$);
      }
    }
    return Object.fromEntries(Object.entries(a).map(([k, x]) => [k, decode(x)]));
  }
  return a;
}

function resolve(ns, path) {
  const keys = path.split(".");
  let at = ns;
  let parent = undefined;
  // a CommonJS module's `module.exports` is the namespace's `default`
  if (!(keys[0] in ns) && ns.default != null && keys[0] in Object(ns.default)) at = ns.default;
  for (const k of keys) {
    parent = at;
    at = at[k];
  }
  return [parent, at];
}

for (const c of plan.cases) {
  let text;
  // J105-LMF3: a mark on both streams, so that what a case writes to them is told apart.
  if (plan.streams) for (const fd of [1, 2]) writeSync(fd, `\0${c.key}\0`);
  try {
    const ns = await import(pathToFileURL(c.file).href);
    let value;
    if (c.program) {
      value = ns.main();
    } else {
      const [parent, fn] = resolve(ns, c.call);
      const args = (c.args ?? []).map(decode);
      if (typeof fn !== "function") value = fn;
      else if (c.new) value = new fn(...args);
      else value = fn.apply(parent, args);
    }
    // J105-AS1 (async-model.md 5): a case marked `"async": true` answers a promise, and only such
    // a case does; the promise is awaited.
    const promised = value instanceof Promise;
    if (promised !== Boolean(c.async)) {
      text = `harness-error(${escape(promised ? "a promise answered a case not marked async" : "a case marked async answered no promise")})`;
    } else {
      if (promised) value = await value;
      text = canon(value);
    }
  } catch (e) {
    text = e && typeof e === "object" && "name" in e ? `throw(${escape(String(e.name))},${escape(String(e.message))})` : `throw(${escape(typeof e)},${escape(String(e))})`;
  }
  const line = c.key + "\t" + text + "\n";
  if (answers === null) process.stdout.write(line);
  else writeSync(answers, line);
}

// DR-T14 (#48): harvests the regular-expression operations the test262 `built-ins/RegExp` tests run.
//   node scripts/dr-test262-harvest.mjs <test262 checkout> <out dir> [path filter]
// Every test file runs in its own vm context under test262's harness, with the regexp entry points
// wrapped to record what they are asked: `RegExp.prototype.exec`, `test`, the six string methods
// (`match matchAll replace replaceAll split search`), the `Symbol.*` methods and the constructor.
// Each record is an operation on a PLAIN regexp (default prototype, only an own `lastIndex`, an
// untouched `RegExp.prototype`) with plain arguments, or a reason why the operation is outside the
// subset. Node's answers are NOT taken from this run (the wrappers are in the way, and the process
// ages): the cases are pinned afterwards, in fresh processes, by tests/fixtures/dr/pin_ops.mjs and
// pin.mjs. Output: <out>/ops.json, <out>/new.json, <out>/files.json, <out>/negative.json.
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";

const [root, outDir, filter = ""] = process.argv.slice(2);
if (!root || !outDir) {
  console.error("usage: node dr-test262-harvest.mjs <test262> <out dir> [filter]");
  process.exit(2);
}
const MAX_SUBJECT = 4096;
const MAX_BIG = 2000000;

function walk(dir, out) {
  for (const name of fs.readdirSync(dir).sort()) {
    const full = path.join(dir, name);
    if (fs.statSync(full).isDirectory()) walk(full, out);
    else if (name.endsWith(".js") && !name.includes("_FIXTURE")) out.push(full);
  }
  return out;
}

function meta(source) {
  const m = /\/\*---([\s\S]*?)---\*\//.exec(source);
  const text = m ? m[1] : "";
  const list = (key) => {
    const inline = new RegExp(`^${key}:\\s*\\[(.*?)\\]`, "m").exec(text);
    if (inline) return inline[1].split(",").map((x) => x.trim()).filter(Boolean);
    const block = new RegExp(`^${key}:\\s*\\n((?:\\s+-.*\\n?)+)`, "m").exec(text);
    if (block) return block[1].split("\n").map((l) => l.replace(/^\s*-\s*/, "").trim()).filter(Boolean);
    return [];
  };
  const negative = /^negative:/m.test(text) ? { phase: /phase:\s*(\w+)/.exec(text)?.[1], type: /type:\s*(\w+)/.exec(text)?.[1] } : null;
  return { includes: list("includes"), flags: list("flags"), features: list("features"), negative };
}

// Runs inside the test's context: installs the wrappers. `rec` is the host's record function.
const PRELUDE = `(function (rec) {
  "use strict";
  const RE = RegExp, REP = RE.prototype, SP = String.prototype;
  const apply = Reflect.apply, gopd = Object.getOwnPropertyDescriptor, ownKeys = Reflect.ownKeys, gpo = Reflect.getPrototypeOf;
  const defProp = Object.defineProperty;
  const getSource = gopd(REP, "source").get, getFlags = gopd(REP, "flags").get;
  const origExec = REP.exec, origTest = REP.test;
  const keys = ["exec", "test", "toString", "compile", "constructor", "flags", "source", "global", "ignoreCase", "multiline",
    "dotAll", "unicode", "unicodeSets", "sticky", "hasIndices", Symbol.match, Symbol.matchAll, Symbol.replace, Symbol.search, Symbol.split];
  let snap = null;
  const same = (a, b) => a && b && a.value === b.value && a.get === b.get && a.set === b.set && a.writable === b.writable &&
    a.enumerable === b.enumerable && a.configurable === b.configurable;
  const speciesGet = gopd(RE, Symbol.species)?.get;
  let depth = 0;
  // the original wrappers, so the pristine check can see them
  function pristine() {
    for (let i = 0; i < keys.length; i++) if (!same(gopd(REP, keys[i]), snap[i])) return false;
    const sp = gopd(RE, Symbol.species);
    return !!sp && sp.get === speciesGet && gpo(REP) === Object.prototype;
  }
  function enc(v) {
    if (typeof v === "number") {
      if (Object.is(v, -0)) return "-0";
      if (v !== v) return "NaN";
      if (v === Infinity) return "Infinity";
      if (v === -Infinity) return "-Infinity";
      return v;
    }
    if (v === undefined) return "undefined";
    if (v === null) return "null";
    if (v === true) return "true";
    if (typeof v === "string") return "'" + v;
    return undefined;
  }
  // [plain regexp info] or a reason string
  function inspect(r) {
    if (r === null || typeof r !== "object") return "not an object";
    let source, flags;
    try { source = apply(getSource, r, []); flags = apply(getFlags, r, []); } catch (e) { return "not a RegExp"; }
    if (gpo(r) !== REP) return "regexp with another prototype (subclass or setPrototypeOf)";
    const own = ownKeys(r);
    if (own.length !== 1 || own[0] !== "lastIndex") return "regexp with own properties besides lastIndex";
    const d = gopd(r, "lastIndex");
    if (!d || !("value" in d) || !d.writable) return "lastIndex not a writable data property";
    if (!pristine()) return "RegExp.prototype or RegExp[Symbol.species] was modified";
    const li = enc(d.value);
    if (li === undefined) return "lastIndex holds an object, symbol, bigint or false";
    return { p: source, f: flags, li };
  }
  function outside(reason, file) { rec({ k: "outside", reason }); }
  function record(op, r, s, extra) {
    const info = inspect(r);
    if (typeof info === "string") return outside(info);
    if (typeof s !== "string") return outside("subject is not a string primitive");
    rec({ k: "new", p: info.p, f: info.f });
    // \\p{..}, \\P{..} and the flag v are refused at construction whatever the subject is: elide a big one
    const elide = (info.p.includes("\\p{") || info.p.includes("\\P{")) || info.f.includes("v");
    if (s.length > ${MAX_SUBJECT} && elide) return outside("property escape or v flag: refused at construction, subject elided (over ${MAX_SUBJECT} units)");
    if (s.length > ${MAX_BIG}) return outside("subject longer than ${MAX_BIG} units");
    rec({ k: "op", op, p: info.p, f: info.f, s, li: info.li, ...extra });
  }
  function method(name, fn, length) {
    const o = { [name](...args) { return fn.call(this, args, name); } };
    const w = o[name];
    defProp(w, "length", { value: length, configurable: true });
    return w;
  }
  function install(obj, key, orig, wrapper) {
    const d = gopd(obj, key);
    defProp(obj, key, { value: wrapper, writable: d.writable, enumerable: d.enumerable, configurable: d.configurable });
  }
  // RegExp.prototype.exec / test
  for (const [name, orig] of [["exec", origExec], ["test", origTest]]) {
    install(REP, name, orig, method(name, function (args) {
      if (depth === 0) {
        if (args.length === 1 && typeof args[0] === "string") record(name, this, args[0]);
        else if (typeof inspect(this) !== "string") outside("exec/test with a non-string or missing argument");
      }
      depth++;
      try { return apply(orig, this, args); } finally { depth--; }
    }, orig.length));
  }
  // the string methods
  for (const name of ["match", "matchAll", "replace", "replaceAll", "split", "search"]) {
    const orig = SP[name];
    install(SP, name, orig, method(name, function (args) {
      if (depth === 0 && args.length > 0 && args[0] !== null && typeof args[0] === "object") {
        if (inspect(args[0]) === "not a RegExp") outside("a non-RegExp object passed where a regexp goes (custom Symbol protocol)");
        else if (typeof this !== "string") outside("receiver is not a string primitive");
        else if (name === "replace" || name === "replaceAll") {
          if (args.length === 2 && typeof args[1] === "string") record(name, args[0], this, { arg: args[1] });
          else outside(typeof args[1] === "function" ? "function replacer on a test-built regexp" : "replace with a non-string replacement or missing argument");
        } else if (name === "split") {
          if (args.length === 1) record(name, args[0], this);
          else outside("split with a limit");
        } else if (args.length === 1) record(name, args[0], this);
        else outside("string method with extra arguments");
      }
      depth++;
      try { return apply(orig, this, args); } finally { depth--; }
    }, orig.length));
  }
  // direct calls of the Symbol methods
  for (const sym of [Symbol.match, Symbol.matchAll, Symbol.replace, Symbol.search, Symbol.split]) {
    const orig = REP[sym];
    install(REP, sym, orig, method(orig.name, function (args) {
      if (depth === 0) {
        // DR-T14F1 (I2): re[Symbol.x](s, ...) is the string method s.x(re, ...) on a plain regexp
        const opName = { [Symbol.match]: "match", [Symbol.matchAll]: "matchAll", [Symbol.replace]: "replace", [Symbol.search]: "search", [Symbol.split]: "split" }[sym];
        const info = inspect(this);
        if (typeof info === "string") { outside(info); }
        else if (!["string", "number", "boolean", "undefined"].includes(typeof args[0]) && args[0] !== null) outside("Symbol." + opName + " with an object, symbol or bigint subject (ToString runs user code or throws)");
        else if (opName === "replace") {
          if (args.length === 2 && typeof args[1] === "string") record("replace", this, String(args[0]), { arg: args[1] });
          else outside(typeof args[1] === "function" ? "Symbol.replace with a function replacer on a test-built regexp" : "Symbol.replace with a non-string replacement or missing argument");
        } else if (opName === "matchAll") {
          if (args.length !== 1) outside("Symbol.matchAll with extra arguments");
          else if (!info.f.includes("g")) outside("Symbol.matchAll on a non-global regexp (the string method refuses it, the Symbol method does not)");
          else record("matchAll", this, String(args[0]));
        } else if (opName === "split") {
          if (args.length === 1) record("split", this, String(args[0]));
          else outside("split with a limit");
        } else if (args.length === 1) record(opName, this, String(args[0]));
        else outside("Symbol protocol method with extra arguments");
      }
      depth++;
      try { return apply(orig, this, args); } finally { depth--; }
    }, orig.length));
    // keep the name test262 reads ("[Symbol.match]")
    defProp(REP[sym], "name", { value: orig.name, configurable: true });
  }
  // the constructor
  const ok = (v) => typeof v === "string" || v === undefined;
  const P = new Proxy(RE, {
    construct(target, args, nt) { return build(target, args, nt === P ? target : nt, nt === P); },
    apply(target, thisArg, args) { return build(target, args, undefined, true); },
  });
  function build(target, args, nt, plain) {
    const rec_ = plain && args.length >= 1 && args.length <= 2 && typeof args[0] === "string" && ok(args[1]);
    try {
      const r = nt === undefined ? apply(target, undefined, args) : Reflect.construct(target, args, nt);
      if (rec_) rec({ k: "new", p: args[0], f: args[1] === undefined ? "" : args[1] });
      return r;
    } catch (e) {
      if (rec_) rec({ k: "new", p: args[0], f: args[1] === undefined ? "" : args[1] });
      throw e;
    }
  }
  snap = keys.map((k) => gopd(REP, k));
  globalThis.RegExp = P;
})`;

function runFile(file) {
  const source = fs.readFileSync(file, "utf8");
  const info = meta(source);
  const rel = path.relative(path.join(root, "test"), file);
  const entry = { file: rel, features: info.features, flags: info.flags, negative: info.negative, ops: 0, news: 0, outside: {}, outcome: null };
  const records = { ops: [], news: [] };
  if (info.negative && info.negative.phase === "parse") {
    entry.outcome = "negative-parse";
    return { entry, records, negativeText: source };
  }
  if (info.flags.includes("module")) {
    entry.outcome = "module";
    entry.outside["ES module test"] = 1;
    return { entry, records };
  }
  const rec = (r) => {
    if (r.k === "op") { records.ops.push(r); entry.ops++; }
    else if (r.k === "new") { records.news.push(r); entry.news++; }
    else entry.outside[r.reason] = (entry.outside[r.reason] ?? 0) + 1;
  };
  let done = false;
  const sandbox = { print: (m) => { if (String(m).startsWith("Test262:AsyncTestComplete")) done = true; } };
  const ctx = vm.createContext(sandbox);
  const $262 = {
    global: undefined,
    evalScript: (code) => vm.runInContext(code, ctx),
    createRealm: () => { const c = vm.createContext({}); return { global: vm.runInContext("globalThis", c), evalScript: (code) => vm.runInContext(code, c), createRealm: $262.createRealm, gc() {}, detachArrayBuffer() {} }; },
    gc() {},
    detachArrayBuffer() {},
    agent: {},
  };
  sandbox.$262 = $262;
  const raw = info.flags.includes("raw");
  const parts = [];
  if (!raw) {
    for (const h of ["assert.js", "sta.js", ...(info.flags.includes("async") ? ["doneprintHandle.js"] : []), ...info.includes]) {
      parts.push(fs.readFileSync(path.join(root, "harness", h), "utf8"));
    }
  }
  try {
    vm.runInContext(PRELUDE, ctx)(rec);
    $262.global = vm.runInContext("globalThis", ctx);
    const strict = info.flags.includes("onlyStrict") ? '"use strict";\n' : "";
    vm.runInContext(strict + parts.join("\n") + "\n" + source, ctx, { filename: rel, timeout: 120000 });
    entry.outcome = "ok";
  } catch (e) {
    entry.outcome = "threw " + (e && e.name ? e.name : typeof e) + ": " + String(e && e.message).slice(0, 80);
  }
  return { entry, records };
}

const files = walk(path.join(root, "test/built-ins/RegExp"), []).filter((f) => f.includes(filter));
const ops = new Map(), news = new Map(), fileTable = [], negative = [];
let nextId = 0;
for (const file of files) {
  const t0 = Date.now();
  const { entry, records, negativeText } = runFile(file);
  entry.ms = Date.now() - t0;
  entry.opIds = [];
  entry.newIds = [];
  for (const r of records.ops) {
    const key = JSON.stringify([r.op, r.p, r.f, r.s, r.li, r.arg ?? null]);
    if (!ops.has(key)) ops.set(key, { id: nextId++, case: { p: r.p, f: r.f, s: r.s, li: r.li, ops: [r.op], ...(r.arg !== undefined ? { arg: r.arg } : {}) } });
    entry.opIds.push(ops.get(key).id);
  }
  for (const r of records.news) {
    const key = JSON.stringify([r.p, r.f]);
    if (!news.has(key)) news.set(key, { id: nextId++, case: { p: r.p, f: r.f, op: "new" } });
    entry.newIds.push(news.get(key).id);
  }
  entry.opIds = [...new Set(entry.opIds)];
  entry.newIds = [...new Set(entry.newIds)];
  delete entry.ms;
  fileTable.push(entry);
  if (negativeText !== undefined) negative.push({ file: entry.file, text: negativeText });
}
fs.mkdirSync(outDir, { recursive: true });
const dump = (name, value) => fs.writeFileSync(path.join(outDir, name), JSON.stringify(value));
dump("ops.json", [...ops.values()]);
dump("new.json", [...news.values()]);
dump("files.json", fileTable);
dump("negative.json", negative);
console.log(`files ${files.length}, distinct ops ${ops.size}, distinct constructions ${news.size}, negative-parse ${negative.length}`);

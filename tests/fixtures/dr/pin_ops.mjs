// DR-T11 (#48): pins Node's answer for a sequence of operations on ONE RegExp object.
//   node tests/fixtures/dr/pin_ops.mjs <cases.json>   writes <cases>.node.jsonl, one line per op.
// A case is {"p": pattern, "f": flags, "s": subject, "li": lastIndex value or absent, "ops": [names]}.
// `li` is a JSON number, or a string that names a value Node's JSON cannot carry:
//   "-0" "NaN" "Infinity" "-Infinity" "undefined" "null" "true" and "'text" (the string "text").
// "arg" is the replacement string of replace and replaceAll (default "#").
// Ops: exec test match matchAll replace replaceAll split search props. Every line holds the op's
// answer and "li", the regex's lastIndex afterwards; a number is written as a string where JSON
// would lose it (-0, NaN, Infinity).
import fs from "node:fs";

const path = process.argv[2];
const cases = JSON.parse(fs.readFileSync(path, "utf8"));

const orNull = (value) => (value === undefined ? null : value);
const num = (x) => {
  if (typeof x !== "number") return x;
  if (Object.is(x, -0)) return "-0";
  if (Number.isNaN(x)) return "NaN";
  if (x === Infinity) return "Infinity";
  if (x === -Infinity) return "-Infinity";
  return x;
};

function value(text) {
  if (typeof text === "number") return text;
  switch (text) {
    case "-0": return -0;
    case "NaN": return NaN;
    case "Infinity": return Infinity;
    case "-Infinity": return -Infinity;
    case "undefined": return undefined;
    case "null": return null;
    case "true": return true;
  }
  return text.slice(1);
}

function array(m) {
  if (m === null) return null;
  const out = { m: Array.from(m, orNull), index: m.index };
  out.groups = m.groups === undefined ? null : Object.fromEntries(Object.entries(m.groups).map(([k, v]) => [k, orNull(v)]));
  out.indices = m.indices === undefined ? null : Array.from(m.indices, (p) => (p === undefined ? null : p));
  return out;
}

function op(r, name, s, arg) {
  switch (name) {
    case "exec": return { v: array(r.exec(s)) };
    case "test": return { v: r.test(s) };
    case "match": {
      const m = s.match(r);
      return { v: m !== null && !r.global ? array(m) : m };
    }
    case "matchAll": return { v: Array.from(s.matchAll(r), array) };
    case "replace": return { v: s.replace(r, arg) };
    case "replaceAll": return { v: s.replaceAll(r, arg) };
    case "split": return { v: s.split(r) };
    case "search": return { v: s.search(r) };
    case "props": {
      return { v: [r.source, r.flags, r.global, r.ignoreCase, r.multiline, r.dotAll, r.unicode, r.unicodeSets, r.sticky, r.hasIndices, String(r), typeof r, JSON.stringify(r)] };
    }
  }
  throw new Error("op " + name);
}

function run(c) {
  let r;
  try {
    r = new RegExp(c.p, c.f ?? "");
  } catch (e) {
    return c.ops.map(() => ({ error: e.name, message: e.message }));
  }
  if (c.li !== undefined) r.lastIndex = value(c.li);
  const s = c.s ?? "";
  return c.ops.map((name) => {
    let line;
    try {
      line = op(r, name, s, c.arg ?? "#");
    } catch (e) {
      line = { error: e.name, message: e.message };
    }
    line.li = num(r.lastIndex);
    return line;
  });
}

const lines = cases.flatMap((c) => run(c).map((line) => JSON.stringify(line)));
fs.writeFileSync(path.replace(/\.json$/, ".node.jsonl"), lines.join("\n") + "\n");

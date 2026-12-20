// DR (#48): pins Node's answer for every case of a corpus.
//   node tests/fixtures/dr/pin.mjs <cases.json>   writes <cases>.node.jsonl, one line per case.
// A case is {"p": pattern, "f": flags, "s": subject, "li": lastIndex or null,
//            "op": "exec" | "new" | "test", "expect": "answer" | "refused", "seq": [subjects],
//            "rep": [unit, count, tail]};  (rep: the subject is unit repeated count times, then tail)
// only p and f are required. A case with "seq" runs the op on the SAME object for each subject and
// prints one line per subject (lastIndex is set once, before the first).
import fs from "node:fs";

const path = process.argv[2];
if (!path) {
  console.error("usage: node pin.mjs <cases.json>");
  process.exit(2);
}
const cases = JSON.parse(fs.readFileSync(path, "utf8"));

const orNull = (value) => (value === undefined ? null : value);

function step(r, op, subject) {
  if (op === "test") {
    const t = r.test(subject);
    return { t, li: r.lastIndex };
  }
  const m = r.exec(subject);
  if (m === null) return { m: null, li: r.lastIndex };
  const out = { m: Array.from(m, orNull), index: m.index };
  out.groups = m.groups === undefined ? null : Object.fromEntries(Object.entries(m.groups).map(([k, v]) => [k, orNull(v)]));
  out.indices = m.indices === undefined ? null : Array.from(m.indices, orNull);
  if (m.indices !== undefined) out.ig = m.indices.groups === undefined ? null : Object.fromEntries(Object.entries(m.indices.groups).map(([k, v]) => [k, orNull(v)]));
  out.li = r.lastIndex;
  return out;
}

// One answer per line of the case: a "seq" case gives one per subject, any other case one.
function run(c) {
  const op = c.op ?? "exec";
  const count = c.seq === undefined ? 1 : c.seq.length;
  try {
    const r = new RegExp(c.p, c.f ?? "");
    if (op === "new") return [{ flags: r.flags }];
    if (c.li !== undefined && c.li !== null) r.lastIndex = c.li;
    const whole = c.rep === undefined ? (c.s ?? "") : c.rep[0].repeat(c.rep[1]) + c.rep[2];
    const subjects = c.seq === undefined ? [whole] : c.seq;
    return subjects.map((subject) => step(r, op, subject));
  } catch (e) {
    return Array.from({ length: count }, () => ({ error: e.name, message: e.message }));
  }
}

const lines = cases.flatMap((c) => run(c).map((line) => JSON.stringify(line)));
fs.writeFileSync(path.replace(/\.json$/, ".node.jsonl"), lines.join("\n") + "\n");

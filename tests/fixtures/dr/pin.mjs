// DR (#48): pins Node's answer for every case of a corpus.
//   node tests/fixtures/dr/pin.mjs <cases.json>   writes <cases>.node.jsonl, one line per case.
// A case is {"p": pattern, "f": flags, "s": subject, "li": lastIndex or null,
//            "op": "exec" | "new" | "test", "expect": "answer" | "refused"}; only p and f are required.
import fs from "node:fs";

const path = process.argv[2];
if (!path) {
  console.error("usage: node pin.mjs <cases.json>");
  process.exit(2);
}
const cases = JSON.parse(fs.readFileSync(path, "utf8"));

const orNull = (value) => (value === undefined ? null : value);

function run(c) {
  const op = c.op ?? "exec";
  try {
    const r = new RegExp(c.p, c.f ?? "");
    if (op === "new") return { flags: r.flags };
    if (c.li !== undefined && c.li !== null) r.lastIndex = c.li;
    const subject = c.s ?? "";
    if (op === "test") {
      const t = r.test(subject);
      return { t, li: r.lastIndex };
    }
    const m = r.exec(subject);
    if (m === null) return { m: null, li: r.lastIndex };
    const out = { m: Array.from(m, orNull), index: m.index };
    out.groups = m.groups === undefined ? null : Object.fromEntries(Object.entries(m.groups).map(([k, v]) => [k, orNull(v)]));
    out.indices = m.indices === undefined ? null : Array.from(m.indices, orNull);
    out.li = r.lastIndex;
    return out;
  } catch (e) {
    return { error: e.name, message: e.message };
  }
}

const lines = cases.map((c) => JSON.stringify(run(c)));
fs.writeFileSync(path.replace(/\.json$/, ".node.jsonl"), lines.join("\n") + "\n");

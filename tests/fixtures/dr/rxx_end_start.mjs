// J105-RXX (p1): run each case [pattern, flags, subject, lastIndex] of rxx_end_start.jsonl on Node, one JSON line
// each: [index, match, lastIndex after], ["null", lastIndex after] or ["err", name].
// `node tests/fixtures/dr/rxx_end_start.mjs tests/fixtures/dr/rxx_end_start.jsonl > tests/fixtures/dr/rxx_end_start.node.jsonl`
import { readFileSync } from "node:fs";
for (const line of readFileSync(process.argv[2], "utf8").split("\n")) {
  if (!line) continue;
  const [p, f, s, li] = JSON.parse(line);
  let out;
  try {
    const r = new RegExp(p, f);
    r.lastIndex = li;
    const m = r.exec(s);
    out = m === null ? ["null", r.lastIndex] : [m.index, m[0], r.lastIndex];
  } catch (e) {
    out = ["err", e.constructor.name];
  }
  console.log(JSON.stringify(out));
}

// DR-T8 (#48): pins Node's case folding for the runtime's fold check (tests/dr_fold_check.rs).
//   node tests/fixtures/dr/pin_fold.mjs table > tests/fixtures/dr/fold_table.node.txt
//   node tests/fixtures/dr/pin_fold.mjs check <fold.json>   (the check the test runs when `node` is there)
//
// `table` prints Node's own answers, no input from Python:
//   N <lo> <hi> <delta>   Canonicalize without `u` (22.2.2.7.3), for the UTF-16 units lo..hi whose
//                         result is the unit plus <delta> (decimal): `String.fromCharCode(c).toUpperCase()`
//                         with the spec's rules (kept when it is not one unit, or when a unit >= 128
//                         would turn into one < 128). Consecutive units with one delta share a line.
//   U <hex> <hex> ...     an equivalence class of `iu` (size >= 2, members ascending), found as the
//                         connected parts of the characters reachable by toLowerCase/toUpperCase (or that
//                         share a full case mapping, as U+FB05 and U+FB06 share `ST`) whose
//                         `new RegExp("^\u{c}$", "iu")` matches each other.
// `check` takes {"u": [[c, fold], ...]} (the runtime's simple fold, as pairs, for every code point
// whose fold is not itself) and prints the code points where Node disagrees as [[c, bits], ...]:
// bit 1: `^\u{c}$`/iu does not match the character `fold(c)`; bit 2: it matches the fold of c-1 or
// c+1 although that one differs from fold(c). Empty is the answer the test requires.
import fs from "node:fs";

const mode = process.argv[2];
const hex = (c) => c.toString(16).padStart(4, "0");
const surrogate = (c) => c >= 0xd800 && c <= 0xdfff;

function table() {
  const out = [];
  let run = null;
  for (let c = 0; c < 0x10000; c++) {
    const up = String.fromCharCode(c).toUpperCase();
    let canon = c;
    if (up.length === 1) {
      const cu = up.charCodeAt(0);
      canon = c >= 128 && cu < 128 ? c : cu;
    }
    const delta = canon - c;
    if (run !== null && run.delta === delta && run.hi === c - 1) run.hi = c;
    else {
      if (run !== null) out.push(`N ${hex(run.lo)} ${hex(run.hi)} ${run.delta}`);
      run = { lo: c, hi: c, delta };
    }
  }
  out.push(`N ${hex(run.lo)} ${hex(run.hi)} ${run.delta}`);
  // the code points with a case relative, by closure under toLowerCase / toUpperCase
  const near = new Map();
  const single = (s) => (Array.from(s).length === 1 ? s.codePointAt(0) : null);
  const link = (c, d) => {
    if (c === d) return;
    if (!near.has(c)) near.set(c, new Set());
    if (!near.has(d)) near.set(d, new Set());
    near.get(c).add(d);
    near.get(d).add(c);
  };
  const sharing = new Map(); // characters whose full upper or lower case is one and the same longer string
  for (let c = 0; c < 0x20000; c++) {
    if (surrogate(c)) continue;
    const ch = String.fromCodePoint(c);
    for (const text of [ch.toLowerCase(), ch.toUpperCase()]) {
      const d = single(text);
      if (d !== null) link(c, d);
      else if (text !== ch) {
        if (!sharing.has(text)) sharing.set(text, []);
        sharing.get(text).push(c);
      }
    }
  }
  for (const group of sharing.values()) for (const c of group) link(group[0], c);
  const seen = new Set();
  const classes = [];
  for (const start of [...near.keys()].sort((a, b) => a - b)) {
    if (seen.has(start)) continue;
    const part = [];
    const queue = [start];
    seen.add(start);
    while (queue.length) {
      const c = queue.pop();
      part.push(c);
      const re = new RegExp("^\\u{" + c.toString(16) + "}$", "iu");
      for (const d of near.get(c)) {
        if (!seen.has(d) && re.test(String.fromCodePoint(d))) {
          seen.add(d);
          queue.push(d);
        }
      }
    }
    // a member may only be reachable through one the regexp did not confirm: keep the confirmed part
    if (part.length > 1) classes.push(part.sort((a, b) => a - b));
  }
  classes.sort((a, b) => a[0] - b[0]);
  for (const part of classes) out.push("U " + part.map((c) => c.toString(16)).join(" "));
  console.log(out.join("\n"));
}

function check(path) {
  const fold = new Map(JSON.parse(fs.readFileSync(path, "utf8")).u);
  const out = [];
  for (let c = 0; c < 0x110000; c++) {
    if (surrogate(c)) continue;
    const f = fold.get(c) ?? c;
    const re = new RegExp("^\\u{" + c.toString(16) + "}$", "iu");
    let bits = 0;
    if (!re.test(String.fromCodePoint(f))) bits |= 1;
    for (const d of [c - 1, c + 1]) {
      if (d < 0 || d > 0x10ffff || surrogate(d)) continue;
      const g = fold.get(d) ?? d;
      if (g !== f && re.test(String.fromCodePoint(g))) bits |= 2;
    }
    if (bits) out.push([c, bits]);
  }
  console.log(JSON.stringify(out));
}

if (mode === "table") table();
else if (mode === "check" && process.argv[3]) check(process.argv[3]);
else {
  console.error("usage: node pin_fold.mjs table | check <fold.json>");
  process.exit(2);
}

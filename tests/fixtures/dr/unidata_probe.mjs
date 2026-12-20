// J105-PY1: Node's answers to the probes of tests/dr_refusals.rs `unicode_version_guard`, which the
// runtime must give on every Python (its case folds and group-name categories are Unicode 17.0
// tables, not the running Python's). One line per probe: the code points of the match, or `null`;
// the last probe prints the code points of the one group name.
//   node tests/fixtures/dr/unidata_probe.mjs > tests/fixtures/dr/unidata_probe.node.txt
const hex = (s) => Array.from(s, (c) => c.codePointAt(0).toString(16)).join(" ");
const probes = [
  ["\u00df", "iu", "\u1e9e"], // the guard's old probes: ß / ẞ, é / É, a / ſ, [a-z] / k
  ["\u00e9", "i", "\u00c9"],
  ["a", "iu", "\u017f"],
  ["[a-z]", "iu", "k"],
  ["\u019b", "i", "\ua7dc"], // Unicode 16.0 gave U+019B an upper case (U+A7DC)
  ["\ua7dc", "iu", "\u019b"],
  ["\u{10d50}", "iu", "\u{10d70}"], // Garay (Unicode 16.0) folds
  ["\u{10d50}", "i", "\u{10d70}"], // without `u` the two units of each never fold
];
for (const [p, f, s] of probes) {
  const m = new RegExp(p, f).exec(s);
  console.log(m === null ? "null" : hex(m[0]));
}
// U+0C5C (Unicode 17.0) is a letter, so it may name a group
console.log(Object.keys(new RegExp("(?<\u0c5c>x)").exec("x").groups).map(hex).join(","));

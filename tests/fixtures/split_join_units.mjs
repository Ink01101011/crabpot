// J105-PT95: what Node answers for 50,000 seeded split / join pairs, one SHA-256 per 1,000 of them
// (`split_join_units.node.txt`, Node v26.13.0: `node split_join_units.mjs > split_join_units.node.txt`).
// `tests/split_join_units.rs` builds the same pairs in Python: keep the two generators in step.
import { createHash } from "node:crypto";

const PIECES = ["a", "b", " ", ",", "\n", "\r", "\u00e9", "\u00ff", "\u0e01", "\u0e44", "\u{1f600}", "\u{1d54f}",
  "\ud800", "\ud83d", "\ude00", "\udfff"];
const SEPARATORS = [",", "\n", "\r\n", ", ", "a", " ", "", "\u00e9", "\u0e01", "\u{1f600}", "\ud83d", "\ude00"];
let state = 95;
const below = (n) => (state = (state * 48271) % 2147483647) % n;
const word = () => {
  let out = "";
  for (let i = below(4); i > 0; i--) out += PIECES[below(PIECES.length)];
  return out;
};
const units = (s) => Array.from({ length: s.length }, (_, i) => s.charCodeAt(i).toString(16)).join(".");
const list = (items) => items.map(units).join("|") + "#" + items.length;

let hash = createHash("sha256");
for (let i = 0; i < 50000; i++) {
  const separator = SEPARATORS[below(below(3) ? 7 : SEPARATORS.length)];
  const glue = SEPARATORS[below(below(3) ? 7 : SEPARATORS.length)];
  const words = [];
  for (let n = below(5); n > 0; n--) words.push(word());
  const text = words.join(separator);
  const parts = text.split(separator);
  hash.update([list(parts), units(parts.join(glue)), units(words.join(glue))].join(";") + "\n");
  if (i % 1000 === 999) {
    console.log(hash.digest("hex"));
    hash = createHash("sha256");
  }
}

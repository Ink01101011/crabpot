// J105-PYX (PYR M1): every code point (not a surrogate) as a group name's first and as its second character, with `u`.
// Prints the ranges of code points accepted, one "S a-b" or "C a-b" line per range (hex).
// `idname_ranges.node.txt` is this script's output under Node 26.13.0 (node tests/fixtures/dr/idname_ranges.mjs);
// tests/dr_idname.rs requires the runtime's `_js_re_id_start` / `_js_re_id_continue` to give the same ranges.
const out = [];
for (const [tag, pre] of [["S", ""], ["C", "a"]]) {
  let start = -1;
  for (let c = 0x80; c <= 0x110000; c++) {
    let ok = false;
    if (c < 0x110000 && !(c >= 0xd800 && c <= 0xdfff)) {
      try { new RegExp("(?<" + pre + String.fromCodePoint(c) + ">x)", "u"); ok = true; } catch (e) { ok = false; }
    }
    if (ok && start < 0) start = c;
    if (!ok && start >= 0) { out.push(`${tag} ${start.toString(16)}-${(c - 1).toString(16)}`); start = -1; }
  }
}
console.log(out.join("\n"));

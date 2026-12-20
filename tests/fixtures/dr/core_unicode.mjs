// J105-PY2: Node's answers for the core's Unicode-dependent string methods over every code point
// (U+0000..U+10FFFF but the surrogates), as runs of code points with the same answer key. Its output is
// recorded in core_unicode.node.txt (`node core_unicode.mjs > core_unicode.node.txt`; never edit it by hand);
// tests/dr_core_unicode.rs computes the same keys through the runtime on each Python and requires the same lines.
//   L a-b key   toLowerCase(X): `=` unchanged, `+d`/`-d` one code point X+d (hex), else `h` and the code points
//   G a-b key   the U+03A3 after/before X lowered in "A"+X+"Σ", " "+X+"Σ", "AΣ"+X, "AΣ"+X+"A": `f` final ς, `s` σ
//   N a-b key   normalize(X) when that is not X (its code points); else normalize("-"+X+U+0334) and
//               normalize("-"+U+0345+X): `=` unchanged, `r` the two marks swapped, else the code points; when
//               either moves, also `:a.b`, how many of the 55 probe marks (one per combining class) X moves
//               ahead of when it follows them and behind when it precedes them
//   W a-b key   trim(X) is empty (`w`) or not (`=`)
//   S a-b key   /\s/.test(X) (`s`) or not (`=`)
//   D x nfd nfc a code point with a canonical decomposition (Hangul syllables aside): its NFD and Node's NFC of it
//   E in out    named cases (J105-PYR M2): normalize(in)
const PROBES = [0x334,0x16FF0,0x93C,0x3099,0x94D,0x5B0,0x5B1,0x5B2,0x5B3,0x5B4,0x5B5,0x5B6,0x5B7,0x5B8,0x5B9,
  0x5BB,0x5BC,0x5BD,0x5BF,0x5C1,0x5C2,0xFB1E,0x64B,0x64C,0x64D,0x618,0x619,0x61A,0x651,0x652,0x670,0x711,0xC55,
  0xC56,0xE38,0xE48,0xEB8,0xEC8,0xF71,0xF72,0xF74,0x321,0x1DCE,0x31B,0x302A,0x316,0x59A,0x302E,0x1D16D,0x5AE,
  0x300,0x315,0x35C,0x35D,0x345].map((c) => String.fromCodePoint(c));
const hex = (s) => Array.from(s, (ch) => ch.codePointAt(0).toString(16)).join(".");
const nfc = (s) => s.normalize();
function lower(x) {
  const y = x.toLowerCase();
  if (y === x) return "=";
  const a = Array.from(y);
  if (a.length === 1) { const d = a[0].codePointAt(0) - x.codePointAt(0); return (d < 0 ? "-" : "+") + Math.abs(d).toString(16); }
  return "h" + hex(y);
}
function sigma(x) {
  const at = (s, i) => (s === "\u03c2" ? "f" : s === "\u03c3" ? "s" : "?" + hex(s));
  const a = Array.from(("A" + x + "\u03a3").toLowerCase());
  const b = Array.from((" " + x + "\u03a3").toLowerCase());
  const c = Array.from(("A\u03a3" + x).toLowerCase());
  const d = Array.from(("A\u03a3" + x + "A").toLowerCase());
  return at(a[a.length - 1]) + at(b[b.length - 1]) + at(c[1]) + at(d[1]);
}
function moved(input, swapped) {
  const out = nfc(input);
  return out === input ? "=" : out === swapped ? "r" : hex(out);
}
function norm(x) {
  if (nfc(x) !== x) return hex(nfc(x));
  const two = moved("-" + x + "\u0334", "-\u0334" + x);
  const three = moved("-\u0345" + x, "-" + x + "\u0345");
  let key = two + "," + three;
  if (two !== "=" || three !== "=") {
    let ahead = 0, behind = 0, odd = "";
    for (const m of PROBES) {
      const p = moved("-" + m + x, "-" + x + m);
      const q = moved("-" + x + m, "-" + m + x);
      if (p === "r") ahead++; else if (p !== "=") odd += "/" + p;
      if (q === "r") behind++; else if (q !== "=") odd += "/" + q;
    }
    key += ":" + ahead + "." + behind + odd;
  }
  return key;
}
const trim = (x) => (x.trim() === "" ? "w" : "=");
const space = (x) => (/\s/.test(x) ? "s" : "=");
const out = [];
for (const [tag, fn] of [["L", lower], ["G", sigma], ["N", norm], ["W", trim], ["S", space]]) {
  let start = 0, key = null;
  for (let c = 0; c <= 0x110000; c++) {
    if (c >= 0xd800 && c <= 0xdfff) continue;
    const k = c < 0x110000 ? fn(String.fromCodePoint(c)) : null;
    if (k !== key) {
      if (key !== null) out.push(`${tag} ${start.toString(16)}-${(c === 0xe000 ? 0xd7ff : c - 1).toString(16)} ${key}`);
      start = c; key = k;
    }
  }
}
for (let c = 0; c < 0x110000; c++) {
  if ((c >= 0xd800 && c <= 0xdfff) || (c >= 0xac00 && c <= 0xd7a3)) continue;
  const x = String.fromCodePoint(c), d = x.normalize("NFD");
  if (d !== x) out.push(`D ${c.toString(16)} ${hex(d)} ${hex(nfc(d))}`);
}
for (const s of ["a\u1ac1\u0316", "a\u0898\u0316"]) out.push(`E ${hex(s)} ${hex(nfc(s))}`);
console.log(out.join("\n"));

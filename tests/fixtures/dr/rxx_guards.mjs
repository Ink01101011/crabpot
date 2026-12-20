// J105-RXX: the Node 26.13.0 answers of tests/dr_fast_path.rs's guard rows, one line each:
// `node tests/fixtures/dr/rxx_guards.mjs > tests/fixtures/dr/rxx_guards.node.txt`.
const show = (v) => JSON.stringify(v, (_k, x) => (x === undefined ? "<U>" : x));
const arr = (m) => (m === null ? null : [Array.from(m), m.index]);
// 1 (m1): /b/y from lastIndex 1, `test` three times on "abb"
const y = /b/y;
y.lastIndex = 1;
console.log(show([y.test("abb"), y.test("abb"), y.test("abb")]));
// 2 (m2): `match` with g of a pattern without captures
console.log(show("xabab".match(/ab/g)));
// 3 (p2): a capture inside a negative lookahead is undefined after it
console.log(
  show([
    arr(/(?!(a)b)a/.exec("ac")),
    arr(/(?!(a)b)a/.exec("ab")),
    arr(/x(?!(y))/.exec("xz")),
    arr(/(?!(?=(a))ab)a/.exec("ac")),
    arr(/(?!(a)(b)c)ab/.exec("abd")),
    arr(/(a)(?!(b)c)/.exec("abd")),
    "ac ab".match(/(?!(a)b)a/g),
    "ac".replace(/(?!(a)b)a/, "[$1]"),
  ]),
);

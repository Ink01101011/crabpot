// J105-PT92: `u` patterns with a negated class, an astral or surrogate range, a named group or an empty match
// over subjects with and without a surrogate.
//   node tests/fixtures/dr/u_narrow.mjs > tests/fixtures/dr/u_narrow.node.jsonl
// One line per pattern, flags and subject: [pattern, flags, plan, subject, answers]. `plan`: whether `re` answers
// the pattern over a subject without a surrogate (`_js_regexp_re`); the test holds the runtime to it.
// The last ENGINE row starts with a run after which it can still fail: linear on the engine, quadratic on `re`.
const PLAN = [
  "(?<![a-z\\u{10000}-\\u{10010}])ago", "(?<!😀)[^\\d\\n]", "(?<=\\ud83d\\ude00)b", "[^a-c]+", "[^😀]", "[😀]", "[^\\u{10000}-\\u{10FFFF}]+",
  "[😀^a]+", "[\\u{1F600}\\-a]+", "[é-\\u{10010}]{1,2}?", "[\\ud000-\\udbff]", "[^\\ud800-\\udfff]", "(?=[^\\s:])[^:]+", "([^\\s:]+)", ".", "\\W+", "\\D\\S",
  "(?<k>[^:\\n]{1,3}?)\\s*:\\s*(?<v>\\S.*)$", "(?<k>a)|(?<k>[^b])", "x*", "[^x]*", "$", "\\b", "(?=[^a])", "(?![^a])", "😀?b", "\\ud83d\\ude00?a",
  "\\u{61}|\\u{E01}", "(?:([^a])|a)?b", "\\uffff|[\\uffff]", "^[^a]",
];
const ENGINE = ["(?<=[^a]+)b", "(?!([^a])b).", "(?:(a)|[^b])*", "(?<k>[^a])\\k<k>", "[^\\S]", "a(?<!b|cd)", "[^\\s:]+\\s*:"];
const SUBJECTS = [
  "", "ago xago ago", "a:b\nc : dd", "é\xa0x\xffb", "กข๓ ago: ก", "\u2028a\uffff\ue000", "a😀b😀", "\u{10000}ago ก", "\ud800a\udc00", "b\ude00\ud83d", "xaxbx^-",
];
const no = (v) => (v === undefined ? null : v);
const one = (m) => m && [Array.from(m, no), m.index, m.groups ? Object.entries(m.groups).map(([k, v]) => [k, no(v)]) : null];
function answers(p, f, s) {
  const r = new RegExp(p, f);
  const out = [];
  const at = (i, run) => { r.lastIndex = i; out.push(run()); };
  const each = (n, run) => Array.from({ length: n }, () => [run(), r.lastIndex]);
  at(0, () => each(3, () => one(r.exec(s))));
  at(2, () => each(2, () => r.test(s)));
  if (f.includes("g")) at(1, () => Array.from(s.matchAll(r), one));
  at(0, () => { const m = s.match(r); return m && Array.from(m, no); });
  at(0, () => s.replace(r, "<$&>"));
  at(0, () => s.replace(r, "#"));
  at(0, () => s.split(r).map(no));
  at(0, () => s.search(r));
  return out;
}
for (const [patterns, plan] of [[PLAN, true], [ENGINE, false]])
  for (const p of patterns)
    for (const f of ["u", "gu", "uy", "guy"])
      for (const s of SUBJECTS) console.log(JSON.stringify([p, f, plan, s, answers(p, f, s)]));

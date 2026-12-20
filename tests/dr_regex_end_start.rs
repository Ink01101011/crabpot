//! J105-RXX (p1 of J105-RXR): V8's late search start. V8 (Node 26.13) starts the search of a regexp
//! anchored at the end and not at the start, not sticky, no earlier than the subject's length less its
//! count of the longest match, when that count is below 1024 and the source has no code unit above
//! U+00FF. Under `u` the count is short for a bracket class that matches an astral character (it counts
//! one unit), so `/[^x]$/u.test("\u{1F600}")` is false in Node; under `g` a start inside a pair steps
//! back to the pair's start. The runtime copies the rule (`_js_re_v8_from_end`).
//!
//! `rxx_end_start.jsonl`: 298 cases (a hand-written battery of anchors, lookarounds, quantified zero-width
//! terms, modifiers, wide sources and flags; the 1024 threshold; and generated cases, 150 of them where
//! V8's start changes the answer), answered by Node 26.13.0 in `rxx_end_start.node.jsonl`
//! (`rxx_end_start.mjs`). At the start SHA the runtime refused 237 of them and answered 7 wrongly.
mod dr_support;

#[test]
fn late_start_of_an_end_anchored_search_answers_as_node() {
    let code = format!(
        r#"
import json
cases = {cases:?}.splitlines()
node = {node:?}.splitlines()
assert len(cases) == len(node) == 298, (len(cases), len(node))
bad = []
for case, want in zip(cases, node):
    p, f, s, li = json.loads(case)
    try:
        r = rt._js_regexp_new(p, f)
        r.last_index = li
        m = rt._js_m_exec(r, s)
        got = ["null", r.last_index] if m is None else [m.index, m[0], r.last_index]
    except rt._JsSyntaxError:
        got = ["err", "SyntaxError"]
    except TypeError as error:
        got = ["refused", str(error)]
    if got != json.loads(want):
        bad.append((case, want, got))
print(len(bad))
for one in bad[:10]:
    print(one)
"#,
        cases = include_str!("fixtures/dr/rxx_end_start.jsonl"),
        node = include_str!("fixtures/dr/rxx_end_start.node.jsonl"),
    );
    let out = dr_support::rt(&code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out.lines().next(), Some("0"), "cases unlike Node:\n{out}");
}

//! ADLC DR (#48), T3: `_JsRegExp`, its constructor, `lastIndex`, `test` and `exec` (DR1, DR10, DR11).
//! The expected values are Node 26.13.0's output, pinned by `tests/fixtures/dr/pin.mjs` beside the
//! corpus (`object_cases.node.jsonl`).
mod dr_support;

use dr_support::{case_lines, exec_cases, expects_refused, rt};

const CORPUS: &str = include_str!("fixtures/dr/object_cases.json");
const NODE: &str = include_str!("fixtures/dr/object_cases.node.jsonl");
const CORPUS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/object_cases.json"
);

/// How many lines a case prints: one per subject of its `"seq"`, else one. (The subjects hold no
/// quote character, so the quotes of the list pair up.)
fn lines_of(case: &str) -> usize {
    match case.split_once("\"seq\": [") {
        None => 1,
        Some((_, rest)) => rest.split_once(']').unwrap().0.matches('"').count() / 2,
    }
}

#[test]
fn last_index_as_node() {
    let cases = case_lines(CORPUS);
    let node: Vec<&str> = NODE.lines().collect();
    let python = exec_cases(CORPUS_PATH);
    let total: usize = cases.iter().map(|case| lines_of(case)).sum();
    assert_eq!(total, node.len(), "corpus and pinned lines differ in count");
    assert_eq!(
        total,
        python.len(),
        "corpus and runtime lines differ in count"
    );
    let (mut at, mut answered, mut refused) = (0, 0, 0);
    for case in cases {
        for _ in 0..lines_of(case) {
            if expects_refused(case) {
                assert_eq!(python[at], "{\"refused\":true}", "must refuse: {case}");
                refused += 1;
            } else {
                assert_eq!(python[at], node[at], "{case}");
                answered += 1;
            }
            at += 1;
        }
    }
    // T6: the y case (2 lines) and the empty `gu` pattern (1) are answered by the engine now
    assert_eq!(refused, 0, "no case waits for the engine any more");
    assert!(answered >= 48, "{answered} lines compared");
}

#[test]
fn object_and_program() {
    // DR1: the empty pattern, a fresh object per call over one shared program, and a regex
    // literal as the pattern.
    let out = rt(r#"
r = rt._js_regexp_new(rt._JS_UNDEFINED, rt._JS_UNDEFINED)
print(repr(r.program.source), repr(r.program.flags), r.last_index)
a = rt._js_regexp_new("a", "g")
b = rt._js_regexp_new("a", "g")
print(a is not b, a.program is b.program)
c = rt._js_regexp_new(a)
print(c.program.flags, c.program.source, c is not a)
d = rt._js_regexp_new(a, rt._JS_UNDEFINED)
e = rt._js_regexp_new(a, "i")
print(d.program.flags, e.program.flags)
f = rt._js_regexp_fresh(a.program)
print(f is not a, f.program is a.program, f.last_index)
try:
    rt._js_regexp_new(rt._js_re.compile("a"))
except TypeError as error:
    print(str(error).startswith("crabpot:"))
try:
    rt._js_regexp_new(rt._JsGlobalRegExp(rt._js_re.compile("a")))
except TypeError as error:
    print(str(error).startswith("crabpot:"))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "'' '' 0\nTrue True\ng a True\ng i\nTrue True 0\nTrue\nTrue\n"
    );
}

#[test]
fn engine_takes_what_fast_leaves() {
    // T6: a pattern outside the fast path is compiled for the engine at construction (no refusal
    // any more); an invalid one still throws its SyntaxError first; what the engine does not do
    // yet (the flag `d`, until T10) is still a loud refusal.
    let out = rt(r#"
for p, f in [("a", "y"), ("", "gu"), ("a*", "u"), ("(", "y"), ("a", "gg"), ("(?=a)", "s"), ("a", "d")]:
    try:
        r = rt._js_regexp_new(p, f)
        print("ok", r.program.fast is None, r.program.engine is not None)
    except rt._JsRegExpSyntaxError as error:
        print("SyntaxError", error.reason)
    except TypeError as error:
        print(str(error))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let want = "ok True True\nok True True\nok True True\nSyntaxError Unterminated group\n\
                SyntaxError Invalid flags\nok True True\ncrabpot: the RegExp flag d is outside the subset\n";
    assert_eq!(out, want);
}

#[test]
fn program_cache_is_bounded() {
    // DR1: 512 entries; at 512 the oldest insertion goes.
    let out = rt(r#"
first = rt._js_regexp_program("x0", "")
for i in range(1, 512):
    rt._js_regexp_program("x" + str(i), "")
print(len(rt._JS_REGEXP_PROGRAMS), rt._js_regexp_program("x0", "") is first)
rt._js_regexp_program("x512", "")
print(len(rt._JS_REGEXP_PROGRAMS), ("x0", "") in rt._JS_REGEXP_PROGRAMS, ("x1", "") in rt._JS_REGEXP_PROGRAMS)
print(rt._js_regexp_program("x0", "") is first)
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "512 True\n512 False True\nFalse\n");
}

#[test]
fn plan_gets_the_tree_of_one_parse() {
    // Controller addendum (DR-T2R): `_js_regexp_fast_plan` trusts that `ast` was parsed from
    // `source`, so the program makes one parse and hands that very tree (and that source and
    // flags) to the planner.
    let out = rt(r#"
calls = []
parse = rt._js_regexp_parse
plan = rt._js_regexp_fast_plan
def spy_parse(source, flags):
    tree = parse(source, flags)
    calls.append(("parse", source, flags, tree))
    return tree
def spy_plan(source, flags, ast):
    calls.append(("plan", source, flags, ast))
    return plan(source, flags, ast)
rt._js_regexp_parse = spy_parse
rt._js_regexp_fast_plan = spy_plan
program = rt._js_regexp_program("^a+$", "u")
print([c[0] for c in calls])
print(calls[0][1:3] == calls[1][1:3], calls[0][3] is calls[1][3], program.ast is calls[0][3])
print(program.fast is not None, program.engine is None)
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "['parse', 'plan']\nTrue True True\nTrue True\n");
}

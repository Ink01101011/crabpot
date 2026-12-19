//! ADLC DR (#48), T6: the engine's VM core (DR5.1-5.3, DR16). The expected values are Node 26.13.0's
//! output, pinned by `tests/fixtures/dr/pin.mjs` beside the corpus (`engine_core.node.jsonl`). Each
//! case runs twice, as the runtime plans it and forced onto the engine, and both must answer as Node.
mod dr_support;

use dr_support::{case_lines, exec_cases, exec_cases_engine, expects_refused, lines_of, rt};

const CORPUS: &str = include_str!("fixtures/dr/engine_core.json");
const NODE: &str = include_str!("fixtures/dr/engine_core.node.jsonl");
const CORPUS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/engine_core.json"
);
const OBJECT_CORPUS: &str = include_str!("fixtures/dr/object_cases.json");
const OBJECT_NODE: &str = include_str!("fixtures/dr/object_cases.node.jsonl");
const OBJECT_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/object_cases.json"
);

/// Compares the lines of the cases tagged `tag` (`"t": "<tag>"`) with Node's, in both modes, and
/// answers how many lines were compared. A case marked `expect: refused` must refuse on the
/// runtime's own plan and on the forced engine.
fn check(tag: &str) -> usize {
    let cases = case_lines(CORPUS);
    let node: Vec<&str> = NODE.lines().collect();
    let planned = exec_cases(CORPUS_PATH);
    let forced = exec_cases_engine(CORPUS_PATH);
    let total: usize = cases.iter().map(|case| lines_of(case)).sum();
    assert_eq!(total, node.len(), "corpus and pinned lines differ in count");
    assert_eq!(total, planned.len(), "corpus and runtime lines differ");
    assert_eq!(total, forced.len(), "corpus and forced lines differ");
    let marker = format!("\"t\": \"{tag}\"");
    let (mut at, mut compared) = (0, 0);
    for case in cases {
        for _ in 0..lines_of(case) {
            if case.contains(&marker) {
                for (mode, got) in [("planned", &planned), ("forced", &forced)] {
                    if expects_refused(case) {
                        assert_eq!(got[at], "{\"refused\":true}", "{mode}: must refuse: {case}");
                    } else {
                        assert_eq!(got[at], node[at], "{mode}: {case}");
                    }
                }
                compared += 1;
            }
            at += 1;
        }
    }
    compared
}

#[test]
fn repeat_matcher() {
    // DR5.3: captures cleared per iteration, an empty iteration after `min` fails, greedy and lazy
    // counted repeats, alternation order. `(a*)b\1+` waits for backreferences (T7).
    assert!(check("repeat_matcher") >= 25);
}

#[test]
fn classes_and_anchors() {
    // DR5.2: `.`, `^`/`$` with `m`, the four line terminators, `\b`/`\B`, `[]`, `[^]`, `\s`, `\d`, `\w`.
    assert!(check("classes_and_anchors") >= 17);
}

#[test]
fn code_units() {
    // DR5.1: units without `u`, code points with it; a lone surrogate is a character; the search
    // and `lastIndex` step back over a pair; T3's two cases (`y`, the empty `gu` pattern) answer.
    assert!(check("code_units") >= 19);
}

#[test]
fn forced_engine_on_object_corpus() {
    // X1-X4 and the rest of T3's subjects, forced onto the engine, answer as Node and as the fast path.
    let cases = case_lines(OBJECT_CORPUS);
    let node: Vec<&str> = OBJECT_NODE.lines().collect();
    let forced = exec_cases_engine(OBJECT_PATH);
    assert_eq!(forced.len(), node.len());
    let total: usize = cases.iter().map(|case| lines_of(case)).sum();
    assert_eq!(total, node.len());
    for (i, (got, want)) in forced.iter().zip(&node).enumerate() {
        assert_eq!(got, want, "line {i}");
    }
}

#[test]
fn deep_input() {
    // DR16: `^a*$` with `s` over a million `a` answers under a recursion limit of 200 (a single
    // backtrack entry, no Python frame per character).
    let out = rt(r#"
import sys
sys.setrecursionlimit(200)
r = rt._js_regexp_new("^a*$", "s")
m = rt._js_regexp_exec(r, "a" * 1_000_000)
print(m is not None, len(m[0]), m.index, r.last_index)
sys.setrecursionlimit(1000)
r = rt._js_regexp_new("(?:a|b)*c", "s")
m = rt._js_regexp_exec(r, "ab" * 100_000 + "c")
print(len(m[0]))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "True 1000000 0 0\n200001\n");
}

#[test]
fn stack_is_capped_and_loud() {
    // DR4: past the cap the run refuses (uncatchable `crabpot:` TypeError), it never answers wrongly.
    let out = rt(r#"
rt._JS_RE_STACK_CAP = 100
r = rt._js_regexp_new("(?:a|b)*c", "s")
try:
    rt._js_regexp_exec(r, "ab" * 200 + "c")
    print("answered")
except TypeError as error:
    print(str(error).startswith("crabpot:"), "backtracks" in str(error))
rt._js_regexp_exec(r, "ab" * 20 + "c")
print("small ok")
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "True True\nsmall ok\n");
}

#[test]
fn not_yet_refuses() {
    // Until T7 (lookaround, backreferences, modifiers), T8 (`i`) and T10 (`d`) these refuse loudly at
    // construction; `\B` that matches nothing consumed under `u` on a surrogate refuses at run time (V8
    // tries a position inside a pair there, the spec does not).
    let out = rt(r#"
cases = [("(?=a)", "s"), ("(?<!a)b", "s"), ("(a)\\1", ""), ("(?<n>a)\\k<n>", ""), ("(?i:a)", ""),
         ("\u00e9", "i"), ("a", "d"), ("a", "di"), ("[a-z]*\\B", "u")]
for p, f in cases:
    try:
        r = rt._js_regexp_new(p, f)
        try:
            rt._js_regexp_exec(r, "abc")
            print("answers", p, f)
        except TypeError as error:
            print("run", str(error).startswith("crabpot:"))
    except TypeError as error:
        print("new", str(error))
r = rt._js_regexp_new("[a-z]*\\B", "u")
rt._js_regexp_exec(r, "ab")
try:
    rt._js_regexp_exec(r, "a\U0001F600")
    print("answers")
except TypeError as error:
    print("run", str(error).startswith("crabpot:"))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let want = "\
new crabpot: a RegExp lookaround is outside the subset
new crabpot: a RegExp lookaround is outside the subset
new crabpot: a RegExp backreference is outside the subset
new crabpot: a RegExp backreference is outside the subset
new crabpot: a RegExp modifier group is outside the subset
new crabpot: the RegExp flag i on this pattern is outside the subset
new crabpot: the RegExp flag d is outside the subset
new crabpot: the RegExp flag d is outside the subset
answers [a-z]*\\B u
run True
";
    assert_eq!(out, want);
}

#[test]
fn undo_log_and_stack_entries() {
    // The program is a flat list of tuples with a header, a greedy repeat of one character pushes one
    // stack entry, and a failed branch restores the captures it wrote.
    let out = rt(r#"
ast = rt._js_regexp_parse("(a)*b", rt._js_regexp_flags("s"))
prog = rt._js_re_compile(ast, "s")
print(prog[0], prog[-1], all(isinstance(i, tuple) for i in prog))
ast = rt._js_regexp_parse("^a*$", rt._js_regexp_flags("s"))
prog = rt._js_re_compile(ast, "s")
print([i[0] for i in prog[1:]])
print(rt._js_re_run(prog, "aaaa", 0, False, False), rt._js_re_run(prog, "aaab", 0, False, False))
ast = rt._js_regexp_parse("(?:(a)|b)*", rt._js_regexp_flags("s"))
prog = rt._js_re_compile(ast, "s")
print(rt._js_re_run(prog, "ab", 0, False, False))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "(1, 7, False) (0,) True\n[7, 8, 7, 0]\n[0, 4] None\n[0, 2, -1, -1]\n"
    );
}

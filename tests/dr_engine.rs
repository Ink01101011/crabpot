//! ADLC DR (#48), T6: the engine's VM core (DR5.1-5.3, DR16). The expected values are Node 26.13.0's
//! output, pinned by `tests/fixtures/dr/pin.mjs` beside the corpus (`engine_core.node.jsonl`). Each
//! case runs twice, as the runtime plans it and forced onto the engine, and both must answer as Node.
mod dr_support;

use dr_support::{
    case_lines, exec_cases, exec_cases_engine, expects_refused, lines_of, rt, rt_single,
};

const CORPUS: &str = include_str!("fixtures/dr/engine_core.json");
const NODE: &str = include_str!("fixtures/dr/engine_core.node.jsonl");
const CORPUS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/engine_core.json"
);
const GROUPS: &str = include_str!("fixtures/dr/engine_groups.json");
const GROUPS_NODE: &str = include_str!("fixtures/dr/engine_groups.node.jsonl");
const GROUPS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/engine_groups.json"
);
const FOLD: &str = include_str!("fixtures/dr/engine_fold.json");
const FOLD_NODE: &str = include_str!("fixtures/dr/engine_fold.node.jsonl");
const FOLD_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/engine_fold.json"
);
const ANNEXB: &str = include_str!("fixtures/dr/engine_annexb.json");
const ANNEXB_NODE: &str = include_str!("fixtures/dr/engine_annexb.node.jsonl");
const ANNEXB_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/engine_annexb.json"
);
const INDICES: &str = include_str!("fixtures/dr/engine_indices.json");
const INDICES_NODE: &str = include_str!("fixtures/dr/engine_indices.node.jsonl");
const INDICES_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/engine_indices.json"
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
    check_in(CORPUS, NODE, CORPUS_PATH, tag)
}

fn check_in(corpus: &str, pinned: &str, path: &str, tag: &str) -> usize {
    let cases = case_lines(corpus);
    let node: Vec<&str> = pinned.lines().collect();
    let planned = exec_cases(path);
    let forced = exec_cases_engine(path);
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
    // J105-RTS: it sets `rt._JS_RE_STACK_CAP`, which only the inlined layout's engine reads.
    let out = rt_single(
        r#"
rt._JS_RE_STACK_CAP = 600
r = rt._js_regexp_new("(?:a|b)*c", "s")
try:
    rt._js_regexp_exec(r, "ab" * 200 + "c")
    print("answered")
except TypeError as error:
    print(str(error).startswith("crabpot:"), "backtracks" in str(error))
rt._js_regexp_exec(r, "ab" * 20 + "c")
print("small ok")
"#,
    )
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "True True\nsmall ok\n");
}

#[test]
fn not_yet_refuses() {
    // The flag `d` answers (T10), but a `u` class (or `\\W`) written
    // after a `(?-i:` group refuses, which V8 parses with the old flag. A `u` pattern with a bracket
    // class that can match an astral character and a `$` answers on a subject that holds a surrogate:
    // J105-RXX copies V8's late search start (`_js_re_v8_from_end`; the answers are Node's in
    // engine_groups.json and tests/dr_regex_end_start.rs).
    let out = rt(r#"
cases = [("(?i:a)", ""), ("(?i:a)b", "s"), ("(?-i:a)", "i"), ("(a)\\1", "i"), ("\u00e9", "i"), ("a", "d"), ("a", "di"), ("(?-i:a)[b]", "iu"), ("(?-i:a)\\W", "iu"), ("(?-i:a)[b]", "i"), ("(?-i:a)(?:)[b]", "iu")]
for p, f in cases:
    try:
        r = rt._js_regexp_new(p, f)
        print("answers", p, f)
    except TypeError as error:
        print("new", str(error))
for p, f in [("[^a]$", "u"), ("[^a]$", "gu"), ("[^a]$", "uy"), ("[^a]$", "mu"), ("(?:[^a]|b)$", "u"), ("\\S$", "u"), ("[^a]+$", "u"), ("x*[^a]$", "u")]:
    r = rt._js_regexp_new(p, f)
    rt._js_regexp_exec(r, "ab")
    try:
        rt._js_regexp_exec(r, "a\U0001F600")
        print("answers", p, f)
    except TypeError as error:
        print("run", p, f, str(error).startswith("crabpot:"))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let want = "\
answers (?i:a) 
answers (?i:a)b s
answers (?-i:a) i
answers (a)\\1 i
answers é i
answers a d
answers a di
new crabpot: a u RegExp class or word escape after a modifier group that changes the flag i is outside the subset
new crabpot: a u RegExp class or word escape after a modifier group that changes the flag i is outside the subset
answers (?-i:a)[b] i
answers (?-i:a)(?:)[b] iu
answers [^a]$ u
answers [^a]$ gu
answers [^a]$ uy
answers [^a]$ mu
answers (?:[^a]|b)$ u
answers \\S$ u
answers [^a]+$ u
answers x*[^a]$ u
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
        "(1, 6, False, 98, 0, False, ((1,), ())) (0,) True\n[7, 8, 20, 7, 0]\n[0, 4] None\n[0, 2, -1, -1]\n"
    );
}

#[test]
fn backreferences() {
    // DR5.4: by number and by name; a forward, non-participating or enclosing reference matches
    // empty; a lookbehind compares leftwards; `i` compares canonicalised (T8).
    assert!(check_in(GROUPS, GROUPS_NODE, GROUPS_PATH, "backreferences") >= 20);
}

#[test]
fn lookaround() {
    // DR5.5: atomic lookahead and lookbehind, captures kept by a positive one, dropped by a negative
    // one, a lookbehind that matches leftwards (rightmost-first captures).
    assert!(check_in(GROUPS, GROUPS_NODE, GROUPS_PATH, "lookaround") >= 38);
}

#[test]
fn modifiers() {
    // DR5.6: `(?ims-ims:...)` switches `m`, `s` and (T8) `i` for its body.
    assert!(check_in(GROUPS, GROUPS_NODE, GROUPS_PATH, "modifiers") >= 18);
}

#[test]
fn named_groups() {
    // DR5.8: `\k<name>`, a duplicate name takes the group that took part.
    assert!(check_in(GROUPS, GROUPS_NODE, GROUPS_PATH, "named_groups") >= 13);
}

#[test]
fn surrogate_positions() {
    // The controller's V8 item: under `u` V8 tries every code unit, a position inside a pair
    // included, and a lastIndex inside a pair is tried at the pair's start first; there no character
    // starts or ends and a backreference fails, but a zero-width construct can match. The `[^a]$`
    // cases are V8's late search start (J105-RXX: copied, no longer refused).
    assert!(check_in(GROUPS, GROUPS_NODE, GROUPS_PATH, "surrogates") >= 24);
}

#[test]
fn groups_object() {
    // `groups` is the subset's plain object: its keys in source order (first appearance of a
    // duplicate name), each value a string or `undefined`, a missing name reads `undefined`.
    let out = rt(r#"
r = rt._js_regexp_new("(?<b>x)|(?<a>y)|(?<b>z)", "")
m = rt._js_regexp_exec(r, "y")
g = m.groups
print(isinstance(g, dict), rt._js_object_keys(g), rt._js_get(g, "a"), rt._js_get(g, "b") is rt._JS_UNDEFINED)
print(rt._js_get(g, "nope") is rt._JS_UNDEFINED, rt._js_get(m, "groups") is g, rt._js_in("a", g), rt._js_in("nope", g))
print(rt._js_json_stringify(g), rt._js_object_entries(g))
m = rt._js_regexp_exec(rt._js_regexp_new("a", ""), "a")
print(rt._js_get(m, "groups") is rt._JS_UNDEFINED)
print(rt._js_object_keys(rt._js_regexp_exec(rt._js_regexp_new("(?<z>.)(?<y>.)(?<x>.)", ""), "abc").groups))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "True ['b', 'a'] y True\nTrue True True False\n{\"a\":\"y\"} [['b', undefined], ['a', 'y']]\nTrue\n['z', 'y', 'x']\n"
    );
}

#[test]
fn lookaround_nests_not_subject() {
    // DR16: a lookaround is one nested run of the VM per nesting of the pattern, never per subject
    // character: a million characters under a recursion limit of 200.
    let out = rt(r#"
import sys
sys.setrecursionlimit(200)
r = rt._js_regexp_new("b(?<=^a*b)(?=a*$)", "s")
m = rt._js_regexp_exec(r, "a" * 300_000 + "b" + "a" * 300_000)
print(m.index, len(m[0]))
r = rt._js_regexp_new("^(?=(a+))\\1$", "s")
m = rt._js_regexp_exec(r, "a" * 200_000)
print(m.index, len(m[0]))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "300000 1\n0 200000\n");
}

#[test]
fn fold_nonu() {
    // DR5.7: without `u` Canonicalize is `toUpperCase` of one unit, kept when it is not one unit or
    // would turn a non-ASCII unit into an ASCII one: `k` is not U+212A, `s` is not U+017F, `ß` is not
    // `ẞ`, `i` is not U+0130, `σ` is `ς`, a surrogate does not fold. Classes and backreferences compare
    // canonicalised.
    assert!(check_in(FOLD, FOLD_NODE, FOLD_PATH, "fold_nonu") >= 87);
}

#[test]
fn fold_u() {
    // DR5.7: with `u` Canonicalize is simple case folding: U+212A is `k`, U+017F is `s`, `ß` is `ẞ`, `\w`
    // and `\b` hold U+017F and U+212A, `ǅ` `ǆ` `Ǆ` are one, Deseret and Cherokee fold, a range matches
    // the folds of its members, `[^\W]` holds U+212A, a backreference compares astral characters whole.
    assert!(check_in(FOLD, FOLD_NODE, FOLD_PATH, "fold_u") >= 132);
}

#[test]
fn fold_modifiers() {
    // `(?i:` and `(?-i:` switch the fold for their body, `\b` and `\w` follow it. V8 reads a `u`
    // class (or `\W`) written after a flag-changing `(?i:` or `(?-i:` group with the other flag, until the next
    // group opens: those refuse (`expect: refused`), also when a lookbehind would compile them first.
    assert!(check_in(FOLD, FOLD_NODE, FOLD_PATH, "fold_mod") >= 78);
}

#[test]
fn annexb_matching() {
    // DR3 and DR9 (the Annex B share): what a non-`u` pattern means once it parses (legacy octal and
    // `\8`, `\c` as a backslash, a lone `]` `{` `}`, `{,2}` as text, a quantified lookahead, a
    // backreference above the group count, `\k` without names, `[\d-a]` as three members), planned
    // and forced onto the engine, under several flag sets, answers as Node does.
    assert!(check_in(ANNEXB, ANNEXB_NODE, ANNEXB_PATH, "annexb_matching") >= 130);
}

#[test]
fn indices_of_the_d_flag() {
    // DR10 (T10): `d` adds `indices` (`[start, end]` or `undefined` per capture) and `indices.groups`
    // to `exec`, planned and forced, with and without `g`, `y`, `i`, `m`, `s` and `u`, over astral
    // subjects, lone surrogates and empty matches, as Node does.
    assert!(check_in(INDICES, INDICES_NODE, INDICES_PATH, "indices") >= 100);
}

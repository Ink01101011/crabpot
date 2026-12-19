//! ADLC DR (#48), DR19 / T18: memoization of failed engine states, modes 0 (off) and 2 (always).
//! It is a speed change only: `memo_never_changes_answers` runs every engine corpus, the research
//! rows and four seeded fuzz families with the switch at 0 and at 2 and requires the same bytes;
//! `scope_and_points` pins which patterns are in scope (no backreference, no lookaround);
//! `ceiling_unchanged` holds the DR4 ceiling verdicts equal; `memo_mode_is_off_by_default`
//! holds the default at 0 until T19.
mod b3_support;
mod dr_support;

use dr_support::{case_lines, exec_cases_memo, expects_refused, json_field, lines_of, rt};
use std::process::Command;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/dr");
const ROWS: &str = include_str!("fixtures/dr/rows.json");
const BUDGET: &str = include_str!("fixtures/dr/budget_cases.json");
const BUDGET_NODE: &str = include_str!("fixtures/dr/budget_cases.node.jsonl");

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// A fuzz corpus of `gen_fuzz.py`, written to `out`.
fn generate(kind: &str, seed: u32, count: u32, out: &std::path::Path) {
    let status = Command::new(python())
        .args(["-I", &format!("{DIR}/gen_fuzz.py"), kind])
        .args([&seed.to_string(), &count.to_string(), out.to_str().unwrap()])
        .status()
        .expect("CRABPOT_PYTHON runs");
    assert!(status.success(), "gen_fuzz.py {kind} failed");
}

/// One probe body of `rows.json`, run as compiled code with `_JS_RE_MEMO_MODE` set first.
fn run_row(name: &str, body: &str, mode: u8) -> String {
    let src = format!("export function probe(): string {{\n  {body}\n}}\n");
    let sources = [("src/row.ts", src.as_str())];
    let modules = crabpot::compile_modules(&sources, &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir =
        std::env::temp_dir().join(format!("crabpot-memo-{name}-{mode}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(package.join("_crabpot_runtime.py"), crabpot::RUNTIME).unwrap();
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let out = Command::new(python())
        .current_dir(&dir)
        .args([
            "-c",
            &format!(
                "import pkg._crabpot_runtime as r; r._JS_RE_MEMO_MODE[0] = {mode}\n\
                 from pkg.row import probe; print(probe())"
            ),
        ])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{name} mode {mode}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// The lines of the corpus at `path` under modes 0 and 2, forced onto the engine, required equal;
/// answers `(lines, cases in scope, cases that compile)`. A case that does not compile (a SyntaxError
/// or a refusal at construction) has no program, so it is in no scope and is not counted.
fn differential(label: &str, path: &str) -> (usize, usize, usize) {
    let off = exec_cases_memo(path, 0, false);
    let always = exec_cases_memo(path, 2, false);
    assert_eq!(off.len(), always.len(), "{label}: line counts differ");
    if let Some(at) = (0..off.len()).find(|&at| off[at] != always[at]) {
        panic!(
            "{label}: line {at} differs\nmode 0: {}\nmode 2: {}",
            off[at], always[at]
        );
    }
    let scope = exec_cases_memo(path, 0, true);
    let in_scope = scope.iter().filter(|line| *line == "1").count();
    let compiled = scope.iter().filter(|line| *line != "-").count();
    println!(
        "{label}: {} lines, {in_scope}/{compiled} compiled cases in scope",
        off.len()
    );
    (off.len(), in_scope, compiled)
}

#[test]
fn memo_never_changes_answers() {
    // E19.1: the engine corpora, the object and budget corpora, and four seeded fuzz families, forced onto
    // the engine (the fast path never memoizes), byte-identical under modes 0 and 2.
    let mut paths: Vec<(String, String)> = [
        "engine_core",
        "engine_groups",
        "engine_fold",
        "engine_annexb",
        "engine_indices",
        "object_cases",
        "budget_cases",
    ]
    .iter()
    .map(|name| (name.to_string(), format!("{DIR}/{name}.json")))
    .collect();
    let dir = std::env::temp_dir().join(format!("crabpot-memo-fuzz-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for kind in ["tame", "utame", "quant", "annexb"] {
        let out = dir.join(format!("{kind}.json"));
        generate(kind, 1919, 500, &out);
        paths.push((format!("fuzz {kind}"), out.to_str().unwrap().to_string()));
    }
    let (mut lines, mut in_scope, mut cases) = (0, 0, 0);
    for (label, path) in &paths {
        let (l, s, c) = differential(label, path);
        lines += l;
        in_scope += s;
        cases += c;
    }
    // the research rows: compiled code, the answer rows only
    let mut rows = 0;
    for row in case_lines(ROWS) {
        if json_field(row, "verdict").unwrap() != "answer" {
            continue;
        }
        let id = json_field(row, "id").unwrap();
        for form in ["literal", "dynamic"] {
            let Some(body) = json_field(row, form) else {
                continue;
            };
            let name = format!("{}-{form}", id.to_lowercase());
            assert_eq!(
                run_row(&name, &body, 0),
                run_row(&name, &body, 2),
                "{id} {form}"
            );
            rows += 1;
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("{lines} lines, {in_scope}/{cases} compiled cases in scope, {rows} row probes");
    assert!(rows >= 40, "rows: {rows}");
    assert!(
        in_scope * 100 >= cases * 60,
        "only {in_scope} of {cases} compiled cases are in scope: the differential would pass vacuously"
    );
}

#[test]
fn memo_key_is_complete() {
    // DR19.3: the state key holds every counter. `^(?:aa|a){3}b` on `aaab` reaches the loop head at
    // position 3 with two iterations done (and fails there) and then with three (and matches): a key
    // without the counters would call the second state failed. Each pattern is compiled and run
    // under both modes; mode 2 answers what mode 0 answers, and the match is there.
    let out = rt(r#"
def run(mode, pattern, subject):
    rt._JS_RE_MEMO_MODE[0] = mode
    flags = rt._js_regexp_flags("s")
    prog = rt._js_re_compile(rt._js_regexp_parse(pattern, flags), flags)
    return rt._js_re_run(prog, subject, 0, False, False)
cases = [
    (r"^(?:aa|a){3}b", "aaab"),
    (r"^(?:aa|a){2,3}b", "aaab"),
    (r"^(?:a|aa){3,}b", "aaaab"),
    (r"^(?:a|aa){3,}?b", "aaaab"),
    (r"^(?:aa|a){0,3}b", "aaab"),
    (r"^(?:(aa|a)b?){2,3}c", "aabac"),
    (r"^(?:aa?|a){4}$", "aaaaa"),
]
for pattern, subject in cases:
    off, always = run(0, pattern, subject), run(2, pattern, subject)
    print(off == always, off)
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    for line in out.lines() {
        assert!(line.starts_with("True"), "{out}");
    }
    assert!(out.lines().next().unwrap().ends_with("[0, 4]"), "{out}");
    assert!(!out.contains("None"), "every case matches: {out}");
}

#[test]
fn scope_and_points() {
    // E19.3 / DR19.1-2: out of scope (a backreference, a lookahead, a lookbehind) and in scope
    // patterns, and the memo points of the compiled program: none while the mode is 0, as many as
    // the quantified groups and variable single-character repeats in mode 2.
    let out = rt(r#"
off = [r"(a)\1", r"(?<n>a)\k<n>", "a(?=b)", "a(?!b)", "(?<=a)b", "(?<!a)b"]
on = ["(a*)*b", "(a+)+b", "(a|aa)+$", "(a|a)*b", r"^(\w+\s?)*$", "a*a*a*[bc]", "(?:a{2,5}b)*c"]
def points(pattern, mode):
    rt._JS_RE_MEMO_MODE[0] = mode
    flags = rt._js_regexp_flags("s")
    prog = rt._js_re_compile(rt._js_regexp_parse(pattern, flags), flags)
    memo = prog[0][6]
    ops = [ins[0] for ins in prog[1:]].count(20)
    return None if memo is None else (len(memo[0]), ops)
for pattern in off + on:
    r = rt._js_regexp_new(pattern, "s")
    print(rt._js_regexp_memo(r), pattern, points(pattern, 0), points(pattern, 2))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let want = r#"off (a)\1 None None
off (?<n>a)\k<n> None None
off a(?=b) None None
off a(?!b) None None
off (?<=a)b None None
off (?<!a)b None None
on (a*)*b (0, 0) (2, 2)
on (a+)+b (0, 0) (2, 2)
on (a|aa)+$ (0, 0) (1, 1)
on (a|a)*b (0, 0) (1, 1)
on ^(\w+\s?)*$ (0, 0) (3, 3)
on a*a*a*[bc] (0, 0) (3, 3)
on (?:a{2,5}b)*c (0, 0) (2, 2)
"#;
    assert_eq!(out, want);
}

#[test]
fn ceiling_unchanged() {
    // E19.4 / DR19.7: `dr_budget`'s ceiling cases give the same verdict under modes 0 and 2: the three
    // inputs of `backtrack_cap` (the third refuses at the ceiling), the three refused counts of
    // `counts_node_cannot_run_are_refused` and the cases of `huge_counts_cost_nothing`, and a run just
    // under the ceiling (a million `ab`, anchored, as `backtrack_cap` anchors it) that answers.
    let run = |mode: u8| {
        rt(&format!(
            r#"
import sys
sys.setrecursionlimit(200)
rt._JS_RE_MEMO_MODE[0] = {mode}
def verdict(pattern, subject):
    r = rt._js_regexp_new(pattern, "s")
    try:
        m = rt._js_regexp_exec(r, subject)
        return "None" if m is None else "answer %d %d" % (m.index, len(m[0]))
    except TypeError as error:
        return str(error)
print(verdict("(?:a|b)*c", "ab" * 600_000))
print(verdict("^(?:a|b)*c", "ab" * 600_000 + "dc"))
print(verdict("(?:a|b)*c", "ab" * 2_000_000 + "dc"))
print(verdict("^(?:a|b)*c", "ab" * 1_000_000 + "c"))
"#
        ))
        .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"))
    };
    let (off, always) = (run(0), run(2));
    assert_eq!(off, always, "the ceiling verdicts differ between modes");
    assert_eq!(
        off,
        "None\nNone\ncrabpot: a RegExp that backtracks this deep is outside the subset\nanswer 0 2000001\n"
    );
    let cases = case_lines(BUDGET);
    let node: Vec<&str> = BUDGET_NODE.lines().collect();
    let path = format!("{DIR}/budget_cases.json");
    let (planned, forced) = (
        exec_cases_memo(&path, 0, false),
        exec_cases_memo(&path, 2, false),
    );
    let total: usize = cases.iter().map(|case| lines_of(case)).sum();
    assert_eq!((total, total), (planned.len(), forced.len()));
    let mut compared = [0; 3];
    for (at, case) in cases.iter().enumerate() {
        for (slot, tag) in ["range", "zero", "long"].iter().enumerate() {
            if !case.contains(&format!("\"t\": \"{tag}\"")) {
                continue;
            }
            assert_eq!(planned[at], forced[at], "{case}");
            if expects_refused(case) {
                assert_eq!(forced[at], "{\"refused\":true}", "must refuse: {case}");
            } else {
                assert_eq!(forced[at], node[at], "{case}");
            }
            compared[slot] += 1;
        }
    }
    assert_eq!(compared[0], 3);
    assert!(compared[1] >= 90 && compared[2] >= 60, "{compared:?}");
}

#[test]
fn memo_mode_is_off_by_default() {
    // T18: production behaviour does not change yet. DR-T19 makes the default 1.
    let out = rt("print(rt._JS_RE_MEMO_MODE[0])")
        .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "0\n");
}

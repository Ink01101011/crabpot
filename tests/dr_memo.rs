//! ADLC DR (#48), DR19 / T18-T19: memoization of failed engine states (0 off, 1 auto, 2 always).
//! It is a speed change only: `memo_never_changes_answers` runs every engine corpus, the research
//! rows and four seeded fuzz families with the switch at 0, 1 and 2 and requires the same bytes;
//! `scope_and_points` pins which patterns are in scope (no backreference, no lookaround);
//! `ceiling_unchanged` holds the DR4 ceiling verdicts equal; `memo_mode_default_is_auto` holds the
//! default at 1; `catastrophic_as_node`, `g_loop_linear`, `memo_starts_late`, `giveback_floor_is_linear`
//! and `start_bit_is_redundant` pin the activation, the bounds and the state parts of DR19.
mod b3_support;
mod dr_support;

use dr_support::{case_lines, exec_cases_memo, expects_refused, json_field, lines_of, rt};
use std::process::Command;
use std::time::{Duration, Instant};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/dr");
const ROWS: &str = include_str!("fixtures/dr/rows.json");
const BUDGET: &str = include_str!("fixtures/dr/budget_cases.json");
const BUDGET_NODE: &str = include_str!("fixtures/dr/budget_cases.node.jsonl");
const MEMO: &str = include_str!("fixtures/dr/memo_cases.json");
const MEMO_NODE: &str = include_str!("fixtures/dr/memo_cases.node.jsonl");
const EQUIV: &str = include_str!("fixtures/dr/memo_equiv.json");
const EQUIV_NODE: &str = include_str!("fixtures/dr/memo_equiv.node.jsonl");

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
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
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

/// The lines of the corpus at `path` under modes 0, 1 and 2, forced onto the engine, required equal;
/// answers `(lines, cases in scope, cases that compile)`. A case that does not compile (a SyntaxError
/// or a refusal at construction) has no program, so it is in no scope and is not counted.
fn differential(label: &str, path: &str) -> (usize, usize, usize) {
    let off = exec_cases_memo(path, 0, false);
    for mode in [1, 2] {
        let other = exec_cases_memo(path, mode, false);
        assert_eq!(off.len(), other.len(), "{label}: line counts differ");
        if let Some(at) = (0..off.len()).find(|&at| off[at] != other[at]) {
            panic!(
                "{label}: line {at} differs\nmode 0: {}\nmode {mode}: {}",
                off[at], other[at]
            );
        }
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
            let off = run_row(&name, &body, 0);
            assert_eq!(off, run_row(&name, &body, 1), "{id} {form} mode 1");
            assert_eq!(off, run_row(&name, &body, 2), "{id} {form} mode 2");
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
fn memo_mode_default_is_auto() {
    // DR19.5: the default is 1 (memoize once the run has popped more than 4 * (n + 1) + 64 entries).
    let out = rt("print(rt._JS_RE_MEMO_MODE[0])")
        .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "1\n");
}

/// A pattern as the text of a JSON string (the corpora hold nothing but backslashes to escape).
fn quote(pattern: &str) -> String {
    format!("\"{}\"", pattern.replace('\\', "\\\\"))
}

#[test]
fn catastrophic_as_node() {
    // E19.2: mode 1 (the default) answers every line of `memo_cases.json` (the DR-T15 set and the B19.2
    // patterns at n of 8, 16 and 24, failing and matching) as Node does, in 1 s for the whole file, and
    // each B19.2 pattern at n = 100,000 answers what Node gives for its linear equivalent.
    let cases = case_lines(MEMO);
    let node: Vec<&str> = MEMO_NODE.lines().collect();
    let started = Instant::now();
    let got = exec_cases_memo(&format!("{DIR}/memo_cases.json"), 1, false);
    let took = started.elapsed();
    assert_eq!((got.len(), cases.len()), (node.len(), node.len()));
    for at in 0..got.len() {
        assert_eq!(got[at], node[at], "{}", cases[at]);
    }
    assert!(
        took < Duration::from_secs(1),
        "{} cases took {took:?}",
        cases.len()
    );
    println!("{} cases, {took:?}", cases.len());
    let equiv = case_lines(EQUIV);
    let node: Vec<&str> = EQUIV_NODE.lines().collect();
    assert_eq!(equiv.len(), node.len());
    let swapped: Vec<String> = equiv
        .iter()
        .map(|case| {
            let (linear, subject) = (
                json_field(case, "p").unwrap(),
                json_field(case, "for").unwrap(),
            );
            let swapped = case.replacen(&quote(&linear), &quote(&subject), 1);
            assert_ne!(&swapped, case, "{case}");
            swapped.replacen(&format!(", \"for\": {}", quote(&subject)), "", 1)
        })
        .collect();
    let dir = std::env::temp_dir().join(format!("crabpot-memo-equiv-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("equiv.json");
    std::fs::write(&path, format!("[\n{}\n]\n", swapped.join(",\n"))).unwrap();
    let started = Instant::now();
    let got = exec_cases_memo(path.to_str().unwrap(), 1, false);
    println!(
        "{} cases at n = 100,000, {:?}",
        got.len(),
        started.elapsed()
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(got.len(), node.len());
    for at in 0..got.len() {
        assert_eq!(got[at], node[at], "{}", swapped[at]);
    }
}

#[test]
fn g_loop_linear() {
    // E19.5 / DR19.6: `(a|b)+?c` with `g` over 200,000 units holding 50,000 matches, on the engine: the
    // same JSON in modes 0 and 1, and mode 1 takes at most 1.5x mode 0's time (median of 3).
    let out = rt(r#"
import time
def run(mode):
    rt._JS_RE_MEMO_MODE[0] = mode
    r = rt._JsRegExp(rt._js_regexp_program("(a|b)+?c", rt._js_regexp_flags("g"), True))
    subject = "abac" * 50000
    times = []
    for _ in range(3):
        started = time.process_time()
        answer = rt._js_json_stringify(rt._js_array_from(rt._js_m_matchAll(subject, r)))
        times.append(time.process_time() - started)
    return len(subject), answer, sorted(times)[1]
off = run(0)
auto = run(1)
print(off[0], off[1].count("],["), off[1] == auto[1], auto[2] / off[2])
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let fields: Vec<&str> = out.split_whitespace().collect();
    assert_eq!(&fields[..3], ["200000", "49999", "True"], "{out}");
    let ratio: f64 = fields[3].parse().unwrap();
    println!("mode 1 / mode 0: {ratio:.2}");
    assert!(ratio <= 1.5, "mode 1 takes {ratio:.2}x of mode 0");
}

/// Python for the next tests: `attempt(mode, pattern, subject)` runs one failing attempt at 0 on the
/// engine with its own `recorded` dict and answers `(entries popped, states recorded, threshold,
/// reads of the subject)`.
const ATTEMPT: &str = r#"
class Reads(list):
    count = 0
    def __getitem__(self, at):
        Reads.count += 1
        return list.__getitem__(self, at)
def attempt(mode, pattern, subject):
    rt._JS_RE_MEMO_MODE[0] = mode
    flags = rt._js_regexp_flags("s")
    prog = rt._js_re_compile(rt._js_regexp_parse(pattern, flags), flags)
    data = Reads(rt._js_re_data(subject)[1])
    n = len(data)
    slots = 2 * (prog[0][0] + 1)
    template = [-1] * slots + [0] * (prog[0][1] - slots)
    recorded = {-1: 1 << 40 if mode == 2 else 0}
    Reads.count = 0
    caps = rt._js_re_attempt(prog, data, n, 0, False, True, template, [], recorded)
    assert caps is None, pattern
    states = sum(1 for key in recorded if key >= 0)
    return recorded[-1] - (1 << 40 if mode == 2 else 0), states, 4 * n + 68, Reads.count
"#;

#[test]
fn memo_starts_late() {
    // DR19.5: mode 1 pushes no mark until the run has popped more than 4 * (n + 1) + 64 entries, so a
    // run with little backtracking records nothing; mode 2 records from the start; mode 0 never.
    let out = rt(&format!(
        r#"{ATTEMPT}
cheap = attempt(1, "(?:ab)*c", "ab" * 5 + "d")
print("cheap", cheap[0] <= cheap[2], cheap[1], attempt(2, "(?:ab)*c", "ab" * 5 + "d")[1] > 0)
heavy = attempt(1, "(a*)*b", "a" * 20 + "c")
print("heavy", heavy[0] > heavy[2], heavy[1] > 0, attempt(0, "(a*)*b", "a" * 12 + "c")[1])
for pattern, subject in [("(a|aa)+$", "a" * 30 + "b"), ("^(?:a|b)*c", "ab" * 40 + "d"), ("(?:a*b?)*c", "ab" * 20 + "d")]:
    popped, states, limit, _ = attempt(1, pattern, subject)
    print("rule", pattern, states == 0 or popped > limit)
"#
    ))
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let want = "cheap True 0 True\nheavy True True 0\nrule (a|aa)+$ True\nrule ^(?:a|b)*c True\nrule (?:a*b?)*c True\n";
    assert_eq!(out, want);
}

#[test]
fn giveback_floor_is_linear() {
    // DR19.8 (the fail floor): a greedy single-character repeat that follows its own memo point gives
    // back only the positions not yet known to fail, and a repeat's scan stops where the run it kept
    // starts. Without the floor the entries popped grow with n squared on these, and without the kept
    // run the reads of the subject do. Each stays under a fixed multiple of n, at three sizes.
    let out = rt(&format!(
        r#"{ATTEMPT}
for pattern, tail in [("(a*)*b", "cb"), ("(a+)+b", "cb"), ("a*a*a*[bc]", "d"), ("(a*)*(a*)*b", "cb")]:
    worst = 0
    for n in (500, 1000, 2000):
        popped, _, _, reads = attempt(2, pattern, "a" * n + tail)
        worst = max(worst, popped / n, reads / n)
    print(pattern, worst < 24, worst)
"#
    ))
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    for line in out.lines() {
        assert!(line.contains(" True "), "{out}");
    }
    assert_eq!(out.lines().count(), 4, "{out}");
}

#[test]
fn start_bit_is_redundant() {
    // DR19.3 (amended by DR-T19): the key holds the counters and not the `pos == start` bit of an
    // iteration. Every loop whose body can be empty, nested once and twice, with every count form,
    // on every subject of length <= 5 over a, b, c: mode 2 answers as mode 0 (captures included).
    let out = rt(r#"
import itertools
bodies = ["a*", "a?", "b?a*", "(?:a|b?)", "a*b?", "(a*)(b?)", "(?:a?b?)", "a*?", "(?:)", "(?:b|)"]
counts = ["*", "+", "*?", "+?", "{2}", "{1,3}", "{2,}", "{0,2}", "{2,3}?"]
patterns = ["(?:%s)%s" % (body, count) + "c" for body in bodies for count in counts]
patterns += ["(?:(?:%s)%s)%s" % (body, inner, outer) + "c" for body in ("a*", "b?a*", "(a|b?)") for inner in ("*", "{2}", "+?") for outer in ("*", "{1,2}", "+")]
subjects = ["".join(t) for n in range(6) for t in itertools.product("abc", repeat=n)]
flags = rt._js_regexp_flags("")
differences = runs = 0
for pattern in patterns:
    rt._JS_RE_MEMO_MODE[0] = 2
    prog = rt._js_re_compile(rt._js_regexp_parse(pattern, flags), flags)
    assert prog[0][6] is not None and prog[0][6][0], pattern
    for subject in subjects:
        rt._JS_RE_MEMO_MODE[0] = 0
        off = rt._js_re_run(prog, subject, 0, False, False)
        rt._JS_RE_MEMO_MODE[0] = 2
        on = rt._js_re_run(prog, subject, 0, False, False)
        runs += 1
        if off != on:
            differences += 1
            print("DIFF", pattern, repr(subject), off, on)
print(len(patterns), runs, differences)
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert!(out.ends_with(" 0\n") && !out.contains("DIFF"), "{out}");
    println!("{}", out.trim());
}

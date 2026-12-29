//! ADLC DR (#48), DR16 / T15: the size and speed budgets that a cargo test can hold, and the cases
//! that proved them. The timings of the spec are run by hand (`python3.15 scripts/dr-bench.py`) and
//! recorded in the T15 report; nothing here is a time limit of the runtime. The two timed tests compare the
//! CPU time of one run with that of a run eight times as large (J105-TST): about 8 where the time is linear, over
//! 50 where it is quadratic, on any machine.
mod dr_support;

use dr_support::{case_lines, exec_cases, exec_cases_engine, expects_refused, lines_of, rt};

const BUDGET: &str = include_str!("fixtures/dr/budget_cases.json");
const BUDGET_NODE: &str = include_str!("fixtures/dr/budget_cases.node.jsonl");
const BUDGET_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/budget_cases.json"
);

// J105-HP3 (owner ruling Q1): the runtime is a core plus lazily imported submodules. The two limits
// below keep their names and hold the core; `submodule_sizes` and `total_size` hold the rest.

#[test]
fn runtime_size() {
    // DR16: `crabpot::RUNTIME` (the core since J105-HP3) is at most 455,000 bytes (was 450,000; raised by DR-T22, see spec DR16).
    // Owner ruling 2026-12-22 (core limit): 560,000 / shipped 380,000 only while the P6 branches merged; J105-RTS moved
    // the cold code into lazy submodules (`_hostloop`, `_console`, `_scope`, `_pattern`, `_rare`, `_numeric`) and
    // restored 455,000 / 309,000.
    assert!(
        crabpot::RUNTIME.len() <= 455_000,
        "RUNTIME is {} bytes",
        crabpot::RUNTIME.len()
    );
}

#[test]
fn shipped_size() {
    // DR16: the shipped form (what `--emit-runtime` writes, there without blank lines) is at most
    // 309,000 bytes (raised from 305,000 by DR-T22, see spec DR16). The limit was 290,000; the owner allowed a move if needed ("ถ้าจำเป็นก็ขยับได้",
    // DR-T15), and spec DR16 records it. Measured at DR-T15: 300,307 bytes. Meeting 290,000 needs a
    // rewrite of the fast translator, which its exact agreement with `translate_regex` (DR7) forbids.
    let shipped = crabpot::shipped(crabpot::RUNTIME, crabpot::host::DEFAULT_SHIPPED_NOTE);
    assert!(
        shipped.len() <= 309_000,
        "the shipped runtime is {} bytes",
        shipped.len()
    );
}

#[test]
fn submodule_sizes() {
    // J105-HP3: each runtime submodule's source is at most 150,000 bytes.
    for (name, text) in crabpot::RUNTIME_SUBMODULES {
        assert!(text.len() <= 150_000, "{name} is {} bytes", text.len());
    }
}

#[test]
fn total_size() {
    // Owner ruling 2026-12-22 "total runtime size": 1,500,000 source (`shipped_total_size` holds the shipped 1,000,000).
    // J105-HP3: the core and every submodule together are at most 650,000 bytes; owner ruling Q-P6-3
    // (RULINGS-P1-2026-12-20): 800,000 (J105-NG2 brings `_url`).
    let total = crabpot::RUNTIME.len()
        + crabpot::RUNTIME_SUBMODULES
            .iter()
            .map(|(_, text)| text.len())
            .sum::<usize>();
    assert!(total <= 1_500_000, "the runtime is {total} bytes in all");
}

#[test]
fn shipped_total_size() {
    // Owner ruling 2026-12-22 "total runtime size" (J105-RTS): every file `--emit-runtime` writes (the core and each
    // submodule, each stripped as `crabpot::shipped` strips the core) is at most 1,000,000 bytes in all.
    let files = crabpot::runtime_files("_crabpot_runtime", None, &crabpot::Host::default());
    assert_eq!(files.len(), 1 + crabpot::RUNTIME_SUBMODULES.len());
    for (name, text) in &files[1..] {
        let source = crabpot::RUNTIME_SUBMODULES
            .iter()
            .find(|(n, _)| format!("{n}.py") == *name)
            .unwrap()
            .1;
        assert!(text.len() < source.len(), "{name} is not shipped stripped");
    }
    let total: usize = files.iter().map(|(_, text)| text.len()).sum();
    assert!(
        total <= 1_000_000,
        "the shipped runtime is {total} bytes in all"
    );
}

#[test]
fn deep_input_no_recursion() {
    // DR16: no Python recursion grows with the subject (T6's case, kept as the budget's proof): a
    // million `a` under `^a*$` and a hundred thousand `ab` under `(?:a|b)*c`, with the recursion
    // limit at 200.
    let out = rt(r#"
import sys
sys.setrecursionlimit(200)
r = rt._js_regexp_new("^a*$", "s")
m = rt._js_regexp_exec(r, "a" * 1_000_000)
print(m is not None, len(m[0]), m.index, r.last_index)
r = rt._js_regexp_new("(?:a|b)*c", "s")
m = rt._js_regexp_exec(r, "ab" * 100_000 + "c")
print(len(m[0]))
r = rt._js_regexp_new("^(a|b)*c", "s")
m = rt._js_regexp_exec(r, "ab" * 100_000 + "c")
print(len(m[0]), m[1])
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "True 1000000 0 0\n200001\n200001 b\n");
}

#[test]
fn backtrack_cap() {
    // DR4 / DR16: past the ceiling the run is refused loudly, never a `MemoryError` or a
    // `RecursionError`. The ceiling is 16,000,000 integers of stack and undo log (128 MB); an
    // iteration of `(?:a|b)*` costs 4.5 on average, so the old test's million entries are now about 3.5
    // million iterations (Node answers `null` for these too). `"ab" * 600_000` with no `c` was the old input: the required `c` is not there, so
    // the engine answers `null` at once, as Node does; the same pattern anchored, with a `c` after a
    // `d`, runs its 1,200,000 iterations to the end and answers `null` as well.
    let out = rt(r#"
import sys
sys.setrecursionlimit(200)
r = rt._js_regexp_new("(?:a|b)*c", "s")
print(rt._js_regexp_exec(r, "ab" * 600_000))
r = rt._js_regexp_new("^(?:a|b)*c", "s")
print(rt._js_regexp_exec(r, "ab" * 600_000 + "dc"))
r = rt._js_regexp_new("(?:a|b)*c", "s")
try:
    rt._js_regexp_exec(r, "ab" * 2_000_000 + "dc")
    print("answered")
except TypeError as error:
    print(str(error))
except (MemoryError, RecursionError) as error:
    print("raised", type(error).__name__)
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "None\nNone\ncrabpot: a RegExp that backtracks this deep is outside the subset\n"
    );
}

#[test]
fn stack_ceiling_is_memory_bounded() {
    // The ceiling is a memory bound: the most a refused run holds stays under 400 MB at peak, where
    // the million-entry cap of T6 held 234-388 MB for a million entries.
    let out = rt(r#"
import resource
r = rt._js_regexp_new("(a|b)*c", "s")
try:
    rt._js_regexp_exec(r, "ab" * 2_000_000 + "dc")
except TypeError:
    pass
peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
peak = peak // 1_000_000 if sys.platform == "darwin" else peak // 1000
print(peak < 400, peak)
"#
    .replace("import resource", "import resource, sys")
    .as_str())
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert!(out.starts_with("True"), "peak memory: {out}");
}

fn check_tag(tag: &str) -> usize {
    let cases = case_lines(BUDGET);
    let node: Vec<&str> = BUDGET_NODE.lines().collect();
    static RUN: std::sync::OnceLock<(Vec<String>, Vec<String>)> = std::sync::OnceLock::new();
    let (planned, forced) =
        RUN.get_or_init(|| (exec_cases(BUDGET_PATH), exec_cases_engine(BUDGET_PATH)));
    let total: usize = cases.iter().map(|case| lines_of(case)).sum();
    assert_eq!(total, node.len(), "corpus and pinned lines differ in count");
    assert_eq!(total, planned.len());
    assert_eq!(total, forced.len());
    let (planned, forced) = (&planned, &forced);
    let marker = format!("\"t\": \"{tag}\"");
    let mut compared = 0;
    for (at, case) in cases.iter().enumerate() {
        if !case.contains(&marker) {
            continue;
        }
        for (mode, got) in [("planned", &planned), ("forced", &forced)] {
            if expects_refused(case) {
                assert_eq!(got[at], "{\"refused\":true}", "{mode}: must refuse: {case}");
            } else {
                assert_eq!(got[at], node[at], "{mode}: {case}");
            }
        }
        compared += 1;
    }
    compared
}

#[test]
fn huge_counts_cost_nothing() {
    // DR-T15 addendum: a quantifier past what any subject can meet, over a body that can only match
    // the empty string (`(?:){4294967295}`, `(){2147483648}`, `(?=a){99999999999}`, `\b{...}`),
    // answers at once, as Node does (the empty-check of the spec, not four billion iterations); one
    // over a body that runs out of subject answers as soon as it does. Each case runs planned and on
    // the engine. A count really iterated meets the ceiling and is refused, which is not Node's answer:
    // with the empty-check taken out 44 of the lines are `refused`, so no time is measured (J105-TST).
    assert!(check_tag("zero") >= 90);
    assert!(check_tag("long") >= 60);
}

#[test]
fn counts_node_cannot_run_are_refused() {
    // `(|a){99999999999}`, `(a?){4294967295}`: V8 throws a RangeError (its backtrack stack is
    // exhausted; where exactly depends on the bytes each iteration pushes, so it cannot be stated as
    // one number). The engine refuses, loudly and uncatchably, after the ceiling.
    assert_eq!(check_tag("range"), 3);
}

#[test]
fn duplicate_names_are_linear() {
    // DR-T1R minor: 20,000 `(?<a>x)` alternatives under `u` took 17 s (quadratic: each group was
    // compared with every earlier one); Node takes 56 ms. The check walks one trie of places, so
    // eight times the groups cost about 12 times the CPU time; compared with each earlier one, 53 times.
    // (Each run has a name of its own: a pattern seen before is not parsed again.)
    let out = rt(r#"
import time
def parse(count):
    times = []
    for name in ("ab", "cd", "ef"):
        pattern = "|".join(["(?<%s>x)" % name] * count)
        start = time.process_time()
        r = rt._js_regexp_new(pattern, "u")
        times.append(time.process_time() - start)
        assert len(r.program.names[name]) == count
    return min(times)
growth = parse(16000) / parse(2000)
print(growth < 24, growth)
for pattern in ["(?<a>x)(?<a>y)", "(?<a>x(?<a>y))", "(?:(?<a>x)|(?<a>y))(?<a>z)", "(?:(?<a>x)|(?<a>y))(?:|(?<a>z))"]:
    try:
        rt._js_regexp_new(pattern, "")
        print("accepted", pattern)
    except rt._JsRegExpSyntaxError as error:
        print(error.message)
for pattern in ["(?<a>x)|(?<a>y)", "(?:(?<a>x)|(?<a>y))|(?<a>z)", "((?<a>x))|(?<a>y)"]:
    rt._js_regexp_new(pattern, "")
print("ok")
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let dup = "Invalid regular expression:";
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[0].starts_with("True "), "{out}");
    for line in &lines[1..5] {
        assert!(
            line.starts_with(dup) && line.ends_with("Duplicate capture group name"),
            "{line}"
        );
    }
    assert_eq!(lines[5], "ok");
}

#[test]
fn unanchored_scans_are_not_quadratic() {
    // DR-T15 addendum: `[^x]+y` over 6,000 characters took 6.2 s under `iu` and 4.4 s under `u`
    // (against milliseconds in Node). A failed attempt at `p` that began with the greedy run `[^x]+`
    // fails at every position that run covers, and a character every match must hold is looked for
    // first. Memoization is off here: it makes these scans linear too, and would hide that the skip is
    // gone (J105-TST). Eight times the subject costs about 8 times the CPU time with the skip and 65 times
    // without it. No flags at all is the fast path, Python `re`, whose cost is its own.
    let out = rt(r#"
import time
rt._JS_RE_MEMO_MODE[0] = 0
def run(flags, subject):
    times = []
    for _ in range(3):
        r = rt._js_regexp_new("[^x]+y", flags)
        start = time.process_time()
        rt._js_regexp_exec(r, subject)
        times.append(time.process_time() - start)
    return max(min(times), 0.0001)
for flags in ["u", "iu", "s"]:
    # no `y` at all, a `y` only at the front, a run with an `x` in it
    for name, subject in [("none", lambda n: "a" * n), ("front", lambda n: "y" + "a" * n), ("x", lambda n: "a" * n + "x" + "a" * n + "y")]:
        growth = run(flags, subject(4000)) / run(flags, subject(500))
        if growth >= 24:
            print(flags, name, growth)
print("done")
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, "done\n");
}

//! ADLC DR (#48), AT2 (DR9): the runtime pattern parser, oxc and Node agree on syntax.
mod dr_support;

use std::path::{Path, PathBuf};
use std::process::Command;

use dr_support::{
    TABLE_M, case_lines, exec_cases, exec_cases_engine, expects_refused, json_field, lines_of,
};

const CORPUS: &str = include_str!("fixtures/dr/syntax_corpus.json");
const NODE: &str = include_str!("fixtures/dr/syntax_corpus.node.jsonl");
const CORPUS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/syntax_corpus.json"
);

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/dr/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Node 26.13 is what the pinned lines come from; without it the fuzz tests skip.
fn node_available() -> bool {
    match Command::new("node").arg("--version").output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).starts_with("v26.13."),
        Err(_) => false,
    }
}

/// Whether Node rejects the first line of a case's answer (`new RegExp` threw).
fn node_rejects(line: &str) -> bool {
    line.starts_with("{\"error\":")
}

/// Whether a pattern can be written as a regex literal, and its flags are ones a literal may carry
/// (the flag errors are checked by `flags_as_node`).
fn literal_case(case: &str) -> Option<(String, String)> {
    let p = json_field(case, "p")?;
    let f = json_field(case, "f").unwrap_or_default();
    if p.contains(['/', '\n', '\r', '\u{2028}', '\u{2029}']) || p.is_empty() || p.starts_with('*') {
        return None;
    }
    if f.chars().any(|c| !"dgimsuy".contains(c)) {
        return None;
    }
    Some((p, f))
}

fn corpus_rows() -> Vec<(&'static str, &'static str, String)> {
    let cases = case_lines(CORPUS);
    let node: Vec<&str> = NODE.lines().collect();
    let python = exec_cases(CORPUS_PATH);
    assert_eq!(cases.len(), node.len());
    assert_eq!(cases.len(), python.len());
    cases
        .into_iter()
        .zip(node)
        .zip(python)
        .map(|((case, node), python)| (case, node, python))
        .collect()
}

fn reason_of(node_line: &str) -> Option<&'static str> {
    TABLE_M
        .into_iter()
        .find(|reason| node_line.ends_with(&format!(": {}\"}}", reason.replace('\\', "\\\\"))))
}

#[test]
fn corpus_is_complete() {
    let cases = case_lines(CORPUS);
    assert!(cases.len() >= 300, "{} cases", cases.len());
    let tagged = |tag: &str| {
        cases
            .iter()
            .filter(|c| c.contains(&format!("\"t\": \"{tag}\"")))
            .count()
    };
    assert!(tagged("annexb") >= 40, "Annex B cases");
    // 120 patterns of the T2 generator (seed 4848), each under "" and "u"
    assert!(tagged("gen") >= 220, "generated cases: {}", tagged("gen"));
    // X1-X4, each under "" and "u" (the "u" ones came with T1, untagged)
    for x in [
        r#""p": "^([0-9a-f]{40}|[0-9a-f]{64})$""#,
        r#""p": "^[A-Za-z0-9][A-Za-z0-9._-]*$""#,
        r#""p": "^sha256:[0-9a-f]{64}$""#,
        r#""p": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$""#,
    ] {
        for f in [r#""f": "", "#, r#""f": "u", "#] {
            assert!(
                cases.iter().any(|c| c.contains(x) && c.contains(f)),
                "X case {x} {f}"
            );
        }
    }
    assert!(tagged("r") >= 40, "the R1-R22 rows");
    // every research row has a case
    let text = CORPUS;
    for needle in [
        r#""p": "\\d""#,
        r#""p": "\\w""#,
        r#""p": "\\s""#,
        r#""p": "\\b""#,
        r#""p": "[a-z]""#,
        r#""p": "\\u017f""#,
        r#""p": ".""#,
        r#""p": "a$""#,
        r#""p": "^b""#,
        r#""p": "(?<n>a)\\k<n>""#,
        r#""p": "\\u{61}""#,
        r#""p": "\\p{L}""#,
        r#""p": "(?<=a+)b""#,
        r#""p": "(?:(a)|b)\\1""#,
        r#""p": "\\1(a)""#,
        r#""p": "(?:(a)|b)*""#,
        r#""p": "^.$""#,
        r#""p": "[]""#,
        r#""p": "[^]""#,
        r#""p": "\\A""#,
        r#""p": "\\Z""#,
        r#""p": "a(b)""#,
        r#""p": "a{,2}""#,
        r#""p": "\\cJ""#,
        r#""p": "\\0""#,
        r#""p": "[\\b]""#,
        r#""p": "(?i)a""#,
        r#""p": "(?i:a)""#,
    ] {
        assert!(text.contains(needle), "no corpus case for {needle}");
    }
}

#[test]
fn runtime_parser_agrees_with_node() {
    // DR9: accept, or the same SyntaxError message where the reason is in M; a deferred feature
    // (a case marked refused) may refuse instead. A reason outside M answers `"message":null`, and
    // Node's reason must then be outside M too.
    let mut reasons = Vec::new();
    let mut accepted = 0;
    let mut rejected = 0;
    for (case, node, python) in corpus_rows() {
        if expects_refused(case) {
            assert_eq!(python, "{\"refused\":true}", "must refuse: {case:.80}");
            continue;
        }
        if python.contains("\"message\":null") {
            assert!(
                reason_of(node).is_none(),
                "the runtime refused the message of a reason in table M: {case}\n{node}"
            );
            rejected += 1;
            continue;
        }
        assert_eq!(python, node, "{case}");
        if node_rejects(node) {
            rejected += 1;
            reasons.extend(reason_of(node));
        } else {
            accepted += 1;
        }
    }
    assert!(accepted > 100 && rejected > 100, "{accepted}/{rejected}");
    for reason in TABLE_M {
        assert!(reasons.contains(&reason), "no case pins `{reason}`");
    }
}

/// Raw oxc and Node disagree on these corpus cases (pattern, flags, why). Node's answer is the
/// truth. Every entry is a pattern Node rejects and oxc accepts; the compiler rejects each of them
/// at compile time all the same (`regex_literal_check`, checked by `oxc_agrees_with_node`).
const OXC_EXCEPTIONS: &[(&str, &str, &str)] = &[
    (
        "\\A",
        "u",
        "oxc takes \\A as an identity escape of a letter under u; V8: Invalid escape",
    ),
    (
        "\\Z",
        "u",
        "oxc takes \\Z as an identity escape of a letter under u; V8: Invalid escape",
    ),
    (
        "[\\c]",
        "u",
        "oxc accepts \\c before a non-letter under u; V8: Invalid Unicode escape",
    ),
    ("[\\c-]", "u", "the same, in a class before `-`"),
    (
        "[\\c1]",
        "u",
        "the same, before a digit (ClassControlLetter is Annex B only)",
    ),
    ("[\\c_]", "u", "the same, before `_`"),
];

#[test]
fn oxc_agrees_with_node() {
    let mut seen = Vec::new();
    let mut checked = 0;
    for (case, node, _) in corpus_rows() {
        if expects_refused(case) {
            continue;
        }
        let Some((p, f)) = literal_case(case) else {
            continue;
        };
        checked += 1;
        let oxc = crabpot::regex_literal_verdict(&p, &f);
        let rejects = node_rejects(node);
        // the compiler's verdict is Node's, with no exception
        assert_eq!(
            crabpot::regex_literal_check(&p, &f).is_err(),
            rejects,
            "compiler vs Node: /{p}/{f}: {node}"
        );
        if oxc.is_err() != rejects {
            seen.push((p, f));
        }
    }
    assert!(checked > 400, "{checked} literal cases");
    let mut listed: Vec<(String, String)> = OXC_EXCEPTIONS
        .iter()
        .map(|(p, f, _)| (p.to_string(), f.to_string()))
        .collect();
    seen.sort();
    seen.dedup();
    listed.sort();
    assert_eq!(seen, listed, "oxc's exceptions are the listed ones");
}

// ---------------------------------------------------------------------------------------------
// The committed fuzz: seeded and bounded, skipped without Node 26.13.

/// (kind, seed, count, exec): `exec` kinds also run their subjects through the engine.
const FUZZ: &[(&str, u64, usize, bool)] = &[
    ("annexb", 4848, 250, true),
    ("tame", 4848, 250, true),
    ("rand", 4848, 300, true),
    ("escape", 4848, 250, true),
    ("digits", 4848, 150, true),
    ("digits0", 4848, 120, true),
    ("c", 4848, 250, true),
    ("quant", 4848, 250, true),
    ("named", 4848, 200, true),
    ("class", 4848, 300, true),
    ("uescape", 4848, 250, true),
    ("udigits", 4848, 100, true),
    ("udigits0", 4848, 100, true),
    ("uc", 4848, 250, true),
    ("uquant", 4848, 200, true),
    ("unamed", 4848, 150, true),
    ("uclass", 4848, 250, true),
    ("urand", 4848, 250, true),
    ("utame", 4848, 200, true),
    ("uannexb", 4848, 200, true),
    ("scan", 4848, 300, true),
    ("uscan", 4848, 300, true),
    ("multi", 4848, 1200, false),
];

fn scale() -> usize {
    std::env::var("DR_FUZZ_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
}

/// DR_FUZZ_SEED=n moves every seed of the plan by n, for a run of other corpora.
fn seed_offset() -> u64 {
    std::env::var("DR_FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn list_all() -> bool {
    std::env::var("DR_FUZZ_LIST").is_ok()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-dr-fuzz-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Run {
    cases: Vec<String>,
    node: Vec<String>,
}

fn generate_and_pin(kind: &str, seed: u64, count: usize, dir: &Path) -> (String, Run) {
    let path = dir.join(format!("{kind}_{seed}.json"));
    let path = path.to_str().unwrap().to_string();
    let out = Command::new(python())
        .args(["-I", &fixture("gen_fuzz.py"), kind, &seed.to_string()])
        .args([&count.to_string(), &path])
        .output()
        .expect("CRABPOT_PYTHON runs");
    assert!(
        out.status.success(),
        "gen_fuzz.py: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = Command::new("node")
        .args([&fixture("pin.mjs"), &path])
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "pin.mjs: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(&path).unwrap();
    // gen_fuzz.py writes one JSON array on one line; pin.mjs reads it. Re-split into case lines
    // for `json_field` and `lines_of`: the generator's cases are written by `json.dump`, so the
    // cases are separated at `}, {"p"`.
    let cases = split_cases(&text);
    let node = std::fs::read_to_string(path.replace(".json", ".node.jsonl"))
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    (path, Run { cases, node })
}

/// The cases of a one-line JSON array of case objects (each starts with `{"p": `).
fn split_cases(text: &str) -> Vec<String> {
    let body = text.trim().trim_start_matches('[').trim_end_matches(']');
    body.split("}, {\"p\": ")
        .enumerate()
        .map(|(i, part)| {
            let mut c = if i == 0 {
                part.to_string()
            } else {
                format!("{{\"p\": {part}")
            };
            if !c.starts_with('{') {
                c.insert(0, '{');
            }
            if !c.ends_with('}') {
                c.push('}');
            }
            c
        })
        .collect()
}

#[derive(Default)]
struct Tally {
    lines: usize,
    equal: usize,
    refused: usize,
    unread: usize,
}

fn compare(label: &str, run: &Run, python: &[String], tally: &mut Tally) {
    assert_eq!(run.node.len(), python.len(), "{label}: line counts");
    let mut at = 0;
    for case in &run.cases {
        for _ in 0..lines_of(case) {
            let (n, p) = (&run.node[at], &python[at]);
            at += 1;
            tally.lines += 1;
            if n == p {
                tally.equal += 1;
            } else if p == "{\"refused\":true}" {
                // loud: an earlier task's refusal
                tally.refused += 1;
            } else if p.contains("\"message\":null") {
                assert!(
                    reason_of(n).is_none(),
                    "{label}: the message of a reason in M was refused: {case:.200}\n{n}"
                );
                tally.unread += 1;
            } else {
                panic!(
                    "{label}: runtime differs from Node\ncase {case:.400}\nnode   {n}\nruntime {p}"
                );
            }
        }
    }
}

#[test]
fn fuzz_agrees_with_node() {
    if !node_available() {
        eprintln!("skipped: Node 26.13 is not on the PATH");
        return;
    }
    let dir = scratch("fuzz");
    let mut total = Tally::default();
    let mut compiler_checked = 0;
    for &(kind, seed, count, exec) in FUZZ {
        let (path, run) = generate_and_pin(kind, seed + seed_offset(), count * scale(), &dir);
        let mut tally = Tally::default();
        compare(
            &format!("{kind} planned"),
            &run,
            &exec_cases(&path),
            &mut tally,
        );
        if exec {
            let mut forced = Tally::default();
            compare(
                &format!("{kind} engine"),
                &run,
                &exec_cases_engine(&path),
                &mut forced,
            );
            assert!(
                forced.equal * 10 > forced.lines * 8,
                "{kind}: too many refusals"
            );
        }
        // the compiler's verdict (oxc, corrected) is Node's on every literal-writable pattern
        let mut at = 0;
        for case in &run.cases {
            if let Some((p, f)) = literal_case(case) {
                let rejects = node_rejects(&run.node[at]);
                let mismatch = crabpot::regex_literal_check(&p, &f).is_err() != rejects;
                if list_all() {
                    // DR_FUZZ_LIST=1: list every disagreement, for a longer run
                    if mismatch {
                        println!("GAP {kind} /{p}/{f} {}", run.node[at]);
                    }
                } else {
                    assert!(
                        !mismatch,
                        "{kind}: compiler vs Node: /{p}/{f}: {}",
                        run.node[at]
                    );
                }
                compiler_checked += 1;
            }
            at += lines_of(case);
        }
        println!(
            "{kind}: {} lines, {} equal, {} refused, {} message-null",
            tally.lines, tally.equal, tally.refused, tally.unread
        );
        assert!(
            tally.equal * 10 > tally.lines * 8,
            "{kind}: too many refusals"
        );
        total.lines += tally.lines;
        total.equal += tally.equal;
    }
    assert!(total.equal > 20_000, "{} equal lines", total.equal);
    assert!(
        compiler_checked > 2_000,
        "{compiler_checked} literal checks"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------------------------
// What the compiler does with them.

fn compile_literals(source: &str) -> Result<(), Vec<String>> {
    crabpot::compile_modules(&[("src/a.ts", source)], &crabpot::Options::default()).map(|_| ())
}

#[test]
fn exceptions_are_loud() {
    // Every exception is a pattern Node rejects: the compiler reports a syntax error for it.
    for (p, f, _) in OXC_EXCEPTIONS {
        let lines = compile_literals(&format!("export const R = /{p}/{f};\n")).unwrap_err();
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("src/a.ts:1:") && l.contains("syntax error")),
            "/{p}/{f}: {lines:?}"
        );
    }
    // and a pattern oxc refuses and Node accepts compiles
    for (p, f) in [("[\\ca-\\ca]", ""), ("[\\c_-\\c_]", "g"), ("[\\cA- ]", "u")] {
        compile_literals(&format!("export const R = /{p}/{f};\n"))
            .unwrap_or_else(|lines| panic!("/{p}/{f}: {lines:?}"));
    }
}

#[test]
fn deep_literal_checks_only_itself() {
    // DR-T12F1R M1: a literal nested past 256 groups is not given to oxc's regex parser, but only
    // that literal: parentheses in a string, or in a comment, switch nothing off.
    let deep_string = "(".repeat(300);
    let lines = compile_literals(&format!(
        "const deep = \"{deep_string}\";\nexport const R = /(/;\nexport const S = deep;\n"
    ))
    .unwrap_err();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("src/a.ts:2:") && l.contains("syntax error")),
        "{lines:?}"
    );
    // a deep literal beside a malformed one: the malformed one is still a syntax error
    let deep_literal = format!("{}a{}", "(?:".repeat(300), ")".repeat(300));
    let lines = compile_literals(&format!(
        "export const A = /{deep_literal}/;\nexport const B = /(/u;\n"
    ))
    .unwrap_err();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("src/a.ts:2:") && l.contains("syntax error")),
        "{lines:?}"
    );
    // a deep string and a comment beside good literals: compiles
    compile_literals(&format!(
        "// {deep_string}\nconst deep = \"{deep_string}\";\nexport const R = /(a)/u;\nexport const S = deep;\n"
    ))
    .unwrap_or_else(|lines| panic!("{lines:?}"));
}

#[test]
fn lines_of_reads_the_subjects_as_json() {
    // a subject may hold `]`, `[`, `,` and an escaped quote
    let case = r#"{"p": "a", "f": "g", "seq": ["]", "a]b", "[", "\"]", ",", ""]}"#;
    assert_eq!(lines_of(case), 6);
    assert_eq!(lines_of(r#"{"p": "a", "f": "g", "s": "]"}"#), 1);
    assert_eq!(lines_of(r#"{"p": "a", "seq": []}"#), 0);
}

mod b3_support;

#[test]
fn syntax_errors_are_catchable_as_node_throws_them() {
    // `new RegExp` with one pattern per table-M reason and the flag errors, caught by compiled
    // code: name, `instanceof SyntaxError` and `Error`, and Node's message.
    let source = include_str!("fixtures/dr/t13_syntax_errors.ts");
    let node = include_str!("fixtures/dr/t13_syntax_errors.node.txt");
    let got = b3_support::run("dr-t13-err", &[("src/e.ts", source)], "e");
    assert_eq!(got, node);
}

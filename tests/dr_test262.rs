//! DR-T14 (#48): the test262 `built-ins/RegExp` differential and V8 tier agreement.
//!
//! The full run needs a test262 checkout (`scripts/dr-test262.py`, results in
//! `docs/adlc/dr-test262.md`). What runs here needs none: a selected corpus harvested from it
//! (`t262_ops.json`, `t262_new.json`, pinned from fresh Node processes), the committed result
//! summary, and the corpora of V8's tier disagreements.
mod dr_support;

use dr_support::{case_lines, exec_cases, exec_cases_engine, expects_refused, ops_cases};
use std::process::Command;

const OPS: &str = include_str!("fixtures/dr/t262_ops.json");
const OPS_NODE: &str = include_str!("fixtures/dr/t262_ops.node.jsonl");
const NEW: &str = include_str!("fixtures/dr/t262_new.json");
const NEW_NODE: &str = include_str!("fixtures/dr/t262_new.node.jsonl");
const SUMMARY: &str = include_str!("../docs/adlc/dr-test262-summary.json");

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/dr/{name}", env!("CARGO_MANIFEST_DIR"))
}

const REFUSED: &str = "{\"refused\":true}";

/// A line of the runtime is Node's, or the case is refused (and marked so).
fn check(label: &str, cases: &[&str], node: &[&str], python: &[String]) {
    assert_eq!(cases.len(), node.len(), "{label}: corpus and pins");
    assert_eq!(cases.len(), python.len(), "{label}: corpus and runtime");
    let mut refused = 0;
    for ((case, node), python) in cases.iter().zip(node).zip(python) {
        if expects_refused(case) {
            assert_eq!(python, REFUSED, "{label}: expected a refusal: {case}");
            refused += 1;
        } else {
            assert_eq!(python, node, "{label}: {case}");
        }
    }
    assert!(
        refused > 0 && refused < cases.len(),
        "{label}: refused {refused}"
    );
}

#[test]
fn selected_operations_answer_as_node_or_refuse() {
    let cases = case_lines(OPS);
    let node: Vec<&str> = OPS_NODE.lines().collect();
    check(
        "ops planned",
        &cases,
        &node,
        &ops_cases(&fixture("t262_ops.json"), false),
    );
    check(
        "ops engine",
        &cases,
        &node,
        &ops_cases(&fixture("t262_ops.json"), true),
    );
}

#[test]
fn selected_constructions_answer_as_node_or_refuse() {
    let cases = case_lines(NEW);
    let node: Vec<&str> = NEW_NODE.lines().collect();
    check(
        "new planned",
        &cases,
        &node,
        &exec_cases(&fixture("t262_new.json")),
    );
    check(
        "new engine",
        &cases,
        &node,
        &exec_cases_engine(&fixture("t262_new.json")),
    );
}

/// A pattern V8 answers differently in different tiers (or as the process ages) refuses.
#[test]
fn tier_disagreements_refuse() {
    for (name, count) in [("tier_disagree.json", 49), ("tier_aging.json", 11)] {
        for engine in [false, true] {
            let lines = ops_cases(&fixture(name), engine);
            assert_eq!(lines.len(), count, "{name}");
            for line in &lines {
                assert_eq!(line, REFUSED, "{name} engine={engine}");
            }
        }
    }
}

/// A modifier group that changes `i` around literal characters stays an answer: V8's tiers agree on
/// it over 8 million generated cases.
#[test]
fn tier_agreement_answers_as_node() {
    let node: Vec<&str> = include_str!("fixtures/dr/tier_agree.node.jsonl")
        .lines()
        .collect();
    for engine in [false, true] {
        let lines = ops_cases(&fixture("tier_agree.json"), engine);
        assert_eq!(lines.len(), node.len());
        for (python, node) in lines.iter().zip(&node) {
            assert_eq!(python, node, "engine={engine}");
        }
    }
}

/// V8's tiers: each case of `tier_disagree.json` answers differently in a fresh Node process under
/// at least two of these settings. It skips without Node 26.13. When V8 mends this, the test fails
/// and the refusal (`_js_re_tiers`) can be lifted.
#[test]
fn v8_tiers_still_disagree_on_those_patterns() {
    let version = Command::new("node").arg("--version").output();
    let Ok(version) = version else { return };
    if !String::from_utf8_lossy(&version.stdout).starts_with("v26.13") {
        return;
    }
    let settings: [&[&str]; 3] = [
        &[],
        &["--no-regexp-optimization"],
        &["--regexp-interpret-all"],
    ];
    let dir = std::env::temp_dir().join(format!("crabpot-dr-tier-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (n, case) in case_lines(include_str!("fixtures/dr/tier_disagree.json"))
        .into_iter()
        .enumerate()
    {
        let mut answers = Vec::new();
        for (m, flags) in settings.iter().enumerate() {
            // one case per process: V8's answer depends on what the process ran before
            let file = dir.join(format!("c{n}_{m}.json"));
            std::fs::write(&file, format!("[{case}]")).unwrap();
            let out = Command::new("node")
                .args(*flags)
                .args([
                    "--no-warnings",
                    &fixture("pin_ops.mjs"),
                    file.to_str().unwrap(),
                ])
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            answers
                .push(std::fs::read_to_string(dir.join(format!("c{n}_{m}.node.jsonl"))).unwrap());
        }
        assert!(
            answers.iter().any(|a| a != &answers[0]),
            "{case} no longer disagrees between tiers"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The committed result of the full run: no silent mismatch, and no tier disagreement the runtime
/// answered.
#[test]
fn committed_summary_has_no_silent_mismatch() {
    let number = |key: &str| -> u64 {
        let at = SUMMARY
            .find(&format!("\"{key}\":"))
            .unwrap_or_else(|| panic!("{key}"));
        SUMMARY[at + key.len() + 3..]
            .trim_start()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .unwrap()
    };
    assert_eq!(number("silent_mismatch"), 0);
    assert_eq!(number("tier_unrefused"), 0);
    assert!(number("tier_refused") > 0);
    assert_eq!(number("files"), 1897);
}

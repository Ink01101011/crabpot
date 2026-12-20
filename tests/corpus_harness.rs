//! The corpus differential harness (`scripts/corpus/diff.py`, `docs/corpus/README.md` "The differential harness").
//!
//! - The self-test package (`tests/corpus/selftest`, written for this purpose, compiles with this compiler) has 26 cases
//!   that all `match` between Node and the compiled Python, under both Python hash seeds.
//! - Red proof: in a scratch copy only, one deliberately wrong expected value makes the harness report `mismatch`
//!   and exit non-zero. A harness that cannot fail would prove nothing about the packages it will gate.
//!
//! Runs `node` (the pinned Node) and `CRABPOT_PYTHON` (default `python3`, 3.11 or later), like the other
//! compile-and-run tests.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "crabpot-corpus-harness-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `diff.py --only selftest` with the given extra arguments; the work directory is `work` (must not exist).
fn diff(work: &Path, extra: &[&str]) -> Output {
    Command::new(python())
        .arg("-I")
        .arg(root().join("scripts/corpus/diff.py"))
        .args(["--crabpot", env!("CARGO_BIN_EXE_crabpot")])
        .arg("--work")
        .arg(work)
        .args(["--python", &python(), "--only", "selftest"])
        .args(extra)
        .current_dir(root())
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter")
}

#[test]
fn selftest_matches_node_under_both_seeds() {
    let dir = scratch("green");
    let out = diff(&dir.join("work"), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "diff.py failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("26 case runs: match 26"),
        "unexpected summary:\n{stdout}"
    );
    assert!(stdout.trim_end().ends_with("OK"), "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_wrong_expected_value_is_a_mismatch_and_a_failure() {
    let dir = scratch("red");
    let cases = dir.join("cases");
    let expected = dir.join("expected");
    std::fs::create_dir_all(&cases).unwrap();
    std::fs::create_dir_all(&expected).unwrap();
    std::fs::copy(
        root().join("tests/corpus/cases/selftest.jsonl"),
        cases.join("selftest.jsonl"),
    )
    .unwrap();
    let golden =
        std::fs::read_to_string(root().join("tests/corpus/expected/selftest.jsonl")).unwrap();
    let right = r#"{"id": "sum-basic", "tz": "UTC", "node": "6"}"#;
    assert!(
        golden.contains(right),
        "the self-test's golden answer for sum-basic moved"
    );
    std::fs::write(
        expected.join("selftest.jsonl"),
        golden.replace(right, r#"{"id": "sum-basic", "tz": "UTC", "node": "7"}"#),
    )
    .unwrap();
    let out = diff(
        &dir.join("work"),
        &[
            "--cases-dir",
            cases.to_str().unwrap(),
            "--expected-dir",
            expected.to_str().unwrap(),
        ],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(1),
        "a wrong expected value must fail the run:\n{stdout}"
    );
    assert!(
        stdout.contains("mismatch") && stdout.contains("selftest:sum-basic"),
        "{stdout}"
    );
    assert!(
        stdout.contains("26 case runs: match 25, mismatch 1"),
        "{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

//! The corpus differential harness (`scripts/corpus/diff.py`, `docs/corpus/README.md` "The differential harness").
//!
//! - The self-test package (`tests/corpus/selftest`, written for this purpose, compiles with this compiler) has 29 cases (3 of them async, J105-AS1)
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
        stdout.contains("29 case runs: match 29"),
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
        stdout.contains("29 case runs: match 28, mismatch 1"),
        "{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// J105-AS1 (async-model.md 5): the `"async"` mark is checked on both sides. A sync case marked
/// async (and an async case not marked) is a harness error, never a match, so a sync answer cannot
/// pass for a promise's.
#[test]
fn the_async_mark_must_agree_with_the_answer() {
    let dir = scratch("async-mark");
    let cases = dir.join("cases");
    std::fs::create_dir_all(&cases).unwrap();
    let text = std::fs::read_to_string(root().join("tests/corpus/cases/selftest.jsonl")).unwrap();
    let sync = r#"{"id": "sum-basic", "#;
    let async_case = r#"{"id": "later-call", "#;
    assert!(text.contains(sync) && text.contains(async_case));
    let changed = text
        .replace(sync, r#"{"id": "sum-basic", "async": true, "#)
        .replace(
            r#", "async": true, "src": "selftest/src/later.ts:2", "doc": "42"}"#,
            r#", "src": "selftest/src/later.ts:2", "doc": "42"}"#,
        );
    assert_ne!(changed, text);
    std::fs::write(cases.join("selftest.jsonl"), changed).unwrap();
    let out = diff(&dir.join("work"), &["--cases-dir", cases.to_str().unwrap()]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("selftest:sum-basic") && stdout.contains("selftest:later-call"),
        "{stdout}"
    );
    assert!(stdout.contains("29 case runs: match 27"), "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Red proof of J105-CGR M3 and minor 2: the canonical text tells a Python `float` from an `int` (JS has one number type, a
/// Python caller sees both), prints a big `int` exactly, and keeps an `undefined`-valued key. Each of these used to print the
/// same text as Node's, so a leak went unseen.
#[test]
fn canonical_text_tells_int_from_float_and_keeps_undefined_keys() {
    let dir = scratch("canon");
    let pkg = dir.join("parent").join("t");
    std::fs::create_dir_all(&pkg).unwrap();
    let emit = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(pkg.join("_crabpot_runtime.py"))
        .output()
        .unwrap();
    assert!(emit.status.success());
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    std::fs::write(
        pkg.join("m.py"),
        "from ._crabpot_runtime import _JS_UNDEFINED\n\
         def one(): return 1.0\n\
         def int_one(): return 1\n\
         def big(): return 2**53 + 1\n\
         def zero(): return 0.0\n\
         def extra(): return {'a': _JS_UNDEFINED}\n\
         def same(): return {'a': _JS_UNDEFINED}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("m.mjs"),
        "export const one = () => 1;\nexport const int_one = () => 1;\nexport const big = () => 2 ** 53 + 1;\n\
         export const zero = () => 0;\nexport const extra = () => ({});\nexport const same = () => ({ a: undefined });\n",
    )
    .unwrap();
    let keys = ["one", "int_one", "big", "zero", "extra", "same"];
    let py_cases: Vec<String> = keys
        .iter()
        .map(|k| format!("{{\"key\":\"{k}\",\"module\":\"m\",\"call\":\"{k}\"}}"))
        .collect();
    let js_cases: Vec<String> = keys
        .iter()
        .map(|k| {
            format!(
                "{{\"key\":\"{k}\",\"file\":\"{}\",\"call\":\"{k}\"}}",
                dir.join("m.mjs").display()
            )
        })
        .collect();
    std::fs::write(
        dir.join("py.json"),
        format!(
            "{{\"parent\":\"{}\",\"package\":\"t\",\"cases\":[{}]}}",
            dir.join("parent").display(),
            py_cases.join(",")
        ),
    )
    .unwrap();
    std::fs::write(
        dir.join("js.json"),
        format!("{{\"cases\":[{}]}}", js_cases.join(",")),
    )
    .unwrap();
    let py = Command::new(python())
        .args(["-P", "-B", "-s"])
        .arg(root().join("scripts/corpus/py_driver.py"))
        .arg(dir.join("py.json"))
        .output()
        .unwrap();
    assert!(
        py.status.success(),
        "{}",
        String::from_utf8_lossy(&py.stderr)
    );
    let js = Command::new("node")
        .arg(root().join("scripts/corpus/node_driver.mjs"))
        .arg(dir.join("js.json"))
        .output()
        .expect("node must be on PATH");
    assert!(
        js.status.success(),
        "{}",
        String::from_utf8_lossy(&js.stderr)
    );
    let lines = |o: &Output| -> std::collections::BTreeMap<String, String> {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|l| {
                let (k, v) = l.split_once('\t').unwrap();
                (k.to_string(), v.to_string())
            })
            .collect()
    };
    let (p, n) = (lines(&py), lines(&js));
    assert_eq!(n["one"], "1");
    assert_eq!(
        p["one"], "float:1.0",
        "Python 1.0 must not read as Node's 1"
    );
    assert_eq!(p["int_one"], n["int_one"], "an int is Node's integer");
    assert_eq!(n["big"], "9007199254740992");
    assert_eq!(
        p["big"], "9007199254740993",
        "a big int prints exactly, never through float"
    );
    assert_eq!(p["zero"], "float:0.0");
    assert_ne!(
        p["extra"], n["extra"],
        "an extra undefined key is a mismatch"
    );
    assert_eq!(
        p["same"], n["same"],
        "{{a: undefined}} is kept on both sides"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// J105-CS1: a package with several source dirs (`p-limit/` importing the bare name `yocto-queue`) must find each sibling
/// dir as `node_modules/<package>` on the Node side, or its cases read `golden-stale` with a path-dependent error.
/// Mutation checks (each turns this test red): delete the `stage_node` loop; delete its `dir != "."` guard (the root
/// source would be copied into its own `node_modules`).
#[test]
fn sibling_source_dirs_are_staged_as_node_modules() {
    let dir = scratch("siblings");
    let src = dir.join("src");
    std::fs::create_dir_all(src.join("a")).unwrap();
    std::fs::create_dir_all(src.join("b")).unwrap();
    std::fs::write(src.join("a/index.js"), "export default 1;\n").unwrap();
    std::fs::write(
        src.join("a/package.json"),
        r#"{"name":"pkg-a","type":"module","main":"index.js"}"#,
    )
    .unwrap();
    std::fs::write(src.join("b/index.js"), "export default 2;\n").unwrap();
    let script = r#"
import importlib.util, sys
from pathlib import Path
spec = importlib.util.spec_from_file_location("diff", sys.argv[1])
d = importlib.util.module_from_spec(spec); spec.loader.exec_module(d)
src, dest = Path(sys.argv[2]), Path(sys.argv[3])
d.stage_node({"_dir": src, "package_root": ".", "source": [
    {"dir": "a", "package": "pkg-a"}, {"dir": "b", "package": "b"}, {"dir": ".", "package": "self"}]}, dest, {})
assert (dest / "node_modules/pkg-a/index.js").is_file(), "a renamed sibling dir is not reachable by its package name"
assert (dest / "node_modules/b/index.js").is_file(), "a sibling dir named like its package is missing"
assert not (dest / "node_modules/self").exists(), "the root source (dir '.') must not be copied into node_modules"
assert not (dest / "node_modules/pkg-a/node_modules").exists(), "nothing may be copied into itself"
print("staged")
"#;
    let dest = dir.join("dest");
    let out = Command::new(python())
        .args(["-I", "-c", script])
        .arg(root().join("scripts/corpus/diff.py"))
        .arg(&src)
        .arg(&dest)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("staged"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // The staged sibling must be importable by its bare package name from the staged tree (what Node does for p-limit).
    let node = Command::new("node")
        .current_dir(&dest)
        .args([
            "--input-type=module",
            "-e",
            "import a from 'pkg-a'; import b from 'b'; console.log(a + ':' + b);",
        ])
        .output()
        .expect("node (v26.13.0) must be on PATH");
    assert_eq!(
        String::from_utf8_lossy(&node.stdout).trim(),
        "1:2",
        "{}",
        String::from_utf8_lossy(&node.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// J105-CSX: every `src` citation of the corpus case files points at a real vendored line (not a lone brace, a comment or
/// past the end of the file), so a citation cannot rot silently. Red proof: a scratch copy with one broken citation fails.
#[test]
fn case_src_citations_point_at_vendored_lines() {
    let checker = root().join("scripts/corpus/checksrc.py");
    let ok = Command::new(python())
        .args(["-I"])
        .arg(&checker)
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );
    let dir = scratch("checksrc");
    let cases = dir.join("cases");
    std::fs::create_dir_all(&cases).unwrap();
    for entry in std::fs::read_dir(root().join("tests/corpus/cases")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, cases.join(path.file_name().unwrap())).unwrap();
    }
    let file = cases.join("uuid.jsonl");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("uuid/src/validate.ts:3-5"));
    std::fs::write(
        &file,
        text.replacen("uuid/src/validate.ts:3-5", "uuid/src/validate.ts:500", 1),
    )
    .unwrap();
    let bad = Command::new(python())
        .args(["-I"])
        .arg(&checker)
        .arg("--cases-dir")
        .arg(&cases)
        .output()
        .unwrap();
    assert!(
        !bad.status.success(),
        "a broken citation must fail the checker"
    );
    assert!(String::from_utf8_lossy(&bad.stdout).contains("PAST EOF"));
    let _ = std::fs::remove_dir_all(&dir);
}

//! ADLC DR (#48): shared by the `tests/dr_*.rs` runtime tests (`mod dr_support;`).
//! - `rt(code)` runs Python code against the shipped runtime, imported as `rt`.
//! - `exec_cases(path)` runs a corpus of cases (the shape `tests/fixtures/dr/pin.mjs` takes) against
//!   the runtime and answers one line per case, in the shape `pin.mjs` prints for Node.
#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Table M (spec DR3): the reasons of V8's `Invalid regular expression: /src/flags: <reason>`.
pub const TABLE_M: [&str; 21] = [
    "Unterminated group",
    "Unmatched ')'",
    "Nothing to repeat",
    "Invalid quantifier",
    "Incomplete quantifier",
    "numbers out of order in {} quantifier",
    "Lone quantifier brackets",
    "Range out of order in character class",
    "Unterminated character class",
    "Invalid character class",
    "Invalid escape",
    "Invalid Unicode escape",
    "Invalid decimal escape",
    "Invalid capture group name",
    "Duplicate capture group name",
    "Invalid named reference",
    "Invalid named capture referenced",
    "Invalid group",
    "Invalid flag group",
    "Repeated flag in flag group",
    "\\ at end of pattern",
];

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// A fresh directory holding `crabpot::RUNTIME` as `_crabpot_runtime.py`.
fn runtime_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dr-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::RUNTIME).unwrap();
    dir
}

fn finish(dir: &Path, out: std::process::Output) -> Result<String, String> {
    let _ = std::fs::remove_dir_all(dir);
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).expect("python stdout is UTF-8"))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// Runs `code` with the runtime imported as `rt`: Python's stdout, or its stderr when it fails.
pub fn rt(code: &str) -> Result<String, String> {
    let dir = runtime_dir();
    let program = format!(
        "import sys; sys.path.insert(0, {:?}); import _crabpot_runtime as rt\n{code}",
        dir.to_str().unwrap()
    );
    let out = Command::new(python())
        .args(["-I", "-c", &program])
        .output()
        .expect("CRABPOT_PYTHON runs");
    finish(&dir, out)
}

/// One line per case of the corpus at `path`, as the runtime answers it.
pub fn exec_cases(path: &str) -> Vec<String> {
    run_cases(path, None)
}

/// The same, with every case forced onto the ECMAScript engine (`force_engine`).
pub fn exec_cases_engine(path: &str) -> Vec<String> {
    run_cases(path, Some("engine"))
}

fn run_cases(path: &str, mode: Option<&str>) -> Vec<String> {
    run_script("exec_cases.py", path, mode)
}

/// DR-T11: one line per operation of every case of an operation corpus (`pin_ops.mjs`), as the
/// runtime answers it; `engine` forces every pattern onto the ECMAScript engine.
pub fn ops_cases(path: &str, engine: bool) -> Vec<String> {
    run_script("ops_cases.py", path, engine.then_some("engine"))
}

/// How many operations a case of an operation corpus runs (one line each).
pub fn ops_of(case: &str) -> usize {
    let (_, rest) = case.split_once("\"ops\": [").unwrap();
    rest.split_once(']').unwrap().0.matches('"').count() / 2
}

fn run_script(name: &str, path: &str, mode: Option<&str>) -> Vec<String> {
    let dir = runtime_dir();
    let script = format!("{}/tests/dr_support/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut command = Command::new(python());
    command.args(["-I", &script, dir.to_str().unwrap(), path]);
    if let Some(mode) = mode {
        command.arg(mode);
    }
    let out = command.output().expect("CRABPOT_PYTHON runs");
    finish(&dir, out)
        .unwrap_or_else(|stderr| panic!("exec_cases.py failed:\n{stderr}"))
        .lines()
        .map(str::to_string)
        .collect()
}

/// The case lines of a corpus file (one case per line, between the `[` and `]` lines), without
/// their trailing commas.
pub fn case_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| line.trim_end_matches(','))
        .collect()
}

/// Whether a case line is marked `"expect": "refused"`.
pub fn expects_refused(case: &str) -> bool {
    case.contains("\"expect\": \"refused\"")
}

/// How many lines a case prints: one per subject of its `"seq"`, else one. (The subjects hold no
/// quote character, so the quotes of the list pair up.)
pub fn lines_of(case: &str) -> usize {
    match case.split_once("\"seq\": [") {
        None => 1,
        Some((_, rest)) => rest.split_once(']').unwrap().0.matches('"').count() / 2,
    }
}

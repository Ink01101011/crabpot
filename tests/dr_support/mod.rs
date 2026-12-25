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

/// J105-RTS: `CRABPOT_TEST_LAYOUT=split` runs these tests against the shipped split layout (the core
/// and each lazy submodule as `--emit-runtime` writes them, stripped) instead of `runtime_single()`.
pub fn split_layout() -> bool {
    std::env::var("CRABPOT_TEST_LAYOUT").is_ok_and(|v| v == "split")
}

/// A fresh directory holding `crabpot::runtime_single()` as `_crabpot_runtime.py`, or under
/// `CRABPOT_TEST_LAYOUT=split` the top-level core `_crabpot_runtime.py` and its submodules beside it.
fn runtime_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dr-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    if split_layout() {
        let host = crabpot::Host::default();
        for (file, text) in
            crabpot::runtime_files("_crabpot_runtime", Some("_crabpot_runtime"), &host)
        {
            std::fs::write(dir.join(file), text).unwrap();
        }
    } else {
        std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    }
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
    rt_in(code, runtime_dir())
}

/// J105-RTS: `rt` with `runtime_single()` whatever `CRABPOT_TEST_LAYOUT` says, for a test that replaces a
/// runtime global through `rt` (`rt._JS_RE_STACK_CAP = 600`): split, the submodule reads its own global.
pub fn rt_single(code: &str) -> Result<String, String> {
    let dir = runtime_dir();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    for (name, _) in crabpot::RUNTIME_SUBMODULES {
        let _ = std::fs::remove_file(dir.join(format!("{name}.py")));
    }
    rt_in(code, dir)
}

fn rt_in(code: &str, dir: PathBuf) -> Result<String, String> {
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

/// DR19: the same, forced onto the engine, with the memoization mode set (`--memo <mode>`; 0 off, 2
/// always). With `scope` it prints, in place of the answers, one line per case: `1` when the case's
/// pattern is in memoization scope on the engine, `0` when it is not, `-` when it does not compile.
pub fn exec_cases_memo(path: &str, mode: u8, scope: bool) -> Vec<String> {
    let mode = mode.to_string();
    let mut args = vec!["engine", "--memo", mode.as_str()];
    if scope {
        args.push("--scope");
    }
    run_script_args("exec_cases.py", path, &args)
}

/// J105-TST: the corpus on the engine in memoization mode 1 (the default), failing once Python has used
/// `seconds` of CPU time.
pub fn exec_cases_cpu(path: &str, seconds: u32) -> Vec<String> {
    let args = ["engine", "--memo", "1", "--cpu", &seconds.to_string()];
    run_script_args("exec_cases.py", path, &args)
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
    run_script_args(name, path, mode.as_slice())
}

fn run_script_args(name: &str, path: &str, args: &[&str]) -> Vec<String> {
    let dir = runtime_dir();
    let script = format!("{}/tests/dr_support/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut command = Command::new(python());
    command.args(["-I", &script, dir.to_str().unwrap(), path]);
    command.args(args);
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

/// How many lines a case prints: one per subject of its `"seq"`, else one. The array is read as
/// JSON: a subject may hold `]`, `[`, `,` or an escaped quote.
pub fn lines_of(case: &str) -> usize {
    let Some((_, rest)) = case.split_once("\"seq\": [") else {
        return 1;
    };
    let (mut count, mut in_string, mut escaped) = (0, false, false);
    for c in rest.chars() {
        if in_string {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
        } else if c == '"' {
            in_string = true;
            count += 1;
        } else if c == ']' {
            return count;
        }
    }
    panic!("an unterminated \"seq\" array: {case}")
}

/// The string value of `key` in a corpus case line (`"p"`, `"f"`, `"op"`, ...), decoded as JSON, or
/// `None` if the case has no such key or its value holds a lone surrogate (a Rust string cannot).
/// `\u` escapes of a surrogate pair are joined.
pub fn json_field(case: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\": \"");
    let start = if case.starts_with(&format!("{{{marker}")) {
        1 + marker.len()
    } else {
        // a later key, never one inside a string: keys follow `, `
        case.find(&format!(", {marker}"))? + 2 + marker.len()
    };
    let mut out = String::new();
    let mut chars = case[start..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                'u' => {
                    let unit = |chars: &mut std::str::Chars| {
                        u32::from_str_radix(&chars.take(4).collect::<String>(), 16).unwrap()
                    };
                    let high = unit(&mut chars);
                    let code = if (0xD800..0xDC00).contains(&high) {
                        let mut ahead = chars.clone();
                        if (ahead.next(), ahead.next()) != (Some('\\'), Some('u')) {
                            return None;
                        }
                        let low = unit(&mut ahead);
                        if !(0xDC00..0xE000).contains(&low) {
                            return None;
                        }
                        chars = ahead;
                        0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
                    } else {
                        high
                    };
                    out.push(char::from_u32(code)?);
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

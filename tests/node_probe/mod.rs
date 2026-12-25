//! Shared by the tests that compile a module, run it under Python and hold it to Node's answers,
//! some of them again over a mutated copy (to show the test goes red).

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string())
}

/// `source` compiled as module `name`, its runtime beside it.
pub fn compile(name: &str, source: &str) -> crabpot::Compiled {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    crabpot::compile_modules(&[(&format!("src/{name}.ts"), source)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}\n{source}", lines.join("\n")))
        .remove(0)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// What `script` printed with `pkg` (this runtime, and `code` as `pkg.m`) on its path, or
/// `raised: <last line of stderr>`.
pub fn run(test: &str, runtime: &str, code: &str, script: &str) -> String {
    let dir = scratch(test);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(package.join("_crabpot_runtime.py"), runtime).unwrap();
    std::fs::write(package.join("m.py"), code).unwrap();
    let out = run_python(script, &dir);
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

fn run_python(script: &str, dir: &Path) -> String {
    let python = python();
    let script = format!("import sys\nsys.path.insert(0, sys.argv[1])\n{script}");
    let run = Command::new(&python)
        .args(["-c", &script])
        .arg(dir)
        .output()
        .unwrap_or_else(|err| panic!("cannot run {python}: {err} (set CRABPOT_PYTHON)"));
    if !run.status.success() {
        let err = String::from_utf8_lossy(&run.stderr).to_string();
        return format!("raised: {}", err.trim_end().lines().last().unwrap_or(""));
    }
    String::from_utf8(run.stdout)
        .unwrap()
        .trim_end()
        .to_string()
}

/// `text` with its one `from` (or its first, of several) replaced; a site that moved fails here.
pub fn mutated(text: &str, from: &str, to: &str) -> String {
    assert!(
        text.contains(from),
        "the mutation site moved: `{from}` not in:\n{text}"
    );
    text.replacen(from, to, 1)
}

/// `m.probe()` as `JSON.stringify` writes it, non-ASCII code units escaped, then `m.fuzz(3000)`.
pub const PROBE_AND_FUZZ: &str = r#"
from pkg import _crabpot_runtime as r, m
out = r._js_json_stringify(m.probe())
print(''.join(c if ord(c) < 0x7F else '\\u%04x' % ord(c) for c in r._js_code_units(out)))
print(m.fuzz(3000))
"#;

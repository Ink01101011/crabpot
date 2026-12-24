//! J105-GF3. `throw <any value>` is caught as Node does: `_js_throw` carries a value that is no Error in a
//! `_JsThrownValue`, `_js_catch` hands back the value itself. `tests/fixtures/gf3/` holds Node v26.13.0's answers.
mod b3_support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gf3")
}

fn read(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap()
}

/// Compiles `files` (the entry first) in one run; the module `pkg.main` then runs with `args`.
fn python(name: &str, files: &[(&str, &str)], args: &[&str]) -> Output {
    let dir = std::env::temp_dir().join(format!("crabpot-gf3-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (path, text) in files {
        std::fs::write(dir.join(path), text).unwrap();
    }
    let compiled = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .args(files.iter().map(|(path, _)| *path))
        .args(["--out-dir", "pkg"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&compiled.stderr);
    assert!(compiled.status.success(), "{name}: {stderr}");
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let out = Command::new(python)
        .args(args)
        .current_dir(&dir)
        .output()
        .unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    out
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn a_thrown_value_is_caught_as_node_does() {
    for (name, files) in [
        (
            "caught",
            vec![("main.ts", read("caught.ts")), ("b.ts", read("b.ts"))],
        ),
        ("async", vec![("main.ts", read("async.ts"))]),
    ] {
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let out = python(name, &files, &["-m", "pkg.main"]);
        assert!(out.status.success(), "{name}: {}", text(&out.stderr));
        assert_eq!(text(&out.stdout), read(&format!("{name}.out")), "{name}");
    }
}

/// Uncaught, stderr ends as it does for an Error: a blank line, then the line Node prints for the value; status 1.
#[test]
fn an_uncaught_value_ends_the_program_as_node_does() {
    let mut seen = 0;
    for file in std::fs::read_dir(fixtures().join("uncaught")).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|e| e != "mjs") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let node = read(&format!("uncaught/{name}.node.txt"));
        let source = std::fs::read_to_string(&path).unwrap();
        let out = python(&name, &[("main.mjs", &source)], &["-m", "pkg.main"]);
        let err = text(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        assert!(node.starts_with("exit 1\n"), "{name}");
        let (_, last) = err.trim_end().rsplit_once("\n\n").expect(&name);
        assert!(!last.contains('\n'), "{name}: {err}");
        assert!(node.lines().any(|l| l == last), "{name}: {last:?}\n{node}");
        seen += 1;
    }
    assert_eq!(seen, 11);
}

/// What docs/compiler/subset.md tells a Python caller.
#[test]
fn a_python_caller_reads_the_value() {
    let main = "export function f(v: any): any { throw v; }\nexport async function g(v: any): Promise<any> { throw v; }\n";
    let caller = "
from pkg import main as m
try:
    from pkg import _crabpot_runtime as runtime
except ImportError:
    runtime = m
try:
    m.f({'status': 404})
except runtime._JsThrownValue as error:
    print(error.value['status'] + 1, error)
try:
    m.g('late').result()
except runtime.JsRejected as error:
    print(error.reason)
";
    // Alone, the module holds the runtime; imported by another, the two share the split one.
    let user = "import { f } from './main.js';\nexport const g = f;\n";
    for files in [
        vec![("main.ts", main)],
        vec![("main.ts", main), ("user.ts", user)],
    ] {
        let out = python("caller", &files, &["-c", caller]);
        assert_eq!(
            text(&out.stdout),
            "405 { status: 404 }\nlate\n",
            "{}",
            text(&out.stderr)
        );
    }
}

/// The output reads `None` as "nothing was caught": a caught `null` stops the program, no `catch` takes it. Uncaught
/// (the fixture `null`) or as a promise's reason it is Node's.
#[test]
fn a_caught_null_stops_loudly() {
    for (name, body) in [
        (
            "bound",
            "try { throw null; } catch (e) { return String(e); }",
        ),
        ("unbound", "try { throw null; } catch { return 'c'; }"),
        (
            "outer",
            "try { try { throw null; } catch (e) { return 'c'; } } catch (e) { return 'o'; }",
        ),
    ] {
        let main = format!("export function probe(): string {{ {body} }}\n");
        let err =
            b3_support::try_run(name, &[("src/main.ts", main.as_str())], "main").expect_err(name);
        assert!(
            err.contains("crabpot: catching a thrown null is outside the subset"),
            "{name}: {err}"
        );
    }
}

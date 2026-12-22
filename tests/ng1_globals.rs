//! J105-NG1 (C12c): the Node globals `process`, `navigator`, `console` (with `util.inspect` and `util.format`,
//! `_inspect.py`), `global`, `self`, `escape`, `unescape`, `crypto.randomUUID` and `new WeakSet(iterable)`. The
//! dictionary proofs compare answers; what a program prints is pinned here: each fixture's Node v26.13.0 stdout
//! and stderr are the `.node.*.txt` files beside it, recorded with the environment `run` gives Python.
use std::process::Command;

const INSPECT: &str = include_str!("fixtures/ng1/inspect.ts");
const INSPECT_OUT: &str = include_str!("fixtures/ng1/inspect.node.stdout.txt");
const INSPECT_ERR: &str = include_str!("fixtures/ng1/inspect.node.stderr.txt");
const COLOR: &str = include_str!("fixtures/ng1/inspect_color.ts");
const COLOR_OUT: &str = include_str!("fixtures/ng1/inspect_color.node.stdout.txt");
const COLOR_ERR: &str = include_str!("fixtures/ng1/inspect_color.node.stderr.txt");
const GLOBALS: &str = include_str!("fixtures/ng1/globals.ts");
const GLOBALS_OUT: &str = include_str!("fixtures/ng1/globals.node.stdout.txt");
const GLOBALS_ERR: &str = include_str!("fixtures/ng1/globals.node.stderr.txt");

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

/// Compiles `source`, runs its `probe()` on `CRABPOT_PYTHON` in the fixtures' environment (no other variable, so
/// no color unless `color`) and returns (stdout, stderr, success).
fn run(name: &str, source: &str, color: bool) -> (String, String, bool) {
    let path = format!("src/{name}.ts");
    let modules = crabpot::compile_modules(&[(path.as_str(), source)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-ng1-{name}-{}", std::process::id()));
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
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let mut command = Command::new(python);
    command
        .current_dir(&dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", "/tmp/ng1home")
        .env("LANG", "en_US.UTF-8")
        .env("NG1_PRESET_A", "1")
        .env("NG1_PRESET_B", "2")
        .args([
            "-c",
            &format!("from pkg.{} import probe; probe()", modules[0].py_module),
        ]);
    if color {
        command.env("FORCE_COLOR", "1");
    }
    let out = command.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.success(),
    )
}

fn assert_prints(name: &str, source: &str, color: bool, stdout: &str, stderr: &str) {
    let (out, err, ok) = run(name, source, color);
    assert!(ok, "{err}");
    assert_eq!(out, stdout);
    assert_eq!(err, stderr);
}

#[test]
fn inspect_and_format_print_what_node_prints() {
    assert_prints("inspect", INSPECT, false, INSPECT_OUT, INSPECT_ERR);
}

#[test]
fn inspect_in_color_prints_what_node_prints() {
    assert_prints("color", COLOR, true, COLOR_OUT, COLOR_ERR);
}

#[test]
fn the_host_globals_answer_as_node() {
    assert_prints("globals", GLOBALS, false, GLOBALS_OUT, GLOBALS_ERR);
}

/// What the subset does not reproduce exactly stops at run time, before that call prints anything.
#[test]
fn what_is_not_reproduced_is_refused_at_run_time() {
    for (i, (call, color)) in [
        ("console.log(() => 1)", false),
        ("console.log({ f: () => 1 })", false),
        ("console.error(new Error('x'))", false),
        (
            "console.log(['\u{4e2d}', 'a', 'b', 'c', 'd', 'e', 'f'])",
            false,
        ),
        ("console.log([process.env])", true),
        ("console.dir([1], { showHidden: true })", false),
        ("console.log('%s', process)", false),
        ("process.emitWarning('w')", false),
        ("console.log(process.stdout.write('x'))", false),
        ("console.log(navigator.locks)", false),
    ]
    .iter()
    .enumerate()
    {
        let source = format!("export function probe(): void {{ {call}; }}\n");
        let (out, err, ok) = run(&format!("loud{i}"), &source, *color);
        assert!(!ok, "{call}: printed {out:?}");
        assert!(out.is_empty(), "{call}: {out:?}");
        assert!(err.contains("is outside the subset"), "{call}: {err}");
    }
}

/// A member of `process` the core does not model is refused where it is written. (J105-NGX: `argv` / `exitCode`
/// by mode and `versions` / `release` pinned are modelled now, `ngx_findings`.)
#[test]
fn an_unmodelled_process_member_is_refused_at_compile_time() {
    for (member, column) in [("cwd", 10), ("execPath", 10), ("hrtime", 10)] {
        let source = format!("export function f(): unknown {{\n  return process.{member};\n}}\n");
        match crabpot::compile(&source, "t.ts", &options()) {
            Ok(_) => panic!("process.{member} compiled"),
            Err(lines) => assert_eq!(
                lines,
                [format!(
                    "t.ts:2:{column}: unsupported global process: process"
                )]
            ),
        }
    }
}

#[test]
fn the_core_loads_node_and_inspect_only_when_a_program_needs_them() {
    // `_node.py` (the host objects) and `_inspect.py` (util.inspect) are lazy submodules: printing primitives and
    // a WeakSet load neither; reading process.env loads `_node` only; printing an object loads `_inspect` only.
    let sources = [
        (
            "src/prims.ts",
            "export function probe(): void { console.log('a', 1, true, null); console.error(-0); }",
        ),
        (
            "src/env.ts",
            "export function probe(): void { console.log(typeof process.env.NG1_PRESET_A, escape('a b')); }",
        ),
        (
            "src/obj.ts",
            "export function probe(): void { console.log({ a: [1, 'x'] }); }",
        ),
    ];
    let modules = crabpot::compile_modules(&sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-ng1-lazy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(package.join("_crabpot_runtime.py"))
        .status()
        .unwrap();
    assert!(status.success());
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let mut seen = String::new();
    for module in &modules {
        let script = format!(
            "import sys\nfrom pkg.{0} import probe\nprobe()\n\
             print([m for m in ('pkg._node', 'pkg._inspect') if m in sys.modules])",
            module.py_module
        );
        let out = Command::new(&python)
            .current_dir(&dir)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("NG1_PRESET_A", "1")
            .args(["-c", &script])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        seen.push_str(&String::from_utf8(out.stdout).unwrap());
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        seen,
        "a 1 true null\n[]\nstring a%20b\n['pkg._node']\n{ a: [ 1, 'x' ] }\n['pkg._inspect']\n"
    );
}

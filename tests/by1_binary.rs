//! J105-BY1 (C12a): Buffer, Uint8Array.fromBase64 / toBase64, TextEncoder and TextDecoder print what Node v26.13.0
//! prints. Each fixture under `tests/fixtures/by1/` prints strings only (`console.log`), so its bytes compare with
//! the `.node.stdout.txt` recorded beside it. Every Python the environment names runs it (`CRABPOT_PYTHON`, and
//! `CRABPOT_FLOOR_PYTHON` / `CRABPOT_B3_PYTHON` when set: 3.11, 3.12 and 3.15 give the same bytes), with the runtime
//! as one file and as the core with its submodules beside it, where `_binary.py` loads only when a value needs it.
use std::process::Command;

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

fn pythons() -> Vec<String> {
    let mut out = vec![std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())];
    for var in ["CRABPOT_FLOOR_PYTHON", "CRABPOT_B3_PYTHON"] {
        if let Ok(p) = std::env::var(var)
            && !out.contains(&p)
        {
            out.push(p);
        }
    }
    out
}

/// Compiles `source` as `src/<name>.ts` (and `extra`, more `(path, source)` modules) into a package, the runtime
/// written `split` (core and submodules) or as one file, and runs `script` (which imports `pkg.<name>`) in `python`.
/// Answers (stdout, stderr, success).
fn run(
    name: &str,
    source: &str,
    extra: &[(&str, &str)],
    split: bool,
    python: &str,
    script: &str,
) -> (String, String, bool) {
    let path = format!("src/{name}.ts");
    let mut sources = vec![(path.as_str(), source)];
    sources.extend_from_slice(extra);
    let modules = crabpot::compile_modules(&sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    // J105-BY1: the tests run in parallel threads, and two of them compile the same fixture, so each run has its own
    // directory (a name from the process id alone made the second `remove_dir_all` fail).
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "crabpot-by1-{name}-{split}-{}-{}",
        std::process::id(),
        RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    if split {
        std::fs::write(package.join("_crabpot_runtime.py"), crabpot::RUNTIME).unwrap();
        for (sub, text) in crabpot::RUNTIME_SUBMODULES {
            std::fs::write(
                package.join(format!("{sub}.py")),
                crabpot::runtime_submodule(text, "._crabpot_runtime"),
            )
            .unwrap();
        }
    } else {
        std::fs::write(
            package.join("_crabpot_runtime.py"),
            crabpot::runtime_single(),
        )
        .unwrap();
    }
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let out = Command::new(python)
        .current_dir(&dir)
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.success(),
    )
}

fn prints_what_node_prints(name: &str, source: &str, node: &str) {
    let script =
        format!("import sys; sys.path.insert(0, '.'); from pkg.{name} import probe; probe()");
    for python in pythons() {
        for split in [false, true] {
            let (stdout, stderr, ok) = run(name, source, &[], split, &python, &script);
            assert!(ok, "{python} split={split}:\n{stderr}");
            assert_eq!(stdout, node, "{python} split={split}");
        }
    }
}

#[test]
fn buffer_prints_what_node_prints() {
    prints_what_node_prints(
        "buffer",
        include_str!("fixtures/by1/buffer.ts"),
        include_str!("fixtures/by1/buffer.node.stdout.txt"),
    );
}

#[test]
fn base64_and_text_coding_print_what_node_prints() {
    prints_what_node_prints(
        "base64",
        include_str!("fixtures/by1/base64.ts"),
        include_str!("fixtures/by1/base64.node.stdout.txt"),
    );
}

/// A seeded fuzz of every coding both ways (`J105-BY1-scripts/gen_fuzz.py`).
#[test]
fn a_seeded_fuzz_of_the_codings_prints_what_node_prints() {
    prints_what_node_prints(
        "fuzz",
        include_str!("fixtures/by1/fuzz.ts"),
        include_str!("fixtures/by1/fuzz.node.stdout.txt"),
    );
}

/// A program that names `Buffer` loads `_binary`; one that names nothing binary never does.
#[test]
fn buffer_loads_binary_only_for_a_module_that_needs_it() {
    let script = "import sys; sys.path.insert(0, '.')\nimport pkg._crabpot_runtime, pkg.plain as p\nprint(p.probe(), 'pkg._binary' in sys.modules)\nimport pkg.buffer\nprint('pkg._binary' in sys.modules)\n";
    let python = pythons().remove(0);
    let (stdout, stderr, ok) = run(
        "buffer",
        include_str!("fixtures/by1/buffer.ts"),
        &[(
            "src/plain.ts",
            "export function probe(): number[] {\n  return [1, 2].slice(1);\n}\n",
        )],
        true,
        &python,
        script,
    );
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "[2] False\nTrue\n");
}

/// J105-BYX (J105-BYR B2, B3, m1, m2): `Buffer` / `Uint8Array` read as values answer their statics (an alias calls
/// them; a typed array's `from` read unbound throws V8's TypeError), `buf.fill` reads its arguments as lib/buffer.js
/// `_fill` does (a string in its encoding, a view repeated, offset and end validated), and a TextDecoder label outside
/// WHATWG's table is Node's ERR_ENCODING_NOT_SUPPORTED. At J105-BY1 (`446e460`) the statics read `undefined`, a
/// string or a Buffer filled zeros, and the label and the empty fill were refused.
#[test]
fn byx_statics_fill_and_labels_print_what_node_prints() {
    prints_what_node_prints(
        "byx",
        include_str!("fixtures/by1/byx.ts"),
        include_str!("fixtures/by1/byx.node.stdout.txt"),
    );
}

/// J105-BYX (J105-BYR B4): a host's Buffer (a `bytearray` from its `Buffer.concat` adapter) reads
/// `toString(encoding, start, end)` with lib/buffer.js's range rules, as a `_binary` Buffer does. At J105-BY1
/// (`446e460`) the range was dropped and the whole buffer answered.
#[test]
fn a_host_buffer_reads_to_string_ranges() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/by1/host");
    let host =
        crabpot::Host::load(&fixtures.join("crabpot.toml")).unwrap_or_else(|e| panic!("{e}"));
    let hosted = crabpot::Options {
        host: std::sync::Arc::new(host),
        ..options()
    };
    let source = include_str!("fixtures/by1/host/ranges.ts");
    let modules = crabpot::compile_modules(&[("src/ranges.ts", source)], &hosted)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let node = include_str!("fixtures/by1/host/ranges.node.stdout.txt");
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    for python in pythons() {
        let dir = std::env::temp_dir().join(format!(
            "crabpot-by1-host-{}-{}",
            std::process::id(),
            RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let package = dir.join("pkg");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(package.join("__init__.py"), "").unwrap();
        std::fs::write(package.join("_crabpot_runtime.py"), crabpot::RUNTIME).unwrap();
        for (sub, text) in crabpot::RUNTIME_SUBMODULES {
            std::fs::write(
                package.join(format!("{sub}.py")),
                crabpot::runtime_submodule(text, "._crabpot_runtime"),
            )
            .unwrap();
        }
        std::fs::copy(
            fixtures.join("adapters.py"),
            package.join("_crabpot_adapters.py"),
        )
        .unwrap();
        for module in &modules {
            std::fs::write(
                package.join(format!("{}.py", module.py_module)),
                &module.code,
            )
            .unwrap();
        }
        let out = Command::new(&python)
            .current_dir(&dir)
            .args([
                "-I",
                "-c",
                "import sys; sys.path.insert(0, '.'); from pkg.ranges import probe; probe()",
            ])
            .output()
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            out.status.success(),
            "{python}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8(out.stdout).unwrap(), node, "{python}");
    }
}

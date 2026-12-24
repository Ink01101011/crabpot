//! ADLC B3 (#27): shared by the `tests/b3_*.rs` probes (`mod b3_support;`). A probe is a fixture
//! under `tests/fixtures/b3/` whose exported `probe()` returns a JSON string; the pinned Node
//! 26.13.0 answer is the `.node.txt` file beside it (`node` run on the fixture as written).
#![allow(dead_code)]
use std::process::Command;

pub fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

/// Compiles `sources` (`(path, text)` pairs) twice and requires the same bytes, writes the
/// modules and the runtime to a fresh package, runs `from pkg.<entry> import probe; print(probe())`
/// on `CRABPOT_PYTHON`, and returns Python's stdout, or `Err` with its stderr when it fails.
pub fn try_run(name: &str, sources: &[(&str, &str)], entry: &str) -> Result<String, String> {
    try_run_entry(name, sources, entry, "probe")
}

/// `try_run`, calling the exported function `function` (not `probe`) of module `entry`.
pub fn try_run_entry(
    name: &str,
    sources: &[(&str, &str)],
    entry: &str,
    function: &str,
) -> Result<String, String> {
    // J105-RTS: `CRABPOT_TEST_LAYOUT=split` runs every probe in the shipped split layout.
    let split = std::env::var("CRABPOT_TEST_LAYOUT").is_ok_and(|v| v == "split");
    try_run_in(
        name,
        sources,
        entry,
        function,
        if split { "split" } else { "single" },
    )
}

/// J105-RTS: `try_run` with `runtime_single()`, whatever `CRABPOT_TEST_LAYOUT` says.
pub fn try_run_single(name: &str, sources: &[(&str, &str)], entry: &str) -> Result<String, String> {
    try_run_in(name, sources, entry, "probe", "single")
}

/// J105-RFX (RFR M3a): `try_run` in the shipped split layout: the core and each lazy submodule as
/// `--emit-runtime` writes them (`crabpot::runtime_files`), so a name a submodule forgets to import
/// fails here as it fails for a user, where `runtime_single()` would hide it.
pub fn try_run_split(name: &str, sources: &[(&str, &str)], entry: &str) -> Result<String, String> {
    try_run_in(name, sources, entry, "probe", "split")
}

/// J105-EV3: `try_run` of one file with the runtime inside it, as `crabpot main.ts -o main.py` writes it: a class
/// of the program and one of the runtime have the same `__module__` and the same globals there.
pub fn try_run_inlined(
    name: &str,
    sources: &[(&str, &str)],
    entry: &str,
) -> Result<String, String> {
    assert_eq!(sources.len(), 1, "an inlined file is one module");
    try_run_in(name, sources, entry, "probe", "inlined")
}

fn try_run_in(
    name: &str,
    sources: &[(&str, &str)],
    entry: &str,
    function: &str,
    layout: &str,
) -> Result<String, String> {
    let mut options = options();
    if layout == "inlined" {
        options.runtime_module = None;
    }
    let modules = crabpot::compile_modules(sources, &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = crabpot::compile_modules(sources, &options).unwrap();
    // J105-RTS: a counter too, as two tests of one file may run one probe name in one layout at once.
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "crabpot-b3-{name}-{layout}-{}-{next}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    if layout == "split" {
        let host = crabpot::Host::default();
        for (file, text) in
            crabpot::runtime_files("_crabpot_runtime", Some("._crabpot_runtime"), &host)
        {
            std::fs::write(package.join(file), text).unwrap();
        }
    } else if layout == "single" {
        std::fs::write(
            package.join("_crabpot_runtime.py"),
            crabpot::runtime_single(),
        )
        .unwrap();
    }
    for (module, repeated) in modules.iter().zip(&again) {
        assert_eq!(
            module.code, repeated.code,
            "non-deterministic {}",
            module.path
        );
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
        // ADLC DR (#48, DR20.3): the function source sidecar, beside its module.
        if let Some(sidecar) = &module.sidecar {
            std::fs::write(
                package.join(
                    std::path::Path::new(&module.sidecar_file)
                        .file_name()
                        .unwrap(),
                ),
                sidecar,
            )
            .unwrap();
        }
    }
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args([
            "-c",
            // J105-AS1 (Q-P6-1 (B)): an async function answers a `JsPromise`; the caller drives it.
            &format!(
                "from pkg.{entry} import {function}\nv = {function}()\nprint(v.result() if type(v).__name__ == '_JsPromise' else v)"
            ),
        ])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// `try_run`, failing the test with Python's stderr when it raises.
pub fn run(name: &str, sources: &[(&str, &str)], entry: &str) -> String {
    try_run(name, sources, entry).unwrap_or_else(|stderr| panic!("{stderr}"))
}

/// Requires that `sources` are refused with a diagnostic line containing `expected`.
pub fn refused(sources: &[(&str, &str)], expected: &str) {
    match crabpot::compile_modules(sources, &options()) {
        Ok(_) => panic!("compiled, not refused: {expected}"),
        Err(lines) => assert!(
            lines.iter().any(|l| l.contains(expected)),
            "expected {expected:?} in {lines:?}"
        ),
    }
}

//! J105-MYC2: the compiled leg of a test. The generated modules are built with mypyc and the runtime stays
//! interpreted, as it ships: crabpot's runtime is not a program mypyc compiles.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The `mypyc` of `CRABPOT_MYPYC` (its Python is `CRABPOT_PYTHON`'s version); `None`: the leg is skipped.
pub fn mypyc() -> Option<String> {
    let found = std::env::var("CRABPOT_MYPYC").ok();
    if found.is_none() {
        eprintln!(
            "CRABPOT_MYPYC not set (the path of a mypyc of CRABPOT_PYTHON's version): the compiled leg is skipped"
        );
    }
    found
}

/// Build `<dir>/pkg/<module>.py` of every module in place. An extension beside its `.py` is what Python
/// imports, so the leg cannot pass on the interpreted modules.
pub fn build(mypyc: &str, dir: &Path, modules: &[&str]) {
    let ini = "[mypy]\nignore_missing_imports = True\nfollow_imports = silent\ndisable_error_code = annotation-unchecked\n";
    std::fs::write(dir.join("mypy.ini"), ini).unwrap();
    let build = Command::new(mypyc)
        .args(modules.iter().map(|m| format!("pkg/{m}.py")))
        .env("MYPYPATH", dir)
        .env("MYPYC_OPT_LEVEL", "0")
        .current_dir(dir)
        .output()
        .expect("mypyc");
    assert!(
        build.status.success(),
        "mypyc failed:\n{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let built: Vec<String> = std::fs::read_dir(dir.join("pkg"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".so") || name.ends_with(".pyd"))
        .collect();
    for module in modules {
        assert!(
            built
                .iter()
                .any(|name| name.split('.').next() == Some(module)),
            "no extension of {module}: {built:?}"
        );
    }
    assert!(
        !built
            .iter()
            .any(|name| name.starts_with("_crabpot_runtime")),
        "the runtime is interpreted, as it ships: {built:?}"
    );
}

#[allow(dead_code)]
pub fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

#[allow(dead_code)]
pub fn ok(what: &str, out: Output) -> String {
    assert!(
        out.status.success(),
        "{what} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// `<dir>/crabpot_runtime` as the wheel holds it, and `<dir>/pkg`, the modules of
/// `fixtures/<fixture>` in package mode.
#[allow(dead_code)] // each test file compiles this module for itself
pub fn package(name: &str, fixture: &str, modules: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = Command::new(python())
        .arg("-I")
        .arg(root.join("scripts/build-runtime-package.py"))
        .arg("--outdir")
        .arg(&dir)
        .output();
    ok("the runtime package", build.unwrap());
    let unzip = "import glob, sys, zipfile\nzipfile.ZipFile(glob.glob(sys.argv[1] + '/*.whl')[0]).extractall(sys.argv[1])";
    let unzip = Command::new(python())
        .args(["-I", "-c", unzip])
        .arg(&dir)
        .output();
    ok("unzip", unzip.unwrap());
    let src = root.join("tests/fixtures").join(fixture);
    let compile = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .args(modules.iter().map(|m| src.join(format!("{m}.ts"))))
        .args(["--runtime-module", "crabpot_runtime", "--package-root"])
        .arg(&src)
        .arg("--out-dir")
        .arg(dir.join("pkg"))
        .output();
    ok("crabpot", compile.unwrap());
    if !dir.join("pkg/__init__.py").exists() {
        std::fs::write(dir.join("pkg/__init__.py"), "").unwrap();
    }
    dir
}

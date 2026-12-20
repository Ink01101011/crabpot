//! J105-HP1 (crabpot #4): the runtime as its own Python distribution, `crabpot-runtime`.
//! Row 1: the package builds offline (standard library only) and carries crabpot's version and the
//! sha256 of `crabpot::RUNTIME`.
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Builds the wheel and sdist into `out` (with `SOURCE_DATE_EPOCH` when given), returning stdout.
pub fn build(out: &Path, epoch: Option<&str>) -> String {
    let mut cmd = Command::new(python());
    cmd.arg("-I")
        .arg(root().join("scripts/build-runtime-package.py"))
        .arg("--outdir")
        .arg(out);
    match epoch {
        Some(e) => cmd.env("SOURCE_DATE_EPOCH", e),
        None => cmd.env_remove("SOURCE_DATE_EPOCH"),
    };
    let run = cmd.output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap()
}

/// The text of `crabpot_runtime/__init__.py` inside the wheel in `dir`.
pub fn wheel_module(dir: &Path) -> String {
    let wheel = dir.join(format!(
        "crabpot_runtime-{}-py3-none-any.whl",
        env!("CARGO_PKG_VERSION")
    ));
    let script = "import sys, zipfile\nz = zipfile.ZipFile(sys.argv[1])\nsys.stdout.write(z.read('crabpot_runtime/__init__.py').decode())\n";
    let run = Command::new(python())
        .args(["-I", "-c", script])
        .arg(&wheel)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap()
}

#[test]
fn the_wheel_carries_crabpots_version_and_the_runtime_sha256() {
    let dir = scratch("pkg-version");
    build(&dir, Some("1700000000"));
    let module = wheel_module(&dir);
    let sha = format!("{:x}", Sha256::digest(crabpot::RUNTIME.as_bytes()));
    // The module is the runtime verbatim, then the two names the import-time check reads.
    assert!(
        module.starts_with(crabpot::RUNTIME),
        "the module must begin with RUNTIME byte for byte"
    );
    let footer = &module[crabpot::RUNTIME.len()..];
    assert_eq!(
        footer,
        format!(
            "\n\n__version__ = \"{}\"\nRUNTIME_SHA256 = \"{sha}\"\n",
            env!("CARGO_PKG_VERSION")
        )
    );
    // The metadata names the distribution `crabpot-runtime` at crabpot's version.
    let script = "import sys, zipfile\nz = zipfile.ZipFile(sys.argv[1])\nsys.stdout.write(z.read('crabpot_runtime-%s.dist-info/METADATA' % sys.argv[2]).decode())\n";
    let wheel = dir.join(format!(
        "crabpot_runtime-{}-py3-none-any.whl",
        env!("CARGO_PKG_VERSION")
    ));
    let run = Command::new(python())
        .args(["-I", "-c", script])
        .arg(&wheel)
        .arg(env!("CARGO_PKG_VERSION"))
        .output()
        .unwrap();
    let metadata = String::from_utf8(run.stdout).unwrap();
    assert!(metadata.contains("\nName: crabpot-runtime\n"), "{metadata}");
    assert!(
        metadata.contains(&format!("\nVersion: {}\n", env!("CARGO_PKG_VERSION"))),
        "{metadata}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_package_module_imports_and_exports_the_runtime() {
    let dir = scratch("pkg-import");
    build(&dir, Some("1700000000"));
    let wheel = dir.join(format!(
        "crabpot_runtime-{}-py3-none-any.whl",
        env!("CARGO_PKG_VERSION")
    ));
    // A wheel is importable as it is (zipimport): the offline install this unit's gates use is an unzip.
    let run = Command::new(python())
        .args(["-I", "-c"])
        .arg("import sys; sys.path.insert(0, sys.argv[1]); import crabpot_runtime as r; print(r.__version__, r.RUNTIME_SHA256, hasattr(r, '_js_regexp_new'))")
        .arg(&wheel)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let out = String::from_utf8(run.stdout).unwrap();
    let sha = format!("{:x}", Sha256::digest(crabpot::RUNTIME.as_bytes()));
    assert_eq!(
        out.trim(),
        format!("{} {sha} True", env!("CARGO_PKG_VERSION"))
    );
    std::fs::remove_dir_all(dir).unwrap();
}

//! J105-HP1 (crabpot #4): the runtime as its own Python distribution, `crabpot-runtime`.
//! Row 1: the package builds offline (standard library only) and carries crabpot's version and the
//! sha256 of the runtime (`crabpot::runtime_sha256`: the core, then each submodule, J105-HP3).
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
    wheel_file(dir, "crabpot_runtime/__init__.py")
}

/// J105-HP3: one file of the wheel, as text.
pub fn wheel_file(dir: &Path, name: &str) -> String {
    let wheel = dir.join(format!(
        "crabpot_runtime-{}-py3-none-any.whl",
        env!("CARGO_PKG_VERSION")
    ));
    let script = "import sys, zipfile\nz = zipfile.ZipFile(sys.argv[1])\nsys.stdout.write(z.read(sys.argv[2]).decode())\n";
    let run = Command::new(python())
        .args(["-I", "-c", script])
        .arg(&wheel)
        .arg(name)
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
    let sha = crabpot::runtime_sha256();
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
    // J105-HP3: each submodule is in the package, importing the core as the package itself.
    for (name, text) in crabpot::RUNTIME_SUBMODULES {
        assert_eq!(
            wheel_file(&dir, &format!("crabpot_runtime/{name}.py")),
            crabpot::runtime_submodule(text, ".")
        );
    }
    // J105-HP3 (F-HP2-1): the package is typed (PEP 561), so a mypyc build that imports it keeps
    // the runtime base classes of the classes it compiles.
    assert_eq!(wheel_file(&dir, "crabpot_runtime/py.typed"), "");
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
    let sha = crabpot::runtime_sha256();
    assert_eq!(
        out.trim(),
        format!("{} {sha} True", env!("CARGO_PKG_VERSION"))
    );
    std::fs::remove_dir_all(dir).unwrap();
}

fn sha256_of(path: &Path) -> String {
    format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))
}

#[test]
fn two_builds_with_one_source_date_epoch_are_byte_identical() {
    // Row 2: the same epoch gives the same wheel and sdist, whatever the working directory, the hash
    // seed and the time zone; a wheel built from the sdist equals the wheel built from the tree.
    let (a, b) = (scratch("pkg-repro-a"), scratch("pkg-repro-b"));
    let first = build(&a, Some("1700000000"));
    let run = Command::new(python())
        .current_dir(&b)
        .env("PYTHONHASHSEED", "7")
        .env("TZ", "Asia/Bangkok")
        .env("SOURCE_DATE_EPOCH", "1700000000")
        .args(["-I"])
        .arg(root().join("scripts/build-runtime-package.py"))
        .arg("--outdir")
        .arg(&b)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(first, String::from_utf8(run.stdout).unwrap());
    let version = env!("CARGO_PKG_VERSION");
    let wheel = format!("crabpot_runtime-{version}-py3-none-any.whl");
    let sdist = format!("crabpot_runtime-{version}.tar.gz");
    for name in [&wheel, &sdist] {
        assert_eq!(sha256_of(&a.join(name)), sha256_of(&b.join(name)), "{name}");
    }
    // A different epoch is a different build (the timestamps are the epoch's, not the clock's).
    let c = scratch("pkg-repro-c");
    build(&c, Some("1700000010"));
    assert_ne!(sha256_of(&a.join(&wheel)), sha256_of(&c.join(&wheel)));
    // The sdist builds the same wheel.
    let d = scratch("pkg-repro-d");
    let script = "import os, sys, tarfile\n\
        tarfile.open(sys.argv[1]).extractall(sys.argv[2])\n\
        root = os.path.join(sys.argv[2], sys.argv[3])\n\
        sys.path.insert(0, root)\n\
        import crabpot_build\n\
        crabpot_build.build_wheel(sys.argv[4])\n";
    let extract = d.join("src");
    let out = d.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let run = Command::new(python())
        .env("SOURCE_DATE_EPOCH", "1700000000")
        .args(["-c", script])
        .arg(a.join(&sdist))
        .arg(&extract)
        .arg(format!("crabpot_runtime-{version}"))
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(sha256_of(&a.join(&wheel)), sha256_of(&out.join(&wheel)));
    for dir in [a, b, c, d] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

/// Row 3: compiles a one-function module with `--runtime-module` and returns the generated text.
fn compile(dir: &Path, runtime_module: Option<&str>) -> String {
    let input = dir.join("example.ts");
    std::fs::write(
        &input,
        "export function add(a: number, b: number): number { return a + b; }\nexport const xs = [1, 2].map((x) => x + 1);\n",
    )
    .unwrap();
    let output = dir.join("example.py");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_crabpot"));
    cmd.arg(&input).arg("-o").arg(&output);
    if let Some(m) = runtime_module {
        cmd.args(["--runtime-module", m]);
    }
    let run = cmd.output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::read_to_string(output).unwrap()
}

/// Imports `example` with `site` ahead on `sys.path`; `(ok, stdout, stderr)`.
fn import_example(dir: &Path, site: &Path) -> (bool, String, String) {
    let run = Command::new(python())
        .current_dir(dir)
        .env("PYTHONPATH", site)
        .args(["-c", "from example import add; print(add(20, 22))"])
        .output()
        .unwrap();
    (
        run.status.success(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        String::from_utf8_lossy(&run.stderr).into_owned(),
    )
}

#[test]
fn package_mode_stops_at_import_when_the_installed_runtime_differs() {
    let dir = scratch("pkg-mode");
    let text = compile(&dir, Some("crabpot_runtime"));
    let sha = crabpot::runtime_sha256();
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        text.contains("import crabpot_runtime as _js_package\nif ("),
        "{text}"
    );
    // The installed package, as `pip install` of the wheel leaves it: a directory with the module.
    let good = dir.join("good");
    std::fs::create_dir_all(good.join("crabpot_runtime")).unwrap();
    let module = |ver: &str, hash: &str| {
        format!(
            "{}\n\n__version__ = \"{ver}\"\nRUNTIME_SHA256 = \"{hash}\"\n",
            crabpot::RUNTIME
        )
    };
    std::fs::write(
        good.join("crabpot_runtime/__init__.py"),
        module(version, &sha),
    )
    .unwrap();
    // The same text plus the footer is what the wheel holds; the real wheel's module is the same bytes.
    let (ok, out, err) = import_example(&dir, &good);
    assert!(ok, "{err}");
    assert_eq!(out.trim(), "42");
    // Another version of the runtime installed: a loud stop naming both.
    let other = dir.join("other");
    std::fs::create_dir_all(other.join("crabpot_runtime")).unwrap();
    std::fs::write(
        other.join("crabpot_runtime/__init__.py"),
        module("9.9.9", &sha),
    )
    .unwrap();
    let (ok, _, err) = import_example(&dir, &other);
    assert!(!ok, "a runtime of another version must stop the import");
    let line = format!(
        "ImportError: crabpot: generated by crabpot {version} (runtime sha256 {sha}) but crabpot_runtime 9.9.9 is installed"
    );
    assert!(err.contains(&line), "{err}");
    let remedy = format!("9.9.9 is installed; pip install crabpot-runtime=={version}");
    assert!(err.contains(&remedy), "{err}");
    // The same version with other bytes (a rebuilt runtime) stops too, and says which sha256 it has.
    let rebuilt = dir.join("rebuilt");
    std::fs::create_dir_all(rebuilt.join("crabpot_runtime")).unwrap();
    std::fs::write(
        rebuilt.join("crabpot_runtime/__init__.py"),
        module(version, "0".repeat(64).as_str()),
    )
    .unwrap();
    let (ok, _, err) = import_example(&dir, &rebuilt);
    assert!(!ok);
    assert!(
        err.contains(&format!(
            "but crabpot_runtime {version} is installed with runtime sha256 {}; pip install --force-reinstall crabpot-runtime=={version}",
            "0".repeat(64)
        )),
        "{err}"
    );
    // A runtime without the two names (before this package) is refused with the same words.
    let bare = dir.join("bare");
    std::fs::create_dir_all(bare.join("crabpot_runtime")).unwrap();
    std::fs::write(bare.join("crabpot_runtime/__init__.py"), crabpot::RUNTIME).unwrap();
    let (ok, _, err) = import_example(&dir, &bare);
    assert!(!ok);
    assert!(
        err.contains("but crabpot_runtime (no version) is installed"),
        "{err}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn only_package_mode_emits_the_check_and_embedded_mode_is_unchanged() {
    let dir = scratch("pkg-mode-bytes");
    for module in [None, Some("._crabpot_runtime"), Some("crabpot.runtime")] {
        let text = compile(&dir, module);
        assert!(
            !text.contains("_js_package") && !text.contains("RUNTIME_SHA256"),
            "{module:?}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// The one line `name = "value"` (TOML) or `NAME = "value"` (Python) of `text` that starts with
/// `key`, its quoted value.
fn quoted_value<'a>(text: &'a str, key: &str) -> &'a str {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with(&format!("{key} = \"")))
        .collect();
    assert_eq!(lines.len(), 1, "one `{key} = \"...\"` line");
    lines[0][key.len() + 4..].trim_end_matches('"')
}

#[test]
fn requires_python_is_one_value_in_pyproject_and_the_backend() {
    // J105-HPX (F-HPR-4): the backend writes `Requires-Python` from `REQUIRES_PYTHON` and never reads
    // `pyproject.toml`, so the two declarations are held equal here.
    let read = |p: &str| std::fs::read_to_string(root().join(p)).unwrap();
    let toml = read("python/pyproject.toml");
    let backend = read("python/crabpot_build.py");
    assert_eq!(
        quoted_value(&toml, "requires-python"),
        quoted_value(&backend, "REQUIRES_PYTHON")
    );
}

//! J105-MYC1: generated modules compiled with mypyc (package mode) on the pure runtime package.
//! mypyc gives most functions it compiles no `__code__` and no signature, and a module's
//! `async def` a code object that says it takes no parameter; the runtime reads what they take from
//! the module's `.py` beside the extension. The four modules of `fixtures/myc1` ask what a function
//! can be asked (too few and too many arguments, a default, a rest parameter, `name`, `length`,
//! `this`, `bind`/`call`/`apply`, a method as a value, a function as a constructor and as a Map
//! key, own properties, `super`, a class without `new`, async functions and methods, source text);
//! `node.txt` is what Node v26.13.0 printed for them.
//!
//! The compiled leg needs `CRABPOT_MYPYC`, a `mypyc` whose Python is `CRABPOT_PYTHON`'s version.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NODE: &str = include_str!("fixtures/myc1/node.txt");

const MAIN: &str = r#"
from pkg import main
from crabpot_runtime import _js_p_main
print("\n".join(map(str, main.probe())))
main.late(lambda s: print(s))
_js_p_main()
"#;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn ok(what: &str, out: Output) -> String {
    assert!(
        out.status.success(),
        "{what} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// `<dir>/crabpot_runtime` as the wheel holds it, and `<dir>/pkg`, the fixture's modules.
fn package(name: &str) -> PathBuf {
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
    let src = root.join("tests/fixtures/myc1");
    let compile = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .args(["lib", "shape", "more", "main"].map(|m| src.join(format!("{m}.ts"))))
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

fn run(dir: &Path, script: &str) -> Output {
    Command::new(python())
        .args(["-c", script])
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn pure_modules_answer_as_node() {
    let dir = package("myc1-pure");
    assert_eq!(ok("pure", run(&dir, MAIN)), NODE);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn compiled_modules_answer_as_node() {
    let Ok(mypyc) = std::env::var("CRABPOT_MYPYC") else {
        eprintln!(
            "CRABPOT_MYPYC not set (the path of a mypyc of CRABPOT_PYTHON's version): the compiled leg is skipped"
        );
        return;
    };
    let dir = package("myc1-compiled");
    let ini = "[mypy]\nignore_missing_imports = True\nfollow_imports = silent\ndisable_error_code = annotation-unchecked\n";
    std::fs::write(dir.join("mypy.ini"), ini).unwrap();
    let build = Command::new(&mypyc)
        .args(["lib", "shape", "more", "main"].map(|m| format!("pkg/{m}.py")))
        .env("MYPYPATH", &dir)
        .env("MYPYC_OPT_LEVEL", "0")
        .current_dir(&dir)
        .output();
    ok("mypyc", build.unwrap());
    let what = "from pkg import lib, main, more, shape\nimport crabpot_runtime as r\nprint([m.__file__.endswith('.py') for m in (lib, shape, more, main, r)])";
    assert_eq!(
        ok("import", run(&dir, what)),
        "[False, False, False, False, True]\n",
        "the modules compiled, the runtime pure"
    );
    assert_eq!(ok("compiled", run(&dir, MAIN)), NODE);
    // The premise: the `.py` is beside the extension. Without it nothing is guessed.
    for (module, script, stop) in [
        (
            "shape",
            "from pkg import shape\nimport crabpot_runtime as r\nr._js_invoke(shape.Shape('a'), 'name2', 1)",
            "crabpot: a function of pkg.shape, compiled with mypyc without its .py beside it, is outside the subset",
        ),
        (
            "lib",
            "from pkg import lib",
            "crabpot: reading 'prototype' of a function is outside the subset",
        ),
    ] {
        std::fs::remove_file(dir.join(format!("pkg/{module}.py"))).unwrap();
        let out = run(&dir, script);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{script}: {out:?}");
        assert!(err.contains(stop), "{script}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

//! ADLC B3 (#27, owner ruling 2026-12-18): bare package imports through an opt-in package map
//! (`Options::packages`, `--package NAME=DIR` and `--package NAME/SUB=DIR2`). A mapped package's
//! modules are printed `NAME/...` and compile to the Python package `NAME` beside the root's
//! modules; `import ... from 'NAME'` names its `index.ts`, `'NAME/sub'` the path its export map
//! gives `sub`. An unmapped package, a subpath the map does not list, and a mapped package
//! without the package layout are refused. The expected values are Node 26.13.0's (the bare
//! specifiers rewritten to the paths the map names), pinned below.
use std::path::Path;
use std::process::Command;

const INDEX: &str = "export const VERSION = 'm1';\nexport * from './ops/arith';\n";
const ARITH: &str = "import { clamp } from '../util/clamp';\nexport function twice(x: number): number { return clamp(x * 2); }\n";
const CLAMP: &str = "export function clamp(x: number): number { return x > 10 ? 10 : x; }\n";
const MAIN: &str = "import { VERSION } from 'mathlib';\nimport { twice } from 'mathlib/ops';\nimport { twice as t2 } from 'mathlib';\nexport function probe(): string {\n    return JSON.stringify([VERSION, twice(3), t2(9)]);\n}\n";
// Node 26.13.0, `mathlib` -> vendor/mathlib/src/index.ts, `mathlib/ops` -> .../ops/arith.ts.
const NODE: &str = "[\"m1\",6,10]\n";

fn mathlib() -> crabpot::Package {
    crabpot::Package {
        name: "mathlib".to_string(),
        exports: vec![("ops".to_string(), "ops/arith.ts".to_string())],
        json: None,
    }
}

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some("src".to_string()),
        packages: vec![mathlib()],
        ..crabpot::Options::default()
    }
}

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-pmap-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn py(dir: &Path, code: &str) -> String {
    let out = Command::new(python())
        .current_dir(dir)
        .args(["-c", code])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn sources(main: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("src/main.ts", main),
        ("mathlib/index.ts", INDEX),
        ("mathlib/ops/arith.ts", ARITH),
        ("mathlib/util/clamp.ts", CLAMP),
    ]
}

fn refused(options: &crabpot::Options, sources: &[(&str, &str)]) -> Vec<String> {
    match crabpot::compile_modules(sources, options) {
        Ok(_) => panic!("compiled, not refused"),
        Err(lines) => lines,
    }
}

#[test]
fn bare_imports_name_the_mapped_package_and_run() {
    let modules = crabpot::compile_modules(&sources(MAIN), &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let files: Vec<&str> = modules.iter().map(|m| m.file.as_str()).collect();
    assert_eq!(
        files,
        [
            "main.py",
            "mathlib/__init__.py",
            "mathlib/ops/arith.py",
            "mathlib/util/clamp.py"
        ]
    );
    let main = &modules[0].code;
    assert!(
        main.contains("from .mathlib import VERSION, twice as t2\n"),
        "{main}"
    );
    assert!(
        main.contains("from .mathlib.ops.arith import twice\n"),
        "{main}"
    );
    let dir = scratch("lib");
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    for m in &modules {
        let file = out.join(&m.file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, &m.code).unwrap();
    }
    let got = py(&dir, "from out.main import probe; print(probe())");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, NODE);
}

#[test]
fn unlisted_subpaths_unmapped_packages_and_the_flat_layout_are_refused() {
    // The export map lists `ops` only: Node refuses `mathlib/util/clamp`, and so does the map.
    let lines = refused(
        &options(),
        &sources("import { clamp } from 'mathlib/util/clamp';\nexport const x = clamp(1);\n"),
    );
    assert!(
        lines.iter().any(|l| l
            == "src/main.ts:1:10: unsupported import of clamp from mathlib/util/clamp: no compiled module and no declared adapter: clamp"),
        "{lines:?}"
    );
    let lines = refused(
        &options(),
        &sources("import { y } from 'otherlib';\nexport const x = y;\n"),
    );
    assert!(
        lines.iter().any(|l| l
            == "src/main.ts:1:10: unsupported import of y from otherlib: no compiled module and no declared adapter: y"),
        "{lines:?}"
    );
    // Without an export map every subpath is its path below the package.
    let open = crabpot::Options {
        packages: vec![crabpot::Package {
            name: "mathlib".to_string(),
            exports: Vec::new(),
            json: None,
        }],
        ..options()
    };
    crabpot::compile_modules(
        &sources("import { clamp } from 'mathlib/util/clamp';\nexport const x = clamp(1);\n"),
        &open,
    )
    .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    // A `..` in a bare specifier never climbs out of the package.
    let lines = refused(
        &open,
        &sources(
            "import { clamp } from 'mathlib/../mathlib/util/clamp';\nexport const x = clamp(1);\n",
        ),
    );
    assert!(
        lines.iter().any(|l| l.contains("no compiled module")),
        "{lines:?}"
    );
    let flat = crabpot::Options {
        package_root: None,
        ..options()
    };
    assert_eq!(
        refused(&flat, &sources(MAIN)),
        ["crabpot: a mapped package (--package) needs the package layout (--package-root)"]
    );
}

#[test]
fn the_command_line_maps_packages() {
    let dir = scratch("cli");
    let files = [
        ("src/main.ts", MAIN),
        ("vendor/mathlib/src/index.ts", INDEX),
        ("vendor/mathlib/src/ops/arith.ts", ARITH),
        ("vendor/mathlib/src/util/clamp.ts", CLAMP),
    ];
    for (path, source) in files {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, source).unwrap();
    }
    let crabpot = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap()
    };
    let mut args: Vec<&str> = files.iter().map(|(p, _)| *p).collect();
    args.extend([
        "--out-dir",
        "out",
        "--package-root",
        "src",
        "--runtime-module",
        "._crabpot_runtime",
        "--package",
        "mathlib=vendor/mathlib/src",
        "--package",
        "mathlib/ops=vendor/mathlib/src/ops/arith.ts",
    ]);
    let built = crabpot(&args);
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(
        crabpot(&["--emit-runtime", "out/_crabpot_runtime.py"])
            .status
            .success()
    );
    assert!(dir.join("out/mathlib/__init__.py").is_file());
    let got = py(&dir, "from out.main import probe; print(probe())");
    // An export entry of a package no `NAME=DIR` maps, and one outside its directory.
    let orphan = crabpot(&[
        "src/main.ts",
        "--out-dir",
        "out",
        "--package-root",
        "src",
        "--package",
        "mathlib/ops=vendor/mathlib/src/ops",
    ]);
    let outside = crabpot(&[
        "src/main.ts",
        "--out-dir",
        "out",
        "--package-root",
        "src",
        "--package",
        "mathlib=vendor/mathlib/src/ops",
        "--package",
        "mathlib/x=vendor/mathlib/src/util",
    ]);
    // `--package` needs `--package-root`.
    let flat = crabpot(&[
        "src/main.ts",
        "--out-dir",
        "out",
        "--package",
        "mathlib=vendor/mathlib/src",
    ]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, NODE);
    assert_eq!(orphan.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&orphan.stderr)
            .contains("no --package mathlib=DIR maps the package mathlib"),
        "{}",
        String::from_utf8_lossy(&orphan.stderr)
    );
    assert_eq!(outside.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&outside.stderr)
            .contains("is not below the package mathlib's directory"),
        "{}",
        String::from_utf8_lossy(&outside.stderr)
    );
    assert_eq!(flat.status.code(), Some(2));
}

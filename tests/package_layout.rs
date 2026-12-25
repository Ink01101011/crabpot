//! ADLC B3 (#27, owner ruling 2026-12-17): the opt-in package layout (`Options::package_root`,
//! `--package-root`). Directories become Python packages, `index.ts` its directory's
//! `__init__.py`, a segment is spelled as a binding (`function-type` -> `function_type`), and
//! imports between modules are relative across packages. Without it the flat layout is unchanged.
use std::path::Path;
use std::process::Command;

fn options(root: &str) -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some(root.to_string()),
        ..crabpot::Options::default()
    }
}

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-pkg-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `python -c <code>` in `dir`, its stdout (asserting success).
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

const TYPES: &str = "export type CompareFn<T> = (a: T, b: T) => number;\n";
const ASSERT: &str = "export function assertArrayInput(arr: unknown): void {\n    if (!Array.isArray(arr)) {\n        throw new TypeError('Input must be an array');\n    }\n}\n";
const INDEX: &str = "import { assertArrayInput } from './assertArrayInput';\nimport { scale } from '../scale';\nexport function checked(xs: number[]): number { assertArrayInput(xs); return scale(xs.length); }\n";
const SCALE: &str = "export function scale(x: number): number { return x * 10; }\n";
const MAIN: &str = r#"import { CompareFn } from '../../types/function-type';
import { checked } from '../../utils/assertion';
import { scale } from '../../utils/scale';
import { half } from './mergeHelpers';
const order: CompareFn<number> = (a, b) => a - b;
export function probe(): string {
    let error = '';
    try {
        checked('x' as unknown as number[]);
    } catch (e) {
        error = (e as Error).message;
    }
    return JSON.stringify([checked([1, 2, 3]), scale(2), half(9), order(1, 2), error]);
}
"#;
const HELPERS: &str = "export function half(x: number): number { return Math.floor(x / 2); }\n";

fn sources() -> Vec<(&'static str, &'static str)> {
    vec![
        ("src/sorted/merge/mergeSort.ts", MAIN),
        ("src/sorted/merge/mergeHelpers.ts", HELPERS),
        ("src/types/function-type.ts", TYPES),
        ("src/utils/assertion/index.ts", INDEX),
        ("src/utils/assertion/assertArrayInput.ts", ASSERT),
        ("src/utils/scale.ts", SCALE),
    ]
}

#[test]
fn a_nested_closure_compiles_to_packages_and_runs() {
    let modules = crabpot::compile_modules(&sources(), &options("src"))
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = crabpot::compile_modules(&sources(), &options("src")).unwrap();
    let files: Vec<&str> = modules.iter().map(|m| m.file.as_str()).collect();
    assert_eq!(
        files,
        [
            "sorted/merge/merge_sort.py",
            "sorted/merge/merge_helpers.py",
            "types/function_type.py",
            "utils/assertion/__init__.py",
            "utils/assertion/assert_array_input.py",
            "utils/scale.py",
        ]
    );
    let main = &modules[0].code;
    assert!(main.contains("from ..._crabpot_runtime import ("), "{main}");
    assert!(
        main.contains("from ...utils.assertion import checked"),
        "{main}"
    );
    assert!(main.contains("from ...utils.scale import scale"), "{main}");
    assert!(main.contains("from .merge_helpers import half"), "{main}");
    assert!(
        !main.contains("function_type"),
        "a type-only import is erased:\n{main}"
    );
    let init = &modules[3].code;
    assert!(
        init.contains("from .assert_array_input import assert_array_input"),
        "{init}"
    );
    assert!(init.contains("from ..scale import scale"), "{init}");
    let dir = scratch("closure");
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    for (module, repeated) in modules.iter().zip(&again) {
        assert_eq!(
            module.code, repeated.code,
            "non-deterministic {}",
            module.file
        );
        let target = out.join(&module.file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, &module.code).unwrap();
    }
    let got = py(
        &dir,
        "from out.sorted.merge.merge_sort import probe; print(probe())",
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, "[30,20,4,-1,\"Input must be an array\"]\n");
}

#[test]
fn the_flat_layout_is_unchanged_without_a_package_root() {
    let flat = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(
        &[("src/a/main.ts", "import { scale } from '../utils/scale';\nexport function probe(): string { return JSON.stringify([scale(1)]); }\n"), ("src/utils/scale.ts", SCALE)],
        &flat,
    )
    .unwrap();
    assert_eq!(modules[0].file, "main.py");
    assert_eq!(modules[1].file, "scale.py");
    assert!(modules[0].code.contains("from ._crabpot_runtime import ("));
    assert!(modules[0].code.contains("from .scale import scale"));
}

fn refused(sources: &[(&str, &str)], expected: &str) {
    match crabpot::compile_modules(sources, &options("src")) {
        Ok(_) => panic!("compiled, not refused: {expected}"),
        Err(lines) => assert!(
            lines.iter().any(|l| l.contains(expected)),
            "expected {expected:?} in\n  {}",
            lines.join("\n  ")
        ),
    }
}

#[test]
fn names_python_cannot_import_are_refused() {
    let one = "export function one(): number { return 1; }\n";
    refused(
        &[("lib/one.ts", one)],
        "is not a .ts, .js, .mjs or .cjs file below the package root src",
    );
    refused(&[("src/1st.ts", one)], "1st is not a Python identifier");
    // A module and a package of one name, and two spellings of one name.
    refused(
        &[("src/a.ts", one), ("src/a/index.ts", one)],
        "a is not a distinct Python module",
    );
    refused(
        &[("src/a.ts", one), ("src/a/b.ts", one)],
        "is not a distinct Python module",
    );
    refused(
        &[("src/foo-bar.ts", one), ("src/foo_bar.ts", one)],
        "foo_bar is not a distinct Python module",
    );
}

/// J105-GY3: a file or folder named as a Python keyword has another name, clear of its neighbours, in the file, the
/// sidecar and every import. `match` and `type` are names in an import and keep their own.
#[test]
fn a_keyword_is_renamed_as_a_module_name() {
    let of = |n: u32| format!("export function f(): number {{ return {n}; }}\n");
    let (a, b, c, d, e) = (of(1), of(2), of(3), of(4), of(5));
    let main = "import { f as a } from './import';\nimport { f as b } from './import_';\nimport { f as c } from './class/None';\nimport { f as d } from './class/in/is';\nimport { f as e } from './match/type';\n\
        export function probe(): string { return JSON.stringify([a(), b(), c(), d(), e()]); }\n";
    let sources = [
        ("src/main.ts", main),
        ("src/import.ts", a.as_str()),
        ("src/import_.ts", b.as_str()),
        ("src/class/None.ts", c.as_str()),
        ("src/class/in/is.ts", d.as_str()),
        ("src/match/type.ts", e.as_str()),
    ];
    let modules = crabpot::compile_modules(&sources, &options("src")).unwrap();
    let files: Vec<&str> = modules.iter().map(|m| m.file.as_str()).collect();
    assert_eq!(
        files,
        [
            "main.py",
            "import__.py",
            "import_.py",
            "class_/none.py",
            "class_/in_/is_.py",
            "match/type.py"
        ]
    );
    let dir = scratch("keywords");
    for module in &modules {
        let file = dir.join("pkg").join(&module.file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, &module.code).unwrap();
    }
    std::fs::write(
        dir.join("pkg/_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    assert_eq!(
        py(&dir, "from pkg.main import probe; print(probe())"),
        "[1,2,3,4,5]\n"
    );
}

#[test]
fn the_command_line_writes_the_packages() {
    let dir = scratch("cli");
    for (path, source) in sources() {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, source).unwrap();
    }
    let mut args: Vec<String> = sources().iter().map(|(p, _)| p.to_string()).collect();
    args.extend(
        [
            "--out-dir",
            "out",
            "--package-root",
            "src",
            "--runtime-module",
            "._crabpot_runtime",
        ]
        .map(String::from),
    );
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .current_dir(&dir)
        .args(&args)
        .status()
        .unwrap();
    assert!(status.success());
    let runtime = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .current_dir(&dir)
        .args(["--emit-runtime", "out/_crabpot_runtime.py"])
        .status()
        .unwrap();
    assert!(runtime.success());
    assert!(dir.join("out/utils/assertion/__init__.py").is_file());
    assert!(dir.join("out/types/function_type.py").is_file());
    let got = py(
        &dir,
        "from out.sorted.merge.merge_sort import probe; print(probe())",
    );
    // `-o` (one output file) takes no package root.
    let usage = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .current_dir(&dir)
        .args(["src/utils/scale.ts", "-o", "x.py", "--package-root", "src"])
        .status()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, "[30,20,4,-1,\"Input must be an array\"]\n");
    assert_eq!(usage.code(), Some(2));
}

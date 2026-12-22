//! ADLC B3 (#27): `export * from './m'` among the modules of one call, as ECMAScript's
//! `GetExportedNames` reads it: every name `m` exports but `default` and the names the module
//! exports itself, through chains and cycles; a name two `export *` provide from different
//! declarations is exported by neither; an explicit `export { a } from` settles it. A module can
//! import a name through `export *` and through `export { a } from` (the expected values are
//! Node's: `tests/fixtures` style, pinned below).
use std::process::Command;

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

fn refused(sources: &[(&str, &str)]) -> Vec<String> {
    match crabpot::compile_modules(sources, &options()) {
        Ok(_) => panic!("compiled, not refused"),
        Err(lines) => lines,
    }
}

/// Compile `sources` into one package, run `pkg.<entry>.probe()` and return what it printed.
fn run(name: &str, sources: &[(&str, &str)], entry: &str) -> String {
    let modules = crabpot::compile_modules(sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = crabpot::compile_modules(sources, &options()).unwrap();
    let dir = std::env::temp_dir().join(format!("crabpot-star-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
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
    }
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args([
            "-c",
            &format!("from pkg.{entry} import probe; print(probe())"),
        ])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

const A: &str = "export function one(): number { return 1; }\nexport function shared(): string { return 'a'; }\nexport const A_ONLY = 10;\nexport type Pair = [number, number];\n";
const B: &str = "export function two(): number { return 2; }\nexport function shared(): string { return 'b'; }\n";

#[test]
fn names_flow_through_a_chain_of_export_star() {
    let mid = "export * from './a';\nexport * from './b';\nexport function one(): number { return 100; }\n";
    let top = "export * from './mid';\n";
    let main = "import { one, two, A_ONLY, Pair } from './top';\nexport function probe(): string {\n    const p: Pair = [one(), two()];\n    return JSON.stringify([p, A_ONLY]);\n}\n";
    let got = run(
        "chain",
        &[
            ("src/main.ts", main),
            ("src/top.ts", top),
            ("src/mid.ts", mid),
            ("src/a.ts", A),
            ("src/b.ts", B),
        ],
        "main",
    );
    assert_eq!(got, "[[100,2],10]\n");
}

#[test]
fn an_explicit_re_export_settles_an_ambiguous_name() {
    let mid = "export * from './a';\nexport * from './b';\nexport { shared } from './b';\n";
    let main = "import { shared, one } from './mid';\nexport function probe(): string { return JSON.stringify([shared(), one()]); }\n";
    let got = run(
        "explicit",
        &[
            ("src/main.ts", main),
            ("src/mid.ts", mid),
            ("src/a.ts", A),
            ("src/b.ts", B),
        ],
        "main",
    );
    assert_eq!(got, "[\"b\",1]\n");
}

#[test]
fn a_cycle_of_export_star_settles() {
    let x = "export * from './y';\nexport function fx(): string { return 'x'; }\n";
    let y = "export * from './x';\nexport function fy(): string { return 'y'; }\n";
    let main = "import { fx, fy } from './x';\nimport { fx as gx } from './y';\nexport function probe(): string { return JSON.stringify([fx(), fy(), gx()]); }\n";
    let got = run(
        "cycle",
        &[("src/main.ts", main), ("src/x.ts", x), ("src/y.ts", y)],
        "main",
    );
    assert_eq!(got, "[\"x\",\"y\",\"x\"]\n");
}

fn refused_with(sources: &[(&str, &str)], expected: &str) {
    let lines = refused(sources);
    assert!(
        lines.iter().any(|l| l.contains(expected)),
        "expected {expected:?} in\n  {}",
        lines.join("\n  ")
    );
}

#[test]
fn what_export_star_cannot_carry_is_refused() {
    let both = "export * from './a';\nexport * from './b';\n";
    // Ambiguous: exported by neither `export *` (TypeScript refuses the import too).
    refused_with(
        &[
            (
                "src/main.ts",
                "import { shared } from './mid';\nexport const s = shared();\n",
            ),
            ("src/mid.ts", both),
            ("src/a.ts", A),
            ("src/b.ts", B),
        ],
        "src/main.ts:1:10: unsupported import of shared from ./mid, which that module does not export: shared",
    );
    // J105-MA1: `export * as ns` of a compiled module compiles (tests/modules_esm.rs); of a
    // module not compiled in the same call it stays refused.
    refused_with(
        &[
            ("src/mid.ts", "export * as ns from './missing';\n"),
            ("src/a.ts", A),
        ],
        "src/mid.ts:1:1: unsupported export * as a namespace of a module not compiled in the same call: export * as ns from './missing';",
    );
    refused_with(
        &[("src/mid.ts", "export * from './missing';\n")],
        "src/mid.ts:1:1: unsupported export * from a module not compiled in the same call: export * from './missing';",
    );
    // A re-export that names something the module already exports is a link error in Node.
    refused_with(
        &[
            (
                "src/mid.ts",
                "export class K {}\nexport { L as K } from './k';\n",
            ),
            ("src/k.ts", "export class L {}\n"),
        ],
        "re-export of K from ./k, a name this module already exports",
    );
}

//! ADLC B3 (#27, owner ruling 2026-12-18): a module a barrel loads through `export *` that no kept
//! module needs is left out when the compiler proves it load-pure (`lower::load_pure`) together
//! with everything it imports (`lower::barrel_skips`): Node evaluates it, but that observes
//! nothing and cannot throw, and no kept module reads a name of it. It is not lowered (its
//! unsupported constructs are not refused) and not written; the barrel re-exports none of its
//! names. Anything impure, a module importing an impure one, a name a kept module imports, a
//! root's `export *`, an import of a name the module does not export, and a shadowed builtin keep
//! it. The expected values are Node 26.13.0's, pinned below.
use std::process::Command;

const INDEX: &str =
    "export * from './used';\nexport * from './unused';\nexport * from './consts';\n";
const USED: &str = "import { LIMIT } from './consts';\nexport function used(x: number): number { return x > LIMIT ? LIMIT : x + 1; }\n";
const CONSTS: &str =
    "export const LIMIT = 5;\nexport const NOTE = `max ${Number.MAX_SAFE_INTEGER}`;\n";
const UNUSED: &str = "import { LIMIT } from './consts';\nexport class Spare { size = LIMIT; }\nexport function unused(x: number): number { return Math.f16round(x); }\n";
const MAIN: &str = "import { used } from './lib';\nexport function probe(): string { return JSON.stringify([used(1), used(9)]); }\n";
// Node 26.13.0 (specifiers with `.ts`).
const NODE: &str = "[2,5]\n";
const UNKNOWN: &str = "unsupported builtin call Math.f16round";

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some("src".to_string()),
        ..crabpot::Options::default()
    }
}

fn call(
    unused: &'static str,
    extra: &[(&'static str, &'static str)],
) -> Vec<(&'static str, &'static str)> {
    let mut sources = vec![
        ("src/main.ts", MAIN),
        ("src/lib/index.ts", INDEX),
        ("src/lib/used.ts", USED),
        ("src/lib/consts.ts", CONSTS),
        ("src/lib/unused.ts", unused),
    ];
    sources.extend_from_slice(extra);
    sources
}

fn refused(sources: &[(&str, &str)]) -> Vec<String> {
    match crabpot::compile_modules(sources, &options()) {
        Ok(_) => panic!("compiled, not refused"),
        Err(lines) => lines,
    }
}

fn kept(sources: &[(&str, &str)]) {
    let lines = refused(sources);
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("src/lib/unused.ts:") && l.contains(UNKNOWN)),
        "{lines:?}"
    );
}

#[test]
fn a_load_pure_module_no_kept_module_needs_is_left_out() {
    let modules = crabpot::compile_modules(&call(UNUSED, &[]), &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let files: Vec<&str> = modules.iter().map(|m| m.file.as_str()).collect();
    assert_eq!(
        files,
        ["main.py", "lib/__init__.py", "lib/used.py", "lib/consts.py"]
    );
    let barrel = &modules[1].code;
    assert!(
        !barrel.contains("unused") && !barrel.contains("Spare"),
        "{barrel}"
    );
    let dir = std::env::temp_dir().join(format!("crabpot-skips-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    for m in &modules {
        let file = out.join(&m.file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, &m.code).unwrap();
    }
    let run = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from out.main import probe; print(probe())"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout).unwrap(), NODE);
}

#[test]
fn an_impure_module_is_kept() {
    // A call at load.
    kept(&call(
        "import { used } from './used';\nexport const T = used(1);\nexport function unused(x: number): number { return Math.f16round(x); }\n",
        &[],
    ));
    // A class that extends anything (the base is read at load).
    kept(&call(
        "export class Spare extends Error {}\nexport function unused(x: number): number { return Math.f16round(x); }\n",
        &[],
    ));
    // A builtin it shadows is no builtin constant.
    kept(&call(
        "const Number = { MAX_SAFE_INTEGER: 1 };\nexport const N = `${Number.MAX_SAFE_INTEGER}`;\nexport function unused(x: number): number { return Math.f16round(x); }\n",
        &[],
    ));
}

#[test]
fn a_pure_module_importing_an_impure_one_is_kept() {
    kept(&call(
        "import { Z } from './effect';\nexport function unused(x: number): number { return Math.f16round(x) + Z.length; }\n",
        &[("src/lib/effect.ts", "export const Z = [1].map((v) => v);\n")],
    ));
}

#[test]
fn a_used_name_a_root_barrel_and_a_missing_import_keep_it() {
    // A kept module imports a name of it.
    let main = "import { used, unused } from './lib';\nexport function probe(): string { return JSON.stringify([used(1), unused(8)]); }\n";
    kept(&[
        ("src/main.ts", main),
        ("src/lib/index.ts", INDEX),
        ("src/lib/used.ts", USED),
        ("src/lib/consts.ts", CONSTS),
        ("src/lib/unused.ts", UNUSED),
    ]);
    // The barrel is a root (nothing imports it): its whole surface is the product.
    kept(&[
        ("src/lib/index.ts", INDEX),
        ("src/lib/used.ts", USED),
        ("src/lib/consts.ts", CONSTS),
        ("src/lib/unused.ts", UNUSED),
    ]);
    // An import of a name its module does not export is a link error in Node.
    let lines = refused(&call(
        "import { NOPE } from './consts';\nexport function unused(x: number): number { return Math.f16round(x); }\n",
        &[],
    ));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("src/lib/unused.ts:") && l.contains("NOPE")),
        "{lines:?}"
    );
}

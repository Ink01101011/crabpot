//! ADLC B3 (#27): the modules of one call import each other as TypeScript resolves them without
//! an extension (`../util/twice` -> `twice.ts`, `../util` -> `util/index.ts`, in that order), and
//! a type a compiled module exports, imported without `type`, is erased as `import type` is.
//! Nothing outside the call is probed: every other import stays refused.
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
    let dir = std::env::temp_dir().join(format!("crabpot-modres-{name}-{}", std::process::id()));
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

const TYPES: &str = "export type CompareFn<T> = (a: T, b: T) => number;\nexport type SortedArray<T> = T[];\ninterface Box { v: number }\nexport type { Box };\n";
const TWICE: &str = "export function twice(x: number): number { return x * 2; }\n";

#[test]
fn extensionless_imports_and_type_names_compile_and_run() {
    let main = r#"import { CompareFn, SortedArray, Box } from '../../types/functionType';
import { twice } from '../../util/twice';
const ascending: CompareFn<number> = (a, b) => a - b;
export function probe(): string {
    const xs: SortedArray<number> = [3, 1, 2];
    const box: Box = { v: twice(4) };
    return JSON.stringify([ascending(xs[0], xs[1]), box.v]);
}
"#;
    let sources = [
        ("src/sorted/merge/main.ts", main),
        ("src/types/functionType.ts", TYPES),
        ("src/util/twice.ts", TWICE),
    ];
    assert_eq!(run("extensionless", &sources, "main"), "[2,8]\n");
}

#[test]
fn a_directory_import_is_its_index() {
    let main = "import { thrice } from './util';\nexport function probe(): string { return JSON.stringify([thrice(2)]); }\n";
    let sources = [
        ("src/main.ts", main),
        (
            "src/util/index.ts",
            "export function thrice(x: number): number { return x * 3; }\n",
        ),
    ];
    assert_eq!(run("index", &sources, "main"), "[6]\n");
}

#[test]
fn a_file_comes_before_a_directory_index() {
    // `./lib` names `lib.ts` before `lib/index.ts`, as TypeScript resolves it.
    let main = "import { twice } from './lib';\nexport function probe(): string { return JSON.stringify([twice(2)]); }\n";
    let sources = [
        ("src/main.ts", main),
        ("src/lib.ts", TWICE),
        (
            "src/lib/index.ts",
            "export function twice(x: number): number { return x * 100; }\n",
        ),
    ];
    assert_eq!(run("file-first", &sources, "main"), "[4]\n");
}

#[test]
fn what_resolves_to_no_module_of_the_call_stays_refused() {
    // An extensionless import of a module not in the call: never probed on disk.
    let lines = refused(&[(
        "src/main.ts",
        "import { twice } from './util/twice';\nexport function f(): number { return twice(1); }\n",
    )]);
    assert!(
        lines.iter().any(|l| l.contains("no compiled module")),
        "{lines:?}"
    );
    // A type name used as a value: TypeScript refuses it, and so does the compiler.
    let lines = refused(&[
        (
            "src/main.ts",
            "import { CompareFn } from './types';\nexport function f(): unknown { return CompareFn; }\n",
        ),
        ("src/types.ts", TYPES),
    ]);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("unsupported global CompareFn")),
        "{lines:?}"
    );
    // A name the module declares but does not export, type or value.
    let lines = refused(&[
        (
            "src/main.ts",
            "import { Hidden } from './types';\nexport function f(x: Hidden): number { return x; }\n",
        ),
        (
            "src/types.ts",
            "type Hidden = number;\nexport function g(): number { return 1; }\n",
        ),
    ]);
    assert!(
        lines.iter().any(|l| l.contains("does not export")),
        "{lines:?}"
    );
}

//! ADLC B3 (#27): `export default <name>;` of a class, function or `const` the module declares,
//! and `import X from './m'` (alone or with named imports): the importer binds what `m` declares
//! under that name, every fact of it kept (a class's Error ancestry, its methods). Any other
//! `export default`, a named import of a name exported only as `default`, and a `default` through
//! `export *` are refused. The expected values are Node 26.13.0's, pinned below.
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
    let dir = std::env::temp_dir().join(format!("crabpot-default-{name}-{}", std::process::id()));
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

const ERRORS: &str = "class FlowError extends Error {\n  readonly code: string;\n  constructor(code: string, message: string) {\n    super(`[${code}] ${message}`);\n    this.code = code;\n  }\n}\n\nexport default FlowError;\n";
const COUNTER: &str = "import FlowError from './errors';\n\nexport class Base {\n  label(): string { return 'base'; }\n}\n\nclass Counter {\n  private n: number;\n  constructor(start: number) { this.n = start; }\n  bump(by: number): number {\n    if (by < 0) {\n      throw new FlowError('E_NEG', `bad step ${by}`);\n    }\n    this.n += by;\n    return this.n;\n  }\n}\n\nexport default Counter;\n";
const UTIL: &str = "function twice(x: number): number { return x * 2; }\nexport const LIMIT = 3;\nexport default twice;\n";
const MAIN: &str = "import Counter, { Base } from './counter';\nimport Err from './errors';\nimport FlowError from './errors';\nimport double, { LIMIT } from './util';\n\nexport function probe(): string {\n  const c = new Counter(1);\n  const out: string[] = [String(c.bump(double(LIMIT))), new Base().label()];\n  try {\n    c.bump(-1);\n  } catch (e) {\n    if (e instanceof Err && e instanceof FlowError && e instanceof Error) {\n      out.push(e.code, e.message);\n    } else {\n      out.push('other');\n    }\n  }\n  return JSON.stringify(out);\n}\n";

#[test]
fn default_imports_bind_the_declared_class_function_and_error() {
    let got = run(
        "basic",
        &[
            ("src/main.ts", MAIN),
            ("src/counter.ts", COUNTER),
            ("src/errors.ts", ERRORS),
            ("src/util.ts", UTIL),
        ],
        "main",
    );
    // Node 26.13.0: ["7","base","E_NEG","[E_NEG] bad step -1"]
    assert_eq!(got, "[\"7\",\"base\",\"E_NEG\",\"[E_NEG] bad step -1\"]\n");
}

#[test]
fn a_name_exported_only_as_default_is_not_a_named_export() {
    let lines = refused(&[
        ("src/k.ts", "class K {}\nexport default K;\n"),
        (
            "src/main.ts",
            "import { K } from './k';\nexport const x = K;\n",
        ),
    ]);
    assert!(
        lines.iter().any(|l| l
            == "src/main.ts:1:10: unsupported import of K from ./k, which that module does not export: K"),
        "{lines:?}"
    );
}

#[test]
fn export_star_does_not_carry_default() {
    let lines = refused(&[
        (
            "src/u.ts",
            "function f(): number { return 1; }\nexport default f;\n",
        ),
        ("src/mid.ts", "export * from './u';\n"),
        (
            "src/main.ts",
            "import g from './mid';\nexport const y = g();\n",
        ),
    ]);
    assert!(
        lines.iter().any(|l| l
            == "src/main.ts:1:8: unsupported import of default from ./mid, which that module does not export: g"),
        "{lines:?}"
    );
}

/// J105-MA1: `export default <expression>`, of a `let` and of a named function or class compile
/// (tests/modules_esm.rs); an anonymous function or class stays refused.
#[test]
fn other_default_exports_are_refused() {
    for source in [
        "export default function (): number { return 1; }\n",
        "export default class {}\n",
    ] {
        let lines = refused(&[("src/t.ts", source)]);
        assert!(
            lines.iter().any(|l| l.contains(
                "unsupported export default of anything but a class, function or const this module declares"
            )),
            "{source}: {lines:?}"
        );
    }
}

//! ADLC B3 (#27): an arrow function used as a value in a module-level initializer (an object
//! literal's member, an array element, exsorted's `ERROR_MESSAGES`) is a module-level `def`
//! written before the binding, and `Number.MIN_SAFE_INTEGER` is the constant. Expected values are
//! Node's (`node main.ts` on the same sources).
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
    let dir = std::env::temp_dir().join(format!("crabpot-modarrow-{name}-{}", std::process::id()));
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

const CONSTS: &str = r#"let calls = 0;
const SCALE = 3;
export function bump(): number {
    calls = calls + 1;
    return calls;
}
export const MESSAGES = {
    plain: 'plain',
    tooLarge: (threshold: number) => `too large (max: ${threshold})`,
    scaled: (x: number): number => x * SCALE + calls,
    bounds: `between ${Number.MIN_SAFE_INTEGER} and ${Number.MAX_SAFE_INTEGER}`,
} as const;
export const STEPS = [(x: number) => x + 1, (x: number) => x * 2];
const first = MESSAGES.tooLarge;
export const FIRST = first(7);
"#;

const MAIN: &str = r#"import { MESSAGES, STEPS, FIRST, bump } from './consts';
export function probe(): string {
    let v = 5;
    for (const step of STEPS) {
        v = step(v);
    }
    const tooLarge = MESSAGES.tooLarge;
    const scaled = MESSAGES.scaled;
    const before = scaled(2);
    bump();
    return JSON.stringify([MESSAGES.plain, tooLarge(10), before, scaled(2), MESSAGES.bounds, v, FIRST]);
}
"#;

#[test]
fn module_level_arrow_values_run_as_node_runs_them() {
    let got = run(
        "values",
        &[("src/main.ts", MAIN), ("src/consts.ts", CONSTS)],
        "main",
    );
    assert_eq!(
        got,
        "[\"plain\",\"too large (max: 10)\",6,7,\"between -9007199254740991 and 9007199254740991\",12,\"too large (max: 7)\"]\n"
    );
}

#[test]
fn a_module_level_function_binding_keeps_its_rules() {
    // `const f = () => ...` stays a module function; J105-MS1: `let f = () => ...` is a module
    // binding whose value is the arrow (`tests/ms1_module_state.rs`, p16), no `def f`.
    let modules = crabpot::compile_modules(
        &[("src/m.ts", "export let f = (x: number) => x;\n")],
        &options(),
    )
    .unwrap_or_else(|lines| panic!("refused: {lines:?}"));
    assert!(!modules[0].code.contains("def f("), "{}", modules[0].code);
    // A destructuring module `let` stays refused.
    let lines = refused(&[("src/m.ts", "export let { a } = { a: 1 };\n")]);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("destructuring declaration")),
        "{lines:?}"
    );
}

//! ADLC B3 (#27): exsorted's `defaultCompareFn` tests `x instanceof Date` and reads a Date's
//! `getTime()` / `toISOString()`. The subset holds a Date only inside the fused forms
//! (`new Date(ms).toISOString()`, `.getUTC<Field>()`), never as a value, so `instanceof Date` is
//! false for every value (`_js_is_date`) and those methods of any other receiver are refused at
//! run time (`_js_date_method`). Expected values are Node's (`node rank.ts` on the same source).
use std::process::Command;

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

/// Compile `sources` into one package, run `pkg.<entry>.probe()` and return what it printed.
fn run(name: &str, sources: &[(&str, &str)], entry: &str) -> String {
    let modules = crabpot::compile_modules(sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = crabpot::compile_modules(sources, &options()).unwrap();
    let dir = std::env::temp_dir().join(format!("crabpot-date-{name}-{}", std::process::id()));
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

const RANK: &str = r#"export function rank(value: unknown): number {
  if (value === null) return 1;
  if (typeof value === 'number') return 3;
  if (value instanceof Date) return 6;
  if (Array.isArray(value)) return 7;
  return 8;
}
export function stamp(value: unknown): string {
  if (value instanceof Date) {
    return `Date:${value.toISOString()}:${value.getTime()}`;
  }
  return 'plain';
}
export function probe(): string {
  return JSON.stringify([rank(null), rank(2), rank([1]), rank({ a: 1 }), stamp(3), stamp({ getTime: 1 }), new Date(0).toISOString()]);
}
export function reach(value: unknown): number {
  return (value as Date).getTime();
}
"#;

#[test]
fn no_value_of_the_subset_is_a_date() {
    let got = run("rank", &[("src/rank.ts", RANK)], "rank");
    assert_eq!(
        got,
        "[1,3,7,8,\"plain\",\"plain\",\"1970-01-01T00:00:00.000Z\"]\n"
    );
}

#[test]
fn a_date_method_of_another_receiver_is_refused_when_it_runs() {
    let modules = crabpot::compile_modules(&[("src/rank.ts", RANK)], &options()).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("_js_is_date(value)"), "{code}");
    assert!(
        code.contains("_js_date_method(value, \"getTime\")"),
        "{code}"
    );
    let dir = std::env::temp_dir().join(format!("crabpot-date-reach-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    std::fs::write(package.join("rank.py"), code).unwrap();
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from pkg.rank import reach; reach({'getTime': 1})"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(
            "TypeError: crabpot: .getTime() of dict is outside the subset (a Date value)"
        ),
        "{stderr}"
    );
}

#[test]
fn a_compiled_class_named_date_is_still_that_class() {
    let source = "class Date {\n  getTime(): number { return 42; }\n}\nexport function probe(): string {\n  const d: unknown = new Date();\n  return JSON.stringify([d instanceof Date, (d as Date).getTime()]);\n}\n";
    let got = run("own", &[("src/own.ts", source)], "own");
    assert_eq!(got, "[true,42]\n");
}

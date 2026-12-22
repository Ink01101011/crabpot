//! J105-FX2 rows 2 and 3: an integral number a Python caller reads is an `int`, as the number model
//! spells it (`_js_double_out`), where native float arithmetic made it a float (`6666166675000.0`,
//! `1.0`). Node's answers (`.node.txt`) were recorded once by Node v26.13.0 on the fixture as
//! written, and are never edited.
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// Compiles the one module `src` (split runtime), runs the Python `expr` (with the module imported
/// as `m`) and returns what it prints.
fn run_py(name: &str, src: &str, expr: &str) -> Result<String, String> {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let path = format!("src/{name}.ts");
    let modules = crabpot::compile_modules(&[(&path, src)], &options)
        .unwrap_or_else(|lines| panic!("{name}: refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-fx2n-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", &format!("import pkg.{name} as m; print({expr})")])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// Row 2: a typed twin's accumulator (`let s = 0; ... s += a[i] * b[i]; return s`) is an int or a
/// float, proven neither, so FX1's float-only rule left the twin's native sum as it was: at
/// 9e3cf2c `dot(200)` answered `6616750.0` to a Python caller, where Node answers `6616750`. The
/// guarded entry now hands any number the twin may answer as a float back int-when-exact; a
/// non-integral sum (`fraction`) and an int (`dot(0)`) are as before.
#[test]
fn a_typed_twin_accumulator_is_an_int_when_exact() {
    let got = run_py(
        "r2_accum",
        include_str!("fixtures/fx2/r2_accum.ts"),
        "\",\".join(repr(v) for v in [m.dot(200), m.scalar(1000), m.helper(1000), m.fraction(6), m.fraction(7), m.dot(0)])",
    );
    assert_eq!(
        got.as_deref(),
        Ok(include_str!("fixtures/fx2/r2_accum.node.txt")),
        "a Python caller reads Node's numbers"
    );
}

/// Python for Node's `show` that recorded `r3_float_sums.node.txt`: an int as its digits, a float
/// as its shortest repr (so an integral float shows as `1.0`, which Node never prints), -0 as `-0`.
const SHOW: &str = "(lambda show: ' '.join(show(v) for v in [m.sums(), m.products(), m.pieces(), m.negative_zero(), m.accumulate()]))((lambda f: (lambda v: f(f, v)))(lambda f, v: '[' + ','.join(f(f, x) for x in v) + ']' if type(v) is list else '{' + ','.join(k + ':' + f(f, x) for k, x in v.items()) + '}' if type(v) is dict else '-0' if type(v) is float and v == 0 and str(v)[0] == '-' else repr(v)))";

/// Row 3: a float sum or product that is integral reached a Python caller as a float: at 9e3cf2c
/// (with `parseFloat` answering `number`, as it now does) `[0.25 + 0.75, z + z, ...]` was
/// `[1.0, 1.0, ...]`, `parseFloat('2') * 1.5` was `3.0` and the accumulator `2.0`. `_js_num`
/// now answers an integral float within 2^53 as that int (-0 stays a float), and an array or
/// object literal's element proven a float leaves int-when-exact.
#[test]
fn an_integral_float_sum_is_an_int_a_python_caller_reads() {
    let got = run_py(
        "r3_float_sums",
        include_str!("fixtures/fx2/r3_float_sums.ts"),
        SHOW,
    );
    assert_eq!(
        got.as_deref(),
        Ok(include_str!("fixtures/fx2/r3_float_sums.node.txt")),
        "a Python caller reads Node's numbers"
    );
}

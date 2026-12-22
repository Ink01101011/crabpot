//! J105-FX3 (owner ruling 2026-12-22, the wide wrap): a value that may be an integral float where
//! the number model spells an int reaches a Python caller int-when-exact: a read of a binding some
//! assignment binds to such a value (`s += 0.5` in an untyped body), a `_js_add` of two operands
//! that may both be floats (a nested arrow `(a: number, b: number): number => a + b`), and
//! `Math.max` / `Math.min`, at a `return`, an arrow's body, a `yield`, an array literal's element
//! and an object literal's value. Node's answers (`maybe_float.node.txt`) were recorded once by
//! Node v26.13.0 with `fixtures/fx3/record.mjs` on the fixture as written, and are never edited:
//! each number in the number model's spelling (`i:` an integer within 2^53 that is not -0, which
//! Python holds as an `int`; `f:` any other number, a Python `float`).
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// The Python side of `record.mjs`: each call's value with its Python type (`int` -> `i:`, `float`
/// -> `f:` and the runtime's JS spelling of it), so an integral float shows as `f:1` where Node's
/// number is `i:1`.
const SHOW: &str = r#"
import importlib, json, re, sys
m = importlib.import_module("pkg.maybe_float")
rt = importlib.import_module("pkg._crabpot_runtime")
def show(v):
    if type(v).__name__ == "generator": return show(list(v))
    if type(v) is list: return "[" + ",".join(show(x) for x in v) + "]"
    if type(v) is bool: return "true" if v else "false"
    if type(v) is int: return "i:" + str(v)
    if type(v) is float: return "f:" + ("-0" if v == 0 and str(v)[0] == "-" else rt._js_str(v))
    if type(v) is str: return json.dumps(v, ensure_ascii=False)
    if type(v) is dict: return "{" + ",".join(k + ":" + show(x) for k, x in v.items()) + "}"
    if isinstance(v, rt._JsBigInt): return "b:" + str(v.value)
    return "?" + repr(v)
for line in sys.stdin.read().splitlines():
    call = line.split(" => ", 1)[0]
    name, args = call.replace("true", "True").replace("false", "False").split("(", 1)
    py = re.sub(r"(?<!^)([A-Z])", lambda g: "_" + g.group(1).lower(), name)
    print(call + " => " + show(eval("m." + py + "(" + args, {"m": m})))
"#;

#[test]
fn a_value_that_may_be_an_integral_float_reaches_a_python_caller_int_when_exact() {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let src = include_str!("fixtures/fx3/maybe_float.ts");
    let node = include_str!("fixtures/fx3/maybe_float.node.txt");
    let modules = crabpot::compile_modules(&[("src/maybe_float.ts", src)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-fx3-{}", std::process::id()));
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
    let mut child = Command::new(python())
        .current_dir(&dir)
        .args(["-c", SHOW])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(node.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got = String::from_utf8(out.stdout).unwrap();
    let wrong: Vec<String> = node
        .lines()
        .zip(got.lines())
        .filter(|(n, p)| n != p)
        .map(|(n, p)| format!("node   {n}\npython {p}"))
        .collect();
    assert_eq!(got.lines().count(), node.lines().count());
    assert!(
        wrong.is_empty(),
        "a Python caller reads Node's numbers:\n{}",
        wrong.join("\n")
    );
}

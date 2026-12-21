//! J105-VR2: `console.log`, `.info`, `.error` and `.warn` of primitive arguments print the bytes Node prints, on
//! the stream Node prints them on. The dictionary proof compares answers (all `undefined` here), not what a
//! program prints, so the printed bytes are pinned here: the fixture's Node v26.13.0 stdout and stderr are the
//! `.node.*.txt` files beside it.
use std::process::Command;

const SOURCE: &str = include_str!("fixtures/vr2/console.ts");
const NODE_STDOUT: &str = include_str!("fixtures/vr2/console.node.stdout.txt");
const NODE_STDERR: &str = include_str!("fixtures/vr2/console.node.stderr.txt");

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

/// Compiles `sources`, runs `probe()` of the first module on `CRABPOT_PYTHON` and returns (stdout, stderr, success).
fn run(name: &str, sources: &[(&str, &str)]) -> (Vec<u8>, Vec<u8>, bool) {
    let modules = crabpot::compile_modules(sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-vr2-{name}-{}", std::process::id()));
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
    let entry = &modules[0].py_module;
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", &format!("from pkg.{entry} import probe; probe()")])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (out.stdout, out.stderr, out.status.success())
}

#[test]
fn console_prints_what_node_prints_on_the_stream_node_uses() {
    let (stdout, stderr, ok) = run("console", &[("src/console.ts", SOURCE)]);
    assert!(ok, "{}", String::from_utf8_lossy(&stderr));
    assert_eq!(String::from_utf8(stdout).unwrap(), NODE_STDOUT);
    assert_eq!(String::from_utf8(stderr).unwrap(), NODE_STDERR);
}

/// What the subset does not reproduce exactly stops at run time, before anything of that call is printed.
#[test]
fn non_primitive_arguments_and_format_strings_are_refused_at_run_time() {
    for (i, call) in [
        "console.log({ a: 1 })",
        "console.log([1, 2])",
        "console.log('x', { a: 1 })",
        "console.error([])",
        "console.warn(new Map())",
        "console.info(() => 1)",
        "console.log('%s', 'x')",
        "console.log('100%d', 1)",
        "console.error('%%', 1)",
    ]
    .iter()
    .enumerate()
    {
        let source = format!("export function probe(): void {{ {call}; }}\n");
        let name = format!("refused{i}");
        let path = format!("src/{name}.ts");
        let (stdout, stderr, ok) = run(&name, &[(path.as_str(), source.as_str())]);
        assert!(
            !ok,
            "{call}: printed {:?}",
            String::from_utf8_lossy(&stdout)
        );
        assert!(stdout.is_empty(), "{call}");
        assert!(
            String::from_utf8_lossy(&stderr).contains("is outside the subset"),
            "{call}: {}",
            String::from_utf8_lossy(&stderr)
        );
    }
}

/// A spread argument holds no row's guard (`spread = false`): refused at compile time as the phrase's own refusal (`builtin call console.log`), which the
/// corpus table classes C12c (the unguarded rows' text, `spread argument`, would be C14, which the gate does not allow).
#[test]
fn a_spread_argument_is_refused_at_compile_time_in_a_named_class() {
    let source =
        "export function probe(): void {\n  const xs = ['a', 1];\n  console.log(...xs);\n}\n";
    match crabpot::compile_modules(&[("src/spread.ts", source)], &options()) {
        Ok(_) => panic!("a spread argument compiled"),
        Err(lines) => assert!(
            lines
                .iter()
                .any(|l| l.contains("unsupported builtin call console.log")),
            "{lines:?}"
        ),
    }
}

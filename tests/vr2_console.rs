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
        .env_remove("FORCE_COLOR")
        .env_remove("NO_COLOR")
        .env_remove("NODE_DISABLE_COLORS")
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

/// J105-NG1: what VR2 refused at run time (objects, arrays, format strings) now prints what Node v26.13.0 prints
/// (`util.inspect` and `util.format`, `_inspect.py`; recorded from Node, stdout and stderr each); a function is
/// still refused (tests/ng1_globals.rs holds the rest).
#[test]
fn objects_and_format_strings_print_what_node_prints() {
    for (i, (call, stdout, stderr)) in [
        ("console.log({ a: 1 })", "{ a: 1 }\n", ""),
        ("console.log([1, 2])", "[ 1, 2 ]\n", ""),
        ("console.log('x', { a: 1 })", "x { a: 1 }\n", ""),
        ("console.error([])", "", "[]\n"),
        ("console.warn(new Map())", "", "Map(0) {}\n"),
        ("console.log('%s', 'x')", "x\n", ""),
        ("console.log('100%d', 1)", "1001\n", ""),
        ("console.error('%%', 1)", "", "% 1\n"),
    ]
    .iter()
    .enumerate()
    {
        let source = format!("export function probe(): void {{ {call}; }}\n");
        let name = format!("printed{i}");
        let path = format!("src/{name}.ts");
        let (out, err, ok) = run(&name, &[(path.as_str(), source.as_str())]);
        assert!(ok, "{call}: {}", String::from_utf8_lossy(&err));
        assert_eq!(String::from_utf8(out).unwrap(), *stdout, "{call}");
        assert_eq!(String::from_utf8(err).unwrap(), *stderr, "{call}");
    }
    let source = "export function probe(): void { console.info(() => 1); }\n";
    let (out, err, ok) = run("refused", &[("src/refused.ts", source)]);
    assert!(!ok && out.is_empty());
    assert!(String::from_utf8_lossy(&err).contains("is outside the subset"));
}

/// J105-NG1: a spread argument is the row `console.log.spread` (iterated as JS iterates it); Node v26.13.0 prints
/// `a 1`.
#[test]
fn a_spread_argument_prints_what_node_prints() {
    let source =
        "export function probe(): void {\n  const xs = ['a', 1];\n  console.log(...xs);\n}\n";
    let (out, err, ok) = run("spread", &[("src/spread.ts", source)]);
    assert!(ok, "{}", String::from_utf8_lossy(&err));
    assert_eq!(String::from_utf8(out).unwrap(), "a 1\n");
}

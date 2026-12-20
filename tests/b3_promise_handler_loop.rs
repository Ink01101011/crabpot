//! ADLC B3 (#27): a promise handler (`.then(v => v + x)`) made in a loop runs when its promise
//! settles, which can be after the iteration ended (a `Promise.race` loser). Under the config that
//! keeps async functions (`async_kept`), each handler reads its own iteration's binding, as Node's
//! closure does: a `def` with keyword-only defaults, or a lambda bound to that iteration's `def`.
use std::process::Command;
use std::sync::Arc;

const SOURCE: &str = include_str!("fixtures/b3/t11_promise_handler_loop.ts");
const NODE: &str = include_str!("fixtures/b3/t11_promise_handler_loop.node.txt");

const HOST: &str = r#"[[async_kept]]
module = "src/main.ts"
name = "leaf"
why = "test"
[[async_kept]]
module = "src/main.ts"
name = "scenario"
public = "boundary"
why = "test"
"#;

fn options() -> crabpot::Options {
    let host = crabpot::host::Host::parse(HOST, std::path::Path::new("."))
        .unwrap_or_else(|e| panic!("the test host parses: {e}"));
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    }
}

#[test]
fn t11_handlers_in_a_loop_read_their_own_iteration() {
    let modules = crabpot::compile_modules(&[("src/main.ts", SOURCE)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-b3-t11-{}", std::process::id()));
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
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from pkg.main import scenario; print(scenario())"])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap(), NODE);
}

/// A handler inside a callback inside a loop cannot take the loop's keyword-only defaults: refused.
#[test]
fn t11_refuses_a_handler_in_a_callback_in_a_loop() {
    let source = "async function leaf(n: number): Promise<number> { await null; return n; }\n\
export async function scenario(): Promise<number> {\n  let t = 0;\n  for (const k of [1, 2]) {\n    const all = await Promise.all([1, 2].map((y) => leaf(y).then((v) => v + k)));\n    t += all.length;\n  }\n  return t;\n}\n";
    match crabpot::compile_modules(&[("src/main.ts", source)], &options()) {
        Ok(_) => panic!("compiled, not refused"),
        Err(lines) => assert!(
            lines
                .iter()
                .any(|l| l.contains("promise handler in a callback inside a loop")),
            "{lines:?}"
        ),
    }
}

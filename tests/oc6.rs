//! J105-OC6: a class's own method or function field as a value. `tests/fixtures/oc6/<name>.out` is what Node v26.13.0
//! prints for `<name>.ts`; the compiled module prints the same, with the single-file and the split runtime.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(program: &str, args: &[&str], dir: &Path) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn folder(name: &str, source: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-oc6-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.ts"), source).unwrap();
    dir
}

#[test]
fn every_program_prints_what_node_prints() {
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oc6");
    let mut seen = 0;
    for entry in std::fs::read_dir(&fixtures).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "ts") {
            continue;
        }
        seen += 1;
        let name = path.file_stem().unwrap().to_str().unwrap();
        let node = std::fs::read_to_string(path.with_extension("out")).unwrap();
        let dir = folder(name, &std::fs::read_to_string(&path).unwrap());
        for (compile, start) in [
            (&["main.ts", "-o", "main.py"], &["main.py"][..]),
            (&["main.ts", "--out-dir", "pkg"], &["-m", "pkg.main"][..]),
        ] {
            let out = run(env!("CARGO_BIN_EXE_crabpot"), compile, &dir);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{name}: {stderr}");
            let out = run(&python, start, &dir);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                node,
                "{name}, {start:?}: {stderr}"
            );
            assert!(out.status.success(), "{name}: {stderr}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    assert!(seen > 0);
}

/// What stays refused says what to write instead, and that compiles.
#[test]
fn an_async_method_as_a_value_names_the_way_out() {
    let class = |value: &str| {
        format!(
            "export class A {{ n = 4; h: any; async m(k: number) {{ return this.n * k; }} constructor() {{ this.h = {value}; }} }}\n"
        )
    };
    for (value, compiles) in [
        ("this.m.bind(this)", false),
        ("(...a: any[]) => this.m(...a)", true),
    ] {
        let dir = folder(&format!("async-{compiles}"), &class(value));
        let out = run(
            env!("CARGO_BIN_EXE_crabpot"),
            &["main.ts", "-o", "main.py"],
            &dir,
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.success(), compiles, "{value}: {stderr}");
        assert!(
            compiles || stderr.contains("`(...a) => this.m(...a)` is a function that calls it"),
            "{stderr}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

/// J105-OC11: the parameter of another module's function is given an object whose `toString` is no function: V8 names
/// the callee there, and a compile without such an object writes the plain call.
#[test]
fn a_to_string_that_is_no_function_is_named_in_another_module() {
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let lib = "export function q1(q: any): any { return q.toString(); }\nexport function q2(q: any): any { return q.a.b.toString(); }\n";
    let main = |held: &str| {
        format!(
            "import {{ q1, q2 }} from './lib.ts';\nconst er = (f: any) => {{ try {{ return f(); }} catch (e: any) {{ return e.message; }} }};\nconsole.log([er(() => q1({{ toString: {held} }})), er(() => q2({{ a: {{ b: {{ toString: {held} }} }} }})), q1(5), q1({{}}), q1([1])].join('|'));\n"
        )
    };
    for (held, node, worded) in [
        (
            "1",
            "q.toString is not a function|q.a.b.toString is not a function|5|[object Object]|1\n",
            true,
        ),
        ("() => 'f'", "f|f|5|[object Object]|1\n", false),
    ] {
        let dir = folder(&format!("two-{worded}"), &main(held));
        std::fs::write(dir.join("lib.ts"), lib).unwrap();
        let out = run(
            env!("CARGO_BIN_EXE_crabpot"),
            &["main.ts", "lib.ts", "--out-dir", "pkg"],
            &dir,
        );
        assert!(out.status.success(), "{out:?}");
        let code = std::fs::read_to_string(dir.join("pkg/lib.py")).unwrap();
        assert_eq!(code.contains("_js_text="), worded, "{code}");
        let out = run(&python, &["-m", "pkg.main"], &dir);
        assert_eq!(String::from_utf8_lossy(&out.stdout), node, "{out:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

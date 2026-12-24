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

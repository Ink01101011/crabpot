//! J105-DTX: the fixes of J105-DTR's review of the Date rows. Each fixture in `tests/fixtures/dtx/` exports `probe()`
//! and prints what Node v26.13.0 printed (`<name>.<zone>.node.txt`, recorded with that `TZ` and `LC_ALL=C.UTF-8`), in
//! every Python the environment names, with the runtime split and as one file.
use std::process::Command;

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

fn pythons() -> Vec<String> {
    let mut out = vec![std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())];
    for var in ["CRABPOT_FLOOR_PYTHON", "CRABPOT_B3_PYTHON"] {
        if let Ok(p) = std::env::var(var)
            && !out.contains(&p)
        {
            out.push(p);
        }
    }
    out
}

/// Compiles `source` as `src/<name>.ts` into a package (the runtime `split` or as one file), runs its `probe()` in
/// `python` with `TZ=tz`, and answers (stdout, stderr, success).
fn run(name: &str, source: &str, split: bool, python: &str, tz: &str) -> (String, String, bool) {
    let path = format!("src/{name}.ts");
    let modules = crabpot::compile_modules(&[(&path, source)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dtx-{name}-{split}-{}-{}-{}",
        std::process::id(),
        python.len(),
        tz.len()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    if split {
        std::fs::write(package.join("_crabpot_runtime.py"), crabpot::RUNTIME).unwrap();
        for (sub, text) in crabpot::RUNTIME_SUBMODULES {
            std::fs::write(
                package.join(format!("{sub}.py")),
                crabpot::runtime_submodule(text, "._crabpot_runtime"),
            )
            .unwrap();
        }
    } else {
        std::fs::write(
            package.join("_crabpot_runtime.py"),
            crabpot::runtime_single(),
        )
        .unwrap();
    }
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let script =
        format!("import sys; sys.path.insert(0, '.'); from pkg.{name} import probe; probe()");
    let out = Command::new(python)
        .current_dir(&dir)
        .args(["-I", "-c", &script])
        .env("LC_ALL", "C.UTF-8")
        .env("TZ", tz)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.success(),
    )
}

fn prints_what_node_prints(name: &str, source: &str, tz: &str, node: &str) {
    for python in pythons() {
        for split in [false, true] {
            let (stdout, stderr, ok) = run(name, source, split, &python, tz);
            assert!(ok, "{python} split={split} TZ={tz}:\n{stderr}");
            assert_eq!(stdout, node, "{python} split={split} TZ={tz}");
        }
    }
}

/// DTR M1: a receiver that is not a Date runs its own method of a Date method's name and its answer passes through
/// unchanged (a `void` `setTime`, a string `getDate`), and the site claims no type for it.
#[test]
fn a_non_date_receiver_answers_its_own_method() {
    let source = include_str!("fixtures/dtx/m1_receiver.ts");
    prints_what_node_prints(
        "m1_receiver",
        source,
        "UTC",
        include_str!("fixtures/dtx/m1_receiver.utc.node.txt"),
    );
    prints_what_node_prints(
        "m1_receiver",
        source,
        "America/New_York",
        include_str!("fixtures/dtx/m1_receiver.ny.node.txt"),
    );
}

/// DTR m1: a compiled class declares `getTime`, `toISOString`, `toJSON` (`_js_invoke`) or `setHours` (`_js_dispatch`);
/// a Date receiver of those calls runs its own method, an instance the class's.
#[test]
fn a_date_runs_its_own_method_where_a_class_declares_the_name() {
    let source = include_str!("fixtures/dtx/m1b_class_names.ts");
    prints_what_node_prints(
        "m1b_class_names",
        source,
        "UTC",
        include_str!("fixtures/dtx/m1b_class_names.utc.node.txt"),
    );
    prints_what_node_prints(
        "m1b_class_names",
        source,
        "America/New_York",
        include_str!("fixtures/dtx/m1b_class_names.ny.node.txt"),
    );
}

/// DTR m2: `JSON.stringify(x, replacer, indent)` calls a Date's `toJSON` before the replacer and the indent, as the
/// plain `JSON.stringify(x)` does.
#[test]
fn json_with_a_replacer_or_an_indent_calls_a_dates_to_json() {
    let source = include_str!("fixtures/dtx/m2_json.ts");
    prints_what_node_prints(
        "m2_json",
        source,
        "UTC",
        include_str!("fixtures/dtx/m2_json.utc.node.txt"),
    );
    prints_what_node_prints(
        "m2_json",
        source,
        "America/New_York",
        include_str!("fixtures/dtx/m2_json.ny.node.txt"),
    );
}

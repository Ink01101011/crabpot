//! J105-DT3: `Date.parse` / `new Date(string)` beyond ISO. The fixture prints Node v26.13.0's answers for the shapes
//! the subset lists (`tests/fixtures/dt3/parse.<zone>.node.txt`, recorded with that `TZ`), in `TZ=UTC` and
//! `TZ=America/New_York`, in every Python the environment names, with the runtime split and as one file. Every other
//! string that has a digit and is not ISO stops loudly where V8's legacy parser answers (never NaN, never a guess).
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

/// Compiles `sources` into a package, the runtime written `split` (core and submodules) or as one file, and runs
/// `script` in `python` with `TZ` set to `tz`. Answers (stdout, stderr, success).
fn run(
    tag: &str,
    sources: &[(&str, &str)],
    split: bool,
    python: &str,
    tz: Option<&str>,
    script: &str,
) -> (String, String, bool) {
    let modules = crabpot::compile_modules(sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dt3-{tag}-{split}-{}-{}-{}",
        std::process::id(),
        python.len(),
        tz.map_or(0, str::len)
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
    let mut cmd = Command::new(python);
    cmd.current_dir(&dir)
        .args(["-I", "-c", script])
        .env("LC_ALL", "C.UTF-8");
    match tz {
        Some(z) => cmd.env("TZ", z),
        None => cmd.env_remove("TZ"),
    };
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.success(),
    )
}

fn prints_what_node_prints(name: &str, source: &str, tz: &str, node: &str) {
    let path = format!("src/{name}.ts");
    let script =
        format!("import sys; sys.path.insert(0, '.'); from pkg.{name} import probe; probe()");
    for python in pythons() {
        for split in [false, true] {
            let (stdout, stderr, ok) =
                run(name, &[(&path, source)], split, &python, Some(tz), &script);
            assert!(ok, "{python} split={split} TZ={tz}:\n{stderr}");
            assert_eq!(stdout, node, "{python} split={split} TZ={tz}");
        }
    }
}

#[test]
fn parsed_forms_print_what_node_prints_in_utc() {
    prints_what_node_prints(
        "parse",
        include_str!("fixtures/dt3/parse.ts"),
        "UTC",
        include_str!("fixtures/dt3/parse.utc.node.txt"),
    );
}

#[test]
fn parsed_forms_print_what_node_prints_in_new_york() {
    prints_what_node_prints(
        "parse",
        include_str!("fixtures/dt3/parse.ts"),
        "America/New_York",
        include_str!("fixtures/dt3/parse.ny.node.txt"),
    );
}

/// A string V8's legacy parser reads that the list does not name is refused at run time, in `Date.parse` and in
/// `new Date(string)`; a string without a digit is NaN (V8 never reads one).
#[test]
fn a_string_outside_the_list_is_refused() {
    let source = "export function probe(s: string): string { return String(Date.parse(s)) + \" \" + String(new Date(s).getTime()); }\n";
    let script = "import sys; sys.path.insert(0, '.')\nfrom pkg.refuse import probe\nfor s in sys.argv[1:]:\n  try:\n    print(repr(s), probe(s))\n  except TypeError as e:\n    print(repr(s), 'refused' if 'outside the subset' in str(e) else 'WRONG ' + str(e))\n";
    let strings = [
        "Dec 21 26",
        "12/21/26",
        "Dec 21 2026 10:60",
        "Dec 21 2026 10:00 PM",
        "Dec 21 2026 10:00 EST",
        "foo 2026",
        "2026-12-21x",
        "20261221",
        "Dec 21st 2026",
        "x",
        "",
        "Monday morning",
    ];
    let expected = [
        "refused", "refused", "refused", "refused", "refused", "refused", "refused", "refused",
        "refused", "NaN NaN", "NaN NaN", "NaN NaN",
    ];
    let modules = crabpot::compile_modules(&[("src/refuse.ts", source)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    for python in pythons() {
        let dir = std::env::temp_dir().join(format!(
            "crabpot-dt3-refuse-{}-{}",
            std::process::id(),
            python.len()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let package = dir.join("pkg");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(package.join("__init__.py"), "").unwrap();
        std::fs::write(package.join("_crabpot_runtime.py"), crabpot::RUNTIME).unwrap();
        for (sub, text) in crabpot::RUNTIME_SUBMODULES {
            std::fs::write(
                package.join(format!("{sub}.py")),
                crabpot::runtime_submodule(text, "._crabpot_runtime"),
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
        let out = Command::new(&python)
            .current_dir(&dir)
            .args(["-I", "-c", script, "--"])
            .args(strings)
            .env("TZ", "UTC")
            .output()
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            out.status.success(),
            "{python}:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let got = String::from_utf8(out.stdout).unwrap();
        for (s, want) in strings.iter().zip(expected) {
            assert!(
                got.contains(&format!("{s:?} {want}\n"))
                    || got.contains(&format!("'{s}' {want}\n")),
                "{python}: {s:?} should be {want}:\n{got}"
            );
        }
    }
}

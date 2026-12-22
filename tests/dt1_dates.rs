//! J105-DT1 (C12c `Date`): the Date value prints what Node v26.13.0 prints, in `TZ=UTC` and in
//! `TZ=America/New_York` (DST). Each fixture under `tests/fixtures/dt1/` prints strings only (`console.log`), so its
//! bytes compare with the `.<zone>.node.txt` recorded beside it (Node run with that `TZ`). Every Python the
//! environment names runs it (`CRABPOT_PYTHON`, and `CRABPOT_FLOOR_PYTHON` / `CRABPOT_B3_PYTHON` when set), with the
//! runtime as one file and as the core with its submodules beside it, where `_date.py` loads only when a Date is
//! made and `zoneinfo` only when local time is read in a zone other than UTC.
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
/// `script` in `python` with `TZ` set to `tz` (`None`: unset). Answers (stdout, stderr, success).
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
        "crabpot-dt1-{tag}-{split}-{}-{}-{}",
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
    cmd.current_dir(&dir).args(["-I", "-c", script]);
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
fn dates_print_what_node_prints_in_utc() {
    prints_what_node_prints(
        "observe",
        include_str!("fixtures/dt1/observe.ts"),
        "UTC",
        include_str!("fixtures/dt1/observe.utc.node.txt"),
    );
}

#[test]
fn dates_print_what_node_prints_in_new_york() {
    prints_what_node_prints(
        "observe",
        include_str!("fixtures/dt1/observe.ts"),
        "America/New_York",
        include_str!("fixtures/dt1/observe.ny.node.txt"),
    );
}

#[test]
fn utc_answers_every_year_node_does() {
    prints_what_node_prints(
        "observe_utc",
        include_str!("fixtures/dt1/observe_utc.ts"),
        "UTC",
        include_str!("fixtures/dt1/observe_utc.utc.node.txt"),
    );
}

const LOCAL: &str = "export function probe(y: number): unknown { return [new Date(y, 6, 20).getTime(), Date.parse(String(y) + '-07-20T00:00')]; }\n";

/// Local time a zone does not prove is refused loudly (Node answers each of these): a year outside 1970..2037 in
/// New York, a zone the table does not hold, `TZ` empty (Node: `GMT+00:00`) or unset (Node: the machine's zone).
#[test]
fn local_time_outside_what_is_proven_is_refused() {
    let python = &pythons()[0];
    let cases: [(Option<&str>, i32); 5] = [
        (Some("America/New_York"), 1969),
        (Some("America/New_York"), 2040),
        (Some("Asia/Tokyo"), 2026),
        (Some(""), 2026),
        (None, 2026),
    ];
    for (tz, year) in cases {
        let script = format!(
            "import sys; sys.path.insert(0, '.'); from pkg.local import probe; print(probe({year}))"
        );
        let (stdout, stderr, ok) = run(
            "local",
            &[("src/local.ts", LOCAL)],
            true,
            python,
            tz,
            &script,
        );
        assert!(
            !ok && stderr.contains("is outside the subset") && stdout.is_empty(),
            "TZ={tz:?} {year}: {stdout}{stderr}"
        );
    }
    // UTC answers need no zone: the same year in New York's proven range answers.
    let script =
        "import sys; sys.path.insert(0, '.'); from pkg.local import probe; print(probe(2026))";
    let (stdout, stderr, ok) = run(
        "local",
        &[("src/local.ts", LOCAL)],
        true,
        python,
        Some("America/New_York"),
        script,
    );
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "[1784520000000, 1784520000000]\n");
}

/// `_date.py` loads only when a Date is made; `zoneinfo` only when local time is read in New York.
#[test]
fn date_and_zoneinfo_load_only_when_needed() {
    let plain = "export function probe(): unknown { return 1 + 1; }\n";
    let utc = "export function probe(): unknown { return new Date(2026, 0, 1).getTime(); }\n";
    let python = &pythons()[0];
    let check = |name: &str, source: &str, tz: &str| {
        let path = format!("src/{name}.ts");
        let script = format!(
            "import sys; sys.path.insert(0, '.'); from pkg.{name} import probe; probe(); print('pkg._date' in sys.modules, 'zoneinfo' in sys.modules)"
        );
        let (stdout, stderr, ok) = run(name, &[(&path, source)], true, python, Some(tz), &script);
        assert!(ok, "{stderr}");
        stdout
    };
    assert_eq!(check("plain", plain, "America/New_York"), "False False\n");
    assert_eq!(check("utc", utc, "UTC"), "True False\n");
    assert_eq!(check("utc", utc, "America/New_York"), "True True\n");
}

/// A host's global class adapter `Date` (a host that reads the local calendar from its own clock) loads beside the
/// core rows `global.Date.new` / `.new.now`, and `new Date()` still constructs the host's class: the lowering selects
/// a global class adapter before any `position = "new"` core row, and a class carries no proof, so spec 4.1 point 2
/// (a global adapter a core row also means) does not apply to it. Before J105-DT1 no core row was named `Date`.
#[test]
fn a_host_class_adapter_named_date_keeps_new_date() {
    let dir = std::env::temp_dir().join(format!("crabpot-dt1-host-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("adapters.py"), "class HostDate:\n    pass\n").unwrap();
    let toml = "generator = \"crabpot (test host)\"\nadapter_source = \"adapters.py\"\n\n[[adapter]]\nname = \"Date\"\npy_name = \"HostDate\"\nkind = \"class\"\nmethods = [\"getFullYear\"]\nwhy = \"test: the host's own calendar class\"\n";
    let host = crabpot::Host::parse_named(toml, &dir, "crabpot.toml", false)
        .unwrap_or_else(|e| panic!("{e}"));
    let hosted = crabpot::Options {
        host: std::sync::Arc::new(host),
        ..options()
    };
    let py = crabpot::compile(
        "export function year(): number {\n  const d = new Date();\n  return d.getFullYear();\n}\n",
        "src/year.ts",
        &hosted,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(py.contains("HostDate()"), "{py}");
    assert!(!py.contains("_js_dt_new"), "{py}");
    // Without the adapter the same source is the core row.
    let core = crabpot::compile(
        "export function year(): number {\n  const d = new Date();\n  return d.getFullYear();\n}\n",
        "src/year.ts",
        &options(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(core.contains("_js_dt_new()"), "{core}");
    let _ = std::fs::remove_dir_all(&dir);
}

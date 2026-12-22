//! J105-DT2 (C12c `Date`): the Date getters, setters and formats print what Node v26.13.0 prints, in `TZ=UTC` and in
//! `TZ=America/New_York` (DST). Each fixture under `tests/fixtures/dt2/` prints strings only (`console.log`), so its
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
    locale: &str,
    script: &str,
) -> (String, String, bool) {
    let modules = crabpot::compile_modules(sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dt2-{tag}-{split}-{}-{}-{}",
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
    // The locale the toLocale*String rows answer in is read from these (en-US for `C.UTF-8`).
    cmd.current_dir(&dir)
        .args(["-I", "-c", script])
        .env("LC_ALL", locale);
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
            let (stdout, stderr, ok) = run(
                name,
                &[(&path, source)],
                split,
                &python,
                Some(tz),
                "C.UTF-8",
                &script,
            );
            assert!(ok, "{python} split={split} TZ={tz}:\n{stderr}");
            assert_eq!(stdout, node, "{python} split={split} TZ={tz}");
        }
    }
}

/// A Date method is a dictionary row (`method.getFullYear`, ...): a call of it is the row's helper, not the generic
/// property call (`_js_call_member`) that every other name takes.
#[test]
fn a_date_getter_is_a_dictionary_row() {
    let source =
        "export function year(d: Date): number {\n  return d.getFullYear() + d.getUTCDay();\n}\n";
    let py =
        crabpot::compile(source, "src/year.ts", &options()).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(py.contains("_js_m_getFullYear(d)"), "{py}");
    assert!(py.contains("_js_m_getUTCDay(d)"), "{py}");
    assert!(!py.contains("_js_call_member"), "{py}");
}

#[test]
fn setters_print_what_node_prints_in_utc() {
    prints_what_node_prints(
        "set",
        include_str!("fixtures/dt2/set.ts"),
        "UTC",
        include_str!("fixtures/dt2/set.utc.node.txt"),
    );
}

#[test]
fn setters_print_what_node_prints_in_new_york() {
    prints_what_node_prints(
        "set",
        include_str!("fixtures/dt2/set.ts"),
        "America/New_York",
        include_str!("fixtures/dt2/set.ny.node.txt"),
    );
}

/// A setter is a dictionary row, and the call writes the helper, not the generic property call.
#[test]
fn a_date_setter_is_a_dictionary_row() {
    let source = "export function bump(d: Date): number {\n  return d.setHours(1, 2) + d.setUTCDate(3) + d.setTime(4);\n}\n";
    let py =
        crabpot::compile(source, "src/bump.ts", &options()).unwrap_or_else(|e| panic!("{e:?}"));
    for helper in [
        "_js_m_setHours(d, 1, 2)",
        "_js_m_setUTCDate(d, 3)",
        "_js_m_setTime(d, 4)",
    ] {
        assert!(py.contains(helper), "{helper}: {py}");
    }
    assert!(!py.contains("_js_call_member"), "{py}");
}

#[test]
fn formats_print_what_node_prints_in_utc() {
    prints_what_node_prints(
        "format",
        include_str!("fixtures/dt2/format.ts"),
        "UTC",
        include_str!("fixtures/dt2/format.utc.node.txt"),
    );
}

#[test]
fn formats_print_what_node_prints_in_new_york() {
    prints_what_node_prints(
        "format",
        include_str!("fixtures/dt2/format.ts"),
        "America/New_York",
        include_str!("fixtures/dt2/format.ny.node.txt"),
    );
}

const LOCALE: &str = "export function probe(): unknown { return [new Date(0).toLocaleDateString(), new Date(0).toUTCString()]; }\n";

/// The no-argument `toLocale*String` forms answer in en-US only: Node takes its locale from `LC_ALL`, `LC_MESSAGES` and
/// `LANG`, and a process in any other locale (or with an empty value) is refused loudly where Node answers in that
/// locale (en-GB prints `01/01/1970`). Without a locale, or with an en-US or C one, it answers. `toUTCString` needs none.
#[test]
fn a_locale_that_is_not_en_us_is_refused() {
    let python = &pythons()[0];
    let script =
        "import sys; sys.path.insert(0, '.'); from pkg.locale import probe; print(probe())";
    for (locale, refused) in [
        ("en_GB.UTF-8", true),
        ("th_TH.UTF-8", true),
        ("", true),
        ("posix", true),
        ("en_US.UTF-8", false),
        ("C", false),
        ("POSIX", false),
        ("C.UTF-8", false),
    ] {
        let (stdout, stderr, ok) = run(
            "locale",
            &[("src/locale.ts", LOCALE)],
            true,
            python,
            Some("UTC"),
            locale,
            script,
        );
        if refused {
            assert!(
                !ok && stderr.contains("is outside the subset") && stdout.is_empty(),
                "{locale:?}: {stdout}{stderr}"
            );
        } else {
            assert!(ok, "{locale:?}: {stderr}");
            assert_eq!(
                stdout, "['1/1/1970', 'Thu, 01 Jan 1970 00:00:00 GMT']\n",
                "{locale:?}"
            );
        }
    }
}

/// A format is a dictionary row, and the call writes the helper, not the generic property call.
#[test]
fn a_date_format_is_a_dictionary_row() {
    let source = "export function text(d: Date): string {\n  return d.toUTCString() + d.toDateString() + d.toTimeString() + d.toLocaleString();\n}\n";
    let py =
        crabpot::compile(source, "src/text.ts", &options()).unwrap_or_else(|e| panic!("{e:?}"));
    for helper in [
        "_js_m_toUTCString(d)",
        "_js_m_toDateString(d)",
        "_js_m_toTimeString(d)",
        "_js_m_toLocaleString(d)",
    ] {
        assert!(py.contains(helper), "{helper}: {py}");
    }
    assert!(!py.contains("_js_call_member"), "{py}");
}

/// A Date in arithmetic with an `any` operand is ToNumber of the Date (its time value), not Python's own operator.
#[test]
fn dates_in_arithmetic_print_what_node_prints() {
    for (tz, node) in [
        ("UTC", include_str!("fixtures/dt2/arith.utc.node.txt")),
        (
            "America/New_York",
            include_str!("fixtures/dt2/arith.ny.node.txt"),
        ),
    ] {
        prints_what_node_prints("arith", include_str!("fixtures/dt2/arith.ts"), tz, node);
    }
}

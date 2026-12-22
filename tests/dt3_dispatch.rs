//! J105-DT3 row 0: a method name that a core row (`method.getFullYear`) and a compiled class both declare is called
//! through `_js_dispatch(x, "getFullYear", _js_m_getFullYear)`, where it used to be `_js_invoke(x, "getFullYear")`
//! (bantamkit's host class adapter `Date` declares `getFullYear`, `getMonth`, `getDate`). The receiver decides: an
//! instance of the class (or an object holding its own function of that name) runs its own method, a Date the row.
//! The fixture prints what Node v26.13.0 printed (`dispatch.utc.node.txt`) in every Python the environment names.
use std::process::Command;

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

#[test]
fn a_host_class_method_and_a_date_row_share_the_dispatch() {
    let source = include_str!("fixtures/dt3/dispatch.ts");
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let py =
        crabpot::compile(source, "src/dispatch.ts", &options).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        py.contains(r#"_js_dispatch(x, "getFullYear", _js_m_getFullYear)"#),
        "{py}"
    );
    let modules = crabpot::compile_modules(&[("src/dispatch.ts", source)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    for python in pythons() {
        let dir = std::env::temp_dir().join(format!(
            "crabpot-dt3-{}-{}",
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
            .args([
                "-I",
                "-c",
                "import sys; sys.path.insert(0, '.'); from pkg.dispatch import probe; probe()",
            ])
            .env("TZ", "UTC")
            .env("LC_ALL", "C.UTF-8")
            .output()
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            out.status.success(),
            "{python}:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            include_str!("fixtures/dt3/dispatch.utc.node.txt"),
            "{python}"
        );
    }
}

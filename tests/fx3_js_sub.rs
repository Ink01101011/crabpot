//! J105-FX3 row 4 (OPR M1, the general part): a binary `-` or `-=` an operand of which is not
//! proven a number or a BigInt goes through `_js_sub` (ToNumeric of each side, two BigInts
//! exactly, a BigInt and a number JS's catchable TypeError). At ec146e3 Python's own `-` raised a
//! TypeError no JS `catch` meant (`"12" - 1`, `null - 1`) or answered a Set difference. The
//! fixtures are J105-OPR's `p19` and `p19b` and this unit's `r4_sub_any`; Node's answers
//! (`.node.txt`) were recorded once by Node v26.13.0 with `fixtures/fx3/node_probe.mjs` (each
//! fixture's `probe()` printed), and are never edited.
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// Compiles `src` (split runtime) and prints its `probe()` under the gate Python.
fn probe(name: &str, src: &str) -> String {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let path = format!("src/{name}.ts");
    let modules = crabpot::compile_modules(&[(&path, src)], &options)
        .unwrap_or_else(|lines| panic!("{name}: refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-fx3s-{name}-{}", std::process::id()));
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
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", &format!("import pkg.{name} as m; print(m.probe())")])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    if out.status.success() {
        String::from_utf8(out.stdout).unwrap()
    } else {
        format!("RAISED\n{}", String::from_utf8_lossy(&out.stderr))
    }
}

#[test]
fn a_minus_on_values_not_proven_numbers_is_js_subtraction() {
    for (name, src, node) in [
        (
            "p19_minus_pow_known",
            include_str!("fixtures/fx3/p19_minus_pow_known.ts"),
            include_str!("fixtures/fx3/p19_minus_pow_known.node.txt"),
        ),
        (
            "p19b_minus_silent",
            include_str!("fixtures/fx3/p19b_minus_silent.ts"),
            include_str!("fixtures/fx3/p19b_minus_silent.node.txt"),
        ),
        (
            "r4_sub_any",
            include_str!("fixtures/fx3/r4_sub_any.ts"),
            include_str!("fixtures/fx3/r4_sub_any.node.txt"),
        ),
    ] {
        assert_eq!(probe(name, src), node, "{name}: Python answers Node's");
    }
}

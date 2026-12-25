//! J105-G1F's check, accepted by the owner on 2026-12-24 (J105-G1IN): a class that another compile unit made, called
//! without `new`. The two units share one runtime and meet only through the values a caller hands over; the
//! `.node.txt` was recorded once by running Node v26.13.0 on both sources.
mod b3_support;

const LIB: &str = include_str!("fixtures/g1in_units/lib.mjs");

/// `l` is the object a caller builds of the first unit's exports.
fn agree(name: &str, file: &str, source: &str, node: &str) {
    let dir = std::env::temp_dir().join(format!("crabpot-g1in-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    let write = |file: &str, text: &str| std::fs::write(package.join(file), text).unwrap();
    write("__init__.py", "");
    write("_crabpot_runtime.py", crabpot::runtime_single());
    for source in [("lib.mjs", LIB), (file, source)] {
        let unit = crabpot::compile_modules(&[source], &b3_support::options()).unwrap();
        write(&format!("{}.py", unit[0].py_module), &unit[0].code);
    }
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let program = format!(
        "import pkg.lib as l, pkg.{name} as u\nprint(u.answers({{k: getattr(l, k) for k in ('C', 'E', 'f', 'run')}}))"
    );
    let out = std::process::Command::new(python)
        .current_dir(&dir)
        .args(["-c", &program])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(String::from_utf8_lossy(&out.stdout), node, "{name}: {err}");
}

#[test]
fn a_class_of_another_unit_is_not_called_without_new() {
    agree(
        "use",
        "use.mjs",
        include_str!("fixtures/g1in_units/use.mjs"),
        include_str!("fixtures/g1in_units/use.node.txt"),
    );
}

/// In TypeScript where the written type is lost (`any`).
#[test]
fn a_class_of_another_unit_reaches_typescript_through_any() {
    agree(
        "typed",
        "typed.ts",
        include_str!("fixtures/g1in_units/typed.ts"),
        include_str!("fixtures/g1in_units/typed.node.txt"),
    );
}

/// J105-G1K: what is read out of an untyped value, or answered by one, is untyped too.
#[test]
fn a_class_read_out_of_any_is_not_called_without_new() {
    agree(
        "out_of_any",
        "out_of_any.ts",
        include_str!("fixtures/g1in_units/out_of_any.ts"),
        include_str!("fixtures/g1in_units/out_of_any.node.txt"),
    );
}

/// The check stays off a call of a value whose written type is a function's, however it was read.
#[test]
fn a_typed_local_is_called_unchecked() {
    let checks = |source: &str| {
        let unit = crabpot::compile_modules(&[("m.ts", source)], &b3_support::options()).unwrap();
        unit[0].code.matches("isinstance(").count()
    };
    let typed = "type L = { f: (x: number) => number; all: ((x: number) => number)[] };\n\
        export function one(l: L) { const f = l.f; return f(1); }\n\
        export function each(l: L) { let s = 0; for (const f of l.all) s += f(s); return s; }\n\
        export function apart({ f }: L) { return f(1); }\n";
    assert_eq!(checks(typed), 0);
    assert_eq!(checks(&typed.replace("(l: L)", "(l: any)")), 2);
}

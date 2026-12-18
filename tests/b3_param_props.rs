//! ADLC B3 (#27), B3-X4: a constructor parameter property (`public` / `private` / `protected` /
//! `readonly` on a constructor parameter, alone, combined, with or without a default) is refused at
//! compile time in a plain class, an Error subclass and a `[[python_args]]` class. Node's type
//! stripping rejects the syntax, and crabpot would otherwise compile it with the property silently
//! `undefined`.
mod b3_support;

const REFUSAL: &str =
    "constructor parameter property (public/private/protected/readonly) is outside the subset";

/// Each parameter text carries one parameter property: the first seven without a default, the last
/// seven with one (each modifier and combination, both ways).
const PARAMS: &[&str] = &[
    "public y: number",
    "private x: string",
    "protected z: number",
    "readonly p: number",
    "public readonly w: number",
    "private readonly v: number",
    "protected readonly u: number",
    "public y = 1",
    "private x = 'a'",
    "protected z = 2",
    "readonly p: number = 3",
    "public readonly w: number = 4",
    "private readonly v: number = 5",
    "protected readonly u: number = 6",
];

#[test]
fn a_plain_class_parameter_property_stays_refused() {
    for param in PARAMS {
        let source = format!(
            "export class P {{\n  constructor({param}) {{}}\n}}\nexport function probe(): string {{ return String(new P(1).constructor.name); }}\n"
        );
        b3_support::refused(&[("src/b3pp_plain.ts", &source)], REFUSAL);
    }
}

#[test]
fn an_error_subclass_parameter_property_stays_refused() {
    for param in PARAMS {
        let source = format!(
            "export class E extends Error {{\n  constructor({param}) {{\n    super(\"a\");\n  }}\n}}\nexport function probe(): string {{ return String(new E(1).message); }}\n"
        );
        b3_support::refused(&[("src/b3pp_error.ts", &source)], REFUSAL);
    }
}

#[test]
fn a_parameter_property_beside_plain_parameters_stays_refused() {
    let source = "export class P {\n  constructor(a: number, private b: number) {}\n}\nexport function probe(): string { return String(new P(1, 2).constructor.name); }\n";
    b3_support::refused(&[("src/b3pp_mixed.ts", source)], REFUSAL);
}

/// A `[[python_args]]` class: the row names it, as `j103_ux2.rs` does, so the class is built on
/// the Python exception base.
fn python_args_refused(param: &str) {
    const ROWS: &str = "[[python_args]]\nmodule = \"t.ts\"\nname = \"AppError\"\nwhy = \"Python is the reference.\"\n";
    let source = format!(
        "export class AppError extends Error {{\n  constructor({param}) {{\n    super(\"a\");\n  }}\n}}\n"
    );
    let host = crabpot::host::Host::parse(ROWS, std::path::Path::new(".")).unwrap();
    let options = crabpot::Options {
        host: std::sync::Arc::new(host),
        ..crabpot::Options::default()
    };
    match crabpot::compile(&source, "t.ts", &options) {
        Ok(_) => panic!("compiled, not refused: {param}"),
        Err(lines) => assert!(
            lines.iter().any(|l| l.contains(REFUSAL)),
            "expected {REFUSAL:?} for {param:?} in {lines:?}"
        ),
    }
}

#[test]
fn a_python_args_class_parameter_property_stays_refused() {
    for param in PARAMS {
        python_args_refused(param);
    }
}

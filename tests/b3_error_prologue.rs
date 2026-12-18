//! ADLC B3 (#27), R2.18: statements before `super(...)` in an Error subclass.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t18_error_prologue.ts");
const NODE: &str = include_str!("fixtures/b3/t18_error_prologue.node.txt");

#[test]
fn t18_error_prologue() {
    let got = b3_support::run("t18", &[("src/t18.ts", SOURCE)], "t18");
    assert_eq!(got, NODE);
}

const ORDER: &str = include_str!("fixtures/b3/t18_error_prologue_order.ts");
const ORDER_NODE: &str = include_str!("fixtures/b3/t18_error_prologue_order.node.txt");

#[test]
fn prologue_runs_before_fields_and_the_rest() {
    let got = b3_support::run("t18o", &[("src/t18o.ts", ORDER)], "t18o");
    assert_eq!(got, ORDER_NODE);
}

fn ctor(body: &str) -> String {
    format!(
        "class E extends Error {{\n  x = 1;\n  constructor(m: string) {{\n{body}\n  }}\n}}\nexport function probe(): string {{ return String(new E(\"a\").message); }}\n"
    )
}

#[test]
fn a_prologue_that_names_this_super_new_target_or_returns_stays_refused() {
    for body in [
        "    this.x = 2;\n    super(m);",
        "    const t = () => this;\n    super(m);",
        "    if (!m) return;\n    super(m);",
        "    const n = new.target;\n    super(m);",
    ] {
        let source = ctor(body);
        b3_support::refused(&[("src/t18r.ts", &source)], "before super(...)");
    }
}

#[test]
fn a_second_or_nested_super_stays_refused() {
    for body in [
        "    super(m);\n    super(m);",
        "    if (m) { super(m); }\n    super(m);",
    ] {
        let source = ctor(body);
        b3_support::refused(&[("src/t18s.ts", &source)], "super(...)");
    }
    let source = ctor("    const a = 1;\n    if (a) { super(m); }");
    b3_support::refused(&[("src/t18s.ts", &source)], "super(...)");
}

//! ADLC B3 (#27): a class field holding an arrow function (`f = (n) => n * 2`).
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t10_class_field_arrow.ts");
const NODE: &str = include_str!("fixtures/b3/t10_class_field_arrow.node.txt");

/// The arrow is a `def` written inside `__init__` (each instance has its own), and it reads
/// `this`, a module binding and a constructor-assigned field as Node does.
#[test]
fn t10_class_field_arrow() {
    let got = b3_support::run("t10", &[("src/t10.ts", SOURCE)], "t10");
    assert_eq!(got, NODE);
}

/// A field initializer does not see the constructor's parameters, but Python's `__init__` scope
/// does: a name both declare is refused, not read from the wrong scope (Node reads the module's).
#[test]
fn t10_refuses_a_field_that_reads_a_name_the_constructor_declares() {
    for field in ["f = () => p;", "v = p;"] {
        let source = format!(
            "const p = 100;\nclass A {{\n  {field}\n  g: number;\n  constructor(p: number) {{ this.g = p; }}\n}}\nexport function probe(): string {{ return String(new A(1).g); }}\n"
        );
        b3_support::refused(
            &[("src/t10r.ts", &source)],
            "class field initializer that reads `p`, also declared by the constructor",
        );
    }
}

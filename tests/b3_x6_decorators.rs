//! ADLC B3 (#27), X6 bug 3: a decorator in any position is refused at compile time, naming it. A
//! constructor-parameter or method-parameter decorator used to compile with the decorator dropped.
mod b3_support;

#[test]
fn every_decorator_position_is_refused_naming_the_decorator() {
    let cases: [(&str, &str); 17] = [
        ("@dec class A { x = 1; }", "decorator @dec"),
        (
            "class A { @dec m(): number { return 1; } }",
            "decorator @dec",
        ),
        ("class A { @dec x = 1; }", "decorator @dec"),
        (
            "class A { @dec get g(): number { return 1; } }",
            "decorator @dec",
        ),
        ("class A { @dec set s(v: number) {} }", "decorator @dec"),
        ("class A { @dec accessor v = 1; }", "decorator @dec"),
        ("class A { @dec static s = 1; }", "decorator @dec"),
        (
            "class A { @dec.e(1) m(): number { return 1; } }",
            "decorator @dec.e(1)",
        ),
        (
            "class A { constructor(@dec p: number) {} }",
            "decorator @dec",
        ),
        (
            "class A { constructor(@dec public p: number) {} }",
            "decorator @dec",
        ),
        (
            "class A { m(@dec p: number): number { return p; } }",
            "decorator @dec",
        ),
        (
            "class A { m(a: number, @dec() p: number): number { return p; } }",
            "decorator @dec()",
        ),
        ("class A { m(@dec ...x: number[]) {} }", "decorator @dec"),
        (
            "class A { constructor(@dec ...x: number[]) {} }",
            "decorator @dec",
        ),
        (
            "class A { static m(@dec ...x: number[]) {} }",
            "decorator @dec",
        ),
        ("export @dec class A {}", "decorator @dec"),
        ("@dec export class A {}", "decorator @dec"),
    ];
    for (declaration, expected) in cases {
        let source = format!(
            "function dec(..._a: any[]): any {{ return undefined; }}\n{declaration}\nexport function probe(): string {{ return \"x\"; }}\n"
        );
        b3_support::refused(&[("src/x6d.ts", &source)], expected);
    }
}

/// A class with no decorator still compiles.
#[test]
fn a_class_without_decorators_still_compiles() {
    let source = "class A { constructor(p: number) { this.p = p; } p: number; m(a: number): number { return a + this.p; } }\nexport function probe(): string { return String(new A(1).m(2)); }\n";
    assert_eq!(
        b3_support::run("x6d", &[("src/x6d.ts", source)], "x6d"),
        "3\n"
    );
}

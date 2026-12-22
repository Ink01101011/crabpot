//! ADLC B3 (#27), R2.7: object-literal method shorthand.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t07_object_method.ts");
const NODE: &str = include_str!("fixtures/b3/t07_object_method.node.txt");

#[test]
fn t07_object_method() {
    let got = b3_support::run("t07", &[("src/t07.ts", SOURCE)], "t07");
    assert_eq!(got, NODE);
}

/// J105-FM3: a method that uses `this` compiles (FM1 spec 3, `tests/fm3_this.rs`); one that uses
/// `super` (the object's prototype, `[[HomeObject]]`) stays refused.
#[test]
fn a_method_that_uses_super_is_refused() {
    let source = "export const o = { n: 1, get(): number { return super.n; } };\n";
    b3_support::refused(
        &[("src/t07b.ts", source)],
        "object method that uses this, super or arguments",
    );
}

/// The textual `this` scan of `object` reads the method's code without its comments; this
/// spelling hides `arguments` from it (an escape), and a later stage refuses it. This pin keeps that so.
/// J105-FM2b: the later stage words it `arguments read as a value` (a function that does not own
/// its `arguments` by its text reads none).
#[test]
fn a_method_spelling_arguments_with_an_escape_is_refused() {
    let source = "export const o = { get(): number { return argu\\u006dents.length; } };\n";
    b3_support::refused(
        &[("src/t07c.ts", source)],
        "unsupported arguments read as a value",
    );
}

/// R2.24: a comment in `new/*c*/.target` no longer hides `new.target` from the textual scan, so the
/// receiver check refuses the method itself.
#[test]
fn a_method_spelling_new_target_with_a_comment_is_refused() {
    let source = "export const o = { get(): any { return new/*c*/.target; } };\n";
    b3_support::refused(
        &[("src/t07d.ts", source)],
        "object method that uses this, super or arguments",
    );
}

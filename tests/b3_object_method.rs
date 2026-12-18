//! ADLC B3 (#27), R2.7: object-literal method shorthand.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t07_object_method.ts");
const NODE: &str = include_str!("fixtures/b3/t07_object_method.node.txt");

#[test]
fn t07_object_method() {
    let got = b3_support::run("t07", &[("src/t07.ts", SOURCE)], "t07");
    assert_eq!(got, NODE);
}

#[test]
fn a_method_that_uses_this_is_refused() {
    let source = "export const o = { n: 1, get(): number { return this.n; } };\n";
    b3_support::refused(
        &[("src/t07b.ts", source)],
        "object method that uses this, super or arguments",
    );
}

/// The textual `this` scan of `object` reads source text; these two spellings hide `arguments`
/// and `new.target` from it, and a later stage refuses them. These pins keep that so.
#[test]
fn a_method_spelling_arguments_with_an_escape_is_refused() {
    let source = "export const o = { get(): number { return argu\\u006dents.length; } };\n";
    b3_support::refused(&[("src/t07c.ts", source)], "unsupported global arguments");
}

#[test]
fn a_method_spelling_new_target_with_a_comment_is_refused() {
    let source = "export const o = { get(): any { return new/*c*/.target; } };\n";
    b3_support::refused(&[("src/t07d.ts", source)], "unsupported expression");
}

//! ADLC B3 (#27), R2.24: an object-literal method whose comments name `this`, `super`,
//! `arguments` or `new.target`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t23a_method_comment.ts");
const NODE: &str = include_str!("fixtures/b3/t23a_method_comment.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t23a", &[("src/t23a.ts", SOURCE)], "t23a");
    assert_eq!(got, NODE);
}

#[test]
fn a_method_that_uses_this_beside_a_comment_is_refused() {
    let source = "export const o = { n: 1, get(): number { /* this */ return this.n; } };\n";
    b3_support::refused(
        &[("src/t23ab.ts", source)],
        "object method that uses this, super or arguments",
    );
}

#[test]
fn a_method_that_names_this_in_a_string_stays_refused() {
    let source = "export const o = { get(): string { return \"this\"; } };\n";
    b3_support::refused(
        &[("src/t23ac.ts", source)],
        "object method that uses this, super or arguments",
    );
}

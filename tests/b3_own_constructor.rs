//! ADLC B3 (#27), B3-X1: `o.constructor` reads an own data property named `constructor` first.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t25_own_constructor.ts");
const NODE: &str = include_str!("fixtures/b3/t25_own_constructor.node.txt");

#[test]
fn own_constructor_property_answers_as_node() {
    let got = b3_support::run("t25", &[("src/t25.ts", SOURCE)], "t25");
    assert_eq!(got, NODE);
}

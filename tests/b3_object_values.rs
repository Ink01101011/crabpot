//! ADLC B3 (#27), R2.1: `Object.values`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t01_object_values.ts");
const NODE: &str = include_str!("fixtures/b3/t01_object_values.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t01", &[("src/t01.ts", SOURCE)], "t01");
    assert_eq!(got, NODE);
}

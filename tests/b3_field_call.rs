//! ADLC B3 (#27), R2.5: calling a function held in a property.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t05_field_call.ts");
const NODE: &str = include_str!("fixtures/b3/t05_field_call.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t05", &[("src/t05.ts", SOURCE)], "t05");
    assert_eq!(got, NODE);
}

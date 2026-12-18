//! ADLC B3 (#27), R2.2: `Object.freeze` and `Object.isFrozen`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t02_freeze.ts");
const NODE: &str = include_str!("fixtures/b3/t02_freeze.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t02", &[("src/t02.ts", SOURCE)], "t02");
    assert_eq!(got, NODE);
}

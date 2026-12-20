//! ADLC B3 (#27), R2.3: `at`, `findIndex`, `flat`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t03_array_methods.ts");
const NODE: &str = include_str!("fixtures/b3/t03_array_methods.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t03", &[("src/t03.ts", SOURCE)], "t03");
    assert_eq!(got, NODE);
}

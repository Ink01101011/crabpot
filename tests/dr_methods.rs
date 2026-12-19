//! DR-T10 (#48): `match`, `matchAll`, `replace`, `replaceAll` and `split` on `new RegExp` values,
//! and the `d` flag.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/dr/m01_methods.ts");
const NODE: &str = include_str!("fixtures/dr/m01_methods.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-m01", &[("src/m01.ts", SOURCE)], "m01");
    assert_eq!(got, NODE);
}

const STATE_SOURCE: &str = include_str!("fixtures/dr/m02_v8_and_state.ts");
const STATE_NODE: &str = include_str!("fixtures/dr/m02_v8_and_state.node.txt");

#[test]
fn state_and_v8_split_answer_as_node() {
    // `lastIndex` side effects of each method, the `d` flag on `matchAll`, an absent group, and
    // V8's split (a plain search without `y`, the sticky algorithm with it).
    let got = b3_support::run("dr-m02", &[("src/m02.ts", STATE_SOURCE)], "m02");
    assert_eq!(got, STATE_NODE);
}

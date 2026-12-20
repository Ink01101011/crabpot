//! ADLC B3 (#27), R2.2: `Object.freeze` and `Object.isFrozen`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t02_freeze.ts");
const NODE: &str = include_str!("fixtures/b3/t02_freeze.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t02", &[("src/t02.ts", SOURCE)], "t02");
    assert_eq!(got, NODE);
}

const KEYS_SOURCE: &str = include_str!("fixtures/b3/m1_frozen_index_key.ts");
const KEYS_NODE: &str = include_str!("fixtures/b3/m1_frozen_index_key.node.txt");

/// J105-PY2X m1: a write of "²" on a frozen array is a catchable TypeError, as in Node, not the
/// uncatchable ValueError of `int("²")`.
#[test]
fn frozen_array_write_of_a_non_ascii_digit_key_is_a_type_error() {
    let got = b3_support::run("m1", &[("src/m1.ts", KEYS_SOURCE)], "m1");
    assert_eq!(got, KEYS_NODE);
}

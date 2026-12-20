//! DR-T14 (#48), DR13: parity scenarios. Each fixture is a probe whose Node 26.13.0 answer is
//! pinned beside it (`<name>.node.txt`, one fresh Node process per file).
mod b3_support;

const FLAGS_SOURCE: &str = include_str!("fixtures/dr/f01_flags.ts");
const FLAGS_NODE: &str = include_str!("fixtures/dr/f01_flags.node.txt");
const INVALID_SOURCE: &str = include_str!("fixtures/dr/e01_invalid.ts");
const INVALID_NODE: &str = include_str!("fixtures/dr/e01_invalid.node.txt");
const REAL_SOURCE: &str = include_str!("fixtures/dr/x01_real.ts");
const REAL_NODE: &str = include_str!("fixtures/dr/x01_real.node.txt");

#[test]
fn flags_as_node() {
    // every flag alone and the listed combinations, on four pattern/subject pairs, run twice
    let got = b3_support::run("dr-f01", &[("src/f01.ts", FLAGS_SOURCE)], "f01");
    assert_eq!(got, FLAGS_NODE);
}

#[test]
fn invalid_as_node() {
    // 30 invalid patterns (name, instanceof, message) and `String(e)` of five
    let got = b3_support::run("dr-e01", &[("src/e01.ts", INVALID_SOURCE)], "e01");
    assert_eq!(got, INVALID_NODE);
}

#[test]
fn real_patterns_as_node() {
    // X1-X4 against ten subjects each: valid, invalid, astral, lone surrogates, empty, trailing newline
    let got = b3_support::run("dr-x01", &[("src/x01.ts", REAL_SOURCE)], "x01");
    assert_eq!(got, REAL_NODE);
}

//! ADLC B3 (#27), B3-X1: an array callback that grows, shrinks or overwrites its receiver, and
//! `flat(Infinity)` over deep nesting. The expected values are Node 26.13.0's.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t24_live_reads.ts");
const NODE: &str = include_str!("fixtures/b3/t24_live_reads.node.txt");

#[test]
fn callbacks_read_the_receiver_live_as_node() {
    let got = b3_support::run("t24", &[("src/t24.ts", SOURCE)], "t24");
    assert_eq!(got, NODE);
}

#[test]
fn flat_infinity_is_iterative() {
    // Node 26.13.0: depth 5000 answers `[1]`; depth 10000 throws RangeError.
    let source = "export function probe(): string {\n  let a: unknown[] = [1];\n  for (let i = 0; i < 5000; i++) {\n    a = [a];\n  }\n  return JSON.stringify(a.flat(Infinity));\n}\n";
    let got = b3_support::run("t24b", &[("src/t24b.ts", source)], "t24b");
    assert_eq!(got, "[1]\n");
}

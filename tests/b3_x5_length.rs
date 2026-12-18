//! ADLC B3 (#27), X5: assignment to an array's `length`. Pinned from Node 26.13.0.
mod b3_support;

const LENGTH: &str = include_str!("fixtures/b3/x5_length.ts");
const LENGTH_NODE: &str = include_str!("fixtures/b3/x5_length.node.txt");

#[test]
fn array_length_writes_answer_as_node() {
    let got = b3_support::run("x5l", &[("src/x5l.ts", LENGTH)], "x5l");
    assert_eq!(got, LENGTH_NODE);
}

#[test]
fn growing_a_plain_array_through_length_is_refused_at_run_time() {
    let source = "export function probe(): string {\n  const a = [1, 2];\n  a.length = 5;\n  return JSON.stringify(a);\n}\n";
    let err = b3_support::try_run("x5g", &[("src/x5g.ts", source)], "x5g").unwrap_err();
    assert!(
        err.contains("length") && err.contains("outside the subset"),
        "{err}"
    );
}

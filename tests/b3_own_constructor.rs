//! ADLC B3 (#27), B3-X1: `o.constructor` reads an own data property named `constructor` first.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t25_own_constructor.ts");
const NODE: &str = include_str!("fixtures/b3/t25_own_constructor.node.txt");

#[test]
fn own_constructor_property_answers_as_node() {
    let got = b3_support::run("t25", &[("src/t25.ts", SOURCE)], "t25");
    assert_eq!(got, NODE);
}

/// Node: `typeof ({ x: 1 }).constructor` is "function". J105-FM4 (FM1 spec 7.2): the constructor of a
/// plain object is the builtin `Object` read as a value, so the answer is Node's (it was refused).
#[test]
fn bare_constructor_of_a_plain_object_is_object() {
    let got = b3_support::try_run_entry(
        "t25b",
        &[("src/t25b.ts", SOURCE)],
        "t25b",
        "bare_object_constructor",
    )
    .unwrap();
    assert_eq!(got, "\"function\"\n");
}

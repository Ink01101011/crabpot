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

/// REV F1 (9): a hole array grows through `length` up to 2**24 slots; past it the write is
/// refused at run time (V8 would allow 2**32 - 1, which would exhaust memory here).
#[test]
fn growing_a_hole_array_past_the_cap_is_refused() {
    let big = "export function probe(): string {\n  const a = new Array<number>(2);\n  a.length = 20000000;\n  return String(a.length);\n}\n";
    let err = b3_support::try_run("x5b", &[("src/x5b.ts", big)], "x5b").unwrap_err();
    assert!(
        err.contains("past 2**24") && err.contains("outside the subset"),
        "{err}"
    );
    let ok = "export function probe(): string {\n  const a = new Array<number>(2);\n  a.length = 1000;\n  return String(a.length);\n}\n";
    assert_eq!(
        b3_support::run("x5c", &[("src/x5c.ts", ok)], "x5c").trim_end(),
        "1000"
    );
}

/// REV F2: `new Array(n)` past 2**24 gets the same refusal as growth through `length`; the cap
/// itself still allocates.
#[test]
fn new_array_past_the_cap_is_refused() {
    let big = "export function probe(): string {\n  const a = new Array<number>(4294967295);\n  return String(a.length);\n}\n";
    let err = b3_support::try_run("x5n", &[("src/x5n.ts", big)], "x5n").unwrap_err();
    assert!(
        err.contains("past 2**24") && err.contains("outside the subset"),
        "{err}"
    );
    let ok = "export function probe(): string {\n  const a = new Array<number>(1000);\n  return String(a.length);\n}\n";
    assert_eq!(
        b3_support::run("x5o", &[("src/x5o.ts", ok)], "x5o").trim_end(),
        "1000"
    );
}

//! ADLC B3 (#27), R2.4: a data property named like a builtin method, read as a value.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t04_member_data.ts");
const NODE: &str = include_str!("fixtures/b3/t04_member_data.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t04", &[("src/t04.ts", SOURCE)], "t04");
    assert_eq!(got, NODE);
}

#[test]
fn array_method_read_as_value_fails_at_run_time() {
    let source = "export function f(xs: number[]): unknown { return xs.at; }\n\
export function probe(): string { return JSON.stringify(f([1]) === undefined); }\n";
    let err = b3_support::try_run("t04b", &[("src/t04b.ts", source)], "t04b").unwrap_err();
    assert!(
        err.contains("reading the method 'at' as a value is outside the subset"),
        "{err}"
    );
}

//! ADLC B3 (#27), R2.20: `Math.round` and `Date.parse` of an ISO date-time string.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t20_round_parse.ts");
const NODE: &str = include_str!("fixtures/b3/t20_round_parse.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t20", &[("src/t20.ts", SOURCE)], "t20");
    assert_eq!(got, NODE);
}

#[test]
fn date_parse_refuses_what_the_subset_does_not_model() {
    let probe = |text: &str| {
        format!("export function probe(): string {{\n  return String(Date.parse({text}));\n}}\n")
    };
    let dec = probe("\"Dec 18 2026\"");
    let err = b3_support::try_run("t20d", &[("src/t20.ts", &dec)], "t20").unwrap_err();
    assert!(err.contains("not an ISO date-time string"), "{err}");
    let local = probe("\"2026-12-18T10:00\"");
    let err = b3_support::try_run("t20l", &[("src/t20.ts", &local)], "t20").unwrap_err();
    assert!(err.contains("local date-time"), "{err}");
}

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
    // J105-DT3: `Dec 18 2026` is a listed legacy shape now (`tests/dt3_parse.rs`); a two-digit year is not.
    let dec = probe("\"Dec 18 26\"");
    let err = b3_support::try_run("t20d", &[("src/t20.ts", &dec)], "t20").unwrap_err();
    assert!(err.contains("not an ISO date-time string"), "{err}");
    // J105-DT1: a local date-time (no `Z` or offset) is answered in the zone `TZ` names (UTC or
    // America/New_York) and refused in any other or with `TZ` unset: `tests/dt1_dates.rs`.
}

const RANGE: &str = include_str!("fixtures/b3/t20f1_date_range.ts");
const RANGE_NODE: &str = include_str!("fixtures/b3/t20f1_date_range.node.txt");

#[test]
fn date_parse_keeps_nan_and_the_limits_at_the_range_edges() {
    // ECMA-262's time-value range (±8.64e15) and the date-time forms that Node answers NaN for in
    // every time zone (UTC, Asia/Bangkok and America/New_York, probed for the T1 fix).
    let got = b3_support::run("t20f1", &[("src/t20f1.ts", RANGE)], "t20f1");
    assert_eq!(got, RANGE_NODE);
}

#[test]
fn date_parse_refuses_date_only_forms_that_fall_back_to_local_time() {
    // A date-only string with a field outside its ISO range: V8 falls back to its legacy parser and
    // answers a local-time number, which depends on the zone (`0001-13-01` is UTC+7 in Bangkok).
    for text in [
        "0001-13-01",
        "0001-01-32",
        "0001-01-00",
        "0001-01-99",
        "0012-13-01",
        "+000001-13-01",
        "-000000-01-01",
        "-000000",
        "2026-13",
    ] {
        let source = format!(
            "export function probe(): string {{\n  return String(Date.parse(\"{text}\"));\n}}\n"
        );
        let err = b3_support::try_run("t20f1r", &[("src/t20.ts", &source)], "t20").unwrap_err();
        assert!(err.contains("is outside the subset"), "{text}: {err}");
    }
}

//! ADLC B3 (#27), R2.21: `localeCompare` (owner ruling 2026-12-18: ASCII by ICU's root collation).
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t21_locale_compare.ts");
const NODE: &str = include_str!("fixtures/b3/t21_locale_compare.node.txt");

#[test]
fn t21_locale_compare() {
    let got = b3_support::run("t21", &[("src/t21.ts", SOURCE)], "t21");
    assert_eq!(got, NODE);
}

#[test]
fn locale_compare_refuses_text_outside_ascii_and_locale_arguments() {
    let source =
        "export function probe(): string {\n  return String(\"é\".localeCompare(\"e\"));\n}\n";
    let err = b3_support::try_run("t21n", &[("src/t21.ts", source)], "t21").unwrap_err();
    assert!(
        err.contains("localeCompare of text outside ASCII is outside the subset"),
        "{err}"
    );
    let other =
        "export function probe(): string {\n  return String(\"e\".localeCompare(\"é\"));\n}\n";
    let err = b3_support::try_run("t21m", &[("src/t21.ts", other)], "t21").unwrap_err();
    assert!(err.contains("outside ASCII"), "{err}");
    for call in [
        "a.localeCompare(\"b\", \"en\")",
        "a.localeCompare(\"b\", undefined, {})",
        "a.localeCompare()",
    ] {
        let source = format!("export function f(a: string): number {{ return {call}; }}\n");
        b3_support::refused(
            &[("src/t21.ts", &source)],
            "argument count for .localeCompare",
        );
    }
}

/// Hand-picked ASCII pairs, each sign pinned from Node 26.13.0 under its default (en-US, root
/// collation) locale. The test below only checks these rows; the wider agreement runs (30 000
/// random pairs and all 128 x 128 ASCII pairs) were made outside this repo, against that default
/// locale only: under a `th`, `cs` or `da` default locale Node itself answers differently. Each
/// row is `(a, b, sign)`.
const PAIRS: &[(&str, &str, i32)] = &[
    ("", "", 0),
    ("", "a", -1),
    ("a", "", 1),
    ("a", "ab", -1),
    ("ab", "a", 1),
    ("a", "A", -1),
    ("A", "a", 1),
    ("a", "B", -1),
    ("B", "a", 1),
    ("Ab", "aB", 1),
    ("a\u{0}", "a", 0),
    ("\u{1}\u{7f}", "", 0),
    ("a-b", "a_b", 1),
    ("a b", "ab", -1),
    ("1", "a", -1),
    ("~", "0", -1),
    ("_", "-", -1),
    ("$", "0", -1),
    ("Zebra", "apple", 1),
    ("x10", "x2", -1),
];

#[test]
fn locale_compare_pinned_pairs_and_undefined() {
    let rows: Vec<String> = PAIRS
        .iter()
        .map(|(a, b, _)| format!("{a:?}.localeCompare({b:?})"))
        .collect();
    let want: Vec<String> = PAIRS.iter().map(|(.., s)| s.to_string()).collect();
    let source = format!(
        "export function probe(): string {{\n  const u: any = undefined;\n  const r = [{}, \"a\".localeCompare(u), \"undefined\".localeCompare(u), \"z\".localeCompare(null as any), \"b\".localeCompare(1 as any)];\n  return JSON.stringify(r);\n}}\n",
        rows.join(", ")
    );
    let got = b3_support::run("t21p", &[("src/t21.ts", &source)], "t21");
    assert_eq!(got.trim(), format!("[{},-1,0,1,1]", want.join(",")),);
}

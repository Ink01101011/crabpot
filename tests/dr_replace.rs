//! DR-TX1 (#48): `$` replacement patterns, function replacers and lazy `matchAll`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/dr/r01_replace.ts");
const NODE: &str = include_str!("fixtures/dr/r01_replace.node.txt");

#[test]
fn replacements_replacers_and_lazy_match_all_answer_as_node() {
    // Every `$` form (the edge cases `$0`, `$00`, `$10` with few groups, `$<` without named
    // groups, a trailing `$`), the replacer's arguments with and without named groups and with
    // `d`, non-string replacer results and replacement values, a throwing replacer, a replacer
    // that writes `lastIndex` or the subject binding, and `matchAll` stopped early, read at each
    // step and spread.
    let got = b3_support::run("dr-r01", &[("src/r01.ts", SOURCE)], "r01");
    assert_eq!(got, NODE);
}

const FIX_SOURCE: &str = include_str!("fixtures/dr/r02_fix1.ts");
const FIX_NODE: &str = include_str!("fixtures/dr/r02_fix1.node.txt");

#[test]
fn fix_round_one_answers_as_node() {
    // DR-TX1F1: declared functions called back (or called) with the wrong count of arguments; a
    // plain object's own `toString` / `valueOf` through `String`, a template, `+`, `join`, a
    // replacer's result and a replacement value; `String(groups)` throwing; a stored `matchAll`
    // iterator (`.next()`, for-of, spread, `Array.from`) with Node's `lastIndex` order; and
    // `matchAll` of a string or another primitive.
    let got = b3_support::run("dr-r02", &[("src/r02.ts", FIX_SOURCE)], "r02");
    assert_eq!(got, FIX_NODE);
}

#[test]
fn match_all_helpers_not_modelled_stay_refused() {
    // The iterator's other members are not modelled: reading one is a loud run-time refusal.
    let got = b3_support::try_run(
        "dr-r03",
        &[(
            "src/r03.ts",
            "export function probe(): string {\n  const it = 'ab'.matchAll(/a/g) as unknown as { length: number };\n  return String(it.length);\n}\n",
        )],
        "r03",
    );
    let err = got.expect_err("refused at run time");
    assert!(err.contains("crabpot:"), "{err}");
}

const ASTRAL_SOURCE: &str = include_str!("fixtures/dr/n01_astral_names.ts");
const ASTRAL_NODE: &str = include_str!("fixtures/dr/n01_astral_names.node.txt");

#[test]
fn astral_group_names_answer_as_node() {
    // DR-T14F1 C1: `$<name>`, `\k<name>`, `groups`, `indices.groups`, a replacer's `groups` and the
    // duplicate-name check, with names outside the BMP (literal, `\u{...}`, surrogate pair escapes)
    let got = b3_support::run("dr-n01", &[("src/n01.ts", ASTRAL_SOURCE)], "n01");
    assert_eq!(got, ASTRAL_NODE);
}

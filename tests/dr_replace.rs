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

#[test]
fn a_stored_match_all_iterator_is_still_refused() {
    // The iterator is lazy at run time, but the compiler lets `matchAll` stand only where it is
    // iterated at once (`.next()`, `.length` and the iterator helpers stay refused).
    b3_support::refused(
        &[(
            "src/r02.ts",
            "export function f(s: string): unknown {\n  const it = s.matchAll(/a/g);\n  return it.next();\n}\n",
        )],
        "matchAll anywhere but as a for-of's iterable or an array spread",
    );
}

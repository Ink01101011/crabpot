//! Regular expressions are compiled at their first use, not when a module or the runtime loads; a literal that the
//! runtime may refuse is still built at load (`_js_regexp_waits`).
mod dr_support;

#[test]
fn patterns_are_compiled_at_first_use() {
    let code = include_str!("fixtures/lazy_patterns/literals.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(
        out,
        "a literal: compiled once, at its first use\n\
         what may be refused: built at load\n\
         crabpot: regex literal /a(/ rejected\n\
         four first users at once: one answer\n\
         the runtime's own patterns: compiled at first use\n"
    );
}

//! DR-T12 (#48): regex literals through the run-time RegExp path (DR8).
mod b3_support;
mod dr_support;

const LITERAL: &str = include_str!("fixtures/dr/l01_literal.ts");
const LITERAL_NODE: &str = include_str!("fixtures/dr/l01_literal.node.txt");
const FRESH: &str = include_str!("fixtures/dr/l02_fresh.ts");
const FRESH_NODE: &str = include_str!("fixtures/dr/l02_fresh.node.txt");

fn compile(source: &str) -> Result<String, Vec<String>> {
    crabpot::compile_modules(&[("src/a.ts", source)], &b3_support::options())
        .map(|mut m| m.remove(0).code)
}

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-l01", &[("src/l01.ts", LITERAL)], "l01");
    assert_eq!(got, LITERAL_NODE);
}

#[test]
fn fresh_per_evaluation() {
    let got = b3_support::run("dr-l02", &[("src/l02.ts", FRESH)], "l02");
    assert_eq!(got, FRESH_NODE);
    // The program is shared and hoisted once; each evaluation makes its own object.
    let code = compile("export function f(): RegExp[] {\n  return [/a/y, /a/y, /a/u];\n}\n")
        .unwrap_or_else(|lines| panic!("{lines:?}"));
    assert_eq!(
        code.matches("_js_regexp_program_literal(").count(),
        2,
        "{code}"
    );
    assert_eq!(
        code.matches("_js_regexp_fresh(_JS_REP_0)").count(),
        2,
        "{code}"
    );
}

#[test]
fn early_error_refused() {
    let lines = compile("export const R = /(/u;\n").unwrap_err();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("src/a.ts:1:") && l.contains("syntax error")),
        "{lines:?}"
    );
}

#[test]
fn literal_refusals() {
    b3_support::refused(&[("src/a.ts", "export const R = /a/v;\n")], "regex flag v");
    b3_support::refused(
        &[("src/a.ts", "export const R = /\\p{L}/u;\n")],
        "regex property escape \\p",
    );
    b3_support::refused(
        &[("src/a.ts", "export const R = /[\\P{L}]/iu;\n")],
        "regex property escape \\p",
    );
    // `\\p` is a backslash and a `p`, and `\p` without `u` is the letter `p`: both compile.
    for source in [
        "export const R = /\\\\p/u;\n",
        "export const R = /\\p{L}/;\n",
    ] {
        compile(source).unwrap_or_else(|lines| panic!("{source}: {lines:?}"));
    }
}

#[test]
fn b3_set_stays_on_re() {
    // DR8.1: a literal in the old set compiles to the old code, with no program constant.
    let code =
        compile("export function f(s: string): boolean {\n  return /^a+$/i.test(s);\n}\n").unwrap();
    assert!(code.contains("_JS_RE_0"), "{code}");
    assert!(!code.contains("_JS_REP_"), "{code}");
}

#[test]
fn template_falls_back() {
    // J86's translation refuses `(a*)+`; the template is a run-time pattern (answers: the
    // `j103_ux3` test of the empty-iteration patterns, pinned against Node).
    let src = "export function f(s: string): boolean {\n  return new RegExp(`(a*)+`).test(s);\n}\n";
    let code = compile(src).unwrap_or_else(|lines| panic!("{lines:?}"));
    assert!(
        code.contains("_js_regexp_new(`") || code.contains("_js_regexp_new("),
        "{code}"
    );
    assert!(!code.contains("_js_regexp_dynamic"), "{code}");
}

#[test]
fn identity_of_literals() {
    // No `lastIndex` anywhere, so the literals of the old set stay on `re`; an operand of `===`
    // is a fresh object all the same (`/a/ === /a/` is false), and the case the shared
    // object could answer wrongly that is visible by name (two module consts) is refused.
    let src = include_str!("fixtures/dr/l03_identity.ts");
    let got = b3_support::run("dr-l03", &[("src/l03.ts", src)], "l03");
    assert_eq!(got, include_str!("fixtures/dr/l03_identity.node.txt"));
    b3_support::refused(
        &[(
            "src/a.ts",
            "const a = /x/;\nconst b = /x/;\n\nexport function f(): boolean {\n  return a === b;\n}\n",
        )],
        "identity comparison of two regex literal values",
    );
}

#[test]
fn deferred_pattern_refuses_where_evaluated() {
    // A literal whose pattern the runtime defers (a `u` word escape after a modifier group that
    // changes `i`) refuses where it is evaluated, uncatchably; the module still loads and the
    // other functions answer.
    let src = "export function fine(s: string): boolean {\n  return /a+/u.test(s);\n}\n\nexport function deferred(s: string): boolean {\n  return /(?i:a)\\w/u.test(s);\n}\n\nexport function probe(): string {\n  return JSON.stringify(fine(\"aa\"));\n}\n\nexport function bad(): string {\n  return JSON.stringify(deferred(\"aa\"));\n}\n";
    let got = b3_support::run("dr-late", &[("src/a.ts", src)], "a");
    assert_eq!(got, "true\n");
    let err = b3_support::try_run_entry("dr-late2", &[("src/a.ts", src)], "a", "bad").unwrap_err();
    assert!(
        err.contains("crabpot: a u RegExp class or word escape after a modifier group"),
        "{err}"
    );
}

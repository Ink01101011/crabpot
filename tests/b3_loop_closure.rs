//! ADLC B3 (#27), R2.9: functions defined inside a loop.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t09_loop_closure.ts");
const NODE: &str = include_str!("fixtures/b3/t09_loop_closure.node.txt");

#[test]
fn t09_loop_closure() {
    let got = b3_support::run("t09", &[("src/t09.ts", SOURCE)], "t09");
    assert_eq!(got, NODE);
}

/// Each form JS answers by sharing or copying a binding that a keyword-only default cannot, stays
/// refused with its reason.
#[test]
fn t09_refuses_what_a_default_cannot_bind() {
    let cases: [(&str, &str); 6] = [
        (
            "for (const a of [1, 2]) { let x = a; fs.push(() => { x = x + 1; return x; }); }",
            "it assigns `x`",
        ),
        (
            "for (const a of [1, 2]) { let x = a; fs.push(() => x); x = x + 1; }",
            "a `let` the loop assigns after declaring it",
        ),
        (
            "for (const a of [1, 2]) { let q = a; for (const b of [1]) { fs.push(() => q + b); } q = 9; }",
            "a `let` the loop assigns after declaring it",
        ),
        (
            "for (const a of [1, 2]) { fs.push(() => b + a); const b = a; }",
            "before its declaration is complete",
        ),
        // J105-SC1: a closure over a `for (let ...;;)` head binding reads its iteration's copy
        // (sc1 fixtures); one the body assigns after the closure is made stays refused.
        (
            "for (let i = 0; i < 2; i++) { fs.push(() => i); i += 1; }",
            "head binding the body assigns after the function is made",
        ),
        (
            "for (const a of [1]) { try { throw new Error('e'); } catch (e) { fs.push(() => String(e) + a); } }",
            "it reads a catch binding",
        ),
    ];
    for (body, expected) in cases {
        let source = format!(
            "export function probe(): string {{\n  const fs: Array<() => any> = [];\n  {body}\n  return String(fs.length);\n}}\n"
        );
        b3_support::refused(&[("src/t09r.ts", &source)], expected);
    }
}

const STORED: &str = include_str!("fixtures/b3/t09b_stored_arrow_loop.ts");
const STORED_NODE: &str = include_str!("fixtures/b3/t09b_stored_arrow_loop.node.txt");

/// A stored expression arrow in a loop (`fs.push(() => x)`) is a `def` with a keyword-only default
/// for the loop-scoped `x` (a `lambda` would read the last `x`), and answers as Node does.
#[test]
fn t09_stored_arrow_is_a_def_with_a_keyword_default() {
    let sources = [("src/t09b.ts", STORED)];
    let modules = crabpot::compile_modules(&sources, &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(
        code.contains("def _js_fn0(*_js_extra, x=x):"),
        "no def with a keyword-only default:\n{code}"
    );
    assert!(!code.contains("lambda *_js_extra, x=x"), "{code}");
    assert_eq!(b3_support::run("t09b", &sources, "t09b"), STORED_NODE);
}

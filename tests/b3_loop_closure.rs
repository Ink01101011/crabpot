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
        (
            "for (let i = 0; i < 2; i++) { fs.push(() => i); }",
            "a binding of a `for (;;)` head",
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

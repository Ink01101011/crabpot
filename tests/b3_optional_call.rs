//! ADLC B3 (#27), R2.6: optional call.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t06_optional_call.ts");
const NODE: &str = include_str!("fixtures/b3/t06_optional_call.node.txt");

#[test]
fn t06_optional_call() {
    let got = b3_support::run("t06", &[("src/t06.ts", SOURCE)], "t06");
    assert_eq!(got, NODE);
}

const WORDS: &str = include_str!("fixtures/b3/t06b_optional_call_words.ts");
const WORDS_NODE: &str = include_str!("fixtures/b3/t06b_optional_call_words.node.txt");

#[test]
fn a_value_that_is_not_callable_throws_in_v8_words() {
    let got = b3_support::run("t06b", &[("src/t06b.ts", WORDS)], "t06b");
    assert_eq!(got, WORDS_NODE);
}

#[test]
fn a_callee_v8_words_differently_is_refused() {
    // V8 prints `(intermediate value)` for a parenthesized part that holds an optional link.
    for callee in ["(o?.z)", "(o.a?.z)", "(o?.z as () => number)"] {
        let source = format!(
            "interface B {{ z?: () => number; a?: {{ z?: () => number }} }}\nexport function f(o: B | undefined): unknown {{ return {callee}?.(); }}\n"
        );
        b3_support::refused(&[("src/t06c.ts", &source)], "callee");
    }
}

#[test]
fn a_builtin_method_stays_refused() {
    let method = "export function f(xs: number[]): unknown { return xs.join?.(\",\"); }\n";
    b3_support::refused(&[("src/t06d.ts", method)], "method .join read as a value");
}

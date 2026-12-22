//! ADLC B3 (#27), X5: `Map`/`Set` `forEach` (V8's live iteration). Pinned from Node 26.13.0.
mod b3_support;

const FOREACH: &str = include_str!("fixtures/b3/x5_foreach.ts");
const FOREACH_NODE: &str = include_str!("fixtures/b3/x5_foreach.node.txt");

#[test]
fn map_and_set_foreach_answer_as_node() {
    let got = b3_support::run("x5f", &[("src/x5f.ts", FOREACH)], "x5f");
    assert_eq!(got, FOREACH_NODE);
}

/// J105-FM3 (FM1 spec 3.2): `forEach`'s `thisArg` is the callback's `this` (an arrow ignores it;
/// `tests/fm3_this.rs`); one argument past it stays refused.
#[test]
fn foreach_with_an_argument_past_this_arg_is_refused() {
    let source = "export function probe(): string {\n  const m = new Map<string, number>();\n  m.forEach((v) => { void v; }, m, 1);\n  return \"\";\n}\n";
    b3_support::refused(&[("src/x5t.ts", source)], "forEach");
}

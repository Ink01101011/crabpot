//! ADLC B3 (#27), X5: `Map`/`Set` `forEach` (V8's live iteration). Pinned from Node 26.13.0.
mod b3_support;

const FOREACH: &str = include_str!("fixtures/b3/x5_foreach.ts");
const FOREACH_NODE: &str = include_str!("fixtures/b3/x5_foreach.node.txt");

#[test]
fn map_and_set_foreach_answer_as_node() {
    let got = b3_support::run("x5f", &[("src/x5f.ts", FOREACH)], "x5f");
    assert_eq!(got, FOREACH_NODE);
}

#[test]
fn foreach_with_a_this_arg_is_refused() {
    let source = "export function probe(): string {\n  const m = new Map<string, number>();\n  m.forEach((v) => { void v; }, m);\n  return \"\";\n}\n";
    b3_support::refused(&[("src/x5t.ts", source)], "forEach");
}

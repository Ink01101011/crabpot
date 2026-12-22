//! ADLC B3 (#27), R2.5: calling a function held in a property.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t05_field_call.ts");
const NODE: &str = include_str!("fixtures/b3/t05_field_call.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t05", &[("src/t05.ts", SOURCE)], "t05");
    assert_eq!(got, NODE);
}

const ORDER: &str = include_str!("fixtures/b3/t05b_field_call_order.ts");
const ORDER_NODE: &str = include_str!("fixtures/b3/t05b_field_call_order.node.txt");

#[test]
fn evaluates_in_node_order_and_words_errors_as_v8() {
    let got = b3_support::run("t05b", &[("src/t05b.ts", ORDER)], "t05b");
    assert_eq!(got, ORDER_NODE);
}

#[test]
fn a_callee_v8_words_differently_is_refused() {
    let source = "export function probe(): string {\n  const o: { a?: unknown } = {};\n  return String(((o || o) as unknown as { z: () => number }).z());\n}\n";
    b3_support::refused(&[("src/t05c.ts", source)], "callee");
}

#[test]
fn an_optional_chain_callee_answers_as_node() {
    // J105-FM2b (FM1 spec 9.3): V8 v26.13.0 prints an optional chain's callee as written
    // (`o?.a.z is not a function`), as `callee_text_opt` does, so these compile now and answer
    // as Node (recorded in `tests/fixtures/fm2b/chain_callees.node.txt`).
    let source = include_str!("fixtures/fm2b/chain_callees.ts");
    let node = include_str!("fixtures/fm2b/chain_callees.node.txt");
    let got = b3_support::run("t05d", &[("src/t05d.ts", source)], "t05d");
    assert_eq!(got, node);
}

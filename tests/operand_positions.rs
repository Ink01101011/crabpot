//! J105-PT111: an operand that binds loosely in Python (a conditional, `and` / `or`, `not`, a lambda, a walrus, an
//! `await`, a `yield`) keeps its own brackets in every place the lowering writes one into a larger expression: under
//! `&&`, `||`, `??`, `?:`, the unary and binary operators, a template, a spread, a default, a comprehension, a lambda's
//! body, and the statements that test or walk a value. `operand_positions.ts` holds each kind in each place; the
//! `*.node.txt` is what Node v26.13.0 answered for its `probe()`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/operand_positions.ts");
const NODE: &str = include_str!("fixtures/operand_positions.node.txt");

#[test]
fn every_operand_keeps_its_brackets_in_every_place() {
    let sources = [("src/probe.ts", SOURCE)];
    let answers = [
        (
            "inlined",
            b3_support::try_run_inlined("pt111_operands", &sources, "probe"),
        ),
        (
            "split",
            b3_support::try_run_split("pt111_operands", &sources, "probe"),
        ),
    ];
    for (layout, answer) in answers {
        let answer = answer.unwrap_or_else(|err| panic!("{layout}: {err}"));
        for (node, python) in NODE.trim_end().lines().zip(answer.lines()) {
            assert_eq!(python, node, "{layout}");
        }
        assert_eq!(answer.trim_end(), NODE.trim_end(), "{layout}");
    }
}

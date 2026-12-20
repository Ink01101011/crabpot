//! ADLC B3 (#27), R2.11: assignment used as a value.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t11_assign_expr.ts");
const NODE: &str = include_str!("fixtures/b3/t11_assign_expr.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t11", &[("src/t11.ts", SOURCE)], "t11");
    assert_eq!(got, NODE);
}

const ORDER: &str = include_str!("fixtures/b3/t11_assign_order.ts");
const ORDER_NODE: &str = include_str!("fixtures/b3/t11_assign_order.node.txt");
const OPERANDS: &str = include_str!("fixtures/b3/t11_assign_operands.ts");
const OPERANDS_NODE: &str = include_str!("fixtures/b3/t11_assign_operands.node.txt");
const SCOPES: &str = include_str!("fixtures/b3/t11_assign_scopes.ts");
const SCOPES_NODE: &str = include_str!("fixtures/b3/t11_assign_scopes.node.txt");

/// Right-associative chains, the value is the right-hand side, operands read left to right,
/// short-circuit (no write when skipped), conditions, template literals, call arguments.
#[test]
fn order_and_short_circuit_as_node() {
    let got = b3_support::run("t11o", &[("src/t11o.ts", ORDER)], "t11o");
    assert_eq!(got, ORDER_NODE);
}

/// Operands of every lowering that reads one twice (a guard, an index, a method receiver).
#[test]
fn operands_as_node() {
    let got = b3_support::run("t11p", &[("src/t11p.ts", OPERANDS)], "t11p");
    assert_eq!(got, OPERANDS_NODE);
}

/// A nested arrow assigning a captured local (`nonlocal`), loop bindings, conditions.
#[test]
fn scopes_as_node() {
    let got = b3_support::run("t11s", &[("src/t11s.ts", SCOPES)], "t11s");
    assert_eq!(got, SCOPES_NODE);
}

/// Where `:=` would bind another scope than JS assigns, or the target is not a plain local, the
/// assignment stays refused.
#[test]
fn refused_where_a_walrus_binds_the_wrong_scope() {
    let cases = [
        // A callback is a lambda: `:=` would bind the lambda's own scope.
        (
            "export function probe(): string {\n  let t = 0;\n  const m = [1, 2].map((v) => (t = t + v));\n  return JSON.stringify([m, t]);\n}\n",
            "assignment inside an expression",
        ),
        // A comprehension's iterable cannot hold `:=`.
        (
            "export function probe(): string {\n  let ys: number[] = [];\n  const a = (ys = [1, 2]).map((v) => v + 1);\n  return JSON.stringify(a);\n}\n",
            "assignment inside an expression",
        ),
        // A module-level `let` would need `global`.
        (
            "let mod = 0;\nexport function probe(): string {\n  const x = (mod = 4);\n  return JSON.stringify([x]);\n}\n",
            "assignment inside an expression",
        ),
        // Member and destructuring targets are statements only.
        (
            "export function probe(): string {\n  const o = { n: 0 };\n  const v = (o.n = 5);\n  return JSON.stringify([v, o]);\n}\n",
            "assignment inside an expression",
        ),
        (
            "export function probe(): string {\n  let a = 0;\n  let b = 0;\n  const w = ([a, b] = [1, 2]);\n  return JSON.stringify([w, a, b]);\n}\n",
            "assignment inside an expression",
        ),
        // A closure over a loop binding the loop assigns stays refused, the assignment being
        // an expression or not.
        (
            "export function probe(): string {\n  const fns: Array<() => number> = [];\n  for (const v of [1, 2]) {\n    let last = 0;\n    const u = (last = v * 2);\n    fns.push(() => last + u);\n  }\n  return JSON.stringify(fns.map((f) => f()));\n}\n",
            "a `let` the loop assigns after declaring it",
        ),
    ];
    for (i, (source, expected)) in cases.iter().enumerate() {
        let path = format!("src/t11r{i}.ts");
        b3_support::refused(&[(path.as_str(), source)], expected);
    }
}

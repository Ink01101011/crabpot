//! ADLC B3 (#27), R2.14: rest parameters and spread arguments.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t14_rest_params.ts");
const NODE: &str = include_str!("fixtures/b3/t14_rest_params.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t14", &[("src/t14.ts", SOURCE)], "t14");
    assert_eq!(got, NODE);
}

/// Pinned from Node 26.13.0 (`node --no-warnings`, the source run as written).
const EDGES: &str = include_str!("fixtures/b3/t14e_rest_params_edges.ts");
const EDGES_NODE: &str = include_str!("fixtures/b3/t14e_rest_params_edges.node.txt");

#[test]
fn edges_answer_as_node() {
    let got = b3_support::run("t14e", &[("src/t14e.ts", EDGES)], "t14e");
    assert_eq!(got, EDGES_NODE);
}

const CLOSURES: &str = include_str!("fixtures/b3/t14f_rest_params_closures.ts");
const CLOSURES_NODE: &str = include_str!("fixtures/b3/t14f_rest_params_closures.node.txt");

#[test]
fn closures_callbacks_and_methods_answer_as_node() {
    let got = b3_support::run("t14f", &[("src/t14f.ts", CLOSURES)], "t14f");
    assert_eq!(got, CLOSURES_NODE);
}

#[test]
fn a_rest_pattern_and_builtin_spreads_stay_refused() {
    b3_support::refused(
        &[(
            "src/r1.ts",
            "function f(...[a, b]: number[]): number { return a + b; }\nexport function probe(): string { return String(f(1, 2)); }\n",
        )],
        "rest parameter that is a destructuring pattern",
    );
    b3_support::refused(
        &[(
            "src/r2.ts",
            "export function probe(): string { const xs = [1.5]; return String(Math.abs(...xs)); }\n",
        )],
        "spread argument",
    );
}

#[test]
fn a_huge_spread_is_a_run_time_refusal_not_an_answer() {
    // Node answers a RangeError past about 124000 arguments (it depends on the stack): the subset
    // refuses at run time instead of answering.
    let source = "export function probe(): string {\n  const xs = new Array(200000).fill(1);\n  return String(Math.max(...xs));\n}\n";
    let err = b3_support::try_run("t14h", &[("src/t14h.ts", source)], "t14h").unwrap_err();
    assert!(err.contains("outside the subset"), "{err}");
}

#[test]
fn a_null_spread_of_an_unprinted_expression_is_a_run_time_refusal() {
    let source = "function f(...a: number[]): number { return a.length; }\nexport function probe(): string {\n  const xs = [undefined as unknown as number[]];\n  return String(f(...(xs[0] ?? xs[0])));\n}\n";
    let err = b3_support::try_run("t14n", &[("src/t14n.ts", source)], "t14n").unwrap_err();
    assert!(err.contains("outside the subset"), "{err}");
}

const EVERYWHERE: &str = include_str!("fixtures/b3/t14g_spread_everywhere.ts");
const EVERYWHERE_NODE: &str = include_str!("fixtures/b3/t14g_spread_everywhere.node.txt");

#[test]
fn every_spread_iterates_and_fails_as_node() {
    let got = b3_support::run("t14g", &[("src/t14g.ts", EVERYWHERE)], "t14g");
    assert_eq!(got, EVERYWHERE_NODE);
}

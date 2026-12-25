//! ADLC B3 (#27), R2.13: destructuring parameters.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t13_pattern_params.ts");
const NODE: &str = include_str!("fixtures/b3/t13_pattern_params.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t13", &[("src/t13.ts", SOURCE)], "t13");
    assert_eq!(got, NODE);
}

/// Pinned from Node 26.13.0 (`node --no-warnings`, the source run as written).
const EDGES: &str = include_str!("fixtures/b3/t13e_pattern_params_edges.ts");
const EDGES_NODE: &str = include_str!("fixtures/b3/t13e_pattern_params_edges.node.txt");

#[test]
fn edges_answer_as_node() {
    let got = b3_support::run("t13e", &[("src/t13e.ts", EDGES)], "t13e");
    assert_eq!(got, EDGES_NODE);
}

const MEMBERS: &str = include_str!("fixtures/b3/t13f_pattern_params_members.ts");
const MEMBERS_NODE: &str = include_str!("fixtures/b3/t13f_pattern_params_members.node.txt");

#[test]
fn constructors_methods_and_loop_closures_answer_as_node() {
    let got = b3_support::run("t13f", &[("src/t13f.ts", MEMBERS)], "t13f");
    assert_eq!(got, MEMBERS_NODE);
}

#[test]
fn a_nullish_array_parameter_after_an_object_one_raises_outside_the_subset() {
    // V8 words it as a property read there (`Symbol(Symbol.iterator)`): not modelled.
    let source = r#"
function pick({ a }: { a: number }, [b]: number[]): number {
  return a + b;
}
export function probe(): string {
  return JSON.stringify(pick({ a: 1 }, undefined as unknown as number[]));
}
"#;
    let err = b3_support::try_run("t13n", &[("src/t13n.ts", source)], "t13n").unwrap_err();
    assert!(err.contains("is outside the subset"), "{err}");
}

#[test]
fn what_cannot_be_exact_stays_refused() {
    let later = "function f({ a = b, b }: { a?: number; b?: number }): number {\n  return (a as number) + (b as number);\n}\nexport function probe(): string {\n  return JSON.stringify(f({ b: 1 }));\n}\n";
    b3_support::refused(
        &[("src/r1.ts", later)],
        "parameter default that reads a later binding or a body local",
    );
    let later_param = "function f({ a }: { a: number }, b: number = c, c: number = 1): number {\n  return a + b;\n}\nexport function probe(): string {\n  return JSON.stringify(f({ a: 1 }));\n}\n";
    // it compiles now and throws as Node does (its dead zone)
    let stderr = b3_support::try_run("r2", &[("src/r2.ts", later_param)], "r2").unwrap_err();
    assert!(
        stderr.contains("ReferenceError: Cannot access 'c' before initialization"),
        "{stderr}"
    );
    let outer = "const base = 1;\nfunction f({ a }: { a: number }, b: number = a): number {\n  const x = 2;\n  return a + b + x;\n}\nfunction g([a]: number[], { b = a }: { b?: number } = {}): number {\n  const a2 = b as number;\n  return a2;\n}\nexport function probe(): string {\n  return JSON.stringify([f({ a: 1 }), g([1])]);\n}\n";
    // legal: a default reading an earlier binding compiles and runs
    assert_eq!(
        b3_support::run("t13o", &[("src/t13o.ts", outer)], "t13o"),
        "[4,1]\n"
    );
    let nested = "export function probe(): string {\n  const f = ([a, [b]]: number[][]): number => a[0] + b;\n  return JSON.stringify(f([[1], [2]]));\n}\n";
    // J105-SC1: a nested array pattern parameter compiles now (Node v26.13.0's answer).
    assert_eq!(
        b3_support::run("r3n", &[("src/r3n.ts", nested)], "r3n"),
        "3\n"
    );
    let rest = "function f({ a }: { a: number }, ...[more]: number[]): number {\n  return a + more;\n}\nexport function probe(): string {\n  return JSON.stringify(f({ a: 1 }));\n}\n";
    // J105-GY5: a rest pattern compiles now (1 + undefined, Node v26.13.0's answer).
    assert_eq!(
        b3_support::run("r4", &[("src/r4.ts", rest)], "r4"),
        "null\n"
    );
    let in_callback = "export function probe(): string {\n  const rows = [{ items: [{ id: 1 }] }];\n  return JSON.stringify(rows.map(({ items }) => items.map(({ id }) => id)));\n}\n";
    // a callback inside a hoisted callback is a nested `def` too
    assert_eq!(
        b3_support::run("t13c", &[("src/t13c.ts", in_callback)], "t13c"),
        "[[1]]\n"
    );
    let in_lambda = "export function probe(): string {\n  const rows = [{ items: [{ id: 1 }] }];\n  return JSON.stringify(rows.map((r) => r.items.map(({ id }) => id)));\n}\n";
    // J105-GY2: inside a lambda callback too: that callback becomes a `def` first.
    assert_eq!(
        b3_support::run("r5", &[("src/r5.ts", in_lambda)], "r5"),
        "[[1]]\n"
    );
    let array_default = "function f([a]: number[] = [1]): number {\n  return a;\n}\nexport function probe(): string {\n  return JSON.stringify(f());\n}\n";
    assert_eq!(
        b3_support::run("t13d", &[("src/t13d.ts", array_default)], "t13d"),
        "1\n"
    );
}

const NESTING: &str = include_str!("fixtures/b3/t13g_pattern_params_nesting.ts");
const NESTING_NODE: &str = include_str!("fixtures/b3/t13g_pattern_params_nesting.node.txt");

/// A `def` an expression-bodied arrow needs is written inside that arrow's own `def`, where the
/// names it reads are bound (a NameError, or an outer same-named binding, before).
#[test]
fn hoisted_defs_see_the_arrow_that_binds_their_names() {
    let got = b3_support::run("t13g", &[("src/t13g.ts", NESTING)], "t13g");
    assert_eq!(got, NESTING_NODE);
}

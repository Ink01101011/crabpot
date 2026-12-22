//! J105-CF1 (C10): control flow. Each fixture under `tests/fixtures/cf1/` returns a JSON text from
//! `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the fixture run as written).
//! The compiled-text tests pin what each row writes.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/cf1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/cf1/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("cf1-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ------------------------------------------------------------------ row 1: for-in

node_probe!(for_in_orders_keys_as_node, "p01_for_in_order");
node_probe!(
    for_in_over_arrays_strings_and_primitives,
    "p02_for_in_values"
);
node_probe!(for_in_over_a_class_instance, "p03_for_in_class");
node_probe!(
    for_in_skips_deleted_keys_and_not_added_ones,
    "p04_for_in_mutation"
);
node_probe!(
    for_in_closures_bind_per_iteration_or_share,
    "p05_for_in_closures"
);
node_probe!(for_in_into_an_existing_binding, "p06_for_in_existing");
node_probe!(for_in_at_module_level, "p07_for_in_module");
node_probe!(for_in_key_is_a_string, "p08_for_in_reads");

/// `for (k in o)` walks `_js_for_in(o)`; a `const` head is a fresh local, an existing binding is
/// the loop target itself.
#[test]
fn for_in_writes_the_walk() {
    let c = code(
        "export function f(o: object, k: string): string {\n  const out: string[] = [];\n  for (const key in o) {\n    out.push(key);\n  }\n  for (k in o) {\n  }\n  return out.join() + k;\n}\n",
    );
    has_line(&c, "    for key in _js_for_in(o):");
    has_line(&c, "    for k in _js_for_in(o):");
}

/// A typed array's keys are not reproduced: the walk refuses it at run time, loudly.
#[test]
fn for_in_over_a_typed_array_stops_loudly() {
    let src = include_str!("fixtures/cf1/p09_for_in_typed_array.ts");
    let err = b3_support::try_run("cf1-p09", &[("src/p09.ts", src)], "p09").unwrap_err();
    assert!(
        err.contains("crabpot: for-in over a typed array or a DataView is outside the subset"),
        "{err}"
    );
}

/// A head that is no name (a member, a pattern) stays refused.
#[test]
fn for_in_into_a_member_or_a_pattern_stays_refused() {
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(o: object, t: { k: string }): void {\n  for (t.k in o) {\n  }\n}\n",
        )],
        "unsupported for-in",
    );
    b3_support::refused(
        &[(
            "src/b.ts",
            "export function f(o: object): void {\n  for (const [a] in o) {\n    void a;\n  }\n}\n",
        )],
        "unsupported for-in",
    );
}

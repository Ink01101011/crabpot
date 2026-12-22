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

// ------------------------------------------------------------------ row 2: switch

node_probe!(
    switch_falls_through_and_takes_default_anywhere,
    "p10_switch_fallthrough"
);
node_probe!(
    switch_compares_strictly_and_tests_in_order,
    "p11_switch_equality"
);
node_probe!(
    switch_break_inside_a_case_and_continue,
    "p12_switch_break_mid"
);
node_probe!(switch_at_module_level, "p13_switch_module");
node_probe!(switch_inside_loops_and_switches, "p14_switch_in_loops");
node_probe!(switch_forms_once_refused, "p15_switch_once_refused");

/// A switch that falls through picks its first clause once, then runs each clause from it on; a
/// `break` that ends a clause skips the rest.
#[test]
fn switch_general_writes_the_clause_index() {
    let c = code(
        "export function f(x: number): string {\n  let o = '';\n  switch (x) {\n    case 1:\n      o += 'a';\n    case 2:\n    case 3:\n      o += 'b';\n      break;\n    default:\n      o += 'd';\n  }\n  return o;\n}\n",
    );
    for line in [
        "    if x == 1:",
        "        _js_case0 = 0",
        "    elif x == 2 or x == 3:",
        "        _js_case0 = 2",
        "    else:",
        "        _js_case0 = 3",
        "    if _js_case0 <= 0:",
        "    if _js_case0 <= 2:",
        "        _js_case0 = 4",
        "    if _js_case0 <= 3:",
    ] {
        has_line(&c, line);
    }
    assert!(!c.contains("while True:"), "{c}");
}

/// A `break` inside an `if` of a clause needs the loop the clauses then sit in; a `continue` of the
/// enclosing loop leaves it by a flag.
#[test]
fn switch_with_a_mid_clause_break_sits_in_a_loop() {
    let c = code(
        "export function f(xs: number[]): number {\n  let n = 0;\n  for (const x of xs) {\n    switch (x) {\n      case 1:\n        if (n > 2) break;\n        n += 1;\n        break;\n      default:\n        continue;\n    }\n    n += 10;\n  }\n  return n;\n}\n",
    );
    for line in [
        "    _js_jump1 = False",
        "        while True:",
        "                    break",
        "                _js_jump1 = True",
        "        if _js_jump1:",
        "            _js_jump1 = False",
        "            continue",
    ] {
        has_line(&c, line);
    }
}

// ------------------------------------------------------------------ row 3: labels

node_probe!(labelled_loops_break_and_continue, "p16_labels_loops");
node_probe!(
    labelled_block_if_switch_and_finally_order,
    "p17_labels_block_try"
);
node_probe!(labelled_statements_at_module_level, "p18_labels_module");
node_probe!(
    labelled_loop_left_from_a_switch_case,
    "p19_labels_switch_in_loop"
);

/// `continue L` from a nested loop sets L's flag, breaks the inner loop, and continues L after it;
/// `break L` breaks again. The inner loop has no `continue` of its own, so it keeps the plain form.
#[test]
fn labelled_jumps_write_flags() {
    let c = code(
        "export function f(n: number): number {\n  let s = 0;\n  outer: for (let i = 0; i < n; i++) {\n    for (let j = 0; j < n; j++) {\n      if (j > i) continue outer;\n      if (s > 9) break outer;\n      s += j;\n    }\n  }\n  return s;\n}\n",
    );
    for line in [
        "    _js_jump1 = False",
        "    _js_jump2 = False",
        "        while j < n:",
        "                _js_jump1 = True",
        "                _js_jump2 = True",
        "        if _js_jump1:",
        "            _js_jump1 = False",
        "            continue",
        "        if _js_jump2:",
        "            break",
    ] {
        has_line(&c, line);
    }
}

/// A labelled block a `break L` leaves sits in `while True:` ... `break`; one no jump leaves is
/// the block alone.
#[test]
fn labelled_block_is_a_loop_only_when_left() {
    let c = code(
        "export function f(t: string): string {\n  let o = '';\n  a: {\n    if (t.length > 1) break a;\n    o += 'x';\n  }\n  b: {\n    o += 'y';\n  }\n  return o;\n}\n",
    );
    // One loop per copy of the body (a typed twin and the general function): block `a` only.
    assert_eq!(
        c.matches("while True:").count(),
        c.matches("\n    o += \"y\"").count(),
        "{c}"
    );
}

/// A jump to a label no enclosing statement carries stays refused.
#[test]
fn a_jump_to_an_unknown_label_stays_refused() {
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(xs: number[]): void {\n  for (const x of xs) {\n    if (x) continue nowhere;\n  }\n}\n",
        )],
        "unsupported labelled continue",
    );
}

// ------------------------------------------------------------------ row 4: for-of into an existing binding

node_probe!(for_of_into_an_existing_binding, "p20_for_of_existing");
node_probe!(for_of_into_module_bindings, "p21_for_of_existing_module");
node_probe!(
    for_of_into_a_binding_over_what_does_not_iterate,
    "p22_for_of_not_iterable"
);

/// The loop's target is the binding itself; an iterable not proven one goes through `_js_for_of`.
#[test]
fn for_of_into_a_binding_writes_it() {
    let c = code(
        "export function f(xs: number[], o: unknown, x: number): unknown {\n  for (x of xs) {\n  }\n  let y: unknown = 0;\n  for (y of o as unknown[]) {\n  }\n  return [x, y];\n}\n",
    );
    has_line(&c, "    for x in xs:");
    has_line(&c, "    for y in _js_for_of(o, \"o\", False):");
}

/// A member or a pattern target, and a `const` declared outside, stay refused.
#[test]
fn for_of_into_a_member_a_pattern_or_a_const_stays_refused() {
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(xs: number[], o: { p: number }): void {\n  for (o.p of xs) {\n  }\n}\n",
        )],
        "unsupported for-of over an existing binding",
    );
    b3_support::refused(
        &[(
            "src/b.ts",
            "export function f(xs: number[][]): number {\n  let a = 0;\n  let b = 0;\n  for ([a, b] of xs) {\n  }\n  return a + b;\n}\n",
        )],
        "unsupported for-of over an existing binding",
    );
    b3_support::refused(
        &[(
            "src/c.ts",
            "export function f(xs: number[]): number {\n  const k = 0;\n  for (k of xs) {\n  }\n  return k;\n}\n",
        )],
        "assignment to the const binding `k`",
    );
}

// ------------------------------------------------------------------ extra row (J105-VR3): for-of destructuring

node_probe!(
    for_of_destructuring_an_item_that_does_not_iterate_throws,
    "p23_for_of_destructure_items"
);

// ------------------------------------------------------------------ neighbours

node_probe!(
    labels_in_arrows_closures_and_a_last_while,
    "p24_labels_neighbours"
);
node_probe!(switch_inside_a_labelled_for_in, "p25_for_in_switch");
node_probe!(switch_jumps_through_finally, "p26_switch_finally");

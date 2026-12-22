//! J105-EX1: expression forms (C07): an update or an assignment used as a value where the lowering
//! used to refuse it. Each fixture under `tests/fixtures/ex1/` returns a text from `probe()`; the
//! `.node.txt` beside it is Node v26.13.0's answer (the fixture run as written). The compiled-text
//! tests pin what each row writes.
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
            let src = include_str!(concat!("fixtures/ex1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/ex1/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("ex1-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ----------------------------------- row 1: an update as a value on the right of `&&` / `||` / `??`

node_probe!(
    update_on_the_right_of_and_in_a_test,
    "u01_and_update_condition"
);
node_probe!(
    update_on_the_right_runs_only_where_js_runs_it,
    "u02_short_circuit"
);
node_probe!(
    update_on_the_right_converts_its_operand_as_js,
    "u03_tonumeric_operands"
);
node_probe!(update_on_the_right_keeps_a_bigint, "u04_bigint");
node_probe!(
    update_on_the_right_in_an_arrow_writes_the_enclosing_binding,
    "u05_closure_and_nested"
);
node_probe!(
    update_of_an_element_on_the_right_evaluates_in_order,
    "u06_order_of_effects"
);
node_probe!(
    update_of_a_member_on_the_right_inside_a_callback,
    "u07_member_in_callback"
);
node_probe!(
    update_as_a_value_in_conditionals_templates_and_arguments,
    "u08_conditional_and_template"
);

/// Two proven booleans keep Python's `and`, with the walrus inline on its right; any other right
/// side holding a write is a conditional expression, never a thunk (whose walrus would bind the
/// lambda's own scope).
#[test]
fn an_update_on_the_right_of_and_stays_inline() {
    let c = code(
        "export function f(s: string): number {\n  let p = 2;\n  let n = 0;\n  const t: any = s;\n  for (let i = 0; i < s.length; i++) {\n    const c = s.charCodeAt(i);\n    if (c === 41 && --p === 0) return i;\n    if (t && ++n) p = 2;\n  }\n  return n;\n}\n",
    );
    has_line(&c, "        if c == 41 and (p := _js_num(p - 1)) == 0:");
    assert!(!c.contains("lambda"), "{c}");
}

/// Inside a callback (a lambda) a name's update on the right of `&&` stays refused: a walrus there
/// would bind the lambda's scope.
#[test]
fn a_name_updated_on_the_right_inside_a_callback_stays_refused() {
    b3_support::refused(
        &[(
            "src/app.ts",
            "export function f(xs: number[]): number {\n  let n = 0;\n  xs.filter((x) => x > 0 && n++ >= 0);\n  return n;\n}\n",
        )],
        "update expression (++/--) used as a value",
    );
}

// ------------------------------------------------- row 2: a member assignment used as a value

node_probe!(this_member_assigned_as_a_value, "m01_this_member_as_value");
node_probe!(
    this_member_compound_and_logical_as_values,
    "m02_this_compound_logical"
);
node_probe!(
    this_member_without_a_setter_throws_as_node,
    "m03_this_getter_only"
);
node_probe!(
    chained_member_assignments_as_values,
    "m04_chained_member_values"
);
node_probe!(
    member_assignments_in_conditions_and_short_circuits,
    "m05_assignment_in_conditions"
);
node_probe!(
    member_compound_and_logical_values_inside_callbacks,
    "m06_member_writes_in_callbacks"
);
node_probe!(this_computed_member_writes, "m07_this_computed");

/// Inside a callback a compound member value is `_js_update_with` (the right side a lambda of the
/// current value), a logical one `_js_logical_with` (the right side a thunk).
#[test]
fn member_values_inside_a_callback_take_the_thunk_helpers() {
    let c = code(
        "export function f(xs: string[], o: any, g: () => any): any[] {\n  const a = xs.map((x) => (g()[x] += 1));\n  const b = xs.map((x) => (o[x] ??= x));\n  return [a, b];\n}\n",
    );
    assert!(
        c.contains("_js_update_with(g(), x, lambda _js_c")
            && c.contains("_js_logical_with(o, x, \"??\", lambda: x)"),
        "{c}"
    );
}

/// `this.k = v` as a value writes as the statement writes (`self.k = v`, here `setattr`) and
/// answers the value assigned; a compound form reads `self.k` once.
#[test]
fn this_member_as_a_value_writes_as_the_statement_does() {
    let c = code(
        "class S {\n  d: any = null;\n  n = 0;\n  constructor(e: number) {\n    var x = this.d = { e };\n    const y = (this.n += e);\n    this.n = x.e + y;\n  }\n}\nexport function f(): number {\n  return new S(2).n;\n}\n",
    );
    // `setattr` (the statement's `self.k = v`) answering the value through a walrus; the sum
    // int-when-exact as the statement's (FX4).
    has_line(
        &c,
        "        x = (setattr(self, \"d\", _js_u1 := {\"e\": e}) or _js_u1)",
    );
    has_line(
        &c,
        "        y = (setattr(self, \"n\", _js_u2 := _js_double_out(_js_add(self.n, e))) or _js_u2)",
    );
}

// ------------------------------------- row 3: destructuring assignment, as a statement and a value

node_probe!(
    object_pattern_statement_with_defaults,
    "d01_object_statement_defaults"
);
node_probe!(object_pattern_into_module_lets, "d02_module_lets");
node_probe!(
    destructuring_as_a_value_is_its_right_side,
    "d03_value_identity"
);
node_probe!(
    object_pattern_of_null_throws_v8s_sentence,
    "d04_null_errors"
);
node_probe!(array_patterns_swap_holes_and_strings, "d05_swap_and_arrays");
node_probe!(
    nested_patterns_with_defaults_in_order,
    "d06_nested_and_defaults"
);
node_probe!(
    member_targets_evaluate_before_the_read,
    "d07_member_targets_order"
);
node_probe!(object_rest_after_computed_keys, "d08_rest_and_keys");
node_probe!(array_pattern_sees_its_own_writes, "d09_array_write_seen");
node_probe!(array_rest_in_an_assignment_pattern, "d11_array_rest");
node_probe!(
    array_pattern_in_an_object_pattern_words_v8s_errors,
    "d12_array_in_object"
);
node_probe!(proven_sources_take_the_fast_paths, "d13_proven_sources");

/// A right side proven a plain object needs no check and reads each key directly; one proven an
/// array, into names, reads by index and slices its rest.
#[test]
fn proven_sources_read_directly() {
    let c = code(
        "export function f(): number {\n  let a = 0;\n  let b = 0;\n  let r: number[] = [];\n  const o = { a: 1, b: 2 };\n  const xs = [1, 2, 3];\n  ({ a, b } = o);\n  [a, ...r] = xs;\n  return a + b + r.length;\n}\n",
    );
    has_line(
        &c,
        "    a = (_js_t1[\"a\"] if \"a\" in _js_t1 else _JS_UNDEFINED)",
    );
    has_line(
        &c,
        "    a = (_js_t2[0] if 0 < len(_js_t2) else _JS_UNDEFINED)",
    );
    has_line(&c, "    r = _js_t2[1:]");
    assert!(!c.contains("_js_destructure_guard(_js_t1"), "{c}");
}
node_probe!(
    destructuring_in_conditions_and_short_circuits,
    "d10_in_conditions_and_loops"
);
node_probe!(
    a_default_reads_the_binding_before_the_write,
    "x01_defaults_read_old_binding"
);
node_probe!(
    this_frozen_and_typed_array_targets,
    "x02_targets_this_frozen_typed"
);
node_probe!(array_pattern_steps_map_and_set_iterators, "x03_iterators");
node_probe!(
    array_pattern_with_a_default_of_a_non_iterable,
    "x04_not_iterable"
);

/// A parenthesized object pattern statement is its steps: the right side held, V8's guard, one
/// read per property, a default under `is _JS_UNDEFINED`; names and holes keep the one unpacking.
#[test]
fn object_pattern_statement_lowers_step_by_step() {
    let c = code(
        "export function f(c: any): string {\n  let r: any = false;\n  ({ c, r = false } = c);\n  let a: any;\n  let b: any;\n  [a, b] = [b, a];\n  return String(c) + r + a + b;\n}\n",
    );
    has_line(&c, "    _js_t1 = c");
    has_line(&c, "    _js_destructure_guard(_js_t1, \"c\", \"c\")");
    has_line(&c, "    c = _js_get(_js_t1, \"c\")");
    has_line(&c, "    r = _js_get(_js_t1, \"r\")");
    has_line(&c, "    if r is _JS_UNDEFINED:");
    has_line(&c, "        r = False");
}

/// A form that cannot bind where it stands stays refused (J105-EXX: the nested and the computed,
/// defaulted object patterns compile now, `nested_pattern_texts_are_v8s`).
#[test]
fn unmodelled_destructuring_forms_stay_refused() {
    b3_support::refused(
        &[(
            "src/app.ts",
            "export function f(xs: any[]): any {\n  let a: any;\n  xs.forEach((x) => ({ a } = x));\n  return a;\n}\n",
        )],
        "assignment inside an expression",
    );
}

// ------------------------------- J105-EXX (EXR M2, m1): V8's text for a nested pattern's TypeError

node_probe!(nested_pattern_texts_are_v8s, "d14_v8_nested_texts");

/// A nested pattern whose V8 text the subset does not print (`get(...)`) raises the subset's
/// refusal at run time, never a wrong sentence (Node's answers in the `.node.txt`).
#[test]
fn an_unprinted_source_text_is_a_run_time_refusal() {
    let src = include_str!("fixtures/ex1/d15_v8_unmodelled_texts.ts");
    let err = b3_support::try_run_entry(
        "ex1-d15-unmodelled",
        &[("src/d15_v8_unmodelled_texts.ts", src)],
        "d15_v8_unmodelled_texts",
        "probe",
    )
    .unwrap_err();
    assert!(
        err.contains("crabpot: destructuring a null or undefined value of this expression is outside the subset"),
        "{err}"
    );
}

/// The checks each place gets: the parent's key and the source text; a default's text; deeper, the
/// keyless read; a rest only, the keyless read.
#[test]
fn nested_pattern_checks_name_their_place() {
    let c = code(
        "export function f(box: any, n: any): any {\n  let b: any;\n  let r: any;\n  const k = \"x\";\n  ({ a: { [k]: b } } = box);\n  ({ a: { [k]: b } = n } = box);\n  ({ a: { c: { [k]: b } } } = box);\n  ({ a: { ...r } } = box);\n  ({ [k]: b = 1 } = n);\n  return [b, r];\n}\n",
    );
    for line in [
        "    _js_destructure_guard(_js_t2, \"box\", \"a\")",
        "    _js_destructure_guard(_js_t5, \"n\", None)",
        "    _js_null_guard(_js_t9)",
        "    _js_null_guard(_js_t12)",
        "    _js_destructure_guard(_js_t13, \"n\", None)",
    ] {
        has_line(&c, line);
    }
}

// ----------------------------------- J105-EXX (EXR B2, m3): holes and the tuple swap

node_probe!(a_hole_never_writes_underscore, "x07_underscore_binding");

/// A declaration's hole is SC's `_js_hole` too (SCX, merged), so `_` keeps its value.
#[test]
fn declaration_hole_keeps_underscore() {
    let src = include_str!("fixtures/ex1/x08_underscore_declaration.ts");
    let node = include_str!("fixtures/ex1/x08_underscore_declaration.node.txt");
    let got = b3_support::run(
        "ex1-x08-underscore-declaration",
        &[("src/x08_underscore_declaration.ts", src)],
        "x08_underscore_declaration",
    );
    assert_eq!(got, node);
}

/// `[a, b] = [b, a]` from an array literal of as many elements (no spread, no hole) is Python's
/// tuple assignment; a hole, a spread or another count keeps the list (driver ruling 'swap tuple').
#[test]
fn array_literal_swap_is_a_tuple_assignment() {
    let c = code(
        "export function f(xs: any[]): any {\n  let a: any = 1;\n  let b: any = 2;\n  let c: any = 3;\n  [a, b] = [b, a];\n  [a, b, c] = [c, a, b];\n  [a, , b] = [1, 2, 3];\n  [a, b] = [b, ...xs];\n  [a, b] = [c, \"]\"];\n  return [a, b, c];\n}\n",
    );
    has_line(&c, "    a, b = b, a");
    has_line(&c, "    a, b, c = c, a, b");
    has_line(&c, "    a, _js_hole, b = [1, 2, 3]");
    has_line(&c, "    a, b = c, \"]\"");
    assert!(!c.contains("a, b = b, *"), "{c}");
    assert!(!c.contains("\n    _, "), "{c}");
}

// ---------------------------------- row 1 (any target): a Float64Array element updated or assigned

node_probe!(float64_element_updates_and_compounds, "t01_float64_updates");
node_probe!(
    float64_element_updates_in_a_counted_loop,
    "t02_float64_loop"
);

/// `ta[k]++` is `_js_ta_update`, `ta[k] op= v` reads with `_js_ta_get` and stores with
/// `_js_ta_put` (the key held once), `ta[k] = v` as a value is `_js_ta_set`.
#[test]
fn float64_element_writes_go_through_the_typed_helpers() {
    let c = code(
        "export function f(n: number): number {\n  const ta = new Float64Array(n);\n  ta[0]++;\n  ta[n - 1] += 2;\n  const v = (ta[1] = 3);\n  return ta[0] + v;\n}\n",
    );
    has_line(&c, "    _js_ta_update(ta, 0, 1, False)");
    has_line(&c, "    _js_t1 = _js_num(n - 1)");
    has_line(
        &c,
        "    _js_ta_put(ta, _js_t1, _js_add(_js_ta_get(ta, _js_t1), 2))",
    );
    has_line(&c, "    v = _js_ta_set(ta, 1, 3)");
}

// ------------------------------------------- FX4: the value forms' exits, int-when-exact

node_probe!(float_exits_text, "x05_float_exits");

/// Each value form this job lowers hands a Python caller an integral float sum as an `int`, as
/// FX4's statement forms do (`x05_float_exits.ts`; Node answers 1 for each). Before the J105-EX1
/// FX4 fix, `this.n += v`, `this.k ??= v`, `this.g = v`, the callback's `o[x] += 0.5`, the
/// Float64Array sum and both defaults answered `1.0`.
#[test]
fn value_forms_leave_int_when_exact() {
    let src = include_str!("fixtures/ex1/x05_float_exits.ts");
    let got = b3_support::try_run_entry(
        "ex1-x05-exits",
        &[("src/x05_float_exits.ts", src)],
        "x05_float_exits",
        "exits",
    )
    .unwrap();
    assert_eq!(got.trim(), "[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]");
}

/// J105-EXX x MOX (Q-MOR-1 (A)): a member target of a destructuring assignment in sloppy CommonJS
/// code ignores a failed write, as Node does (`_js_put_sloppy`); strict code keeps `_js_put`.
#[test]
fn a_pattern_member_write_in_sloppy_code_ignores_a_failure() {
    let src = "var o = Object.freeze({ a: 1 });\nfunction probe() {\n  var b;\n  ({ a: o.a, b } = { a: 5, b: 2 });\n  return [o.a, b].join(\",\");\n}\nmodule.exports = { probe: probe };\n";
    let modules = crabpot::compile_modules(&[("src/app.js", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let c = &modules[0].code;
    assert!(c.contains("_js_put_sloppy(_js_t2, \"a\", "), "{c}");
    let strict = code(
        "export function f(o: any): any {\n  let b: any;\n  ({ a: o.a, b } = { a: 5, b: 2 });\n  return b;\n}\n",
    );
    assert!(strict.contains("    _js_put(_js_t2, \"a\", "), "{strict}");
}

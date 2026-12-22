//! J105-SC1: block scoping and bindings (C09). Each fixture under `tests/fixtures/sc1/` returns a
//! text from `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the fixture run as
//! written, recorded by J105-SC1). The compiled-text tests pin what each row writes.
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
            let src = include_str!(concat!("fixtures/sc1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/sc1/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("sc1-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ------------------------------------------------- rows 3-4: rest, nested and defaulted patterns

node_probe!(array_rest_is_a_new_array_of_what_is_left, "d01_rest_array");
node_probe!(
    array_rest_of_a_string_takes_code_points,
    "d02_rest_string_astral"
);
node_probe!(array_rest_of_a_set_or_map_walks_it, "d03_rest_set_map");
node_probe!(array_rest_reads_a_hole_as_undefined, "d04_rest_holes");
node_probe!(array_rest_of_short_or_null_input, "d06_rest_short_and_null");
node_probe!(nested_object_pattern_reads_as_v8, "d08_nested_object");
node_probe!(nested_object_pattern_parameter, "d09_nested_param");
node_probe!(
    defaults_apply_to_undefined_not_null,
    "d10_defaults_undefined_not_null"
);
node_probe!(defaults_read_earlier_bindings, "d11_default_reads_earlier");
node_probe!(
    nested_array_pattern_errors_by_kind,
    "d12_nested_array_errors"
);
node_probe!(
    nested_array_pattern_in_object_pattern,
    "d14_nested_array_in_object"
);
node_probe!(array_rest_of_a_rest_parameter, "d16_rest_arguments_like");
node_probe!(
    object_rest_with_a_string_key_keeps_key_order,
    "d17_object_rest_order_assigned"
);
node_probe!(
    array_default_runs_before_the_next_step,
    "d18_default_mutates_source"
);
node_probe!(
    array_default_side_effect_on_a_live_set,
    "d19_set_live_default"
);

/// `[a, ...r] = xs` is one `_js_destructure_rest` (J105-SCX m5: the plain helper as before); a default or a nested pattern is
/// stepped (`_js_destructure_open`), with V8's IteratorClose on a throw.
#[test]
fn rest_and_stepped_patterns_write_their_helpers() {
    let c = code(
        "export function f(xs: any): number {\n  const [a, ...r] = xs;\n  const [b = 1, { c }] = xs;\n  return a + r.length + b + c;\n}\n",
    );
    has_line(&c, "    a, r = _js_destructure_rest(xs, 1, \"xs\")");
    has_line(&c, "    _js_it0 = _js_destructure_open(xs, \"xs\")");
    has_line(&c, "    except BaseException:");
}

/// A default naming a binding of its own declaration bound after it reads it in its TDZ.
#[test]
fn a_default_naming_a_later_binding_stays_refused() {
    b3_support::refused(
        &[(
            "src/r1.ts",
            "export function probe(): string {\n  const [a = b, b] = [undefined, 1] as any[];\n  return String(a);\n}\n",
        )],
        "destructuring default that names its own binding",
    );
    b3_support::refused(
        &[(
            "src/r2.ts",
            "export function probe(): string {\n  const { a = c, o: { c } } = { o: { c: 1 } } as any;\n  return String(a);\n}\n",
        )],
        "destructuring default that names its own binding",
    );
}

// ------------------------------------------- row 5: a closure over a `for (let ...;;)` binding

node_probe!(
    for_let_closure_reads_its_iteration,
    "l01_closure_per_iteration"
);
node_probe!(
    for_let_body_write_before_the_closure,
    "l03_body_assigns_before_closure"
);
node_probe!(for_let_closure_with_continue, "l04_continue");
node_probe!(for_let_nested_loops_each_with_a_closure, "l05_nested_loops");
node_probe!(
    for_let_callbacks_nested_in_callbacks,
    "l06_callback_called_at_once"
);
node_probe!(for_let_closure_beside_body_const, "l09_const_body_and_head");

/// A write in the body after the closure is made (or in a loop around both), and a closure in
/// the head itself, stay refused: the iteration's copy would not see the write.
#[test]
fn for_let_closures_that_a_default_cannot_bind_stay_refused() {
    // J105-SCX (SCR M2): one the body assigns after the closure is made reads a per-iteration
    // cell now (`tests/scx_scoping.rs`, n22); one made in the head stays refused.
    let cases = ["for (let i = 0, g = () => i; i < 2; i++) { fs.push(g); }"];
    for body in cases {
        let source = format!(
            "export function probe(): string {{\n  const fs: Array<() => any> = [];\n  {body}\n  return String(fs.length);\n}}\n"
        );
        b3_support::refused(&[("src/r5.ts", &source)], "function defined inside a loop");
    }
}

// ---------------------------------------- rows 1-2: shadowing declarations and catch bindings

node_probe!(
    shadow_01_module_fn_shadow_called_earlier,
    "s01_module_fn_shadow_called_earlier"
);
node_probe!(
    shadow_02_module_shadow_tdz_read,
    "s02_module_shadow_tdz_read"
);
node_probe!(shadow_03_module_shadow_closure, "s03_module_shadow_closure");
node_probe!(
    shadow_04_nested_block_shadow_closure,
    "s04_nested_block_shadow_closure"
);
node_probe!(shadow_05_catch_shadows_outer, "s05_catch_shadows_outer");
node_probe!(
    shadow_06_catch_shadows_param_underscore,
    "s06_catch_shadows_param_underscore"
);
node_probe!(
    shadow_07_nested_shadow_in_loop_tdz,
    "s07_nested_shadow_in_loop_tdz"
);
node_probe!(shadow_08_for_head_shadow, "s08_for_head_shadow");
node_probe!(shadow_09_do_while_shadow, "s09_do_while_shadow");
node_probe!(shadow_10_shadow_module_class, "s10_shadow_module_class");
node_probe!(
    shadow_11_shadow_module_const_object,
    "s11_shadow_module_const_object"
);
node_probe!(
    shadow_12_shadow_in_inner_block_module,
    "s12_shadow_in_inner_block_module"
);
node_probe!(shadow_13_shadow_object_method, "s13_shadow_object_method");
node_probe!(shadow_14_shadow_types_differ, "s14_shadow_types_differ");
node_probe!(shadow_15_typeof_tdz, "s15_typeof_tdz");
node_probe!(
    shadow_17_catch_closure_and_after,
    "s17_catch_closure_and_after"
);
node_probe!(
    shadow_19_closure_inner_vs_outer_after_loop,
    "s19_closure_inner_vs_outer_after_loop"
);
node_probe!(shadow_20_parser_like_branches, "s20_parser_like_branches");
node_probe!(
    shadow_21_param_default_reads_module,
    "s21_param_default_reads_module"
);
node_probe!(
    shadow_23_shadow_in_switch_case_refused,
    "s23_shadow_in_switch_case_refused"
);
node_probe!(
    shadow_24_shadow_twin_and_closure_loop,
    "s24_shadow_twin_and_closure_loop"
);
node_probe!(shadow_25_module_let_shadow, "s25_module_let_shadow");
node_probe!(
    shadow_26_catch_param_shadows_module_name,
    "s26_catch_param_shadows_module_name"
);

/// A namespace import and a named import, each shadowed by a local of a function (two modules).
#[test]
fn shadow_of_imported_names_two_modules() {
    let main = include_str!("fixtures/sc1/m01_main.ts").replace("m01_checks.ts", "m01_checks.js");
    let checks = include_str!("fixtures/sc1/m01_checks.ts");
    let node = include_str!("fixtures/sc1/m01_main.node.txt");
    let got = b3_support::run(
        "sc1-m01",
        &[("src/m01_main.ts", &main), ("src/m01_checks.ts", checks)],
        "m01_main",
    );
    assert_eq!(got, node);
}

/// A shadowing local gets its own Python local; a read in its TDZ is Node's ReferenceError.
#[test]
fn shadowing_locals_write_their_own_names() {
    let c = code(
        "export function parse(s: string): string {\n  return s;\n}\nexport function f(n: number): string {\n  let i = n;\n  {\n    let i = 2;\n    n += i;\n  }\n  const parse = (s: string) => s + i;\n  return parse(String(n));\n}\n",
    );
    has_line(&c, "    _jsb0_i = 2");
    assert!(c.contains("_jsb1_parse"), "{c}");
}

/// A write before a shadowing declaration is Node's ReferenceError (J105-SCX M4; it was refused
/// at J105-SC1): `tests/scx_scoping.rs` runs the forms against Node's answers.
#[test]
fn a_write_before_a_shadowing_declaration_raises() {
    let c = code(
        "export function probe(): string {\n  let v = 1;\n  {\n    v = 5;\n    let v = 2;\n    return String(v);\n  }\n}\n",
    );
    has_line(&c, "    _JS_TDZ[\"v\"] = 5");
}

// ------------------------------- rows 1-2: neighbours (counted loops, catch, facts, writes)

node_probe!(
    t01_nested_same_name_counted_loops,
    "t01_nested_same_name_counted_loops"
);
node_probe!(
    t02_shadow_assigned_in_nested_def,
    "t02_shadow_assigned_in_nested_def"
);
node_probe!(
    t03_shadow_update_and_shorthand,
    "t03_shadow_update_and_shorthand"
);
node_probe!(
    t04_catch_inside_shadow_block,
    "t04_catch_inside_shadow_block"
);
node_probe!(
    t05_destructure_shadow_module,
    "t05_destructure_shadow_module"
);
node_probe!(
    t06_shadow_typeof_after_block,
    "t06_shadow_typeof_after_block"
);
node_probe!(t07_shadow_string_facts, "t07_shadow_string_facts");
node_probe!(
    t09_param_shadowed_in_block_closure,
    "t09_param_shadowed_in_block_closure"
);
node_probe!(
    t10_while_body_shadow_closure,
    "t10_while_body_shadow_closure"
);
node_probe!(
    t11_shadow_module_array_frozen,
    "t11_shadow_module_array_frozen"
);
node_probe!(t12_tdz_in_own_initializer, "t12_tdz_in_own_initializer");
node_probe!(
    t13_block_let_in_catch_same_name,
    "t13_block_let_in_catch_same_name"
);
node_probe!(
    t14_nested_fn_local_named_like_catch,
    "t14_nested_fn_local_named_like_catch"
);

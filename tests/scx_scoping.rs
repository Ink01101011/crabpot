//! J105-SCX: the review findings of J105-SCR on job SC (block scoping and bindings, C09). Each
//! fixture under `tests/fixtures/scx/` returns a text from `probe()`; the `.node.txt` beside it is
//! Node v26.13.0's answer (recorded by J105-SCR or J105-SCX). Grouped by finding.
mod b3_support;

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/scx/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/scx/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("scx-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// B2: a catch binding hidden inside two shadowing blocks puts the renames back where they stood.
node_probe!(
    b2_catch_inside_two_shadow_blocks,
    "i01_catch_hide_reorders_renames"
);
node_probe!(
    b2_catch_inside_two_shadow_loop_heads,
    "n01_catch_inside_head_rename"
);

// M1 (and m6 j01): a default reads a later binding only through an identifier reference, not a
// string, a member name or an object key of that spelling.
node_probe!(
    m1_default_object_key_names_a_binding,
    "e13_word_count_false_refusal"
);
node_probe!(
    m1_default_string_names_a_later_binding,
    "e13b_default_string_names_later_binding"
);
node_probe!(
    m1_default_member_names_a_later_binding,
    "e13c_default_member_names_later_binding"
);
node_probe!(
    m1_parameter_default_string_names_a_later_binding,
    "j01_param_default_string_names_later"
);

#[test]
fn m1_a_default_reading_a_later_binding_stays_refused() {
    for src in [
        "export function f(o: any): number {\n  const { a = b, b } = o;\n  return a + b;\n}\n",
        "export function f(o: any): number {\n  const { a = `${b}`, b } = o;\n  return a + b;\n}\n",
        "export function f({ a = b, b }: any): number {\n  return a + b;\n}\n",
        "export function f(o: any): number {\n  const { a = { k: b }, b } = o;\n  return a + b;\n}\n",
    ] {
        b3_support::refused(&[("src/m1.ts", src)], "default");
    }
}

// B3 (with m3 and m1's empty nested object): a nested pattern's `null` / `undefined` is worded as
// V8 words it: with the default's source, the declaration's initializer, or the value's kind.
node_probe!(
    b3_nested_default_null_texts,
    "h01_nested_default_value_null_text"
);
node_probe!(
    b3_nested_default_null_texts_decl,
    "h01b_nested_default_value_null_text_decl"
);
node_probe!(
    b3_nested_default_null_decl_only,
    "h01c_nested_default_null_decl_only"
);
node_probe!(
    b3_parameter_nested_default_null,
    "h02_param_nested_default_null"
);
node_probe!(b3_null_is_not_defaulted, "c04_null_not_defaulted_nested");
node_probe!(b3_default_sources_as_v8_prints_them, "n03_render_more");
node_probe!(
    m3_nested_array_without_default_texts,
    "n04_nested_no_default_texts"
);
node_probe!(
    m1_empty_object_element_of_an_array_pattern,
    "n06_empty_in_array"
);

// B1: a declaration in a function made inside another, of a name the enclosing function binds,
// is a binding of its own; the function's other reads keep the enclosing binding.
node_probe!(
    b1_nested_fn_shadows_enclosing_read_before_and_after,
    "e08_two_level_function_shadow"
);
node_probe!(
    b1_nested_fn_body_declaration_dead_zone,
    "e08b_arrow_body_tdz_over_outer"
);
node_probe!(
    b1_nested_fn_block_then_enclosing,
    "e08c_arrow_block_then_read_outer"
);
node_probe!(
    b1_nested_fn_writes_enclosing_and_shadows,
    "e08d_arrow_assigns_outer_and_block_shadow"
);
node_probe!(
    b1_nested_fn_shadows_enclosing_parameter,
    "e08e_arrow_in_block_shadow_param"
);
node_probe!(
    b1_nested_fn_shadows_module_name,
    "e08f_arrow_shadow_module_in_block_then_module"
);
node_probe!(
    b1_callback_shadows_enclosing_local,
    "e08g_callback_block_shadow_enclosing_local"
);
node_probe!(
    b1_callback_shadows_enclosing_parameter,
    "e08h_callback_body_shadow_enclosing_param"
);
node_probe!(
    b1_nested_loop_head_over_enclosing,
    "n07_nested_loop_head_over_enclosing"
);
node_probe!(
    b1_callback_catch_over_enclosing,
    "n08_callback_catch_over_enclosing"
);
node_probe!(
    b1_nested_body_const_read_by_a_closure,
    "n09_nested_body_const_closure"
);
node_probe!(b1_two_levels_of_nesting, "n10_two_levels");
node_probe!(
    b1_write_enclosing_then_shadow,
    "n11_write_enclosing_then_shadow"
);
node_probe!(
    b1_callback_shadow_not_read_outside,
    "n12_callback_shadow_unused_enclosing"
);

// M4: a write in a shadowing declaration's dead zone is Node's ReferenceError, after evaluating
// the value (`=`), or before it (compound, update, logical), in every target form.
node_probe!(
    m4_write_before_shadowing_declaration,
    "s18_shadow_assign_before_decl"
);
node_probe!(
    m4_update_before_shadowing_declaration,
    "e11_tdz_update_before_decl"
);
node_probe!(m4_dead_zone_write_forms, "n13_tdz_write_forms");

// M3: a function made before a shadowing declaration, and a declaration directly in a `switch`
// body, read the local through the TDZ mark: Node's ReferenceError until the declaration ran.
node_probe!(
    m3_closure_made_before_the_declaration,
    "s22_closure_before_shadow_decl"
);
node_probe!(
    m3_inline_callback_before_the_declaration,
    "e10_tdz_via_inline_callback"
);
node_probe!(
    m3_switch_body_shadow_read_in_other_clauses,
    "n14_switch_shadow_clauses"
);
node_probe!(
    m3_closure_before_body_declaration_of_a_nested_fn,
    "n15_closure_before_decl_body"
);

// Driver note 2 (MOR f13, f02): a function's block-only `let`/`const` is out of reach after its
// block: the name there is the enclosing function's, the module's, or an undeclared global.
node_probe!(
    mor_block_binding_out_of_reach,
    "n16_block_binding_out_of_reach"
);

// A plain read there is an undeclared global (Node's ReferenceError): refused. (`typeof` of it is
// `"undefined"`: `f13_typeof_out_of_reach`.)
#[test]
fn mor_block_binding_after_its_block_is_not_the_local() {
    b3_support::refused(
        &[(
            "src/f13.ts",
            "export function probe(): string {\n  let r: string[] = [];\n  { let zork = 1; r.push(typeof zork); }\n  r.push(String(zork));\n  return r.join(\",\");\n}\n",
        )],
        "unsupported global zork",
    );
}

// M2: a loop declaration a function made in the iteration shares with the iteration's own code
// (a write either makes after the function is made) has a per-iteration cell.
node_probe!(
    m2_head_destructured_after_closure,
    "b02_destructure_assign_after"
);
node_probe!(
    m2_head_for_of_target_after_closure,
    "b03_forof_target_assign_after"
);
node_probe!(
    m2_head_compound_after_closure,
    "b10_update_assign_in_body_compound_after"
);
node_probe!(
    m2_head_assigned_late,
    "b12_closure_called_in_iteration_then_late"
);
node_probe!(
    m2_closure_assigns_body_let,
    "b13_closure_assigns_body_let_cb"
);
node_probe!(
    m2_catch_binding_in_loop_closures,
    "e17_catch_in_loop_closures"
);
node_probe!(
    m2_nested_loop_head_written_after,
    "e18_nested_loop_head_capture_inner_write_after"
);
node_probe!(
    m2_shadow_let_in_loop_block,
    "f06_closure_after_shadow_decl_loop_block"
);
node_probe!(
    m2_while_shadow_let_assigned_after,
    "f07_while_shadow_let_assigned_after_closure"
);
node_probe!(
    m2_body_assigns_after_closure,
    "l02_body_assigns_after_closure"
);
node_probe!(
    m2_inner_loop_assigns_head,
    "l08_assign_in_inner_loop_before"
);
node_probe!(m2_cells_continue_writers_labels, "n17_loop_cells");
node_probe!(
    m2_for_of_name_head_cell,
    "n18_forof_head_assigned_after_closure"
);

#[test]
fn m2_closure_made_before_its_loop_binding_stays_refused() {
    b3_support::refused(
        &[(
            "src/m2.ts",
            "export function probe(): string {\n  const r: string[] = []\n  for (let i = 0, g = (): number => i; i < 2; i++) { r.push(String(g())); i += 0 }\n  return r.join(',')\n}\n",
        )],
        "a binding of a `for (;;)` head",
    );
    b3_support::refused(
        &[(
            "src/m2b.ts",
            "export function probe(): string {\n  const fs: Array<() => string> = []\n  for (let k in { a: 1 }) { fs.push(() => k); k = k + '!' }\n  return fs.map((f) => f()).join(',')\n}\n",
        )],
        "a binding of this loop head that a later write changes",
    );
}
node_probe!(m2_x6_closure_writers, "n21_x6_closure_writers");
node_probe!(m2_former_loop_closure_refusals, "n22_former_loop_refusals");

// m4: a catch binding is written in its catch block through the local that holds what was caught.
node_probe!(
    m4m_catch_binding_reassigned_outer_local,
    "e01_catch_param_reassigned_outer_local"
);
node_probe!(
    m4m_catch_binding_compound,
    "e02_catch_param_compound_outer_local"
);
node_probe!(
    m4m_catch_binding_over_a_module_let,
    "e03_catch_param_reassigned_module_let"
);
node_probe!(
    m4m_catch_binding_alone,
    "e04_catch_param_reassigned_no_outer"
);
node_probe!(m4m_catch_binding_write_forms, "n23_catch_binding_writes");

#[test]
fn m4m_catch_binding_writes_closures_cannot_follow_stay_refused() {
    b3_support::refused(
        &[(
            "src/c1.ts",
            "export function probe(): string {\n  const fs: Array<() => string> = []\n  for (const x of ['p', 'q']) {\n    try { throw new Error(x) } catch (e) { fs.push(() => String(e)); e = 'z' }\n  }\n  return fs.map((f) => f()).join(',')\n}\n",
        )],
        "it reads a catch binding the catch block assigns",
    );
    b3_support::refused(
        &[(
            "src/c2.ts",
            "export function probe(): string {\n  try { throw new Error('a') } catch (e) { const f = (): void => { e = 'w' }; f(); return String(e) }\n  return ''\n}\n",
        )],
        "assignment to a catch binding from a nested function",
    );
}

// m2: a function's `var` of a module-level name is its own local over the whole body (hoisted).
node_probe!(m2m_var_shadowing_a_module_name, "a01_var_shadow_module");
node_probe!(
    m2m_var_over_module_names_closures,
    "n26_var_over_module_name"
);
node_probe!(
    m2m_var_over_a_module_function_nested,
    "n27_var_over_module_fn_nested"
);

// m1, m6: a rest that is a pattern, a pattern that binds nothing, computed and digit-led string
// keys, a for-of head's stepped array pattern, and V8's initializer texts.
node_probe!(m1_numeric_like_string_key, "c12_numeric_like_string_key");
node_probe!(
    m6_for_of_head_defaulted_array_pattern,
    "c13_forof_nested_default"
);
node_probe!(
    m1_rest_pattern_and_empty_nested,
    "c15_rest_pattern_and_empty_nested"
);
node_probe!(m1_computed_key, "c16_computed_key");
node_probe!(
    m1_rest_patterns_for_of_steps,
    "n28_rest_patterns_forof_steps"
);
node_probe!(m1_empty_array_patterns, "n29_empty_array_patterns");
node_probe!(m1_array_pattern_initializer_texts, "n30_pattern_init_texts");
node_probe!(m1_computed_and_numeric_keys, "n31_computed_numeric_keys");
node_probe!(m1_default_shapes_null, "n02_default_shapes_null");
node_probe!(m1_more_texts, "n05_more_texts");

// Driver note 3 (EXR B2, d18c): an array pattern's hole never writes a source binding spelled
// `_` (declaration, for-of head, callback parameter); a callback's extras neither.
node_probe!(exr_hole_beside_underscore_decl, "d18c_underscore_decl");
node_probe!(
    exr_hole_beside_underscore_forms,
    "n33_hole_beside_underscore"
);
node_probe!(
    sc_patterns_over_a_map_iterator,
    "n35_patterns_over_map_iterator"
);

// M2 / SY1: the shape of yaml's 5 closure lines (YAMLMap.ts:267, 333 x2, YAMLSet.ts:207, 262): a loop
// body's `let comment` a callback clears, `() => (comment = null)`, beside a function-level flag.
node_probe!(m2_yaml_comment_callbacks, "n38_yaml_comment_callbacks");
// M2: the shape of semver's 3 lines it lifts (ranges/min-version.js:25, outside.js:51): a C-style
// loop body's `let` a `forEach` callback assigns, read after the call.
node_probe!(m2_semver_min_version_shape, "n39_semver_min_version_shape");
// n32 / n34 (driver ruling 2026-12-22, G6 class `destructure-guard`): an object pattern without a
// rest over `null` / `undefined` is V8's `Cannot destructure property ...` (the guard before the
// first read), as it already was with a rest.
node_probe!(
    m1_object_pattern_on_null_without_rest,
    "n32_object_pattern_on_null"
);
node_probe!(m1_static_key_pattern_on_null, "n34_static_key_on_null");
node_probe!(m1_this_sources_on_null, "n40_this_sources_on_null");

// J105-SCX (MOR f13, merge of 6937aee): `typeof x` outside the blocks that alone bind `x`, where
// Node has no global `x`, is `"undefined"` (an unresolvable reference), not a refused global.
node_probe!(f13_typeof_out_of_reach, "n41_typeof_out_of_reach");

// Merge note (driver): FM's named-function-expression name (`self_name`, J105-FM3 4a5da73, not on
// this branch) must give way to a block binding and a catch binding of the same spelling inside
// the function. A named function expression is refused here, so this runs once FM is merged:
// the merger removes the `#[ignore]` (Node's answer is recorded).
#[test]
#[ignore = "needs J105-FM3 (named function expressions); the merger enables it"]
fn fm_self_name_gives_way_to_block_and_catch_bindings() {
    let file = "n36_named_fn_expr_vs_block_bindings";
    let src = include_str!("fixtures/scx/n36_named_fn_expr_vs_block_bindings.ts");
    let node = include_str!("fixtures/scx/n36_named_fn_expr_vs_block_bindings.node.txt");
    let got = b3_support::run(
        "scx-n36",
        &[("src/n36_named_fn_expr_vs_block_bindings.ts", src)],
        file,
    );
    assert_eq!(got, node);
}

// J105-GF7: a parameter or local of a nested function that has the name of an enclosing shadowing
// declaration (itself renamed) is its own binding: not in that declaration's dead zone, and not
// its per-iteration cell.
node_probe!(gf7_name_at_three_levels, "gf7_name_at_three_levels");

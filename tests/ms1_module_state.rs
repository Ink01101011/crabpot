//! J105-MS1: module state (job MS, class C03). Each fixture is a directory under
//! `tests/fixtures/ms1/` whose `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's
//! answer, recorded by running Node on the fixture as written. A fixture whose Node run throws
//! records the throw and is pinned as refused.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/ms1")
        .join(probe)
}

/// The fixture's modules, as `(src/<file>, text)`, sorted by file name.
fn sources(probe: &str) -> Vec<(String, String)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir(probe))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ts"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            (format!("src/{name}"), std::fs::read_to_string(&p).unwrap())
        })
        .collect()
}

fn node(probe: &str) -> String {
    std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap()
}

fn answers_as_node(probe: &str) {
    let owned = sources(probe);
    let refs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    assert_eq!(
        b3_support::run(probe, &refs, "main"),
        node(probe),
        "{probe}"
    );
}

fn refused(probe: &str, expected: &str) {
    let owned = sources(probe);
    let refs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    b3_support::refused(&refs, expected);
}

/// Row 2: a module `let` bound to an arrow is called as a value and reassigned by a function.
#[test]
fn p16_a_let_bound_to_a_function_is_a_module_binding() {
    answers_as_node("p16_let_fn");
}

/// Row 2: a closure inside a module function assigns a module `let` (`global` in its `def`).
#[test]
fn p17_a_closure_assigns_a_module_let() {
    answers_as_node("p17_nested_global_write");
}

/// Row 2: `let x;` is undefined until a module function assigns it.
#[test]
fn p21_a_let_without_initializer_is_undefined() {
    answers_as_node("p21_let_state_fn");
}

/// Row 2: a module `var` is hoisted (undefined before its assignment), redeclared, and assigned
/// by functions and closures.
#[test]
fn p22_a_module_var_is_hoisted() {
    answers_as_node("p22_var_module_fn");
}

/// Row 2: a read of a module `let` (and `typeof` of another) in its temporal dead zone, from a
/// function run by a module initializer, is Node's ReferenceError.
#[test]
fn p23_a_read_in_the_dead_zone_is_a_reference_error() {
    answers_as_node("p23_tdz_const_init");
}

/// Row 2: a function that assigns a module `let` and may run before its declaration is refused
/// (Python would bind the name; Node throws).
#[test]
fn p24_a_write_in_the_dead_zone_stays_refused() {
    refused(
        "p24_tdz_write_refused",
        "module-level binding state that a function may assign before its declaration runs",
    );
}

/// Row 2: a `var` and a function of the same name are a SyntaxError in an ES module (Node).
#[test]
fn p03_a_var_that_redeclares_a_function_is_refused() {
    assert!(node("p03_var_fn_same_name").starts_with("THROW SyntaxError"));
    refused(
        "p03_var_fn_same_name",
        "var that redeclares a module-level name: dual",
    );
}

/// Row 4: module-level expression statements, read and written state, `typeof` of a `let` with no
/// value, in source order with the module's declarations.
#[test]
fn p01_module_statements_read_a_let_without_a_value() {
    answers_as_node("p01_let_uninit");
}

/// Row 4: module-level statements read a hoisted `var` before and after its assignments.
#[test]
fn p02_module_statements_read_a_hoisted_var() {
    answers_as_node("p02_var_hoist");
}

/// Row 4: a module-level `for-of` calls functions (hoisted) that read a `let` declared below it:
/// Node's ReferenceError, caught; after the declaration the value.
#[test]
fn p05_a_function_run_by_a_module_statement_reads_the_dead_zone() {
    answers_as_node("p05_tdz_fn");
}

/// Row 4: module-level C-style `for`, `for-of`, `if`, `try` and expression statements write module
/// state in source order; a function declared below a statement that calls it is hoisted.
#[test]
fn p09_module_statements_run_in_source_order() {
    answers_as_node("p09_module_stmts");
}

/// Row 4: module-time side effects across modules: import order, a module imported twice runs
/// once.
#[test]
fn p10_side_effects_run_in_import_order() {
    answers_as_node("p10_side_effect_order");
}

/// Row 4: a module-level statement that assigns a `let` before its declaration (Node: a
/// ReferenceError) is refused, as a function's write is.
#[test]
fn p04_a_module_statement_writing_the_dead_zone_is_refused() {
    refused(
        "p04_tdz_module",
        "module-level binding later that a function may assign before its declaration runs",
    );
}

/// Row 4: a closure over a module-level `for (let ...)` head binding keeps R2.9's refusal, as it
/// does inside a function.
#[test]
fn p18_a_closure_over_a_module_loop_head_keeps_its_refusal() {
    refused(
        "p18_module_for_let_closure",
        "function defined inside a loop: it reads `i`, a binding of a `for (;;)` head",
    );
}

/// Row 4: a CommonJS export statement keeps its refusal (C01, job MS2).
#[test]
fn p26_a_commonjs_export_statement_keeps_its_refusal() {
    refused(
        "p26_commonjs_export",
        "top-level statement: module.exports.extra = 1;",
    );
}

/// Row 3: a `var` in an `if`/`else`, a `try`, a `catch` and a `switch` is the function's one
/// binding, visible after them; a redeclaration is the same binding.
#[test]
fn p07_a_var_is_function_scoped() {
    answers_as_node("p07_var_blocks");
}

/// Row 3: a `var` read before its assignment is `undefined` (also through `typeof`).
#[test]
fn p08_a_var_is_hoisted_in_its_function() {
    answers_as_node("p08_var_hoist_fn");
}

/// Row 3: closures made in a loop over a `for (var ...)` head and a body `var` all see the final
/// value (one binding, the opposite of a `let`).
#[test]
fn p20_closures_over_a_loop_var_share_it() {
    answers_as_node("p20_loop_var_only");
}

/// Row 3: the same beside a `for (let ...)` closure keeps R2.9's refusal for the `let`.
#[test]
fn p06_a_let_head_beside_a_var_keeps_its_refusal() {
    refused(
        "p06_loop_var_closure",
        "function defined inside a loop: it reads `j`, a binding of a `for (;;)` head",
    );
}

/// Rows 3 and 4: a module-level `for (var ...)` binds a module `var` that closures, functions and
/// later statements read.
#[test]
fn p19_a_module_level_for_var_is_a_module_binding() {
    answers_as_node("p19_module_var_for");
}

/// Row 3: a `var` in a typed function written by a nested closure, a `var` in a `while` body read
/// after the loop, a `var` in an arrow's block.
#[test]
fn p27_vars_in_closures_and_loops() {
    answers_as_node("p27_var_closures");
}

/// Row 3: a `var` of a parameter's name, and a `var` beside a block `let` of the same name, stay
/// refused (one Python local cannot be both bindings).
#[test]
fn p28_p29_a_var_that_shares_a_name_is_refused() {
    refused(
        "p28_var_param_refused",
        "var of a name a parameter or a block declaration binds: a",
    );
    refused(
        "p29_var_let_sibling_refused",
        "var of a name a parameter or a block declaration binds: x",
    );
}

/// Row 3: a C-style `for` whose init assigns an existing binding.
#[test]
fn p30_a_for_init_that_assigns() {
    answers_as_node("p30_for_expr_init");
}

/// Row 2: object-literal methods at module level assign module `let`s (`global` in their `def`).
#[test]
fn p31_an_object_method_assigns_a_module_let() {
    answers_as_node("p31_method_writes_let");
}

/// Row 5: an imported `let` its module's function reassigns reads the current value (`m.x`).
#[test]
fn p11_an_imported_let_is_a_live_binding() {
    answers_as_node("p11_live_import");
}

/// Row 5: through a re-export chain (`export { x } from`, `export *`): the current value; the
/// re-exporting module binds no copy (its `__getattr__` reads the module object).
#[test]
fn p13_a_re_exported_let_is_live() {
    answers_as_node("p13_live_reexport");
}

/// Row 5: through `export { x as y }` in its own module.
#[test]
fn p14_a_renamed_export_of_a_let_is_live() {
    answers_as_node("p14_live_rename");
}

/// Row 5: through a namespace object's members (`c.count`).
#[test]
fn p32_a_namespace_member_is_live() {
    answers_as_node("p32_live_ns_member");
}

/// Row 5: of a module in an import cycle, read in functions only.
#[test]
fn p33_a_live_binding_in_a_cycle_read_in_functions() {
    answers_as_node("p33_live_cycle");
}

/// Row 5: an indirect export (`import { x }; export { x }`) of a live binding.
#[test]
fn p35_an_indirect_export_of_a_let_is_live() {
    answers_as_node("p35_live_export_list");
}

/// Row 5: what stays refused: a namespace object read as a value (it would copy the binding); a
/// module-time read in an import cycle; a write to an import (Node: `TypeError: Assignment to
/// constant variable.`; refused, never a silent write).
#[test]
fn p12_p15_p34_live_bindings_that_stay_refused() {
    refused(
        "p12_live_ns",
        "namespace import read as a value, of a module whose let count is assigned",
    );
    refused(
        "p15_import_write",
        "assignment to a module-level name: count",
    );
}

/// J105-MO1 (C02): a live binding of a module in an import cycle read at module time: the cycle
/// is ordered as Node's (the entry's import of `a` runs `a` first), so it reads 0.
#[test]
fn p34_a_live_binding_read_at_module_time_in_a_cycle() {
    answers_as_node("p34_live_cycle_module_time");
}

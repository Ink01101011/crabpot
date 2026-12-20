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

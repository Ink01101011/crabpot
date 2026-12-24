//! J105-OC1: ordinary programs the compiler refused. Each fixture is `tests/fixtures/oc1/<name>.ts`, which
//! exports `probe()`; `<name>.node.txt` is Node v26.13.0's answer to it as written.
mod b3_support;

fn answers_as_node(name: &str) {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oc1");
    let source = std::fs::read_to_string(dir.join(format!("{name}.ts"))).unwrap();
    let node = std::fs::read_to_string(dir.join(format!("{name}.node.txt"))).unwrap();
    let sources = [("src/main.ts", source.as_str())];
    assert_eq!(
        b3_support::run(&format!("oc1_{name}"), &sources, "main"),
        node,
        "{name}"
    );
}

/// A static field holds a function value as an instance field does: an arrow's `this` is the class.
#[test]
fn a_static_field_holds_a_function() {
    answers_as_node("static_field");
    answers_as_node("static_field_instances");
}

/// A `function` or an object's method in a static field has a `this` of its own.
#[test]
fn a_function_in_a_static_field_has_its_own_this() {
    answers_as_node("static_field_this");
}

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

/// A field's initializer that binds a name of the constructor's itself reads its own.
#[test]
fn a_field_binds_a_name_the_constructor_has_too() {
    answers_as_node("field_names");
}

/// One place that reads the module's binding, or may, and the field stays refused.
#[test]
fn a_field_that_reads_a_name_of_the_constructor_is_refused() {
    for field in [
        "reducer",
        "() => reducer",
        "() => typeof reducer",
        "() => { reducer = 2; return 1; }",
        "[(reducer: any) => reducer, () => reducer]",
        "(a: any) => { { const reducer = 1; a = reducer; } return reducer; }",
        "(a = reducer) => { const reducer = 1; return [a, reducer]; }",
        "({ a = reducer }: any) => a",
        "() => { const g = (reducer: any) => reducer; return g(1) + reducer; }",
    ] {
        let source = format!(
            "export let reducer: any = 'm';\nclass S {{ r: any; constructor(reducer: any) {{ this.r = reducer; }}\n  d: any = {field}; }}\nexport const s = new S(1);\n"
        );
        b3_support::refused(
            &[("src/main.ts", &source)],
            "class field initializer that reads `reducer`, also declared by the constructor",
        );
    }
}

/// A concise arrow that assigns a name is the `def` a block body is: `(x) => (t += x)`, `() => n++`.
#[test]
fn a_concise_callback_assigns_a_name() {
    answers_as_node("callback_assigns");
    answers_as_node("callback_assigns_axes");
    // The forms earlier units pinned as refused.
    answers_as_node("callback_assigns_pins");
}

/// A callback with a block body in a module's initializer, inside another callback, or in an optional chain; and any
/// function value a concise callback holds.
#[test]
fn a_block_bodied_callback_stands_where_a_concise_one_does() {
    answers_as_node("block_callbacks");
    answers_as_node("block_callbacks_axes");
}

/// A builtin read off `globalThis` as a callback is the builtin, whatever its bare name is bound to.
#[test]
fn a_builtin_of_the_global_object_is_a_callback() {
    answers_as_node("global_callbacks");
}

/// The premise: a program cannot replace it, as a write to `globalThis` stops.
#[test]
fn a_write_to_the_global_object_stops() {
    let source = "(globalThis as any).String = (x: any) => 'w' + x;\nexport function probe(): string { return JSON.stringify([1].map(globalThis.String)); }\n";
    let err =
        b3_support::try_run("oc1_global_write", &[("src/main.ts", source)], "main").unwrap_err();
    assert!(
        err.contains("crabpot: property assignment on a non-object"),
        "{err}"
    );
}

/// A method of the program's own named like an array's callback method takes any value, as it is.
#[test]
fn an_own_method_named_like_a_callback_method_takes_any_value() {
    answers_as_node("own_callback_names");
    answers_as_node("own_callback_names_axes");
    answers_as_node("own_callback_names_receivers");
}

/// The builtin of the name given a value that is no function throws in Node: here it stops, and calls nothing.
#[test]
fn an_array_given_no_function_stops() {
    for receiver in ["[1, 2]", "[]", "'abc'", "new Map()", "5", "() => 1"] {
        let source = format!(
            "class R {{ find(id: any) {{ return id; }} }}\nexport function g(r: any, id: any) {{ return r.find(id); }}\nexport function probe(): string {{ try {{ return JSON.stringify(g({receiver}, 'a')); }} catch {{ return 'caught'; }} }}\n"
        );
        let err = b3_support::try_run("oc1_no_function", &[("src/main.ts", &source)], "main")
            .unwrap_err();
        assert!(
            err.contains("crabpot: a callback that is not a function"),
            "{err}"
        );
    }
}

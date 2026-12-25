//! J105-GY2: patterns in patterns, at every place a pattern stands. Every `.node.txt` is Node v26.13.0's answer.
mod b3_support;

/// The probe `name` of `tests/fixtures/nested_patterns`, in the split and in the inlined layout.
fn answers_as_node(name: &str) {
    let dir = format!(
        "{}/tests/fixtures/nested_patterns/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let source = std::fs::read_to_string(format!("{dir}.ts")).unwrap();
    let node = std::fs::read_to_string(format!("{dir}.node.txt")).unwrap();
    let file = format!("src/{name}.ts");
    let sources = [(file.as_str(), source.as_str())];
    let split = b3_support::try_run_split(name, &sources, name);
    assert_eq!(split.as_deref(), Ok(node.as_str()));
    let inlined = b3_support::try_run_inlined(name, &sources, name);
    assert_eq!(inlined.as_deref(), Ok(node.as_str()));
}

/// A callback's parameter that a lambda's head cannot bind makes the callback a `def`, at any depth of callbacks.
#[test]
fn a_callback_takes_any_pattern() {
    answers_as_node("callbacks");
}

/// Defaulted, empty, computed-key, rest-only and number-key patterns nested at each place: V8's sentence for `null` and
/// `undefined` at every level.
#[test]
fn every_shape_is_worded_as_v8_words_it() {
    answers_as_node("shapes");
}

/// A spread anywhere among the arguments of a builtin of any number of arguments: `Object.assign` first of all.
#[test]
fn a_variadic_builtin_takes_a_spread() {
    answers_as_node("spreads");
    answers_as_node("spread_tick");
}

/// `for ([a, { b }] of xs)`: a head that declares nothing takes each item apart as an assignment does.
#[test]
fn a_for_of_head_takes_a_pattern_without_a_declaration() {
    answers_as_node("heads");
    answers_as_node("heads_generators");
    answers_as_node("heads_closing");
}

/// `(...[a, { b }]) =>`: a rest parameter that is a pattern, in every kind of function.
#[test]
fn a_rest_parameter_takes_a_pattern() {
    answers_as_node("rests");
    answers_as_node("rests_closures");
    answers_as_node("rests_dead_zone");
}

/// Any pattern in a module-level `const`, `let` or `var`: a function a default calls finds the name in its dead zone.
#[test]
fn a_module_level_declaration_takes_any_pattern() {
    answers_as_node("modules_forms");
    answers_as_node("modules_order");
    answers_as_node("modules_dead_zone");
    answers_as_node("modules_throws");
    answers_as_node("modules_closures");
    answers_as_node("modules_names");
    answers_as_node("modules_var");
    answers_as_node("modules_await");
}

/// The names a module's pattern binds are exported as any other, a `let` live.
#[test]
fn a_module_exports_what_its_patterns_bind() {
    let main = include_str!("fixtures/nested_patterns/exports/main.ts");
    let a = include_str!("fixtures/nested_patterns/exports/a.ts");
    let got =
        b3_support::try_run_split("exports", &[("src/main.ts", main), ("src/a.ts", a)], "main");
    let node = include_str!("fixtures/nested_patterns/exports/main.node.txt");
    assert_eq!(got.as_deref(), Ok(node));
}

/// A `var` pattern writes the function's one binding, and its defaults may read it.
#[test]
fn a_var_takes_a_pattern() {
    answers_as_node("vars");
}

/// `catch ({ message, cause: { code } })`: bindings of the handler's block, worded with `.catch`.
#[test]
fn a_catch_takes_a_pattern() {
    answers_as_node("catches");
}

/// `new Array(...xs)`: one number is a length, any other count the elements; a shadowed `Array` is the program's.
#[test]
fn an_array_is_constructed_from_a_spread() {
    answers_as_node("array_spreads");
    answers_as_node("array_shadowed");
}

/// `Object.assign`: no target is V8's TypeError; any source gives its own enumerable keys, read then written in turn.
#[test]
fn an_assign_takes_any_source() {
    answers_as_node("assign_sources");
    answers_as_node("assign_order");
    answers_as_node("assign_traps");
    answers_as_node("assign_writes");
}

/// What a lambda's head binds stays a lambda.
#[test]
fn a_flat_pattern_stays_a_lambda() {
    let source = "export const f = (xs: number[][]) => xs.map(([a, , b]) => a + b);\n";
    let out = crabpot::compile_modules(&[("src/a.ts", source)], &b3_support::options()).unwrap();
    assert!(out[0].code.contains("(lambda a, _, b: "), "{}", out[0].code);
}

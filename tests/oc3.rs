//! J105-OC3: a static and an instance method of one name, and what else J105-OC1 left. Each fixture is
//! `tests/fixtures/oc3/<name>.ts`, which exports `probe()`; `<name>.node.txt` is Node v26.13.0's answer.
mod b3_support;

fn fixture(file: &str) -> String {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oc3");
    std::fs::read_to_string(dir.join(file)).unwrap()
}

fn answers_as_node(name: &str) {
    let source = fixture(&format!("{name}.ts"));
    let sources = [("src/main.ts", source.as_str())];
    let answer = b3_support::run(&format!("oc3_{name}"), &sources, "main");
    assert_eq!(
        answer.trim(),
        fixture(&format!("{name}.node.txt")).trim(),
        "{name}"
    );
}

/// Both live, along a chain, by `super`, as a value, in a function, and by a receiver not known.
#[test]
fn a_static_and_an_instance_method_share_a_name() {
    for name in [
        "static_and_instance",
        "static_chain",
        "static_super",
        "static_as_value",
        "static_this_arg",
        "static_call_forms",
        "static_order",
        "static_beside_data",
        "static_and_assigned",
        "static_local",
        "static_local_receivers",
        "static_getter_super_local",
    ] {
        answers_as_node(name);
    }
}

/// The base is of another module, whose own class has no instance member of the name.
#[test]
fn the_base_of_the_static_method_is_imported() {
    let (main, base) = (
        fixture("static_imported.ts"),
        fixture("static_imported_base.ts"),
    );
    let sources = [
        ("src/main.ts", main.as_str()),
        ("src/base.ts", base.as_str()),
    ];
    let answer = b3_support::run("oc3_static_imported", &sources, "main");
    assert_eq!(answer.trim(), fixture("static_imported.node.txt").trim());
}

/// Any other class keeps its static method under its own name.
#[test]
fn an_unshared_static_method_keeps_its_name() {
    let source = "class A { static go(x: any) { return x; } }\nclass B { go(x: any) { return x; } }\nexport const r = [A.go(1), new B().go(2)];\n";
    let code = &crabpot::compile_modules(&[("src/main.ts", source)], &b3_support::options())
        .unwrap()[0]
        .code;
    assert!(
        code.contains("    def go(x") && code.contains("_A.go(1)"),
        "{code}"
    );
    assert!(!code.contains("_js_sm_"), "{code}");
}

/// A class in a function hides a static method of a base that was compiled without knowing it: refused. So is a
/// shared `toString`, which `String(C)` would call.
#[test]
fn a_shared_name_that_cannot_be_kept_apart_is_refused() {
    for source in [
        "class A { static go() { return 1; } }\nexport function f() { class B extends A { go() { return 2; } } return B.go(); }\n",
        "class A { static go() { return 1; } }\nexport function f() { class M extends A {} class B extends M { get go() { return 2; } } return B; }\n",
        "export class A { static toString() { return 's'; } toString() { return 'i'; } }\n",
    ] {
        b3_support::refused(&[("src/main.ts", source)], "duplicate class member");
    }
}

/// No write takes the method's place, as for any other static method.
#[test]
fn a_write_to_a_shared_static_method_stops() {
    let source = "class A { static go() { return 1; } go() { return 2; } }\nexport function probe(): string { (A as any).go = () => 3; return JSON.stringify([A.go(), new A().go()]); }\n";
    let err =
        b3_support::try_run("oc3_static_write", &[("src/main.ts", source)], "main").unwrap_err();
    assert!(
        err.contains("crabpot: assigning the static method 'go'"),
        "{err}"
    );
}

/// `C.nope(1)` of a name no class of the chain has as a static member is Node's TypeError.
#[test]
fn a_static_method_no_class_has_is_not_a_function() {
    answers_as_node("static_unknown");
}

/// J105-OC3 (item 2): a plain object's own function under any builtin method's name is called where nothing proves
/// what the receiver is, whatever it is given; every other receiver answers as before.
#[test]
fn an_objects_own_function_under_a_builtin_name_is_called() {
    for name in [
        "own_function_receivers",
        "own_function_names",
        "own_function_shadows",
        "own_method_this_arg",
        "own_starts_with",
        "local_super",
        "static_super_this",
        "kept_in_loop",
        "own_class_method_two",
        "this_arg_beside_class",
        "this_arg_function",
    ] {
        answers_as_node(name);
    }
}

/// The same for each method name a row of the dictionary has, with none to three arguments.
#[test]
fn every_builtin_method_name_is_an_objects_own() {
    let mut names: Vec<&str> = crabpot::dictionary::active()
        .meanings
        .iter()
        .filter_map(|row| match &row.js {
            crabpot::dictionary::Js::Method(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    names.sort();
    names.dedup();
    assert!(names.len() > 100, "{names:?}");
    let mut source = String::new();
    let mut calls = Vec::new();
    for name in &names {
        for (n, args) in ["", "'x'", "'x', 2", "'x', 2, 3"].iter().enumerate() {
            source += &format!("function {name}_{n}(o: any) {{ return o.{name}({args}); }}\n");
            calls.push(format!(
                "['{name}', {n}, {name}_{n}({{ {name}: (...a: any[]) => a }})]"
            ));
        }
    }
    source += &format!(
        "export function probe(): string {{\n  const wrong = [{}].filter((r: any) => JSON.stringify(r[2]) !== JSON.stringify(['x', 2, 3].slice(0, r[1])));\n  return JSON.stringify(wrong);\n}}\n",
        calls.join(",\n")
    );
    let answer = b3_support::run("oc3_every_name", &[("src/main.ts", &source)], "main");
    assert_eq!(answer.trim(), "[]");
}

/// J105-OC3 (item 2b, J105-GTRL): the class whose method has a builtin's name is declared in a function of another
/// module than the one that calls the method, whichever imports the other.
#[test]
fn a_local_class_of_another_module_has_its_own_method_called() {
    for name in ["local_across", "local_handed_out"] {
        let (main, lib) = (
            fixture(&format!("{name}.ts")),
            fixture(&format!("{name}_lib.ts")),
        );
        let path = format!("src/{name}_lib.ts");
        let sources = [
            ("src/main.ts", main.as_str()),
            (path.as_str(), lib.as_str()),
        ];
        let answer = b3_support::run(&format!("oc3_{name}"), &sources, "main");
        assert_eq!(answer.trim(), fixture(&format!("{name}.node.txt")).trim());
    }
}

/// J105-OC3 (item 3): `String`, `Number`, `Boolean`, `parseInt`, `parseFloat`, `isNaN` and `isFinite` read off the
/// global object are the builtins, called or kept, whatever the program binds to their own names.
#[test]
fn a_builtin_function_read_off_the_global_object_is_the_builtin() {
    for name in ["global_this", "global_this_calls", "global_this_each"] {
        answers_as_node(name);
    }
}

/// J105-OC3 (item 2c, J105-GF4): a method of the program under a callback method's name may keep the arrow it is given
/// and call it with fewer arguments than any builtin does, none too.
#[test]
fn an_arrow_a_method_of_the_program_keeps_may_be_called_with_none() {
    answers_as_node("own_kept_arrow");
}

/// J105-OC8: a static method hands on its `this` by `super.m()` beside any other use of `super`, or in a default.
#[test]
fn a_static_method_that_reads_super_hands_on_its_this() {
    answers_as_node("static_super_read");
}

/// J105-OC8: a static accessor is given no `this` to hand on, and a member of `super` is not called by a computed key.
#[test]
fn super_calls_a_static_member_cannot_hand_this_to_are_refused() {
    for (member, text) in [
        (
            "static get f(): any { return super.who(); }",
            "static getter or setter",
        ),
        (
            "static f(k: any): any { return (super[k] as any)(1); }",
            "call of a computed callee",
        ),
    ] {
        let source = format!(
            "class Base {{ static who(): any {{ return this; }} }}\nclass A extends Base {{ {member} }}\nexport const r = A;\n"
        );
        b3_support::refused(&[("src/main.ts", source.as_str())], text);
    }
}

/// J105-PF1: a static method that hands its `this` on by `super.m()` only to methods that read none is called as plainly
/// as they are; one that is handed on to a method that reads it is not.
#[test]
fn a_static_super_call_whose_method_reads_no_this_is_plain() {
    answers_as_node("static_super_plain");
    let source = fixture("static_super_plain.ts");
    let code = crabpot::compile(&source, "src/m.ts", &b3_support::options()).unwrap();
    for text in [
        "    @staticmethod\n    def solo(x):\n        return super(_C, _C).solo([x])",
        "    @_JsObStaticThis\n    def two(x, *, _js_this=",
    ] {
        assert!(code.contains(text), "{text}\n{code}");
    }
}

/// J105-PF1: where an object of the program has its own `some`, any other receiver runs the callback written inline.
#[test]
fn only_an_object_with_its_own_method_is_made_a_callback() {
    answers_as_node("own_or_builtin_callback");
    let source = fixture("own_or_builtin_callback.ts");
    let code = crabpot::compile(&source, "src/m.ts", &b3_support::options()).unwrap();
    let text = "if type(v) is not list and isinstance(v, dict) else any(_js_strict_eq(x, k) for x in _js_bounded(_js_array(\"some\", v))))";
    assert!(code.contains(text), "{code}");
}

/// J105-OC10: `super.m()` in a static method runs the nearest class's static field or getter of the name, in both
/// layouts and across modules, not the static method of a class above it.
#[test]
fn a_static_field_hides_a_static_method_from_super() {
    for name in ["static_field_super", "static_field_super_two"] {
        let (main, lib) = (
            fixture(&format!("{name}.ts")),
            fixture("static_field_super_two_lib.ts"),
        );
        let mut sources = vec![("src/main.ts", main.as_str())];
        if name.ends_with("_two") {
            sources.push(("src/static_field_super_two_lib.ts", lib.as_str()));
        }
        for (layout, run) in [
            ("single", b3_support::try_run_single as fn(&_, &_, &_) -> _),
            ("split", b3_support::try_run_split),
        ] {
            let answer = run(&format!("oc10_{name}_{layout}"), &sources, "main").unwrap();
            let node = fixture(&format!("{name}.node.txt"));
            assert_eq!(answer.trim(), node.trim(), "{name} {layout}");
        }
    }
}

//! J105-SY3 (C04/C06): the class rows SY2 left. Each fixture is a directory under `tests/fixtures/sy3/` whose
//! `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's answer, recorded by running
//! Node on the fixture as written (a throw that escapes `probe` recorded as
//! `THROW <name>: <message>`). A fixture the subset refuses is pinned by its refusal sentence;
//! one refused at run time (loud) by the runtime's message.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sy3")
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

fn refs(owned: &[(String, String)]) -> Vec<(&str, &str)> {
    owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect()
}

fn answers_as_node(probe: &str) {
    let owned = sources(probe);
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    assert_eq!(
        b3_support::run(probe, &refs(&owned), "main"),
        node,
        "{probe}"
    );
}

#[allow(dead_code)]
fn refused(probe: &str, expected: &str) {
    let owned = sources(probe);
    b3_support::refused(&refs(&owned), expected);
}

#[allow(dead_code)]
fn loud(probe: &str, expected: &str) {
    let owned = sources(probe);
    match b3_support::try_run(probe, &refs(&owned), "main") {
        Ok(out) => panic!("{probe}: answered {out:?}, not refused at run time"),
        Err(stderr) => assert!(stderr.contains(expected), "{probe}: {stderr}"),
    }
}

// J105-SY3 (driver note after SY2X): a base constructor's returned object is `this` of every compiled
// class whose `super()` reaches it: their public fields are defined on it, in order, and `new` answers
// it. Ordinary constructors are unchanged.
#[test]
fn a_base_constructor_object_is_this_of_each_subclass() {
    for probe in [
        "cr01_ctor_return_three_levels",
        "cr04_ctor_return_other_instance",
        "cr05_ctor_return_frozen",
        "cr06_ctor_return_conditional",
        "cr07_ctor_return_no_fields_sub",
        "cr10_ordinary_ctor_unchanged",
    ] {
        answers_as_node(probe);
    }
}

// A subclass that needs more of `this` than its public fields stays loud: statements after `super()`,
// a private member, or an object that is neither a plain object nor a class instance.
#[test]
fn a_base_constructor_object_a_subclass_cannot_take_stays_loud() {
    loud(
        "cr11_ctor_return_derived_body_declared",
        "a derived constructor that uses this after a base constructor returned another object",
    );
    loud(
        "cr08_ctor_return_private_field_sub",
        "a derived constructor that uses this after a base constructor returned another object",
    );
    loud(
        "cr09_ctor_return_array",
        "a class field defined on an object a base constructor returned",
    );
    refused(
        "cr02_ctor_return_derived_body_uses_this",
        "this.w for a member the class does not declare",
    );
    refused(
        "cr03_ctor_return_field_uses_this",
        "this.z for a member the class does not declare",
    );
}

// J105-SY3 (row 1): object-literal accessors (`get k() {...}`, `set k(v) {...}`), each half defined in
// source order on a `_JsObj` (`_js_cls_obj_build`); the getter and setter see the object (or the
// receiver that inherits it) as `this`.
#[test]
fn object_literal_accessors_answer_as_node() {
    for probe in [
        "ac01_basic_get_set",
        "ac03_setter_only_read",
        "ac04_order_and_override",
        "ac05_descriptors",
        "ac06_spread_and_assign",
        "ac07_this_receiver_inherited",
        "ac08_passed_to_function",
        "ac09_for_in_and_delete",
        "ac10_freeze_and_set",
        "ac12_computed_and_numeric_keys",
        "ac13_method_and_accessor_this",
        "ac14_lazy_cache_pattern",
        "ac15_json_tojson_and_stringify",
        "ac16_returned_from_function",
        "ac17_hasownproperty_and_in",
        "ac18_symbol_key",
        "ac19_module_level_literal",
        "ac21_descriptor_methods_get_set",
        "ac22_merge_defs_getter_shape",
        "ac23_this_assignment_value_outside_class",
        "ac24_function_ctor_chained_this_assign",
    ] {
        answers_as_node(probe);
    }
}

// The TypeError of a write to a getter-only accessor, and a getter's own throw, as Node words them;
// `super` in an accessor stays refused.
#[test]
fn object_literal_accessor_throws_as_node() {
    answers_as_node("ac02_getter_only_write");
    answers_as_node("ac11_getter_throws");
    refused(
        "ac20_super_in_accessor",
        "object method that uses this, super or arguments",
    );
}

// J105-SY3 (q14): class members named like a Python keyword (`static from`, `in(x)`, `get class()`,
// fields `is` / `None` / `for`): the attribute keeps the JS name; `lower::kwattr` spells the places
// Python syntax cannot (`getattr` / `setattr`, a `def _jsk_<name>` moved to the JS name after the
// class), in the declaring module and in every module that reads the member.
#[test]
fn keyword_named_members_answer_as_node() {
    for probe in [
        "kw01_static_from_and_method_in",
        "kw02_field_and_accessor_named_keywords",
        "kw03_subclass_overrides_keyword_method",
        "kw04_keyword_method_this_and_callbacks",
        "kw05_compound_on_keyword_member",
        "kw06_object_literal_keyword_keys_unchanged",
        "kw07_static_keyword_field",
        "kw08_imported_class_keyword_members",
        "u06_python_named_methods",
    ] {
        answers_as_node(probe);
    }
}

// J105-SY3 (q18): a class whose heritage is known only at run time (`extends pick()`) reads a member
// it does not declare through the chain (`_js_get`, `_js_call_member`), as JS does; a reserved name
// stays refused. A function-constructor heritage (q18 itself) stays a run-time refusal.
#[test]
fn an_open_heritage_reads_inherited_members() {
    answers_as_node("ob02_open_base_local_class");
    refused(
        "ob03_open_base_reserved_names",
        "this._js_name for a member the class does not declare",
    );
}

// J105-SY3 (q07): `*[Symbol.iterator]()` of a class iterates as Node's; any other symbol-keyed class
// method (a symbol held in a binding, `static [Symbol.hasInstance]`) stays refused.
#[test]
fn symbol_keyed_class_members() {
    answers_as_node("sm01_class_symbol_iterator");
    refused(
        "sm02_class_symbol_keyed_method",
        "static or computed method",
    );
    refused(
        "sm03_class_static_symbol_hasinstance",
        "static or computed method",
    );
}

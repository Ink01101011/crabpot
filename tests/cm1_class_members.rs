//! J105-CM1 (C05): untyped class members, the attribute bag. Each fixture is a directory under
//! `tests/fixtures/cm1/` whose `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's
//! answer, recorded by running Node on the fixture as written. A fixture the subset refuses is
//! pinned by its refusal sentence; one refused at run time (loud) by the runtime's message.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/cm1")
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

fn refused(probe: &str, expected: &str) {
    let owned = sources(probe);
    b3_support::refused(&refs(&owned), expected);
}

fn loud(probe: &str, expected: &str) {
    let owned = sources(probe);
    match b3_support::try_run(probe, &refs(&owned), "main") {
        Ok(out) => panic!("{probe}: answered {out:?}, not refused at run time"),
        Err(stderr) => assert!(stderr.contains(expected), "{probe}: {stderr}"),
    }
}

/// Row 1: a member assigned later reads undefined before its assignment.
#[test]
fn p04_read_before_assign() {
    answers_as_node("p04_read_before_assign");
}

/// Row 1: a name the class never assigns stays refused.
#[test]
fn p05_never_assigned() {
    refused(
        "p05_never_assigned",
        "this.valeu for a member the class does not declare",
    );
}

/// Row 1: members named like Python or dict attributes are plain attributes.
#[test]
fn p06_python_names() {
    answers_as_node("p06_python_names");
}

/// Row 1: a member named like an Object.prototype member stays refused.
#[test]
fn p07_named_constructor() {
    refused(
        "p07_named_constructor",
        "this.constructor for a member the class does not declare",
    );
}

/// Row 1: a toString member stays refused (read before assignment JS answers the inherited one).
#[test]
fn p07_named_tostring() {
    refused(
        "p07_named_toString",
        "this.toString for a member the class does not declare",
    );
}

/// Row 1: a __proto__ member stays refused.
#[test]
fn p07_named_proto_() {
    refused(
        "p07_named___proto__",
        "this.__proto__ for a member the class does not declare",
    );
}

/// Row 1: a runtime _js name stays refused.
#[test]
fn p07_named_js_name() {
    refused(
        "p07_named__js_name",
        "this._js_name for a member the class does not declare",
    );
}

/// Row 1: a Python dunder name stays refused.
#[test]
fn p07_named_dict_() {
    refused(
        "p07_named___dict__",
        "this.__dict__ for a member the class does not declare",
    );
}

/// Row 1: a Python keyword stays refused.
#[test]
fn p07_named_class() {
    refused(
        "p07_named_class",
        "this.class for a member the class does not declare",
    );
}

/// Row 1: an arrow-valued member is called with its lexical this.
#[test]
fn p08_arrow_member() {
    answers_as_node("p08_arrow_member");
}

/// Row 1: a member written as an int then a float prints and compares as JS.
#[test]
fn p11_int_then_float() {
    answers_as_node("p11_int_then_float");
}

/// Row 1: ToPrimitive of an instance whose toString method reads an assigned member.
#[test]
fn p12_tostring_method() {
    answers_as_node("p12_tostring_method");
}

/// Row 1: compound assignment and ++ before the first assignment start from undefined.
#[test]
fn p13_compound_before_assign() {
    answers_as_node("p13_compound_before_assign");
}

/// Row 1: this.f() before f is assigned is Node TypeError text.
#[test]
fn p14_call_unassigned() {
    answers_as_node("p14_call_unassigned");
}

/// Row 1: a member named like a static method stays refused.
#[test]
fn p18_static_same_name() {
    refused(
        "p18_static_same_name",
        "this.make for a member the class does not declare",
    );
}

/// Row 1: members holding instances, arrays and Maps keep their typeof and methods.
#[test]
fn p23_member_typeof_and_delete_free() {
    answers_as_node("p23_member_typeof_and_delete_free");
}

/// Row 1: a constructor delegating to a method that assigns the members.
#[test]
fn p24_parse_delegate() {
    answers_as_node("p24_parse_delegate");
}

/// Row 1: members assigned and read in arrows nested in methods.
#[test]
fn p25_member_in_arrow_callback() {
    answers_as_node("p25_member_in_arrow_callback");
}

/// Row 1: a member holding a shared sentinel compares by identity.
#[test]
fn p28_member_equality() {
    answers_as_node("p28_member_equality");
}

/// Row 2: a member mentioned in a template literal only reads undefined, and is not in.
#[test]
fn p29_string_mention_clean() {
    answers_as_node("p29_string_mention_clean");
}

/// Row 2: Object.assign from an instance stays refused at run time.
#[test]
fn p01_two_paths_order() {
    loud(
        "p01_two_paths_order",
        "Object.assign from anything but a plain object is outside the subset",
    );
}

/// Row 2: JSON.stringify of an instance is its own enumerable keys (J105-RF1).
#[test]
fn p03_json_members() {
    // J105-RF1: answered as Node answers it (was refused at run time).
    answers_as_node("p03_json_members");
}

/// Row 2: Object.freeze(this) then a member write is the strict TypeError.
#[test]
fn p10_freeze_then_write() {
    answers_as_node("p10_freeze_then_write");
}

/// Row 2: a frozen instance reads a never-assigned member as undefined.
#[test]
fn p27_frozen_unassigned() {
    answers_as_node("p27_frozen_unassigned");
}

/// Row 2: keys, entries, values and spread follow each instance assignment order.
#[test]
fn p30_reflective_reads() {
    answers_as_node("p30_reflective_reads");
}

/// Row 2: in is false before the first assignment and true after it, also for undefined.
#[test]
fn p31_in_lifecycle() {
    answers_as_node("p31_in_lifecycle");
}

/// Row 2: underscore members are visible once assigned.
#[test]
fn p33_underscore_members() {
    answers_as_node("p33_underscore_members");
}

/// Row 2: hasOwnProperty on an instance (J105-RF2: row method.hasOwnProperty; it was refused).
#[test]
fn p02_in_and_own() {
    answers_as_node("p02_in_and_own");
}

/// Row 2: for-in over an instance with inferred members visits them in assignment order (job CF
/// lowers for-in; J105-CFX2 cross check: it answers as Node).
#[test]
fn p26_for_in() {
    answers_as_node("p26_for_in");
}

/// Row 3: a member shadows a method of the same name once assigned.
#[test]
fn p32_shadow_lifecycle() {
    answers_as_node("p32_shadow_lifecycle");
}

/// Row 3: this.m() of a shadowing member holding a string is Node TypeError text.
#[test]
fn p16_shadow_not_callable() {
    answers_as_node("p16_shadow_not_callable");
}

/// Row 3: o.m() of a shadowing member holding a string is refused at run time.
#[test]
fn p17_shadow_external_call() {
    loud(
        "p17_shadow_external_call",
        "an own member holding no function that shadows its method, is outside the subset",
    );
}

/// Row 3: a method read as a value stays refused at run time.
#[test]
fn p22_string_mention() {
    loud("p22_string_mention", "reading the method");
}

/// Row 3: hasOwnProperty of a shadowing member (J105-RF2: row method.hasOwnProperty; it was
/// refused).
#[test]
fn p15_shadow_method() {
    answers_as_node("p15_shadow_method");
}

/// Row 3: a write to a getter-only accessor is Node strict TypeError.
#[test]
fn p19_getter_write() {
    answers_as_node("p19_getter_write");
}

/// Row 4: a subclass reads and reassigns a member its base Error class assigns.
#[test]
fn p09_error_inherit_order() {
    answers_as_node("p09_error_inherit_order");
}

/// Row 4: a subclass member named like a base method stays refused (J105-SY2: the base's method
/// is known to the subclass now, so its read as a value is what is refused).
#[test]
fn p20_sub_shadows_base_method() {
    refused(
        "p20_sub_shadows_base_method",
        "method .info read as a value (a method may only be called directly)",
    );
}

/// Row 4: a subclass of an Error class imported from another module reads its base member.
#[test]
fn p34_imported_base() {
    answers_as_node("p34_imported_base");
}

/// Row 4: a base class reading a member only its subclass assigns stays refused.
#[test]
fn p21_base_reads_sub_member() {
    refused(
        "p21_base_reads_sub_member",
        "this.detail for a member the class does not declare",
    );
}

/// Row 5: each C.X read of a static getter runs it, identity holds, an instance does not see it.
#[test]
fn pa7_static_get_runs() {
    answers_as_node("pa7_static_get_runs");
}

/// Row 5: a static getter of a class imported from another module.
#[test]
fn pa6_static_get_imported() {
    answers_as_node("pa6_static_get_imported");
}

/// Row 5: assigning a static getter alone is V8's TypeError (J105-SYX M1; was refused at run
/// time).
#[test]
fn pa2_static_get_assign() {
    answers_as_node("pa2_static_get_assign");
}

/// Row 5: Object.keys of a class with a static getter is [] (J105-SYX; was refused at run time).
#[test]
fn pa3_static_get_keys() {
    answers_as_node("pa3_static_get_keys");
}

/// Row 5: a static method read as a value (refused at run time since J105-FM2b: a class read
/// through `_js_get` runs a static getter of that name, `yaml`'s `YAMLSeq.tagName`). J105-FM3: it
/// is the method as a value (FM1 spec 3.6), so it answers as Node.
#[test]
fn pa4_static_method_value() {
    answers_as_node("pa4_static_method_value");
}

/// Row 5: a static getter reading this stays refused.
#[test]
fn pa5_static_get_this() {
    refused("pa5_static_get_this", "this outside a class");
}

/// Row 6: symbols as sentinels: identity, typeof, description, Symbol.for, a Map key, in on objects.
#[test]
fn pb1_symbol_values() {
    answers_as_node("pb1_symbol_values");
}

/// Row 6: in with a symbol key on a primitive is Node TypeError text.
#[test]
fn pb6_symbol_in_primitive() {
    answers_as_node("pb6_symbol_in_primitive");
}

/// Row 6: a template literal of a symbol is refused at run time.
#[test]
fn pb2_symbol_template() {
    loud(
        "pb2_symbol_template",
        "converting a Symbol to a string is outside the subset",
    );
}

/// Row 6: sym + string is Node's TypeError (J105-TF1X B3: ToPrimitive of a Symbol is the Symbol,
/// and `+`'s ToString of it throws).
#[test]
fn pb3_symbol_plus() {
    answers_as_node("pb3_symbol_plus");
}

/// Row 6: String(sym) is refused at run time.
#[test]
fn pb4_symbol_string() {
    loud(
        "pb4_symbol_string",
        "converting a Symbol to a string is outside the subset",
    );
}

/// Row 6: a symbol property key reads back its value (J105-RF1).
#[test]
fn pb5_symbol_key() {
    // J105-RF1: answered as Node answers it (was refused at run time).
    answers_as_node("pb5_symbol_key");
}

/// Row 6: sym.toString() is `Symbol(desc)` (J105-RF1).
#[test]
fn pb7_symbol_tostring() {
    // J105-RF1: answered as Node answers it (was refused at run time).
    answers_as_node("pb7_symbol_tostring");
}

/// Row 6: JSON.stringify skips a symbol value, `null` in an array (J105-RF1).
#[test]
fn pb8_symbol_json() {
    // J105-RF1: answered as Node answers it (was refused at run time).
    answers_as_node("pb8_symbol_json");
}

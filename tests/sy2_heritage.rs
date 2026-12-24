//! J105-SY2 (C06): class heritage. Each fixture is a directory under `tests/fixtures/sy2/` whose
//! `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's answer, recorded by running
//! Node on the fixture as written (a throw that escapes `probe` recorded as
//! `THROW <name>: <message>`). A fixture the subset refuses is pinned by its refusal sentence;
//! one refused at run time (loud) by the runtime's message.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sy2")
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

/// J105-SY2 (match): basic chain.
#[test]
fn a01_basic_chain() {
    answers_as_node("a01_basic_chain");
}

/// J105-SY2 (match): super member.
#[test]
fn a02_super_member() {
    answers_as_node("a02_super_member");
}

/// J105-SY2 (match): base ctor sees override.
#[test]
fn a03_base_ctor_sees_override() {
    answers_as_node("a03_base_ctor_sees_override");
}

/// J105-SY2 (match): ctor args.
#[test]
fn a04_ctor_args() {
    answers_as_node("a04_ctor_args");
}

/// J105-SY2 (match): static inherit.
#[test]
fn a05_static_inherit() {
    answers_as_node("a05_static_inherit");
}

/// J105-SY2 (match): three level super.
#[test]
fn a06_three_level_super() {
    answers_as_node("a06_three_level_super");
}

/// J105-SY2 (match): private both.
#[test]
fn a07_private_both() {
    answers_as_node("a07_private_both");
}

/// J105-SY2 (match): base setter.
#[test]
fn a08_base_setter() {
    answers_as_node("a08_base_setter");
}

/// J105-SY2 (match): field shadows method.
#[test]
fn a09_field_shadows_method() {
    answers_as_node("a09_field_shadows_method");
}

/// J105-SY2 (match): new target name.
#[test]
fn a10_new_target_name() {
    answers_as_node("a10_new_target_name");
}

/// J105-SY2 (match): string and proto.
#[test]
fn a11_string_and_proto() {
    answers_as_node("a11_string_and_proto");
}

/// J105-SY2 (refused): this before super.
#[test]
fn a12_this_before_super() {
    refused(
        "a12_this_before_super",
        "constructor in a class that extends Error whose statements before super(...) name this, super, new.target or return",
    );
}

/// J105-SY2 (loud): json instance. J105-RFX (merge of RF, object model 3.3): a class instance's
/// own enumerable keys, as Node answers.
#[test]
fn a13_json_instance() {
    answers_as_node("a13_json_instance");
}

/// J105-SY2 (match): error chain still.
#[test]
fn a14_error_chain_still() {
    answers_as_node("a14_error_chain_still");
}

/// J105-SY2 (match): override getter with field.
#[test]
fn a15_override_getter_with_field() {
    answers_as_node("a15_override_getter_with_field");
}

/// J105-SY2 (match): instanceof cross.
#[test]
fn a16_instanceof_cross() {
    answers_as_node("a16_instanceof_cross");
}

/// J105-SY2 (match): super in field init.
#[test]
fn a17_super_in_field_init() {
    answers_as_node("a17_super_in_field_init");
}

/// J105-SY2 (match): static method this free.
#[test]
fn a18_static_method_this_free() {
    answers_as_node("a18_static_method_this_free");
}

/// J105-SY2 (match): method count args.
#[test]
fn a19_method_count_args() {
    answers_as_node("a19_method_count_args");
}

/// J105-SY2 (match): bag members.
#[test]
fn a20_bag_members() {
    answers_as_node("a20_bag_members");
}

/// J105-SY2 (loud): proto objects. J105-PMX (merge of PM, object model 5.3): `B.prototype` is
/// the class's prototype object and `B.prototype instanceof A` walks its chain (PMR B3), as Node
/// answers.
#[test]
fn a21_proto_objects() {
    answers_as_node("a21_proto_objects");
}

/// J105-SY2 (loud): super tostring. J105-RFX (merge of RF2, object model 5.5): past the
/// compiled classes, `Object.prototype.toString` run on `this`, as Node answers.
#[test]
fn a22_super_tostring() {
    answers_as_node("a22_super_tostring");
}

/// J105-SY2 (refused): kept async base.
#[test]
fn a23_kept_async_base() {
    refused("a23_kept_async_base", "extends anything but an Error class");
}

/// J105-SY2 (match): imported base.
#[test]
fn a24_imported_base() {
    answers_as_node("a24_imported_base");
}

/// J105-SY2 (match): error super members.
#[test]
fn a25_error_super_members() {
    answers_as_node("a25_error_super_members");
}

/// J105-SY2 (match): super getter chain.
#[test]
fn a26_super_getter_chain() {
    answers_as_node("a26_super_getter_chain");
}

/// J105-SY2 (refused): base extends builtin.
#[test]
fn a27_base_extends_builtin() {
    refused(
        "a27_base_extends_builtin",
        "extends anything but an Error class",
    );
}

/// J105-SY2 (match): cycle enter base.
#[test]
fn c01_cycle_enter_base() {
    loud(
        "c01_cycle_enter_base",
        "ReferenceError: Cannot access 'A' before initialization",
    );
}

/// J105-SY2 (match): cycle enter derived.
#[test]
fn c02_cycle_enter_derived() {
    answers_as_node("c02_cycle_enter_derived");
}

/// J105-SY2 (match): cycle three.
#[test]
fn c03_cycle_three() {
    answers_as_node("c03_cycle_three");
}

/// J105-SY2 (match): cycle three enter node.
#[test]
fn c04_cycle_three_enter_node() {
    loud(
        "c04_cycle_three_enter_node",
        "ReferenceError: Cannot access 'Node' before initialization",
    );
}

/// J105-SY2 (match): cycle two level.
#[test]
fn c05_cycle_two_level() {
    answers_as_node("c05_cycle_two_level");
}

/// J105-SY2 (match): cycle error base.
#[test]
fn c06_cycle_error_base() {
    answers_as_node("c06_cycle_error_base");
}

/// J105-SY2 (match): heritage number.
#[test]
fn h01_heritage_number() {
    loud(
        "h01_heritage_number",
        "TypeError: Class extends value 5 is not a constructor or null",
    );
}

/// J105-SY2 (match): heritage object.
#[test]
fn h01_heritage_object() {
    loud(
        "h01_heritage_object",
        "TypeError: Class extends value #<Base> is not a constructor or null",
    );
}

/// J105-SY2 (match): heritage member.
#[test]
fn h02_heritage_member() {
    answers_as_node("h02_heritage_member");
}

/// J105-SY2 (match): extends null static.
#[test]
fn h03_extends_null_static() {
    answers_as_node("h03_extends_null_static");
}

/// J105-SY2 (match): heritage local const.
#[test]
fn h04_heritage_local_const() {
    answers_as_node("h04_heritage_local_const");
}

/// J105-SY2 (match): computed method key.
#[test]
fn q07_computed_method_key() {
    answers_as_node("q07_computed_method_key");
}

/// J105-SY2 (refused): hasinstance object rhs. J105-PMX (merge of PM, object model 6.3): an
/// object's own `Symbol.hasInstance` decides `instanceof` (J105-PM2), as Node answers.
#[test]
fn q07_hasinstance_object_rhs() {
    answers_as_node("q07_hasinstance_object_rhs");
}

/// J105-SY2 (match): class instanceof plain.
#[test]
fn q08_class_instanceof_plain() {
    answers_as_node("q08_class_instanceof_plain");
}

/// J105-SY2 (refused): new this static. J105-SY3 (q14): a member named like a Python keyword
/// (`static from`) compiles (`lower::kwattr`), as Node answers.
#[test]
fn q14_new_this_static() {
    answers_as_node("q14_new_this_static");
}

/// J105-SY2 (refused): this constructor new. J105-PMX (merge of PM, object model 6.5): `new C`
/// of a constructor value (`this.constructor`) builds the subclass, as Node answers.
#[test]
fn q16_this_constructor_new() {
    answers_as_node("q16_this_constructor_new");
}

/// J105-SY2 (match): this constructor.
#[test]
fn q16_this_constructor() {
    answers_as_node("q16_this_constructor");
}

/// J105-SY2 (refused; J105-G1CXb: match): super pm parent. J105-FMX (merge of SY #87 into FM): since FM3 the
/// function's `this` compiles; the prototype model (C06b) is what stays refused. J105-PMX (merge
/// of PM): `Animal.prototype.speak = ...` compiles since J105-PM1; a class that extends a function
/// constructor stays refused, now at the method it inherits from it. J105-SY3: a heritage known only
/// at run time reads an undeclared member through the chain, so the refusal is the heritage's own,
/// when the class statement runs (`_js_cls_heritage`). J105-G1CXb: a constructor function is a heritage, so it
/// answers as Node.
#[test]
fn q18_super_pm_parent() {
    answers_as_node("q18_super_pm_parent");
}

/// J105-SY2 (match): extends expr once.
#[test]
fn q19_extends_expr_once() {
    answers_as_node("q19_extends_expr_once");
}

/// J105-SY2 (refused): extends not ctor. J105-G1A (row 1): a class declared in a function is
/// lowered where it stands; its heritage is checked as the class statement runs (`_js_cls_heritage`),
/// Node's TypeError.
#[test]
fn q20_extends_not_ctor() {
    answers_as_node("q20_extends_not_ctor");
}

/// J105-SY2 (loud): extends null. J105-PMX (merge of PM, object model 5.3): `N.prototype` is
/// the class's prototype object, whose own prototype is `null`, as Node answers.
#[test]
fn q21_extends_null() {
    answers_as_node("q21_extends_null");
}

/// J105-SY2 (refused): static this plain. J105-PMX (merge of PM, object model 6.5): a static
/// method's `this` is the class it is called on (J105-PM2), `new this()` builds that one, as Node
/// answers.
#[test]
fn q35_static_this_plain() {
    answers_as_node("q35_static_this_plain");
}

// J105-SY2X (SY2R B1): a value returned from a base class's constructor. `this` and a primitive leave
// `this` the answer of `new`, as in JS; an object other than `this` (which JS answers from `new` of
// the class and of every class extending it) is refused at run time, never dropped by `super()`.
// J105-NGX (driver gate, semver): `new` of that class itself answers the object (metaclass
// `_JsClsNew`), as Node does; `new` of a class extending it stays loud.
// J105-SY3 (driver note after SY2X): a class extending it takes the object as its `this` in
// `super()` (`_js_cls_rebound`: its public fields are defined on the object), and `new` of it answers
// the object, as Node does. Calling a method the object lacks stays loud (a plain object's method
// call is outside the compiled dispatch).
#[test]
fn base_ctor_return_value_is_this_of_the_subclass() {
    answers_as_node("b1_base_ctor_return_object_shared");
    answers_as_node("b1_base_ctor_return_object_literal");
    loud(
        "b1_base_ctor_return_object_method",
        ".m() on dict is outside the subset",
    );
}

#[test]
fn root_ctor_return_object_answers_it_from_new_as_node() {
    answers_as_node("b1_root_ctor_return_object");
    answers_as_node("b1_root_ctor_return_object_uncaught");
}

#[test]
fn base_ctor_return_this_or_a_primitive_answers_as_node() {
    answers_as_node("b1_base_ctor_return_this");
    answers_as_node("b1_base_ctor_return_this_nested");
    answers_as_node("b1_base_ctor_return_primitives");
    answers_as_node("b1_ctor_arrow_return_is_its_own");
}

// J105-SY2X (SY2R B2): `class X extends <an Error>` names the value as V8 does, `name: message`
// (`name` or `message` alone when the other is empty), not `#<Error>`.
#[test]
fn heritage_error_instance_text() {
    for probe in [
        "b2_heritage_error_instance",
        "b2_heritage_error_subclass_instance",
        "b2_heritage_type_error_instance",
        "b2_heritage_error_empty_message",
        "b2_heritage_error_name_changed",
        "b2_heritage_error_empty_name",
    ] {
        throws_as_node(probe);
    }
    answers_as_node("b2_heritage_error_class");
}

/// A fixture whose module throws as it loads: Node recorded `THROW <Name>: <message>`; Python raises
/// the runtime's `_Js<Name>` with that message.
fn throws_as_node(probe: &str) {
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    let thrown = node
        .trim_end()
        .strip_prefix("THROW ")
        .unwrap_or_else(|| panic!("{probe}: Node did not throw: {node}"));
    let owned = sources(probe);
    match b3_support::try_run(probe, &refs(&owned), "main") {
        Ok(out) => panic!("{probe}: answered {out:?}, Node threw {thrown}"),
        Err(stderr) => assert!(
            stderr.contains(&format!("_Js{thrown}")),
            "{probe}: {stderr}"
        ),
    }
}

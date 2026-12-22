//! J105-SY1 (C04): class syntax. Each fixture is a directory under `tests/fixtures/sy1/` whose
//! `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's answer, recorded by running
//! Node on the fixture as written (a throw that escapes `probe` recorded as
//! `THROW <name>: <message>`). A fixture the subset refuses is pinned by its refusal sentence;
//! one refused at run time (loud) by the runtime's message.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sy1")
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

// ---------------------------------------------------------------- row 1: erasures

/// Method, static and constructor overload signatures are erased.
#[test]
fn r1_overloads() {
    answers_as_node("r1_overloads");
}

/// A `declare` field: no own property until written, undefined before, `in` after.
#[test]
fn r1_declare_in() {
    answers_as_node("r1_declare_in");
}

/// Object.keys / entries / spread order with `declare` fields written after the others.
#[test]
fn r1_declare_keys_order() {
    answers_as_node("r1_declare_keys_order");
}

/// A `declare` member in a subclass of an Error class.
#[test]
fn r1_declare_error_sub() {
    answers_as_node("r1_declare_error_sub");
}

/// A type-only `declare namespace` merged with a class, and a non-exported one: erased.
#[test]
fn r1_declare_namespace_merge() {
    answers_as_node("r1_declare_namespace_merge");
}

/// A value read of a name only an ambient namespace binds is Node's ReferenceError.
#[test]
fn r1_declare_namespace_value() {
    answers_as_node("r1_declare_namespace_value");
}

/// `typeof` of that name is "undefined", from a function declared before the namespace.
#[test]
fn r1_ambient_typeof() {
    answers_as_node("r1_ambient_typeof");
}

// ---------------------------------------------------------------- row 2: statics, keys, setters

/// Static fields and blocks in source order; `this` is the class; a later static reads undefined.
#[test]
fn r2_static_order() {
    answers_as_node("r2_static_order");
}

/// Static fields read from another module, through a subclass, from a function declared earlier.
#[test]
fn r2_static_imported() {
    answers_as_node("r2_static_imported");
}

/// Writes to static fields: plain, compound and update forms.
#[test]
fn r2_static_write() {
    answers_as_node("r2_static_write");
}

/// An instance does not see its class's static fields.
#[test]
fn r2_static_instance() {
    answers_as_node("r2_static_instance");
}

/// A static block's locals, and a module `let` it assigns.
#[test]
fn r2_static_block_scope() {
    answers_as_node("r2_static_block_scope");
}

/// Object.keys of a class lists its static fields (J105-SYX; was refused at run time).
#[test]
fn r2_static_keys_loud() {
    answers_as_node("r2_static_keys_loud");
}

/// A static field holding an arrow stays refused (an arrow value, FM's).
#[test]
fn r2_static_arrow() {
    refused(
        "r2_static_arrow",
        "arrow function outside a callback argument",
    );
}

/// Computed keys that are string literals: fields, static fields, methods, getters.
#[test]
fn r2_computed_keys() {
    answers_as_node("r2_computed_keys");
}

/// A setter paired with its getter (setter first in source).
#[test]
fn r2_setter() {
    answers_as_node("r2_setter");
}

/// A setter alone: reading it is undefined.
#[test]
fn r2_setter_only() {
    answers_as_node("r2_setter_only");
}

// ---------------------------------------------------------------- row 3: private fields

/// The yocto-queue shape: private head, tail, size and a getter reading #size.
#[test]
fn r3_queue() {
    answers_as_node("r3_queue");
}

/// Private fields are invisible to keys, for-in, entries, spread, assign and in.
#[test]
fn r3_reflect() {
    answers_as_node("r3_reflect");
}

/// #x in o: plain object, own instance, subclass instance, another class with its own #x.
#[test]
fn r3_in_brand() {
    answers_as_node("r3_in_brand");
}

/// Reading #x of a foreign object is V8's TypeError.
#[test]
fn r3_foreign_read() {
    answers_as_node("r3_foreign_read");
}

/// Writing #x of a foreign object is V8's TypeError.
#[test]
fn r3_foreign_write() {
    answers_as_node("r3_foreign_write");
}

/// This.#n++ / --this.#n as statements and values, compound forms, ToNumeric of a string.
#[test]
fn r3_update_value() {
    answers_as_node("r3_update_value");
}

/// ??=, ||=, &&= on private fields as statements and values.
#[test]
fn r3_logical() {
    answers_as_node("r3_logical");
}

/// A base and a subclass each declaring #x keep two slots.
#[test]
fn r3_same_name_classes() {
    answers_as_node("r3_same_name_classes");
}

/// A private name spelled like the compiler's prefix is its own field.
#[test]
fn r3_source_js_name() {
    answers_as_node("r3_source_js_name");
}

/// Object.freeze does not reach private fields.
#[test]
fn r3_freeze() {
    answers_as_node("r3_freeze");
}

/// A base constructor running a subclass method that reads the subclass's #field: V8's TypeError.
#[test]
fn r3_error_sub() {
    answers_as_node("r3_error_sub");
}

/// Static private fields: the class itself only, not a subclass.
#[test]
fn r3_static_private() {
    answers_as_node("r3_static_private");
}

/// A private field holding a function, called; one holding no function is Node's TypeError.
#[test]
fn r3_field_function() {
    answers_as_node("r3_field_function");
}

/// #x of null / undefined read, written and tested with in.
#[test]
fn r3_null_receiver() {
    answers_as_node("r3_null_receiver");
}

/// JSON.stringify of an instance with a private field stayed refused at run time. J105-RFX
/// (merge of RF1, object model 3.3): its own enumerable keys, the private field not among them,
/// as Node answers.
#[test]
fn r3_json_loud() {
    answers_as_node("r3_json_loud");
}

// ---------------------------------------------------------------- row 4: private methods

/// Private methods called from public ones (the YAMLMap shape), not own keys.
#[test]
fn r4_methods() {
    answers_as_node("r4_methods");
}

/// A private method on another instance, a subclass instance, a foreign object and null.
#[test]
fn r4_foreign_call() {
    answers_as_node("r4_foreign_call");
}

/// #m in o for a class with private methods only.
#[test]
fn r4_in_method() {
    answers_as_node("r4_in_method");
}

/// Private getters and setters, a getter alone and a setter alone.
#[test]
fn r4_accessors() {
    answers_as_node("r4_accessors");
}

/// Static private methods on the class, a subclass and a foreign object.
#[test]
fn r4_static_method() {
    answers_as_node("r4_static_method");
}

/// A private method is not dispatched; a subclass's own #m is another method.
#[test]
fn r4_dispatch() {
    answers_as_node("r4_dispatch");
}

/// A private accessor, method and static method through null, undefined or a primitive.
#[test]
fn r4_null_accessor() {
    answers_as_node("r4_null_accessor");
}

/// A subclass's private method called from its base constructor before its brand exists.
#[test]
fn r4_derived_brand() {
    answers_as_node("r4_derived_brand");
}

/// A private method read as a value stays refused (FM's method-value rules).
#[test]
fn r4_method_value() {
    refused("r4_method_value", "method .#m read as a value");
}

// ---------------------------------------------------------------- row 5: generator methods

/// The yocto-queue shape: *[Symbol.iterator]() over a linked list, for-of, walked again.
#[test]
fn r5_iter_forof() {
    answers_as_node("r5_iter_forof");
}

/// Spread and Array.from (with a map) of an iterable instance.
#[test]
fn r5_iter_spread() {
    answers_as_node("r5_iter_spread");
}

/// An early break from for-of over an instance, then a fresh walk after a mutation.
#[test]
fn r5_iter_break() {
    answers_as_node("r5_iter_break");
}

/// Array destructuring of an iterable instance, with a hole and a missing item.
#[test]
fn r5_iter_destructure() {
    answers_as_node("r5_iter_destructure");
}

/// A subclass inherits [Symbol.iterator].
#[test]
fn r5_iter_subclass() {
    answers_as_node("r5_iter_subclass");
}

/// A recursive generator method iterated by for-of and spread; one with no yield.
#[test]
fn r5_gen_method() {
    answers_as_node("r5_gen_method");
}

/// Yocto-queue's *drain(): a generator method calling a method per step, with an early break.
#[test]
fn r5_drain() {
    answers_as_node("r5_drain");
}

/// A generator method's object held in a variable stays refused (J105-SYX M3: at run time, by
/// the value the call answers), as a generator function's is.
#[test]
fn r5_gen_method_value() {
    loud(
        "r5_gen_method_value",
        "used anywhere but as a for-of's iterable or an array spread, is outside the subset",
    );
}

/// After the FX4 merge: an integral float leaves a private or static field as an integer.
#[test]
fn r3_float_exit() {
    answers_as_node("r3_float_exit");
}

/// J105-AS0's GeneratorExit rule: a generator method left unfinished (a for-of break, a
/// destructuring) runs nothing more when Python closes it at collection.
#[test]
fn r5_dropped() {
    answers_as_node("r5_dropped");
}

/// A yield inside try/finally stays refused: JS runs the finally at a for-of break, Python only
/// at collection (GeneratorExit).
#[test]
fn r5_finally_refused() {
    refused("r5_finally_refused", "unsupported yield: yield 1");
}

/// Static fields written by the class's own methods (plain and compound, the direct class
/// attribute), read before their initializer ran, and written through a subclass, which then
/// reads its own (a silent `undefined` before the fix).
#[test]
fn r2_static_compound() {
    answers_as_node("r2_static_compound");
}

/// SYR p32 (B5): `#x in` a symbol is V8's TypeError naming `Symbol(s)`, as for every primitive.
#[test]
fn private_in_symbol_throws() {
    answers_as_node("private_in_symbol_throws");
}

/// SYR p12b/p12c (B7): a getter-only write on an Error instance names the builtin constructor (`Error`), whatever its subclass, name or message; any other object `#<Class>`.
#[test]
fn getter_only_write_names_error() {
    answers_as_node("getter_only_write_names_error_1");
    answers_as_node("getter_only_write_names_error_2");
    answers_as_node("getter_only_write_names_error_3");
}

/// SYR p01/p02/p56 (B1): a private field written (or updated) before its own initializer ran is V8's TypeError, in a base class whose initializer calls a method and in a derived class; a class with such an initializer otherwise writes as usual.
#[test]
fn private_write_before_initializer_throws() {
    answers_as_node("private_write_before_initializer_throws_1");
    answers_as_node("private_write_before_initializer_throws_2");
    answers_as_node("private_write_before_initializer_throws_3");
    answers_as_node("private_write_before_initializer_throws_4");
}

/// SYR p27/p28/p23 (B2): a private generator method's object held (reused after a break, passed on, stepped by next) is refused, as a public one's.
#[test]
fn private_generator_held_is_refused() {
    refused(
        "private_generator_held_is_refused_1",
        "generator function called anywhere but as a for-of's iterable or an array spread",
    );
    refused(
        "private_generator_held_is_refused_2",
        "generator function called anywhere but as a for-of's iterable or an array spread",
    );
    refused(
        "private_generator_held_is_refused_3",
        "generator function called anywhere but as a for-of's iterable or an array spread",
    );
}

/// SYR p22 (B2): a private generator method spread and iterated by for-of where it is made.
#[test]
fn private_generator_iterated() {
    answers_as_node("private_generator_iterated");
}

/// SYR p68 (B2): a string-keyed generator method (`*['walk']()`) is a generator method too: its object held is refused.
#[test]
fn computed_generator_method_held_is_refused() {
    loud(
        "computed_generator_method_held_is_refused",
        "used anywhere but as a for-of's iterable or an array spread, is outside the subset",
    );
}

/// SYR p25/p26 (M3): a class's *entries() does not refuse a Map's entries() held; a generator method iterated twice from fresh calls.
#[test]
fn generator_name_does_not_refuse_other_receivers() {
    answers_as_node("generator_name_does_not_refuse_other_receivers_1");
    answers_as_node("generator_name_does_not_refuse_other_receivers_2");
}

/// J105-SYX B4 (SYR p04b, p64, p65b, p05, p06): a static field lives apart from the instance members, across the chain and in one class.
#[test]
fn static_and_instance_names_apart() {
    answers_as_node("static_and_instance_names_apart_1");
    answers_as_node("static_and_instance_names_apart_2");
    answers_as_node("static_and_instance_names_apart_3");
    answers_as_node("static_and_instance_names_apart_4");
    answers_as_node("static_and_instance_names_apart_5");
}

/// J105-SYX M1 (SYR p51; new): static getters and setters, alone or paired, inherited, beside a base's static field and an instance member of the name.
#[test]
fn static_accessors() {
    answers_as_node("static_accessors_1");
    answers_as_node("static_accessors_2");
    answers_as_node("static_accessors_3");
}

/// J105-SYX m1 (SYR p08b, p08c; new): a class's own name and length, a static field of either name on its class only.
#[test]
fn static_name_and_length() {
    answers_as_node("static_name_and_length_1");
    answers_as_node("static_name_and_length_2");
    answers_as_node("static_name_and_length_3");
}

/// J105-SYX m4: an expando written on a class reads back through it and its subclasses, and Object.keys lists it.
#[test]
fn class_expando() {
    answers_as_node("class_expando");
}

/// J105-SYX B6 (SYR p58, p59, p62; new): 'k' in C answers for a compiled class: its static fields, accessors and methods along the chain, a function's own and inherited names.
#[test]
fn in_operator_on_class() {
    answers_as_node("in_operator_on_class_1");
    answers_as_node("in_operator_on_class_2");
    answers_as_node("in_operator_on_class_3");
    answers_as_node("in_operator_on_class_4");
}

/// J105-SYX M5 (SYR's member-kind matrix, B3 / B4): Base (extends Error) and Sub each declare
/// `k` as one of none, field, method, getter, setter, accessor, static; the probe constructs,
/// reads, writes and lists. Every case answers as Node except those that read a method as a
/// value, which stay refused by that sentence.
#[test]
fn member_kind_matrix_base_sub() {
    let root = dir("matrix");
    let mut cases: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    cases.sort();
    assert_eq!(cases.len(), 48, "the matrix has 7 x 7 - 1 cases");
    let mut answered = 0;
    for case in &cases {
        let probe = format!("matrix/{case}");
        let owned = sources(&probe);
        let node = std::fs::read_to_string(dir(&probe).join("main.node.txt")).unwrap();
        // J105-FMX (merge of SY #87 into FM): since FM3 a method read as a value compiles (FM1
        // spec 3.6); where its face is not modelled it stops loudly at run time, never silently.
        if case.contains("method") {
            let name = format!("matrix_{case}");
            match b3_support::try_run(&name, &refs(&owned), "main") {
                Ok(got) => assert_eq!(got, node, "{case}"),
                Err(stderr) => assert!(stderr.contains("crabpot: "), "{case}: {stderr}"),
            }
            continue;
        }
        let name = format!("matrix_{case}");
        assert_eq!(
            b3_support::run(&name, &refs(&owned), "main"),
            node,
            "{case}"
        );
        answered += 1;
    }
    assert_eq!(answered, 35);
}

/// J105-SYX B3 (SYR p09b, p09c, p10b, p10c; new): a class field defines an own property over an accessor of the chain, which no setter sees and which reads and writes find first.
#[test]
fn field_shadows_accessor() {
    answers_as_node("field_shadows_accessor_1");
    answers_as_node("field_shadows_accessor_2");
    answers_as_node("field_shadows_accessor_3");
    answers_as_node("field_shadows_accessor_4");
    answers_as_node("field_shadows_accessor_5");
}

/// J105-SYX M4 (SYR p13; new): a base's getter / setter is a member a subclass's this.v reads and writes (its setter runs; V8's TypeError for a getter alone), two classes up too.
#[test]
fn inherited_accessor_is_declared() {
    answers_as_node("inherited_accessor_is_declared_1");
    answers_as_node("inherited_accessor_is_declared_2");
}

/// J105-SYX m2 (SYR p14, p16; new): super.x in a static initializer reads the base class's static; this.x op= v in a static block updates the class's own.
#[test]
fn static_super_and_this_updates() {
    answers_as_node("static_super_and_this_updates_1");
    answers_as_node("static_super_and_this_updates_2");
    answers_as_node("static_super_and_this_updates_3");
}

/// J105-SYX m3 (SYR p54; new): this.#a as an array-destructuring target (a statement), in order with locals, V8's TypeError before the field's initializer ran.
#[test]
fn private_destructuring_target() {
    answers_as_node("private_destructuring_target_1");
    answers_as_node("private_destructuring_target_2");
}

/// J105-SYX B4/M1/B6 across modules: an imported class's static field, method call, getter, an instance-only name, 'k' in and Object.keys; a same-module class with no static field.
#[test]
fn imported_class_statics() {
    answers_as_node("imported_class_statics");
}

/// J105-SYX B3 (driver gate G6): the clash is decided along the chains an instance may have, across modules; unrelated classes sharing a name stay plain (self.k = v, property).
#[test]
fn field_accessor_clash_across_modules() {
    answers_as_node("field_accessor_clash_across_modules");
}

/// J105-SYX B3 (driver gate G6): only the classes whose chains clash change shape. In the fixture
/// above, `Sub` (field `v` over `Base`'s accessor) and `Base` (field `n` under `Sub`'s getter) do;
/// `Other` (a getter `n`) and `Plain` (a field `v`), unrelated to them, keep `self.v = 3` and a
/// plain `property`, as before the fix (the G6 member's generated code stays byte-identical).
#[test]
fn field_accessor_clash_only_along_a_chain() {
    let owned = sources("field_accessor_clash_across_modules");
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(&refs(&owned), &options).expect("compiles");
    let code: String = modules.iter().map(|m| m.code.as_str()).collect();
    let lines: Vec<&str> = code
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("_js_define_field(") || l.contains("= _js_shadowable("))
        .collect();
    assert_eq!(
        lines,
        [
            "_js_define_field(self, \"n\", 1)",
            "v = _js_shadowable(v, \"v\")",
            "_js_define_field(self, \"v\", 5)",
            "n = _js_shadowable(n, \"n\")",
        ],
        "{code}"
    );
    assert!(
        code.contains("self.v = 3"),
        "Plain's field stays a plain write"
    );
}

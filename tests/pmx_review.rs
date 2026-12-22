//! J105-PMX: the prototype model's review findings (J105-PMR B1-B6, SY2R B3, the merge with main),
//! each a regression test on generic fixtures under `tests/fixtures/pmx/`. Each fixture's
//! `.node.txt` was recorded once by running Node v26.13.0 on the fixture as written, and is never
//! edited. At the start SHA (`be98f98`, the merge of main into the prototype model) every test here
//! answered differently from Node (silently), except where its comment says otherwise.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/pmx/", $name, ".mjs")),
            include_str!(concat!("fixtures/pmx/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        match b3_support::try_run_entry(&format!("pmx-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// The merge: a static method that reads `this` in a closure is written as a module-level
/// function (mypyc's closure rule), and its keyword-only `this` is handed on by name.
#[test]
fn static_this_in_hoisted_method() {
    agree(&[fixture!("static_this_closure")]);
}

/// PMR B1: `new.target` is the constructor only for the call `new` made: not for
/// `Parent.call(this)` inside a constructor, a method called from one, or `F.call(this)` inside
/// `F` (which recursed at the start).
#[test]
fn new_target_under_parent_call() {
    agree(&[
        fixture!("new_target_parent_call"),
        fixture!("new_target_call_inside_ctor"),
        fixture!("new_target_method_from_ctor"),
    ]);
}

/// Runs `probe` of each one-module fixture and expects the loud stop `text` (Node answers; crabpot
/// cannot carry the change, so it says so rather than answer differently).
fn loud(fixtures: &[(&str, &str)], text: &str) {
    for (name, src) in fixtures {
        let path = format!("src/{name}.mjs");
        match b3_support::try_run_entry(&format!("pmx-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => panic!("{name}: answered {got:?} where crabpot must stop loudly"),
            Err(stderr) => assert!(
                stderr.contains(text),
                "{name}: not the loud stop {text:?}:\n{stderr}"
            ),
        }
    }
}

macro_rules! source {
    ($name:literal) => {
        ($name, include_str!(concat!("fixtures/pmx/", $name, ".mjs")))
    };
}

/// PMR B2: a compiled class's instances read the Python class, not `K.prototype`'s stand-in, so a
/// change to that object (a write, a replaced method, a delete, a definition, freezing it, a new
/// prototype) stops loudly. Node: `2,function,true`, `new`, `true,TypeError,false`, `true`,
/// `true`, `2`; at the start crabpot answered the first three silently wrong (the change was lost).
/// Reading it (PMR r60, o71) still answers as Node.
#[test]
fn class_prototype_change_stops_loudly() {
    loud(
        &[
            source!("class_proto_write"),
            source!("class_proto_replace"),
            source!("class_proto_delete"),
            source!("class_proto_define"),
            source!("class_proto_freeze"),
            source!("class_proto_set_proto"),
        ],
        "crabpot: changing K.prototype (the prototype object of a compiled class) is outside the subset",
    );
}

/// PMR B3: `x instanceof K` of a compiled class `K` walks the chain of an object whose prototype
/// was set to reach `K.prototype` (`Object.setPrototypeOf`, `Object.create`, a function's
/// `prototype`, a literal's `__proto__`), not only `isinstance`.
#[test]
fn instanceof_class_through_chain() {
    agree(&[
        fixture!("instanceof_class_set_proto"),
        fixture!("instanceof_class_fn_proto"),
        fixture!("instanceof_class_proto_literal"),
    ]);
}

/// PMR B4: a property inherited from a frozen plain object is read-only: a write through an
/// object whose chain reaches it throws V8's TypeError (strict code) and adds no own property.
#[test]
fn frozen_plain_proto_inherited_readonly() {
    agree(&[
        fixture!("frozen_proto_write"),
        fixture!("frozen_proto_fn_ctor"),
    ]);
}

/// PMR B6: V8 names a promoted object in a TypeError by the first `constructor` along its chain
/// (`#<F>` for `new F`, `#<Object>` when that is `Object`): the read-only, getter-only,
/// non-configurable and not-extensible texts.
#[test]
fn readonly_text_names_constructor() {
    agree(&[
        fixture!("readonly_text_new_f"),
        fixture!("readonly_text_chain_names"),
    ]);
}

/// PMR B5: `JSON.stringify` calls a promoted object's inherited `toJSON` (a constructor's
/// prototype method, `Object.create(p)`, a getter answering one, through a replacer too).
#[test]
fn tojson_on_chain() {
    agree(&[
        fixture!("tojson_fn_proto"),
        fixture!("tojson_object_create"),
        fixture!("tojson_chain_forms"),
    ]);
}

/// SY2R B3 (driver note 2026-12-22): `Object.getPrototypeOf` of a root compiled class is
/// `Function.prototype` (`typeof` "function", the same object as a function's), so a walk up a
/// class chain ends at `Object.prototype` and then `null`.
#[test]
fn get_prototype_of_root_class() {
    agree(&[
        fixture!("proto_of_class_chain"),
        fixture!("proto_of_root_class"),
        fixture!("proto_walk_class"),
    ]);
}

/// J105-NGX's C06b refusal of `__proto__: v` in an object literal, lifted: the key links the new
/// object's prototype. A table that starts `{ __proto__: null, ... }` (the shape of an intrinsics
/// table, a quote table, a regex-source table, a `plainObjects` result) inherits nothing; a string
/// key links too; a computed key and a shorthand are own keys; a primitive value is ignored.
#[test]
fn proto_literal_key() {
    agree(&[
        fixture!("proto_key_null_table"),
        fixture!("proto_key_forms"),
    ]);
}

/// The merge: picomatch's `Object.assign(picomatch, pico)` (two functions) compiles since PM1 and
/// main. `Object.assign` onto a function sets its expandos; a function as a source gives its own
/// enumerable expandos (a getter runs with the function as `this`).
#[test]
fn object_assign_functions() {
    agree(&[fixture!("object_assign_functions")]);
}

/// The gate, after the merge: picomatch's `regex.state = state; ... const state = regex.state;
/// delete regex.state;` (a RegExp expando) stopped every picomatch case loudly ("assigning 'state'
/// on a RegExp"). An expando is now written, read and deleted by name; listing or serialising the
/// own keys of a RegExp that holds one (`Object.keys`, `JSON.stringify`, inspect) stops loudly.
#[test]
fn regexp_expando() {
    agree(&[fixture!("regexp_expando")]);
    loud(
        &[source!("regexp_expando_keys")],
        "crabpot: the keys of a RegExp with an expando property is outside the subset",
    );
}

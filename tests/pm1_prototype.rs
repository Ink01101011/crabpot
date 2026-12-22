//! J105-PM1: the prototype model (`docs/compiler/object-model.md` sections 5, 6 and 10;
//! `docs/compiler/function-model.md` 1.2, 3 and 5): a function constructor and `new F`,
//! `F.prototype` and the chain a read walks, `instanceof F`, `Object.create` /
//! `Object.getPrototypeOf` / `Object.setPrototypeOf`, `__proto__` in an object literal, a
//! function's own properties and the `arguments` object. Each probe under `tests/fixtures/pm1/`
//! answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on
//! the fixture as written, and is never edited. At the start SHA (`c812bff`) `class_proto_object`
//! and the four `proto_literal_*` but `computed_shorthand` answered differently from Node (silent),
//! and most others were refused.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/pm1/", $name, ".mjs")),
            include_str!(concat!("fixtures/pm1/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        match b3_support::try_run_entry(&format!("pm1-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// Runs `probe` of `src` and expects a loud crabpot stop whose message holds `expected`.
fn stops(name: &str, src: &str, expected: &str) {
    let path = format!("src/{name}.mjs");
    match b3_support::try_run_entry(&format!("pm1-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => panic!("{name}: answered {got:?} where a loud stop was expected"),
        Err(stderr) => assert!(stderr.contains(expected), "{name}: {stderr}"),
    }
}

/// Row 0 (OM0 o71, a red proof): a compiled class instance's prototype is the class's own
/// prototype object, not the class.
#[test]
fn class_instance_prototype_is_an_object() {
    agree(&[
        fixture!("class_proto_object"),
        fixture!("getprototypeof_class_instance"),
        fixture!("instanceof_class_and_fn"),
    ]);
}

/// Rows 1 and 7: `new F` makes an object whose prototype is `F.prototype`, runs `F` with it as
/// `this` and answers an object `F` returns; a computed constructor (`new (A || B)`,
/// `new x.constructor`); V8's `is not a constructor`; a constructor called without `new`.
#[test]
fn new_of_a_function() {
    agree(&[
        fixture!("new_returns_primitive"),
        fixture!("new_returns_object"),
        fixture!("new_or_ctor"),
        fixture!("new_x_constructor"),
        fixture!("new_not_constructor"),
        fixture!("plain_call_ctor_throws"),
    ]);
}

/// Row 2: methods on `F.prototype`, read along the chain; an own property shadows one; a
/// replaced `F.prototype`; `constructor`; ToPrimitive through an inherited `toString`; data
/// shared through the prototype; a subclass built with `Object.create(Base.prototype)`.
#[test]
fn prototype_methods_and_the_chain() {
    agree(&[
        fixture!("prototype_replaced_after_instance"),
        fixture!("constructor_after_replacement"),
        fixture!("own_shadows_proto_method"),
        fixture!("hasownproperty_inherited"),
        fixture!("forin_inherited_order"),
        fixture!("keys_ignore_inherited"),
        fixture!("string_of_proto_obj"),
        fixture!("prototype_data_shared"),
        fixture!("method_this_from_proto_chain2"),
        fixture!("listcache_pattern"),
        fixture!("stack_switch_over_200"),
        fixture!("emitter_pattern"),
        fixture!("inherited_setter"),
        fixture!("inherited_readonly"),
    ]);
}

/// Row 3: `instanceof F` walks the left side's chain; a primitive is never one; a bound function
/// answers for its target; V8's three TypeErrors.
#[test]
fn instanceof_a_function() {
    agree(&[
        fixture!("instanceof_primitive_left"),
        fixture!("instanceof_bound"),
        fixture!("instanceof_errors"),
        fixture!("create_chain_instanceof"),
    ]);
    stops(
        "instanceof_nonctor_fn",
        include_str!("fixtures/pm1/instanceof_nonctor_fn.mjs"),
        "instanceof a function not known as a constructor is outside the subset",
    );
}

/// Row 4 and NGR B5: `Object.create`, `Object.setPrototypeOf` (a cycle is V8's TypeError), a
/// null prototype, the `__proto__` accessor, and `__proto__:` in an object literal (it sets the
/// prototype; a computed or shorthand one is an own key).
#[test]
fn create_and_set_prototype() {
    agree(&[
        fixture!("create_reads_through"),
        fixture!("create_null_and_props"),
        fixture!("create_errors"),
        fixture!("setprototypeof_basic"),
        fixture!("setprototypeof_cycle"),
        fixture!("proto_accessor_write"),
        fixture!("nullproto_toprimitive"),
        fixture!("proto_literal_null"),
        fixture!("proto_literal_object"),
        fixture!("proto_literal_computed_shorthand"),
        fixture!("proto_literal_primitive"),
        fixture!("proto_literal_order"),
    ]);
}

/// Row 5: a function's own properties (expandos): read, called as a method of the function,
/// enumerated, deleted; a bound function has none; `name` is read-only.
#[test]
fn function_own_properties() {
    agree(&[
        fixture!("expando_function_call"),
        fixture!("expando_then_bind"),
        fixture!("expandos_keys_forin"),
        fixture!("name_readonly"),
    ]);
}

/// Row 6: the `arguments` object of a strict function: unmapped, array-like, spread and sliced,
/// passed on to `apply`, tagged `Arguments`.
#[test]
fn the_arguments_object() {
    agree(&[
        fixture!("arguments_length_defaults"),
        fixture!("arguments_after_reassign"),
        fixture!("spread_arguments"),
        fixture!("slice_call_arguments"),
        fixture!("arguments_object_value"),
        fixture!("arguments_passed_on"),
    ]);
    // Each read of `arguments` may be a fresh object, so a change through one stops loudly.
    stops(
        "arguments_write",
        "function g(x) { arguments[0] = 7; return x; }\nexport function probe() { return String(g(2)); }\n",
        "changing the arguments object is outside the subset",
    );
}

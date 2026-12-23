//! J105-PM2: classes and constructors as values (`docs/compiler/object-model.md` sections 6.1,
//! 6.3, 6.5, 6.6): `new` of a constructor value, a nested function constructor (the trait pattern
//! of a schema library's `$constructor`), `Symbol.hasInstance`, `Object.defineProperty` of a
//! function's `name` / `length` / own keys, `new.target` in a function, `new this` in a static
//! method, `class [Name] extends <expr> {}` as a value, one arguments object per call, and source
//! names holding `$`. Each probe under `tests/fixtures/pm2/` answers as Node v26.13.0 does: the
//! `.node.txt` beside it was recorded once by running Node on the fixture as written, and is never
//! edited. At the start SHA (`5957910`) `new_target_ctor_fn`, `new_target_nested` and
//! `arguments_identity` answered differently from Node (silent), `dollar_*` wrote Python that does
//! not import, and most others were refused.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/pm2/", $name, ".mjs")),
            include_str!(concat!("fixtures/pm2/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        match b3_support::try_run_entry(&format!("pm2-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// Row 1: `new C(...)` of a constructor value (a class-typed parameter, a record's member, a
/// chain, a bound function); V8's `is not a constructor`; `new.target` in a function (red proofs).
#[test]
fn new_of_constructor_values() {
    agree(&[
        fixture!("new_param_class"),
        fixture!("new_param_ctor_fn"),
        fixture!("new_param_not_ctor"),
        fixture!("new_bound_ctor"),
        fixture!("new_class_from_record"),
        fixture!("new_class_noargs"),
        fixture!("new_ctor_member_chain"),
        fixture!("new_as_cast"),
        fixture!("ctor_fn_returns_this"),
        fixture!("new_target_ctor_fn"),
        fixture!("new_target_nested"),
    ]);
}

/// Row 2: an own `Symbol.hasInstance` decides `instanceof` (ToBoolean of its answer, `this` the
/// right side), before the prototype walk.
#[test]
fn symbol_has_instance() {
    agree(&[
        fixture!("hasinstance_truthy"),
        fixture!("hasinstance_with_parent"),
        fixture!("hasinstance_inherited_ctor"),
    ]);
}

/// Row 3: `Object.defineProperty` on a function (`name`, `length`, own keys) and on a class
/// (`name`).
#[test]
fn define_property_on_functions() {
    agree(&[
        fixture!("define_name_fn"),
        fixture!("define_name_then_assign"),
        fixture!("define_fn_props"),
        fixture!("define_length_fn"),
        fixture!("define_name_class"),
    ]);
}

/// Row 4: the trait pattern end to end on generic fixtures: nested function constructors that
/// read `this`, a prototype assigned to one, members installed on a prototype, for-in over it.
#[test]
fn the_trait_pattern() {
    agree(&[
        fixture!("trait_pattern"),
        fixture!("internals_proto"),
        fixture!("proto_member_install"),
        fixture!("forin_bind_proto"),
        fixture!("getprototypeof_walk"),
        fixture!("weakset_proto"),
    ]);
}

/// Rows 5 and 6: `new this` in a static method; `class [Name] extends <expr> {}` as a value
/// (NamedEvaluation of its name, V8's TypeError for a heritage that is not a constructor).
#[test]
fn class_values() {
    agree(&[
        fixture!("new_this_static_noextends"),
        fixture!("static_this_name"),
        fixture!("static_this_in_string"),
        fixture!("class_expr_extends_param"),
        fixture!("class_expr_names"),
        fixture!("class_expr_bad_base"),
        fixture!("class_expr_compiled_base"),
    ]);
}

/// PM1 leftovers: one arguments object per call (a red proof); a source name with `$`.
#[test]
fn arguments_identity_and_dollar_names() {
    agree(&[
        fixture!("arguments_identity"),
        fixture!("dollar_fn_name"),
        fixture!("dollar_names_apart"),
    ]);
}

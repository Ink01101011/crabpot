//! J105-FM4: builtins as values, `x.constructor`, `instanceof` of a builtin, and the driver's
//! note 3 (an arrow called with fewer arguments; the URI functions and `AggregateError`) (FM1's
//! spec, `docs/compiler/function-model.md`, sections 7 and 9.2). Each probe under
//! `tests/fixtures/fm4/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded
//! once by running Node on the fixture as written, and is never edited. At the start SHA
//! (4a5da73) every fixture here was refused, except `arrow_fewer_args`, which raised Python's
//! TypeError.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            "ts",
            include_str!(concat!("fixtures/fm4/", $name, ".ts")),
            include_str!(concat!("fixtures/fm4/", $name, ".node.txt")),
        )
    };
    ($name:literal, mjs) => {
        (
            $name,
            "mjs",
            include_str!(concat!("fixtures/fm4/", $name, ".mjs")),
            include_str!(concat!("fixtures/fm4/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let path = format!("src/{name}.{ext}");
        match b3_support::try_run_entry(&format!("fm4-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// Row 1 (spec 7.1): a builtin read as a value is one object (`===` holds, through a parameter,
/// a property, a `const` alias), called and constructed with JS's arguments, with Node's `name`,
/// `length` and source text; the statics read as values are the global functions where JS's are.
#[test]
fn builtins_are_values() {
    agree(&[
        fixture!("identity_reads"),
        fixture!("alias_new"),
        fixture!("builtin_callbacks"),
        fixture!("builtin_in_object"),
        fixture!("builtin_to_string"),
        fixture!("builtin_call_apply_bind"),
        fixture!("number_statics_identity"),
        fixture!("array_ctor_forms"),
        fixture!("builtin_as_key"),
        fixture!("json_of_builtin"),
        fixture!("typeof_through_param"),
        fixture!("new_object_forms"),
        fixture!("builtin_loose_eq"),
        fixture!("proto_of_identity"),
        fixture!("method_value_receiver_field"),
        fixture!("object_keys_of_builtin"),
        fixture!("fm1_static_method_value", mjs),
        fixture!("fm1_builtin_ctor_values", mjs),
        fixture!("fm1_shadowed_builtin_value", mjs),
        fixture!("fm1_typeof_forms", mjs),
        fixture!("fm1_bound_toString", mjs),
        fixture!("fm1_fm2b_class_name"),
    ]);
}

/// Row 2 (spec 7.2): `x.constructor` of a primitive, a builtin's instance and a compiled class's
/// instance, compared by identity (`ctor === Date`, a dequal-like walk) and constructed
/// (`new (x.constructor)(v)`, a date-fns `constructFrom`-like copy); `new` of a non-function is
/// V8's TypeError.
#[test]
fn constructor_reads_and_new() {
    agree(&[
        fixture!("constructor_of_values"),
        fixture!("new_constructor_of"),
        fixture!("dequal_like"),
        fixture!("construct_from_like"),
        fixture!("new_constructor_not_function"),
        fixture!("constructor_of_primitives"),
        fixture!("constructor_name_kinds"),
        fixture!("error_values"),
        fixture!("fm1_constructor_compare", mjs),
        fixture!("fm1_new_constructor_of", mjs),
        fixture!("call_of_new"),
    ]);
}

/// Row 3 (spec 7.3): `instanceof` a builtin is exact for Object, Function, String, Number,
/// Boolean, Array, Date, RegExp, Map, Set, the binary classes and every Error (EvalError,
/// ReferenceError and URIError among them); a primitive is never an instance.
#[test]
fn instanceof_builtins() {
    agree(&[
        fixture!("instanceof_primitives"),
        fixture!("instanceof_collections_binary"),
        fixture!("instanceof_errors"),
        fixture!("alias_instanceof"),
        fixture!("instanceof_function_object"),
        fixture!("fm1_instanceof_primitives", mjs),
        fixture!("fm1_instanceof_builtin_classes", mjs),
    ]);
}

/// Row 4 (date-fns' symbol path): `symbol in date` is false for a Date, an array, a Map and a
/// builtin value (no value of the subset holds a symbol key); a bound function mapped over values
/// (`constructFrom.bind(null, d)`) and `.call` / `.apply` drop an argument its target does not
/// declare and pass `undefined` for one missing, as JS does (it was Python's TypeError).
#[test]
fn date_fns_symbol_path() {
    agree(&[fixture!("symbol_in_date"), fixture!("bound_extra_args")]);
}

/// Driver note 3: an arrow called with fewer arguments than it declares parameters reads
/// `undefined` for each missing one (it was Python's TypeError); the URI functions and
/// `AggregateError` as calls and values (get-intrinsic reads each as a value).
#[test]
fn driver_note_3() {
    agree(&[
        fixture!("arrow_fewer_args"),
        fixture!("uri_round_trip"),
        fixture!("aggregate_error_use"),
    ]);
}

/// What stays outside: a read of a static the compiler did not see, and
/// `in` of a key the subset does not model are loud stops, never a wrong value.
#[test]
fn the_rest_stops_loudly() {
    let cases = [
        (
            "static_read",
            "function pick(c: any): unknown {\n  return c.from;\n}\nexport function probe(): string {\n  return String(pick(Array));\n}\n",
            "reading 'from' of the builtin Array is outside the subset",
        ),
        (
            "in_key",
            "export function probe(): string {\n  const k: string = 'nope';\n  return String(k in (Array as any));\n}\n",
            "in the builtin Array is outside the subset",
        ),
    ];
    for (name, src, expected) in cases {
        let path = format!("src/{name}.ts");
        match b3_support::try_run_entry(&format!("fm4-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => panic!("{name}: answered {got:?} where a loud stop was expected"),
            Err(stderr) => assert!(stderr.contains(expected), "{name}: {stderr}"),
        }
    }
}

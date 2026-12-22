//! J105-FMX: the fixes of job FM's review (J105-FMR). Each fixture under `tests/fixtures/fmx/`
//! answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on
//! the fixture as written, and is never edited. At the start SHA (28e1ce3, FM4 with main 76ea6ea
//! merged) each test here failed: a fixture raised Python's TypeError or answered a value Node
//! does not.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/fmx/", $name, ".ts")),
            include_str!(concat!("fixtures/fmx/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.ts");
        match b3_support::try_run_entry(&format!("fmx-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// B1: a function called through a member (`o.f(x)`, `o['f'](x)`, `o[k](x)`, a class method of
/// an `any` receiver, a bound this-taking function) with more or fewer arguments than it declares
/// is called as JS calls it: `undefined` for a parameter not passed, an argument not declared
/// dropped; a spread passes what it holds, and a nullish receiver still throws before any
/// argument runs.
#[test]
fn b1_member_call_arity() {
    agree(&[
        fixture!("member_extra_args"),
        fixture!("class_method_any_receiver_arity"),
        fixture!("ctx_fn_extra_arg"),
        fixture!("bound_this_fn_extra_args"),
        fixture!("object_literal_method_arity"),
        fixture!("member_spread_and_order"),
    ]);
}

/// m2: an inline arrow callback that declares more parameters than its slot passes (a `map`
/// callback's fourth, a comparator's third) reads `undefined` for each one not passed.
#[test]
fn m2_inline_callback_extra_params() {
    agree(&[fixture!("callback_arity"), fixture!("lambda_extra_params")]);
}

/// FM4 leftover 1 (the part that moves no G6 member line): a compiled class's static method
/// called through a cast (`(C.s as any)()`), which the type checker did not hold to its
/// parameters, is called as JS calls it.
#[test]
fn leftover1_cast_static_call() {
    agree(&[fixture!("cast_static_arity")]);
}

/// FM4 leftover 1, def side (driver ruling `def-arity-head`): a module function declaration read
/// as a value (passed, stored, aliased; TS-annotated or not) and called through it with fewer or
/// more arguments reads `undefined` for each missing one and drops an extra one, as JS does. At
/// 7aff71fa each raised Python's TypeError (FMR a08, r49; FM4 fm4_38: LOUD-PYTHROW).
#[test]
fn leftover1_fn_value_arity() {
    agree(&[
        fixture!("fn_value_arity_annotated"),
        fixture!("fn_value_arity_pad_cut"),
        fixture!("fn_value_fewer_args"),
    ]);
}

/// B2: `this.f()` and `this.f?.()` in a class, `f` a field holding a function that reads `this`
/// (a field initializer, a constructor-given clock): the instance is its `this`.
#[test]
fn b2_this_field_call() {
    agree(&[
        fixture!("field_holds_this_fn"),
        fixture!("ctor_field_this_fn"),
        fixture!("field_optional_this_call"),
    ]);
}

/// B3: ToPrimitive (`String(o)`, `'' + o`, a template, `o + 1`) and `o.toString()` call an
/// object's own `toString` / `valueOf` with the object as `this`.
#[test]
fn b3_to_primitive_this() {
    agree(&[
        fixture!("tostring_valueof_this"),
        fixture!("class_tostring_this_fn"),
    ]);
}

/// M1: `JSON.stringify` calls a plain object's or a class instance's `toJSON` (SerializeJSONProperty
/// step 2), the object its `this` and the property's key its argument, once, before a replacer.
#[test]
fn m1_json_to_json() {
    agree(&[
        fixture!("tojson_no_this"),
        fixture!("tojson_this"),
        fixture!("tojson_forms"),
    ]);
}

/// m1: an AggregateError's `errors` (and its `message`) is an own property that is not enumerable:
/// `Object.keys` leaves it out, `Object.hasOwn` and `in` find it.
#[test]
fn m1_aggregate_error_keys() {
    agree(&[
        fixture!("aggregate_error_values"),
        fixture!("aggregate_error_keys"),
    ]);
}

/// m3 (the `String` part): `String` read as a value or handed to a callback slot (`S(sym)`,
/// `[sym].map(String)`) answers a Symbol's descriptive string, as JS's `String` does.
#[test]
fn m3_string_value_of_symbol() {
    agree(&[fixture!("string_value_of_symbol")]);
}

/// M2: `await` of a thenable in erased code calls its `then` once with two resolving functions
/// (`length` 1, `name` ""), `this` the thenable; the first call wins; a value with no `then` (a
/// plain object, a number) is itself, through the inline test before `_js_adopt`.
#[test]
fn m2_adopt_faces() {
    agree(&[fixture!("adopt_faces")]);
}

/// Driver gate at 1d90c24 (corpus package dequal): `Object.prototype.hasOwnProperty` read as a
/// value for a later `has.call(o, k)` compiled since FM4 and then stopped at run time.
/// `hasOwnProperty` and `propertyIsEnumerable` (qs, lodash) are now function values that read
/// their `this`, with V8's name, length, text and nullish-`this` TypeError; the other methods of
/// `Object.prototype` read as a value were refused at compile time (J105-RFX: RF2 answers them now,
/// see below). A plain object's inherited
/// `constructor` read by a computed key (minimist) is `Object`, a function's (dequal) or a
/// class's is the new `Function` builtin value, and a Uint8Array's or Buffer's is BY's class.
/// `o.k.call(...)` / `o.k.apply(...)` reads `o.k` with `_js_member_fn`: an array's `push` read
/// that way (minimist `argv._.push.apply(argv._, xs)`) is called on the `this` given.
#[test]
fn gate_object_prototype_method_values() {
    agree(&[
        fixture!("object_proto_method_values"),
        fixture!("inherited_constructor"),
        fixture!("member_method_apply"),
    ]);
    // J105-RFX (merge of RF2, object model 5.5): these three are RF2's method values now, called
    // on the `this` given; each answer is Node v26.13.0's, recorded on this program.
    for (name, node) in [
        ("valueOf", "[object Object]"),
        ("isPrototypeOf", "false"),
        ("toLocaleString", "[object Object]"),
    ] {
        let source = format!(
            "const f: any = Object.prototype.{name};\nexport function probe(): string {{ return String(f.call({{ a: 1 }})); }}\n"
        );
        let path = format!("src/proto_{name}.ts");
        let module = format!("proto_{name}");
        let got = b3_support::try_run_entry(
            &format!("fmx-proto-{name}"),
            &[(&path, &source)],
            &module,
            "probe",
        )
        .unwrap_or_else(|stderr| panic!("{name} raised where Node answers {node:?}:\n{stderr}"));
        assert_eq!(
            got,
            format!("{node}\n"),
            "Object.prototype.{name}: crabpot is not Node"
        );
    }
}

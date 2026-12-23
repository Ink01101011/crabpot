//! J105-G1C: the loud stops lodash-es and events reached once J105-G1B made them compile. Each probe under
//! `tests/fixtures/g1c/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node
//! on the fixture as written (the unit's `fx.sh node`), and is never edited. A probe whose Node answer crabpot cannot
//! reproduce exactly is listed in `loud` and must stop with crabpot's `outside the subset` error, never answer
//! differently. At the start SHA (39b82ad8) every fixture listed in `agree` but those the row's doc names as
//! neighbours stopped loudly (the red proof, `J105-G1C-scripts/red-proof.txt`).
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        (
            $name,
            $ext,
            include_str!(concat!("fixtures/g1c/", $name, ".", $ext)),
            include_str!(concat!("fixtures/g1c/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture in the single-file runtime and in the shipped split layout (each lazy
/// submodule beside the core, as `--emit-runtime` writes them) and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let (sources, entry) = unit(name, ext, src);
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        match b3_support::try_run_entry(&format!("g1c-{name}"), &sources, entry, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
        match b3_support::try_run_split(&format!("g1c-{name}"), &sources, entry) {
            Ok(got) => assert_eq!(&got, node, "{name} (split layout): crabpot is not Node"),
            Err(stderr) => {
                panic!("{name} (split layout) raised where Node answers {node:?}:\n{stderr}")
            }
        }
    }
}

/// Each fixture compiles, and its `probe` stops loudly (crabpot's `outside the subset` TypeError) where Node
/// answers what the `.node.txt` says: a form whose Node answer the subset does not reproduce.
fn loud(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let (sources, entry) = unit(name, ext, src);
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        match b3_support::try_run_entry(&format!("g1c-{name}"), &sources, entry, "probe") {
            Ok(got) => {
                panic!("{name}: answered {got:?} where crabpot should stop (Node: {node:?})")
            }
            Err(stderr) => assert!(
                stderr.contains("is outside the subset"),
                "{name}: not crabpot's loud stop:\n{stderr}"
            ),
        }
    }
}

/// The unit of a fixture and its entry module: the fixture alone, or (J105-G1CY) a CommonJS fixture (`.cjs`, whose
/// `exports.probe` is no module attribute) behind an ES entry that imports it and calls its `probe`.
fn unit<'a>(name: &'a str, ext: &str, src: &str) -> (Vec<(String, String)>, &'a str) {
    let path = format!("src/{name}.{ext}");
    if ext != "cjs" {
        return (vec![(path, src.to_string())], name);
    }
    let entry = format!(
        "import m from './{name}.{ext}';\nexport function probe() {{ return m.probe(); }}\n"
    );
    (
        vec![(path, src.to_string()), ("src/entry.js".to_string(), entry)],
        "entry",
    )
}

/// The emitted module text of a one-module unit.
fn emitted(name: &str, src: &str) -> String {
    let path = format!("src/{name}.js");
    let out = crabpot::compile_modules(&[(&path, src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("{name}: refused:\n{}", lines.join("\n")));
    out.into_iter()
        .map(|c| c.code)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Row 1: `Object` or `Reflect` read as a value that goes somewhere (rule P.3, `src/lower/reflect_values.rs`):
/// every object literal of the unit is a `_JsObj`, so a reflective write reached through the value (lodash's
/// `getNative(Object, 'defineProperty')`) on one of them answers as Node; the ordinary reads of a promoted literal
/// answer as before; an object the unit did not allocate keeps rule R's loud stop.
#[test]
fn reflective_builtin_through_a_value() {
    agree(&[
        fixture!("r1_reflect_param_define", "js"),
        fixture!("r1_empty_descriptor_temp", "js"),
        fixture!("r1_promoted_literals_answer_alike", "js"),
        fixture!("r1_object_value_statics", "js"),
        fixture!("r1_default_descriptor_dict", "js"),
        fixture!("r1_define_on_array_function", "js"),
        fixture!("r1_frozen_literal_type_error", "js"),
    ]);
    loud(&[
        fixture!("r1_json_parse_stays_loud", "js"),
        fixture!("r1_reflect_set_proto_loud", "js"),
    ]);
}

/// Row 1: an `Object` / `Reflect` read that is only compared (`global.Object === Object`) or never a value
/// (`typeof`, `instanceof`, a static call) promotes nothing: the unit's literals stay `dict`s.
#[test]
fn a_compared_builtin_promotes_nothing() {
    let compared = emitted(
        "r1_compared",
        "var same = typeof globalThis == 'object' && globalThis.Object === Object;\n\
         var other = Reflect !== null;\n\
         export function probe(x) { var o = { a: 1 }; return [same, other, o, typeof Object, x instanceof Object, Object.keys(o)]; }\n",
    );
    assert!(
        !compared.contains("_JsObj("),
        "a compared read promoted:\n{compared}"
    );
    let passed = emitted(
        "r1_passed",
        "function f(O) { return O; }\nvar o = { a: 1 };\nexport var g = f(Object);\nexport { o };\n",
    );
    assert!(
        passed.contains("_JsObj("),
        "a passed `Object` did not promote:\n{passed}"
    );
}

/// Row 3: `new C(...)` where `C` holds a builtin constructor value (a parameter, `new (A || B)()`, a module
/// binding): the builtin's `new` row (`_js_ob_construct` hands a `_JsBuiltin` to its own `_js_construct`), as
/// lodash-es's `new Set(values)` and `new (Map || ListCache)` need. A builtin function that is no constructor
/// keeps a loud stop (its `new` row is not modelled, so V8's `C is not a constructor` is not guessed).
#[test]
fn new_through_a_value() {
    agree(&[
        fixture!("r3_new_param_builtins", "js"),
        fixture!("r3_new_or_fallback", "js"),
        fixture!("r3_new_array_date_object", "js"),
        fixture!("r3_new_map_methods_chain", "js"),
        fixture!("r3_not_constructors", "js"),
    ]);
    loud(&[fixture!("r3_builtin_function_loud", "js")]);
}

/// Row 5: in a unit that names `Symbol`, a computed-key write whose key is not proven a string or a number may
/// be a symbol-keyed write (`reflect::Binds::keyed`), so its receiver's allocation sites are promoted (events'
/// `events[type] = listener` on `Object.create(null)`, a type its caller made with `Symbol(...)`); string and
/// number keys answer as before, and a unit that names no `Symbol` keeps its `dict`s.
#[test]
fn maybe_symbol_keys() {
    agree(&[
        fixture!("r5_symbol_key_param_write", "js"),
        fixture!("r5_symbol_key_names_order", "js"),
        fixture!("r5_string_keys_unchanged", "js"),
        fixture!("r5_no_symbol_unit", "js"),
    ]);
    let plain = emitted(
        "r5_plain",
        include_str!("fixtures/g1c/r5_no_symbol_unit.js"),
    );
    assert!(
        !plain.contains("_JsObj("),
        "a unit without Symbol promoted:\n{plain}"
    );
    let made = emitted(
        "r5_made",
        include_str!("fixtures/g1c/r5_string_keys_unchanged.js"),
    );
    assert!(
        made.contains("_JsObj("),
        "a unit with Symbol did not promote:\n{made}"
    );
}

/// Row 2: `Symbol.prototype` (`python/crabpot/_symbol.py`): lodash's `symbolProto.toString.call(sym)` and
/// `symbolProto.valueOf.call(sym)`, one object for every read and for `Object.getPrototypeOf(sym)`, V8's own keys,
/// flags, method faces and TypeErrors. `r2_to_string_own_primitive` and `r2_symbol_reads_unchanged` are neighbours
/// (the first answered `"b"` for `o.toString()` at the start: a silent answer this row's `_js_text` rule ends); a
/// method read as a value, `symbol.valueOf()` and `Object(symbol)` keep their loud stops.
#[test]
fn symbol_prototype() {
    agree(&[
        fixture!("r2_lodash_symbol_proto", "js"),
        fixture!("r2_proto_identity", "js"),
        fixture!("r2_proto_reflection", "js"),
        fixture!("r2_method_faces", "js"),
        fixture!("r2_wrong_this", "js"),
        fixture!("r2_description_and_primitive", "js"),
        fixture!("r2_symbol_reads_unchanged", "js"),
        fixture!("r2_to_string_own_primitive", "js"),
    ]);
    loud(&[
        fixture!("r2_method_value_loud", "js"),
        fixture!("r2_symbol_value_of_loud", "js"),
        fixture!("r2_object_symbol_loud", "js"),
    ]);
}

/// Row 4: an own property of a bound function (events' `_onceWrap`: `wrapped.listener = listener` on
/// `onceWrapper.bind(state)`). The core part is G1X's (`_JsBound` weak-referable, and the core's [[Get]], [[Delete]],
/// keys, for-in, `in` and `Object.assign` reading the function-property table for one), first proven on a throwaway
/// copy by `J105-G1C-scripts/core-patch/r4_bound.py`; since G1X these fixtures agree with Node.
/// `r4_bound_in_no_props` is `'x' in bound` with no property of its own: a catchable TypeError at 39b82ad8 where Node
/// answers `false`, a silent answer the core ended. (G1X's copies in `fixtures/g1b/` were the same probes: J105-G1CY
/// removed them, G1CR m2.)
#[test]
fn bound_function_properties() {
    agree(&[
        fixture!("r4_bound_expando", "js"),
        fixture!("r4_bound_paths", "js"),
        fixture!("r4_bound_in_no_props", "js"),
    ]);
    loud(&[fixture!("r4_bound_prototype_loud", "js")]);
}

/// Row 5: `console.warn = fn` (events' `max-listeners-warning-marks-the-list` captures the warning). Every static
/// `console.warn(...)` compiles to `_console`'s `_js_console_warn`, which calls the assigned function first
/// (`_JS_CONSOLE_OWN`), with `console` as `this`; the original assigned back is no override. A console member the
/// subset does not model stays loud.
#[test]
fn console_method_assignment() {
    agree(&[fixture!("r5_console_warn_override", "js")]);
    loud(&[fixture!("r5_console_write_loud", "js")]);
}

/// lodash's `baseRest` (`toSource`) reads the text of an anonymous function expression: the sidecar keeps it
/// (`src/fnsrc.rs` parses each text as an expression), where at 39b82ad8 it was `null` and `String(f)` stopped
/// loudly.
#[test]
fn anonymous_function_text() {
    agree(&[fixture!("r6_anonymous_function_text", "js")]);
}

/// lodash's `createCaseFirst`: `chr[methodName]()`, a string method called by a key held in a variable
/// (`_rare`'s `_js_call_key`): the string methods that read no argument answer through their call rows' helpers. A
/// method that reads its arguments stays loud.
#[test]
fn string_method_by_key() {
    agree(&[fixture!("r7_string_method_by_key", "js")]);
    loud(&[fixture!("r7_string_method_by_key_loud", "js")]);
}

/// lodash's `isPrototype` and `isPlainObject`: `Ctor.prototype` and `Ctor instanceof Ctor` with `Ctor` a builtin
/// constructor read through a value (`value.constructor`). The builtin value's read is the core's
/// (`_JsBuiltin._js_read`): G1X's, first proven by `J105-G1C-scripts/core-patch/r8_builtin_proto.py` (with the
/// `instanceof` branch in `_object.py` that reads it); both stopped loudly at 9319c5da and agree with Node since G1X.
#[test]
fn builtin_prototype_through_a_value() {
    agree(&[
        fixture!("r8_ctor_prototype_value", "js"),
        fixture!("r8_builtin_instanceof_value", "js"),
    ]);
}

/// J105-G1CY (G1CR B1): a sloppy-mode write, update or delete that strict code throws for is ignored (`false` for
/// `delete`) on a frozen, sealed or non-extensible `_JsObj` and class instance too: `_scope`'s `_js_write_fails`
/// reads the side record (an own read-only property, an own or inherited accessor without a setter, an inherited
/// read-only property, a new key on an object that is not extensible), where at c7b9b33a it read only `_JS_FROZEN`
/// and so threw. Strict code keeps V8's TypeErrors; a delete on a class instance stays loud.
#[test]
fn sloppy_writes_on_side_records() {
    agree(&[
        fixture!("cy_b1_freeze_sloppy_p3", "cjs"),
        fixture!("cy_b1_freeze_sloppy_plain", "cjs"),
        fixture!("cy_b1_freeze_sloppy_statements", "cjs"),
        fixture!("cy_b1_sloppy_inherited", "cjs"),
        fixture!("cy_b1_sloppy_update_ops", "cjs"),
        fixture!("cy_b1_frozen_array_and_json", "cjs"),
        fixture!("cy_b1_sloppy_class_writes", "cjs"),
        fixture!("cy_b1_strict_still_throws", "mjs"),
    ]);
    loud(&[fixture!("cy_b1_class_delete_loud", "cjs")]);
}

/// J105-G1CY (G1CR B2): a member read off a symbol (any key but `description`) is `Symbol.prototype`'s (G1C's
/// `_JsObj`, `_class`'s `_js_cls_symbol_proto`), a getter run with the symbol as `this`; at c7b9b33a every such
/// read answered `undefined`, also after `Symbol.prototype.x = v`. A write on a symbol primitive stays loud.
#[test]
fn symbol_reads_through_symbol_prototype() {
    agree(&[
        fixture!("cy_b2_symbol_proto_define_read", "mjs"),
        fixture!("cy_b2_symbol_proto_write", "mjs"),
        fixture!("cy_b2_symbol_reads", "mjs"),
    ]);
    loud(&[fixture!("cy_b2_symbol_write_loud", "cjs")]);
}

/// J105-G1CY (G1CR B3): `console.<method>` read as a value is the original method (`_console`'s
/// `_js_console_raw_*`), which never calls an assignment, so a wrapper that saved it and calls it prints once, as in
/// Node; at c7b9b33a the value was the static call's entry, which called the wrapper again (`p21`, `q18`: a re-entry
/// a recursion cap or Python's recursion limit ended). The static `console.<method>(...)` keeps calling the
/// assignment, and the original assigned back is no override (`p22`, `r07`, `restore` kept agreeing).
#[test]
fn console_original_read_before_an_override() {
    agree(&[
        fixture!("cy_b3_console_wrap_original", "mjs"),
        fixture!("cy_b3_console_error_wrap", "cjs"),
        fixture!("cy_b3_console_log_wrap_apply", "mjs"),
        fixture!("cy_b3_console_restore_after_wrap", "mjs"),
        fixture!("cy_b3_console_identity_restore", "mjs"),
        fixture!("cy_b3_console_override_chain", "cjs"),
        fixture!("cy_b3_console_wrap_each", "mjs"),
    ]);
}

/// J105-G1CY (G1CR M2): `console.log` of a promoted plain object with a side record (frozen, sealed, not extensible,
/// a property defined non-enumerable, read-only or as an accessor) prints as Node prints any plain object (`_inspect`'s
/// `_js_insp_side_object`): its enumerable own string keys, then its enumerable symbol keys as `Symbol(description)`,
/// an accessor as `[Getter]` / `[Setter]` / `[Getter/Setter]`; `%s` calls an own `toString`, `%j` sees a cycle through
/// an enumerable data property only. At c7b9b33a each stopped loudly. A symbol description Node escapes stays loud.
#[test]
fn inspect_of_side_record_objects() {
    agree(&[
        fixture!("cy_m2_inspect_frozen_and_hidden", "cjs"),
        fixture!("cy_m2_inspect_side_objects", "cjs"),
        fixture!("cy_m2_inspect_symbol_keys", "cjs"),
    ]);
    loud(&[fixture!("cy_m2_inspect_symbol_escape_loud", "cjs")]);
}

/// J105-G1CY (G1CR m1): `Object`'s statics read through the `Object` value past the core's table
/// (`getOwnPropertyNames`, `getOwnPropertyDescriptor(s)`, `setPrototypeOf`, `defineProperties`, `seal`, `isSealed`,
/// `isExtensible`, `preventExtensions`) are `_rare`'s `_js_member_object_static`: one value object each (`===`
/// across routes), Node's `name` and `length`, running the static call row's helper. At c7b9b33a each read stopped
/// loudly. `Object.groupBy` (no row) stays loud.
#[test]
fn object_statics_through_the_value() {
    agree(&[
        fixture!("cy_m1_object_statics_value", "mjs"),
        fixture!("cy_m1_object_value_statics_calls", "mjs"),
        fixture!("cy_m1_gopd_through_value", "cjs"),
    ]);
    loud(&[fixture!("cy_m1_object_group_by_loud", "mjs")]);
}

//! J105-G1B: the rows that let p-limit, uuid and events compile and lift lodash-es's builtin-as-value lines:
//! builtin constructors' statics and `Array.prototype` read as values (row 1), a function expression that reads
//! its own `arguments` beside other functions (row 2), an array hole in a literal (row 3), `AbortSignal.abort`
//! (row 4) and `node:crypto` `createHash` (row 5). Each probe under `tests/fixtures/g1b/` answers as Node v26.13.0
//! does: the `.node.txt` beside it was recorded once by running Node on the fixture as written (the unit's
//! `fx.sh node`), and is never edited. A probe whose Node answer crabpot cannot reproduce exactly is listed in
//! `loud` and must stop with crabpot's `outside the subset` error, never answer differently; one listed in
//! `refused` is refused at compile time with the named reason. At the start SHA
//! (8b5117ce) every fixture here but `r2_inner_name_recursion` (a neighbour: FM2's named function expression,
//! which matched already) was refused at compile time.
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        (
            $name,
            $ext,
            include_str!(concat!("fixtures/g1b/", $name, ".", $ext)),
            include_str!(concat!("fixtures/g1b/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture in the single-file runtime and in the shipped split layout (each lazy
/// submodule beside the core, as `--emit-runtime` writes them) and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let path = format!("src/{name}.{ext}");
        match b3_support::try_run_entry(&format!("g1b-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
        match b3_support::try_run_split(&format!("g1b-{name}"), &[(&path, src)], name) {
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
        let path = format!("src/{name}.{ext}");
        match b3_support::try_run_entry(&format!("g1b-{name}"), &[(&path, src)], name, "probe") {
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

/// Each fixture is refused at compile time with the named reason (`unsupported <reason>`): a form the subset
/// does not lower (Node's answer is beside it all the same).
fn refused(fixtures: &[(&str, &str, &str, &str)], reason: &str) {
    for (name, ext, src, node) in fixtures {
        let path = format!("src/{name}.{ext}");
        match crabpot::compile_modules(&[(&path, src)], &b3_support::options()) {
            Ok(_) => panic!("{name}: compiled where crabpot should refuse (Node: {node:?})"),
            Err(lines) => assert!(
                lines
                    .iter()
                    .any(|l| l.contains(&format!("unsupported {reason}"))),
                "{name}: not the refusal `{reason}`:\n{}",
                lines.join("\n")
            ),
        }
    }
}

/// Row 5: `createHash` of `node:crypto` (md5, sha1, sha224, sha256, sha384, sha512 under Node's names), its
/// `update` (strings in Node's encodings, every ArrayBufferView) and `digest` (a Buffer or an encoded string), and
/// Node's errors (a second digest, an unknown algorithm, a bad algorithm or data argument, odd-length hex).
#[test]
fn node_crypto_create_hash() {
    agree(&[
        fixture!("r5_md5_sha1_hex", "ts"),
        fixture!("r5_digest_buffer", "ts"),
        fixture!("r5_astral_lone", "ts"),
        fixture!("r5_binary_inputs", "ts"),
        fixture!("r5_large_chunks", "ts"),
        fixture!("r5_errors", "ts"),
        fixture!("r5_encodings", "ts"),
        fixture!("r5_out_encodings", "ts"),
        fixture!("r5_names", "ts"),
        fixture!("r5_update_returns", "ts"),
        fixture!("r5_uuid_like", "ts"),
    ]);
    loud(&[fixture!("r5_unmodelled_loud", "ts")]);
}

/// Row 4: `AbortSignal.abort(reason)` (`_node.py`), an aborted signal whose default reason is an AbortError
/// DOMException, as p-limit's `clearQueue` reads it; values recorded from Node v26.13.0.
#[test]
fn abort_signal_abort() {
    agree(&[
        fixture!("r4_aborted_reason", "ts"),
        fixture!("r4_given_reason", "ts"),
        fixture!("r4_identity", "ts"),
        fixture!("r4_late_listener", "ts"),
        fixture!("r4_reason_error_text", "ts"),
        fixture!("r4_reason_text", "ts"),
        fixture!("r4_reject_with_reason", "ts"),
        fixture!("r4_signal_text", "ts"),
        fixture!("r4_throw_if_aborted", "ts"),
    ]);
    loud(&[
        fixture!("r4_throw_string_loud", "ts"),
        fixture!("r4_unmodelled_loud", "ts"),
    ]);
}

/// Row 2: a function expression (named or not) that reads its own `arguments` beside a `'function'` string or a
/// nested function with reads of its own (`src/lower/fn_arguments.rs`); its inner name is bound inside it only.
#[test]
fn function_expression_arguments() {
    agree(&[
        fixture!("r2_typeof_function_string", "ts"),
        fixture!("r2_inner_name_recursion", "ts"),
        fixture!("r2_inner_name_no_leak", "ts"),
        fixture!("r2_nested_owns_reads", "ts"),
        fixture!("r2_promise_executor", "ts"),
        fixture!("r2_arrow_inherits", "ts"),
        fixture!("r2_name_length", "ts"),
        fixture!("r2_this_and_arguments", "ts"),
        fixture!("r2_comment_string_mentions", "ts"),
        fixture!("r2_outer_reads_beside_nested", "js"),
    ]);
    refused(
        &[
            fixture!("r2_strict_inner_assign_refused", "ts"),
            fixture!("r2_sloppy_inner_assign_refused", "cjs"),
        ],
        "assignment to the const binding `named`",
    );
    refused(
        &[fixture!("r2_class_inside_refused", "ts")],
        "function expression",
    );
}

/// Row 3: a hole in an array literal (`[, -0]`, `[1, , 3]`, `[1, ,]`) is a hole of the runtime's holey array
/// (`_js_ob_array_holes`, the slot `new Array(n)` makes): length, `in`, `Object.keys`, `Object.hasOwn`, JSON,
/// `join`, for-of and spread answer as Node; what tells a hole from `undefined` stops loudly; one beside a spread
/// element is refused.
#[test]
fn array_literal_holes() {
    agree(&[
        fixture!("r3_neg_zero_hole", "ts"),
        fixture!("r3_middle_trailing", "ts"),
        fixture!("r3_has_own", "ts"),
        fixture!("r3_fill_then_iterate", "ts"),
        fixture!("r3_for_of_spread", "ts"),
        fixture!("r3_write_index", "ts"),
        fixture!("r3_set_from_holes", "ts"),
        fixture!("r3_nested_holes", "ts"),
        fixture!("r3_some_holes", "ts"),
        fixture!("r3_filter_holes", "ts"),
        fixture!("r3_find_blind", "ts"),
    ]);
    loud(&[
        fixture!("r3_for_each_loud", "ts"),
        fixture!("r3_map_loud", "ts"),
        fixture!("r3_index_of_loud", "ts"),
    ]);
    refused(&[fixture!("r3_spread_beside_refused", "ts")], "array hole");
}

/// Row 1: builtins read as values: `Object.create` and `Object.getOwnPropertySymbols` (their value rows,
/// `_object.py`'s `_JsBuiltin` objects) and the methods of `Array.prototype` read through it, a module alias
/// of it (`var arrayProto = Array.prototype`, only read through) or `[]` (`src/lower/builtin_values.rs`,
/// `_js_ob_array_method`): identity, `typeof`, Node's `name` / `length`, `.call` / `.apply` with an array.
#[test]
fn builtin_values() {
    agree(&[
        fixture!("r1_splice_alias", "js"),
        fixture!("r1_method_identity", "js"),
        fixture!("r1_slice_arguments", "js"),
        fixture!("r1_call_apply", "js"),
        fixture!("r1_splice_returns", "js"),
        fixture!("r1_passed_along", "js"),
        fixture!("r1_object_create_value", "js"),
        fixture!("r1_symbols_feature_test", "js"),
    ]);
    loud(&[
        fixture!("r1_this_not_array_loud", "js"),
        fixture!("r1_splice_no_args_loud", "js"),
    ]);
    refused(
        &[fixture!("r1_unlisted_method_refused", "js")],
        "Array.prototype.map read as a value",
    );
    refused(
        &[
            fixture!("r1_alias_written_refused", "js"),
            fixture!("r1_alias_passed_refused", "js"),
            fixture!("r1_alias_shadowed_refused", "js"),
        ],
        "global Array",
    );
}

/// J105-G1X (G1R B2): a sloppy function with simple parameters has a mapped arguments object: after a write to
/// parameter `i`, `arguments[i]` (and a spread, `slice.call`, `Array.from`, `apply` of `arguments`) reads the
/// parameter's value while `i < arguments.length` (`src/lower/fn_arguments.rs`, `mapped_params`). The G1R
/// reproducers e10, e15, e17, e18, e19 answered the value passed (SILENT) at 9319c5da; so did their neighbours.
/// The arguments object read as a value in such a function is refused (it is made when the call starts).
/// `agree` for a sloppy CommonJS fixture (`exports.probe = ...`): an ES entry module imports it and calls its
/// `probe`, in the single-file runtime and in the shipped split layout.
fn agree_cjs(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let path = format!("src/{name}.{ext}");
        let entry = format!(
            "import m from './{name}.{ext}';\nexport function probe() {{ return m.probe(); }}\n"
        );
        let sources = [(path.as_str(), *src), ("src/entry.js", entry.as_str())];
        match b3_support::try_run_entry(&format!("g1x-{name}"), &sources, "entry", "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
        match b3_support::try_run_split(&format!("g1x-{name}"), &sources, "entry") {
            Ok(got) => assert_eq!(&got, node, "{name} (split layout): crabpot is not Node"),
            Err(stderr) => {
                panic!("{name} (split layout) raised where Node answers {node:?}:\n{stderr}")
            }
        }
    }
}

#[test]
fn mapped_arguments() {
    agree_cjs(&[
        fixture!("g1x_arguments_param_write_sloppy_e10", "cjs"),
        fixture!("g1x_fe_param_write_arguments_sloppy_e15", "cjs"),
        fixture!("g1x_nfe_param_write_arguments_sloppy_e17", "cjs"),
        fixture!("g1x_proto_method_param_write_arguments_e18", "cjs"),
        fixture!("g1x_nfe_nested_arguments_param_write_e19", "cjs"),
        fixture!("g1x_mapped_fewer_args_e20", "cjs"),
        fixture!("g1x_mapped_dynamic_index_e21", "cjs"),
        fixture!("g1x_mapped_spread_array_e22", "cjs"),
        fixture!("g1x_mapped_slice_call_e23", "cjs"),
        fixture!("g1x_mapped_apply_e24", "cjs"),
        fixture!("g1x_mapped_arrow_reads_e25", "cjs"),
        fixture!("g1x_mapped_read_before_write_e28", "cjs"),
        fixture!("g1x_mapped_closure_writes_param_e29", "cjs"),
        fixture!("g1x_mapped_array_from_e30", "cjs"),
        fixture!("g1x_mapped_missing_arg_write_e32", "cjs"),
        fixture!("g1x_mapped_string_index_e33", "cjs"),
        fixture!("g1x_no_write_unchanged_e34", "cjs"),
        fixture!("g1x_mapped_call_spread_plain_e35", "cjs"),
    ]);
    refused(
        &[fixture!("g1x_mapped_value_refused_e26", "cjs")],
        "the arguments object of a sloppy function that assigns a parameter (mapped arguments)",
    );
}

/// J105-G1X (G1R M1): the stand-in `Object.getPrototypeOf` answers for a builtin's values (`=== Array.prototype`)
/// reads as that prototype does (`_rare.py` `_js_member_stand_in`): `slice`, `splice` and `push` are the very
/// values `Array.prototype.m` reads as, `typeof` of any listed method is "function", `length` is 0 and a key Node
/// does not find is `undefined`; any other member Node finds stops loudly. At 9319c5da d07 read `undefined` for
/// `splice` / `slice` (SILENT), and so did the String, Map, Number and `length` neighbours.
#[test]
fn builtin_prototype_stand_in() {
    agree(&[
        fixture!("g1x_array_proto_getprototypeof_d07", "ts"),
        fixture!("g1x_proto_stand_in_values_d14", "ts"),
        fixture!("g1x_string_proto_stand_in_d16", "ts"),
        fixture!("g1x_map_proto_stand_in_d17", "ts"),
        fixture!("g1x_number_bool_proto_stand_in_d18", "ts"),
        fixture!("g1x_array_proto_stand_in_length_d19", "ts"),
    ]);
    loud(&[
        fixture!("g1x_proto_stand_in_other_method_value_d15", "ts"),
        fixture!("g1x_array_proto_stand_in_inherited_d20", "ts"),
    ]);
}

/// J105-G1X (from the G1B report, core item 2): the global object answers the builtins lodash-es reads off it
/// (`global.Object === Object`, `root.Symbol`, `root.Map`, `root.Set`, `root.Date`, `root.DataView`,
/// `root.Uint8Array`, `root.Buffer`: the very values the global names read as; `root['__core-js_shared__']`
/// undefined), and `Object`'s value answers `create`, `defineProperty` and `getOwnPropertySymbols` (`create` and
/// `getOwnPropertySymbols` the same objects `Object.create` reads as). At 9319c5da each read stopped loudly.
#[test]
fn global_object_builtins() {
    agree_cjs(&[
        fixture!("g1x_global_builtins_identity_g05", "cjs"),
        fixture!("g1x_global_symbol_use_g08", "cjs"),
    ]);
}

/// J105-G1X (from the G1C report, core): a bound function holds own properties as a compiled function does
/// (`w.x = 1`, keys, for-in, `Object.assign`, `delete`, `in`; at 9319c5da `'x' in bound` answered a catchable
/// TypeError where Node answers false: silent), and `Ctor.prototype` / `instanceof` with a builtin constructor
/// read through a value (`v.constructor`, lodash `isPrototype`, `isPlainObject`) answer Node's (at 9319c5da both
/// stopped loudly). Fixtures are copies of G1C's r4/r8 probes, Node answers re-recorded by Node v26.13.0.
#[test]
fn bound_properties_and_builtin_prototype_values() {
    agree(&[
        fixture!("g1x_r4_bound_in_no_props", "mjs"),
        fixture!("g1x_r4_bound_paths", "mjs"),
        fixture!("g1x_r8_builtin_instanceof_value", "mjs"),
        fixture!("g1x_r8_ctor_prototype_value", "mjs"),
    ]);
}

/// J105-G1X (from the G1C report, core): `root.Promise` and `root.WeakMap` read off the global object (lodash-es
/// `getNative(root, 'Promise')`, 36 lodash cases) are builtin values with Node's name, length, statics and tags
/// (at 9319c5da the read stopped loudly).
#[test]
fn global_promise_and_weakmap() {
    agree_cjs(&[fixture!("g1x_global_promise_weakmap_g10", "cjs")]);
}

//! J105-RF2 (C12b, docs/compiler/object-model.md 5.4-5.6 and 7): null-prototype objects,
//! `Object.create(null)`, weak collections, `Proxy`, `Object(value)` and the builtin prototypes as
//! values. Each fixture is a directory under `tests/fixtures/rf2/` whose `main.ts` exports `probe()`;
//! `main.node.txt` is Node v26.13.0's answer, recorded by running Node on the fixture as written.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/rf2")
        .join(probe)
}

fn answers_as_node(probe: &str) {
    let source = std::fs::read_to_string(dir(probe).join("main.ts")).unwrap();
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    assert_eq!(
        b3_support::run(probe, &[("src/main.ts", &source)], "main"),
        node,
        "{probe}"
    );
}

macro_rules! node {
    ($($(#[$doc:meta])* $name:ident;)*) => {
        $(
            $(#[$doc])*
            #[test]
            fn $name() {
                answers_as_node(stringify!($name));
            }
        )*
    };
}

node! {
    /// Row 0 (o76): a match's `groups` has no prototype: no inherited name is `in` it.
    s01_groups_in;
    /// Row 0: its inherited names read `undefined`; ToPrimitive is Node's TypeError.
    s02_groups_reads;
    /// Row 0: OM0's o76 as recorded.
    o76_nullproto_groups_in;
    /// Row 4 (5.4): `Object.create(null)`: own keys only, JSON, for-in, entries, a null prototype.
    s03_create_null_basic;
    /// Row 4: ToPrimitive is Node's TypeError; `constructor` is `undefined`.
    s04b_create_null_primitive;
    /// Row 4 (o35): `n.__proto__ = p` on a null-prototype object is an own key.
    s05_create_null_proto_key;
    /// Row 4: delete, spread and assign treat it as a plain object.
    s06_create_null_dict_ops;
    /// Row 4: a counting map keyed by `constructor`, `toString`, `__proto__`.
    s07_create_null_as_map;
    /// Row 4: rule P promotes the site; a descriptor then works.
    s08_create_null_define;
    /// Row 4: a promoted null-prototype object: no inherited names, no ToPrimitive.
    s08b_create_null_promoted;
    /// Row 5 (7.3, o64): object, array, frozen, function and symbol keys; delete and has.
    s10_weakmap_keys;
    /// Row 5: a primitive or registered-symbol key is V8's TypeError.
    s11_weakmap_bad_keys;
    /// Row 5: a primitive lookup answers `undefined` / `false` without throwing.
    s12_weakmap_lookup_primitives;
    /// Row 5: WeakSet, from an iterable too, with its texts.
    s13_weakset;
    /// Row 5: `new WeakRef(target).deref()`, and the invalid-target text.
    s14b_weakref_deref;
    /// Row 5: the tag text, JSON `{}` and no own keys.
    s15b_weak_text;
    /// Row 5: `new WeakMap(entries)` and the entry-object text.
    s16_weakmap_ctor_entries;
    /// Row 5: a WeakMap memo keyed by class instances.
    s17b_weakmap_memo;
    /// Row 6 (7.1): the get trap, its receiver and a string key.
    s20_proxy_get;
    /// Row 6: the set trap; a falsish answer is V8's TypeError in strict code.
    s21_proxy_set;
    /// Row 6: the has trap and its non-configurable invariant.
    s22_proxy_has;
    /// Row 6: the deleteProperty trap; a falsish answer throws.
    s23_proxy_delete;
    /// Row 6: ownKeys, filtered by [[GetOwnProperty]] for `Object.keys`; its invariants.
    s24_proxy_ownkeys;
    /// Row 6: getOwnPropertyDescriptor and `Object.hasOwn`.
    s25_proxy_gopd;
    /// Row 6: defineProperty, reached by `p.y = 2` through OrdinarySet too.
    s26_proxy_define;
    /// Row 6: getPrototypeOf and its non-extensible invariant.
    s27_proxy_getprototypeof;
    /// Row 6: apply, `typeof` 'function', `Reflect.apply`.
    s28_proxy_apply;
    /// Row 6: construct through `Reflect.construct` (`new p` of a local is J105-PM1's).
    s29b_proxy_reflect_construct;
    /// Row 6: `Proxy.revocable`; after `revoke()` every operation but `typeof` throws.
    s30_proxy_revocable;
    /// Row 6 (o59): the get invariants, V8's texts.
    s31_proxy_invariant_get;
    /// Row 6: a non-object target or handler, a trap that is no function.
    s32b_proxy_new_errors;
    /// Row 6: a trap-less proxy forwards everything (for-in, spread, JSON, `in`).
    s33_proxy_forward;
    /// Row 6 (o58): the trap order of `JSON.stringify`.
    s34_proxy_json_order;
    /// Row 6: a proxy of an array: IsArray, the tag, JSON.
    s35_proxy_array;
    /// Row 6 (o61): zod's transparent proxy: `Reflect.set` with the proxy as receiver.
    s36b_proxy_transparent;
    /// Row 6: every Reflect method on a proxy.
    s37_proxy_reflect;
    /// Row 6: a target's getter sees the proxy as `this`.
    s38b_proxy_receiver;
    /// Row 6: a symbol key reaches the trap as a symbol.
    s39_proxy_symbol_key;
    /// Row 6: nested proxies, a proxy as a weak key, spread, entries, String.
    s39b_proxy_nested_and_more;
    /// Row 6: the remaining invariant texts.
    s39c_proxy_invariants;
    /// Row 6: the texts of a revoked proxy.
    s39d_proxy_revoked;
    /// Rows 1 and 3 (5.5): `Object.prototype` as a value: its members, keys, `in`, its prototype.
    s45b_object_prototype_value;
    /// Rows 1 and 3 (o40): `hasOwnProperty.call` and `toString.call` through the method values.
    s46_object_prototype_call;
    /// Rows 1 and 3: `Function.prototype`, a callable answering `undefined`, every function's prototype.
    s47b_function_prototype_value;
    /// Rows 1 and 3: an inherited name read off a plain object is the builtin method value.
    s49b_inherited_values;
    /// Rows 1 and 3 (7.2): `Function.prototype.toString.call` of a compiled function is its source.
    s51_fn_tostring_compiled;
    /// Rows 1 and 3 (o62): the native text lodash's `reIsNative` tests, builtins and bound ones native.
    s52b_native_pattern;
    /// Row 2 (5.6): `Object(o)` is `o`, `Object(null)` a new `{}`.
    s41_object_call_objects;
    /// Row 2 (5.6, o41): `Object(primitive)` is a wrapper: `typeof`, identity, `==`, a string's keys.
    s42_object_call_primitives;
    /// Row 2 (5.6): lodash's `baseHasIn`, `key in Object(value)`.
    s43_object_call_in;
    /// Row 2 (5.6): `new Object(value)`.
    s44_new_object;
    /// Rows `method.hasOwnProperty` / `method.propertyIsEnumerable`: the direct calls.
    s49_inherited_reads;
    /// The same rows on a class instance, a class's own `hasOwnProperty`, a defined key, `null`.
    s49c_direct_member_calls;
}

/// Row 5 (7.3): a key Python can weakly reference (a `_JsObj`, a function) leaves the WeakMap when
/// it is collected; a `dict` key (not weakly referable, py07) is held, so its `id` is never reused.
#[test]
fn weak_keys_are_held_weakly_where_python_can() {
    let script = r#"
import gc, sys
ns = {}
exec(sys.stdin.read(), ns)
wm, ws = ns['_JsWeakMap'](), ns['_JsWeakSet']()
a, d = ns['_JsObj'](), {}
f = lambda: 1
wm.set(a, 1).set(d, 2).set(f, 3)
ws.add(a)
r = ns['_JsWeakRef'](a)
before = (len(wm._entries), len(ws._items), r.deref() is a)
del a, f
gc.collect()
print(before, len(wm._entries), len(ws._items), r.deref() is ns['_JS_UNDEFINED'], wm.get(d))
"#;
    let mut child = std::process::Command::new(
        std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()),
    )
    .args(["-I", "-c", script])
    .stdin(std::process::Stdio::piped())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped())
    .spawn()
    .unwrap();
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(crabpot::runtime_single().as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "(3, 1, True) 1 0 True 2\n"
    );
}

/// Row 1 (5.5): a write, definition or deletion on a builtin prototype stops loudly; Node lets each
/// one through and changes every object of the program, which the runtime's prototypes do not model.
#[test]
fn writes_to_builtin_prototypes_stop_loudly() {
    for (body, expected) in [
        (
            "Object.defineProperty(Object.prototype, 'zz', { value: 1 }); return 1;",
            "a property definition on a _JsPrototype is outside the subset",
        ),
        (
            "(Function.prototype as any).zz = 1; return 1;",
            "outside the subset",
        ),
        (
            "delete (Object.prototype as any).toString; return 1;",
            "outside the subset",
        ),
    ] {
        let source = format!("export function probe(): any {{ {body} }}\n");
        let err = b3_support::try_run("rf2_proto_write", &[("src/main.ts", &source)], "main")
            .expect_err(body);
        assert!(err.contains(expected), "{body}: {err}");
    }
}

fn answers_as_node_split(probe: &str) {
    let source = std::fs::read_to_string(dir(probe).join("main.ts")).unwrap();
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    let got = b3_support::try_run_split(probe, &[("src/main.ts", &source)], "main")
        .unwrap_or_else(|stderr| panic!("{probe}: {stderr}"));
    assert_eq!(got, node, "{probe} (split layout)");
}

/// J105-RFX (RFR M3a): every fixture of this file in the shipped split layout too (the core and
/// each lazy submodule as `--emit-runtime` writes them), where a submodule's missing import shows.
#[test]
fn fixtures_run_in_the_split_layout() {
    let mut probes: Vec<String> = std::fs::read_dir(dir(""))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    probes.sort();
    assert!(probes.len() > 60, "{}", probes.len());
    for probe in &probes {
        answers_as_node_split(probe);
    }
}

/// J105-RFX (RFR B1, M3b): an own `@@iterator` drives every consumer of the iteration protocol:
/// destructuring (a parameter and an assignment too), `new Set/Map/WeakMap/WeakSet`,
/// `Object.fromEntries`, with IteratorClose (`return`) where V8 calls it and V8's texts.
#[test]
fn own_iterator_drives_destructuring_and_collections() {
    for probe in [
        "rfx_q29b_symbol_iterator_object",
        "rfx_q56_iter_destructure",
        "rfx_q57_iter_set_map_ctor",
        "rfx_q58_iter_fromentries",
        "rfx_q60_iter_weak_ctor_promise_all",
        "rfx_q63_symbol_iterator_returns_nonobject",
        "rfx_x01_destructure_close",
        "rfx_x02_forof_close",
        "rfx_x03_collections_close",
        "rfx_x04_iter_errors",
        "rfx_x05_iter_entries_kinds",
        "rfx_x06_iter_param_and_assign",
    ] {
        answers_as_node(probe);
    }
}

/// J105-RFX (RFR B2, M3c): an Error that gets a side record keeps `message` and `stack`
/// non-enumerable (keys, JSON, spread, for-in, entries), and lists `stack` first.
#[test]
fn error_side_record_keeps_message_hidden() {
    for probe in [
        "rfx_q70_error_receivers",
        "rfx_q74_error_plain_vs_defined",
        "rfx_x07_error_side_keys",
        "rfx_x08_error_subclass_side",
    ] {
        answers_as_node(probe);
    }
}

/// J105-RFX (RFR B5): a proxy's failed [[Set]] in strict code is V8's TypeError for the step that
/// failed (a read-only or getter-only target property, a non-extensible target, the receiver's
/// `defineProperty` trap, a `set` trap), not always the `set` trap's text.
#[test]
fn proxy_set_failure_names_the_failing_step() {
    for probe in [
        "rfx_q17_proxy_gopd_define_traps",
        "rfx_q53_proxy_define_only_set",
        "rfx_x09_proxy_set_fail_texts",
    ] {
        answers_as_node(probe);
    }
}

/// J105-RFX (RFR B6): in a module that can make a null-prototype object, `n.toString()` and the
/// other `Object.prototype` method names are the receiver's [[Get]] and call, so a receiver without
/// the method is V8's `n.toString is not a function` and an own one runs; ToPrimitive of an
/// unpromoted null-prototype object calls its own `toString` / `valueOf`.
#[test]
fn null_prototype_method_calls_word_the_callee() {
    for probe in [
        "rfx_q06_null_proto_helpers",
        "rfx_x10_nullproto_method_calls",
    ] {
        answers_as_node(probe);
    }
}

/// J105-RFX (RFR B3, B4): a proxy of an array is not a `list` to the runtime. Its iteration and
/// `push` / `pop` run through its traps in Node's order, and `Array.isArray` of a revoked proxy
/// (an array's or an object's) is V8's TypeError.
#[test]
fn array_proxy_mutation_and_revoked_isarray() {
    for probe in [
        "rfx_x11_proxy_array_traps",
        "rfx_x12_proxy_array_get_log",
        "rfx_q11_proxy_revoked_ops",
        "rfx_q50_revoked_isarray_and_kinds",
    ] {
        answers_as_node(probe);
    }
}

/// J105-RFX (merge of FM #91): one builtin-text mechanism (FM4's `_JsBuiltin` and the one
/// `_JS_OBJECT_PROTO_FACES` table: `Function.prototype.toString.call(Map)`, `has.name`, `has ===
/// ({}).hasOwnProperty`, a side record's non-enumerable and symbol keys through the one
/// `hasOwnProperty` / `propertyIsEnumerable` value); an own `@@iterator` (a generator method too)
/// and a proxy through SC1's rest and nested patterns and EX1's assignment patterns; a wrapper's
/// `instanceof` and `constructor`.
#[test]
fn merge_with_the_function_model_answers_as_node() {
    for probe in [
        "rfx_x13_one_builtin_text",
        "rfx_x14_merge_iterables",
        "rfx_x14b_iter_gen_parts",
        "rfx_x15_wrapper_ctor",
    ] {
        answers_as_node(probe);
    }
}

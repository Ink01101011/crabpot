//! J105-LMF1: a host row with a core row's id takes that row's place (docs/compiler/dictionary.md 4.3, rule 2) in every phrase
//! the lowering writes in its own words (7.2): a `refuse` row refuses the site with its text, one of another helper is
//! written, and a `warn` is printed. `src/dictverify/host_rows.rs` asks the same of each core row's own proof cases.

mod lm_support;

use crabpot::dictionary;

const HELPER: &str = "_js_px_revocable";

/// A host whose one row stands in the place of the core row `id`, with that row's phrase and guard.
fn in_place_of(id: &str, refuse: bool) -> crabpot::Host {
    let raw = dictionary::CORE_FILES
        .iter()
        .flat_map(|(_, text)| {
            let file: toml::Table = text.parse().unwrap();
            file.get("meaning")
                .and_then(|m| m.as_array())
                .cloned()
                .unwrap_or_default()
        })
        .find(|row| row["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("no row {id}"));
    let mut row = toml::Table::new();
    for key in ["id", "js", "when", "arity", "callback"] {
        if let Some(value) = raw.get(key) {
            row.insert(key.into(), value.clone());
        }
    }
    row.insert("override".into(), true.into());
    row.insert("proof".into(), "p.jsonl".into());
    row.insert("why".into(), "the host's words".into());
    if refuse {
        row.insert("status".into(), "refuse".into());
        row.remove("callback");
    } else {
        row.insert("status".into(), "verified".into());
        row.insert("py".into(), HELPER.into());
        row.insert("returns".into(), "any".into());
        row.insert("node".into(), dictionary::NODE.into());
        row.insert("warn".into(), "the host's warning".into());
    }
    let row = toml::Value::Table(row);
    let layer = dictionary::host_layer("t.toml", &[row], std::path::Path::new("."), false);
    crabpot::Host {
        dictionary: Some(layer.unwrap_or_else(|e| panic!("{e}"))),
        ..crabpot::Host::default()
    }
}

fn compile(body: &str, host: crabpot::Host) -> Result<crabpot::Compiled, String> {
    let src = format!(
        "export function f(x: any, y: any, s: string, n: number, m: any): unknown {{\n  {body}\n}}\n"
    );
    crabpot::compile_modules(&[("src/a.ts", &src)], &lm_support::options(host, &[]))
        .map(|mut modules| modules.remove(0))
        .map_err(|lines| lines.join("\n"))
}

const WAIT: &str = "return Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, x);";
const TRUNC: &str = "if (typeof x !== 'number') return 0; if (!Number.isFinite(x)) return 1; return BigInt(Math.trunc(x));";

/// The phrase, what the core writes for it (its own words), and the core rows it is made of.
const PHRASES: &[(&str, &str, &[&str])] = &[
    (
        "return Array(x);",
        "_js_array_holey(x)",
        &["global.Array.call.one"],
    ),
    (
        "return new Array(x);",
        "_js_array_holey(x)",
        &["global.Array.new.one"],
    ),
    (
        "return Array(x).fill(y);",
        "_js_array_filled(x, y)",
        &["global.Array.call.one", "method.fill"],
    ),
    (
        "return new Array(x).fill(y);",
        "_js_array_filled(x, y)",
        &["global.Array.new.one", "method.fill"],
    ),
    (
        "return Object.prototype.hasOwnProperty.call(x, 'a');",
        "_js_object_has_own(x, \"a\")",
        &["object.hasOwn"],
    ),
    (
        "for (const k of ['a', 'b']) if (Object.prototype.hasOwnProperty.call(x, k)) return k; return 0;",
        "_js_object_has_own(x, k)",
        &["object.hasOwn"],
    ),
    (
        "return Object.hasOwn(x, y) ? x[y] : undefined;",
        "_js_own_get(x, y)",
        &["object.hasOwn", "global.undefined.value"],
    ),
    (
        "return x === undefined;",
        "x is _JS_UNDEFINED",
        &["global.undefined.value", "op.strict-eq.undefined"],
    ),
    (
        "return undefined !== x;",
        "x is not _JS_UNDEFINED",
        &["global.undefined.value"],
    ),
    (
        "return x == undefined;",
        "_js_is_nullish(x)",
        &["global.undefined.value"],
    ),
    (
        "switch (x) { case undefined: return 1; default: return 2; }",
        "_JS_UNDEFINED",
        &["global.undefined.value"],
    ),
    (
        "return new Map(Object.entries(x));",
        "_js_map_entries(x)",
        &["object.entries", "global.Map.new"],
    ),
    (
        "return x.every((v: any) => Number.isInteger(v));",
        "_js_every_integer(x)",
        &["method.every", "number.isInteger"],
    ),
    (
        "return x.every((v: any) => typeof v === 'string');",
        "_js_every_string(x)",
        &["method.every"],
    ),
    (
        "return x.every((v: any) => v > y);",
        "return all(",
        &["method.every"],
    ),
    (
        "return x.some((v: any) => v > y);",
        "return any(",
        &["method.some"],
    ),
    (
        "return x.map((v: any) => v > y);",
        "_js_bounded_map(",
        &["method.map"],
    ),
    (
        "return x.filter((v: any) => v > y);",
        "_js_bounded(",
        &["method.filter"],
    ),
    (
        "return x.sort((a: any, b: any) => a - b);",
        "_js_sort_num(",
        &["method.sort"],
    ),
    (
        "return x.sort((a: any, b: any) => b.k - a.k);",
        "_js_sort_keyed(",
        &["method.sort"],
    ),
    (
        "return x.sort((a: any, b: any) => a.k - b.k || a.j - b.j);",
        "_js_sort_lex(",
        &["method.sort"],
    ),
    (
        "const t = new Float64Array(n); return x.sort((a: number, b: number) => t[b]! - t[a]! || a - b);",
        "_js_sort_by_f64(",
        &["method.sort"],
    ),
    (
        "return x.reduce((a: number, v: number) => a + v * 0.5, 0);",
        "_js_double_out(_js_m_reduce(",
        &["method.reduce"],
    ),
    (WAIT, "_js_sleep_ms(x)", &["atomics.wait.sleep"]),
    (TRUNC, "(int(x))", &["global.BigInt.int", "math.trunc"]),
    (
        "return x.constructor.name;",
        "_js_constructor_name(x)",
        &["method.constructor.value"],
    ),
    (
        "return new (x.constructor as any)(y);",
        "_js_constructor_of(x)",
        &["method.constructor.value"],
    ),
    (
        "return `${x}`.split(',').length;",
        "_js_split_len(",
        &["method.split", "method.length.array"],
    ),
    (
        "return [...s].length;",
        "return len(s)",
        &["method.length.array"],
    ),
    (
        "return Object.create(null);",
        "_JsNullProto()",
        &["object.create"],
    ),
    (
        "return Object.defineProperty(x, 'a', { value: y, writable: true, enumerable: true, configurable: true });",
        "_js_define_data(",
        &["object.defineProperty"],
    ),
    (
        "return new Date().toISOString();",
        "_js_date_to_iso(_js_now())",
        &["date.now", "global.Date.new.now"],
    ),
    (
        "return new Date(x).toISOString();",
        "_js_date_to_iso(x)",
        &["global.Date.new"],
    ),
    (
        "return new Date(x).getUTCMonth();",
        "_js_date_utc(x, ",
        &["global.Date.new", "method.getUTCMonth"],
    ),
    ("return Array.from(arguments);", "list(", &["array.from"]),
    ("return Math.max(y, ...x);", "_js_max(y, *", &["math.max"]),
    (
        "return typeof x === 'string';",
        "isinstance(x, str)",
        &["op.typeof"],
    ),
    ("return x ? 1 : 2;", "if _js_truthy(x)", &["op.truthy"]),
    ("return !s;", "return not ", &["op.truthy"]),
    ("return x ** 2;", "_js_pow(x, 2)", &["op.pow"]),
    ("return 2 ** 3;", "return 8", &["op.pow"]),
    (
        "return x == null;",
        "_js_is_nullish(x)",
        &["op.loose-eq.null"],
    ),
    ("return -x;", "_js_neg(x)", &["op.unary-minus"]),
    ("return ~x;", "_js_bnot(x)", &["op.bitwise-not"]),
    ("return new Set(x);", "_JsSet(x)", &["global.Set.new"]),
    ("return new Map(x);", "_JsMap(x)", &["global.Map.new"]),
    (
        "return x.includes(y);",
        "_js_m_includes(x, y)",
        &["method.includes"],
    ),
    ("return x.length;", "_js_len(x)", &["method.length.value"]),
    ("return x.map(Math.abs);", "_js_abs(_js_a0)", &["math.abs"]),
    (
        "return x.map(String);",
        "_js_fx_string(_js_a0)",
        &["global.String"],
    ),
    ("return x.map(Number);", "_js_a0", &["global.Number"]),
    ("return x.map(Boolean);", "_js_a0", &["global.Boolean"]),
    (
        "return x.map(parseInt);",
        "_js_a0, _js_a1",
        &["global.parseInt"],
    ),
    (
        "return x.map(parseFloat);",
        "_js_a0",
        &["global.parseFloat"],
    ),
    ("return x.map(isNaN);", "_js_a0", &["global.isNaN"]),
    ("return x.map(isFinite);", "_js_a0", &["global.isFinite"]),
];

#[test]
fn a_phrase_the_lowering_writes_asks_a_host_row_of_each_of_its_ids() {
    let mut wrong = Vec::new();
    for (body, core, ids) in PHRASES {
        match compile(body, crabpot::Host::default()) {
            Ok(m) if m.code.contains(core) => {}
            got => wrong.push(format!("{body}: the core: {:?}", got.map(|m| m.code))),
        }
        for id in *ids {
            match compile(body, in_place_of(id, true)) {
                Err(text) if text.contains("unsupported the host's words") => {}
                got => wrong.push(format!("{body}: refuse {id}: {:?}", got.map(|m| m.code))),
            }
            match compile(body, in_place_of(id, false)) {
                Ok(m)
                    if m.code.contains(&format!("{HELPER}("))
                        && m.warnings.iter().any(|w| w.ends_with("the host's warning")) => {}
                // `arguments` is no value the host's helper can be given.
                Err(text) if *id == "array.from" && text.contains("arguments read as a value") => {}
                got => wrong.push(format!(
                    "{body}: helper {id}: {:?}",
                    got.map(|m| (m.code, m.warnings))
                )),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

const CMP: &str = r#"
adapter_source = "adapters.py"

[[adapter]]
module = "src/helpers.ts"
name = "cmp"
py_name = "cmp"
kind = "function"
contract = "compare-codepoints"
why = "code-point order"
"#;

/// The sorts by code point, whose comparator is an adapter.
#[test]
fn a_code_point_sort_asks_a_host_row_of_each_of_its_ids() {
    let dir = std::env::temp_dir().join(format!("crabpot-lm-host-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("adapters.py"),
        "def cmp(a, b, *_):\n    return 0\n",
    )
    .unwrap();
    let sorts = [
        (
            "[...new Set(x)]",
            "_js_sort_unique(x, cmp)",
            ["global.Set.new", "method.sort"],
        ),
        (
            "Object.keys(x)",
            "_js_sorted_keys(x, cmp)",
            ["object.keys", "method.sort"],
        ),
    ];
    for (source, core, ids) in sorts {
        let src = format!(
            "import {{ cmp }} from './helpers.js';\nexport function f(x: any): unknown {{\n  return {source}.sort(cmp);\n}}\n"
        );
        let compile = |row: Option<crabpot::Host>| {
            let mut host = crabpot::Host::parse(CMP, &dir).unwrap();
            host.dictionary = row.and_then(|row| row.dictionary);
            crabpot::compile_modules(&[("src/a.ts", &src)], &lm_support::options(host, &[]))
                .map(|modules| (modules[0].code.clone(), modules[0].warnings.len()))
        };
        let (code, _) = compile(None).unwrap();
        assert!(code.contains(core), "{code}");
        for id in ids {
            let text = compile(Some(in_place_of(id, true))).unwrap_err().join("\n");
            assert!(text.contains("unsupported the host's words"), "{text}");
            let (code, warnings) = compile(Some(in_place_of(id, false))).unwrap();
            assert!(code.contains(HELPER), "{source}: {id}: {code}");
            assert_eq!(warnings, 1, "{source}: {id}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// 4.3 rule 3: a host row in a general core row's place leaves each narrower core row its own guard.
#[test]
fn a_narrower_core_sibling_keeps_its_guard() {
    for (id, body, core) in [
        ("op.unary-minus", "return -BigInt(5);", "return _js_neg("),
        (
            "op.bitwise-not",
            "return ~BigInt(5);",
            "return _js_big_not(",
        ),
        (
            "method.includes",
            "return x.includes(y, n);",
            "return _js_includes_from(",
        ),
        (
            "method.length.value",
            "return `${x}!`.length;",
            "_js_str_len(",
        ),
        (
            "method.length.value",
            "return [x, y].length;",
            "return len([x, y])",
        ),
    ] {
        let module = compile(body, in_place_of(id, true)).unwrap_or_else(|e| panic!("{body}: {e}"));
        assert!(module.code.contains(core), "{body}: {}", module.code);
    }
    for name in ["Map", "Set"] {
        let id = format!("global.{name}.new");
        let text = compile(
            &format!("return new {name}(x, y);"),
            in_place_of(&id, false),
        )
        .map(|m| m.code)
        .unwrap_err();
        // J105-LMF3: the host row keeps the core row's `arity`, which refuses a second argument.
        assert!(
            text.contains(&format!("unsupported argument count for new {name}")),
            "{text}"
        );
    }
}

/// J105-LM8c: `BigInt(x)` answers a BigInt, which is the core row's claim; a host's row claims what it says.
#[test]
fn a_hosts_bigint_claims_its_own_answer() {
    let body = "return s + BigInt(x).toString();";
    let core = compile(body, crabpot::Host::default()).unwrap().code;
    assert!(
        core.contains("return _js_add(s, _js_m_toString(_js_bigint(x)))"),
        "{core}"
    );
    let host = compile(body, in_place_of("global.BigInt", false))
        .unwrap()
        .code;
    assert!(
        host.contains(&format!(
            "_js_double_out(_js_add(s, _js_m_toString({HELPER}(x))))"
        )),
        "{host}"
    );
    let text = compile(body, in_place_of("global.BigInt", true))
        .map(|m| m.code)
        .unwrap_err();
    assert!(text.contains("unsupported the host's words"), "{text}");
}

/// The place is the replaced row's: a guard that meets a sibling's without being wider or narrower is refused, and so
/// is a new row beside the core's.
#[test]
fn a_host_row_beside_a_core_row_is_still_a_conflict() {
    let row = |id: &str, when: &str| {
        let text = format!(
            "[[meaning]]\nid = \"{id}\"\njs = \"op:unary-\"\n{when}\nstatus = \"refuse\"\nwhy = \"w\"\noverride = true\nproof = \"p.jsonl\"\n"
        );
        crabpot::Host::parse_named(&text, std::path::Path::new("."), "t.toml", false).map(|_| ())
    };
    row("op.unary-minus", "").unwrap();
    for (id, when, sibling) in [
        (
            "op.unary-minus",
            "when = { operand = \"bigint\" }",
            "op.unary-minus.bigint",
        ),
        ("op.unary-minus.bigint", "", "op.unary-minus"),
        ("h.minus", "", "op.unary-minus"),
    ] {
        let text = row(id, when).unwrap_err();
        assert!(
            text.contains(&format!("row {id} overlaps the core row {sibling} ")),
            "{text}"
        );
    }
}

/// J105-LMX1: `if (typeof x === 'object' && x !== undefined)` gives a `dict` a branch without the test, for the core's
/// answers only: a host's row of `undefined`, or of an operator in the test, is asked for every value.
#[test]
fn a_test_a_dict_decides_asks_a_host_row_of_each_of_its_parts() {
    let split = "if type(x) is dict:";
    for (test, ids) in [
        (
            "typeof x === 'object' && x !== undefined",
            &["global.undefined.value", "op.strict-eq", "op.and"][..],
        ),
        (
            "typeof x !== 'object' || x == null",
            &["op.strict-ne", "op.loose-eq.null", "op.or"],
        ),
        ("!(typeof x === 'object')", &["op.not"]),
    ] {
        let body = format!("if ({test}) {{ return x.k + x.j; }} return x.i + x.k;");
        let core = compile(&body, crabpot::Host::default()).unwrap().code;
        assert!(core.contains(split), "{test}: {core}");
        for id in ids {
            match compile(&body, in_place_of(id, true)) {
                Err(text) => assert!(text.contains("the host's words"), "{id}: {text}"),
                Ok(m) => assert!(!m.code.contains(split), "{test}: {id}: {}", m.code),
            }
            let code = compile(&body, in_place_of(id, false)).unwrap().code;
            assert!(!code.contains(split), "{test}: {id}: {code}");
        }
    }
}

/// Merge of feat/g1 (J105-P1M): an object that a symbol key or `defineProperty` meets is made a `_JsObj` where it is
/// allocated (rule P), and for these three the core's own answer is what is wrapped or re-written: a host's stays its own.
#[test]
fn a_promoted_allocation_leaves_a_host_rows_answer() {
    for (made, core, id) in [
        (
            "Object.fromEntries(x)",
            "_JsObj(_js_object_from_entries(x))",
            "object.fromEntries",
        ),
        (
            "new Object()",
            "_JsObj(_js_ob_object())",
            "global.Object.new",
        ),
        ("Object.create(x)", "_js_ob_create(x, {})", "object.create"),
        (
            "Object.create(null)",
            "_js_ob_null_proto()",
            "object.create",
        ),
    ] {
        let body = format!(
            "const o: any = {made}; Object.defineProperty(o, 'h', {{ value: 1 }}); return o;"
        );
        let written = compile(&body, crabpot::Host::default()).unwrap().code;
        assert!(written.contains(core), "{made}: {written}");
        let text = compile(&body, in_place_of(id, true)).err().unwrap();
        assert!(text.contains("the host's words"), "{made}: {text}");
        let code = compile(&body, in_place_of(id, false)).unwrap().code;
        assert!(code.contains(&format!("o = {HELPER}(")), "{made}: {code}");
    }
}

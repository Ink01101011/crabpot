//! J105-G1CXa (docs/compiler/object-model.md 2.3, rule P.3): only an object literal that can reach a reflective write
//! the lowering does not follow is a `_JsObj`; every other one stays a `dict`, per literal. Each probe under
//! `tests/fixtures/g1cxa/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node
//! on the fixture as written and is never edited. The `q*` probes are the unit's spec examples.
mod b3_support;

use std::process::Command;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        fixture!($name, $ext, [])
    };
    ($name:literal, $ext:literal, [$($other:literal),*]) => {
        (
            $name,
            vec![
                (concat!("src/main.", $ext), include_str!(concat!("fixtures/g1cxa/", $name, ".", $ext))),
                $((concat!("src/", $other), include_str!(concat!("fixtures/g1cxa/", $name, ".", $other))),)*
            ],
            include_str!(concat!("fixtures/g1cxa/", $name, ".node.txt")),
        )
    };
}

type Fixture = (
    &'static str,
    Vec<(&'static str, &'static str)>,
    &'static str,
);

/// A CommonJS probe (its `exports.probe` is no module attribute) runs behind an ES entry.
fn run(name: &str, mut sources: Vec<(&str, &str)>) -> Result<String, String> {
    let mut entry = "main";
    if sources[0].0.ends_with(".cjs") {
        entry = "entry";
        sources.push((
            "src/entry.mjs",
            "import m from './main.cjs';\nexport function probe() { return m.probe(); }\n",
        ));
    }
    b3_support::try_run_entry(&format!("g1cxa-{name}"), &sources, entry, "probe")
}

fn agree(fixtures: Vec<Fixture>) {
    for (name, sources, node) in fixtures {
        match run(name, sources) {
            Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

fn emitted(sources: &[(&str, &str)]) -> Vec<String> {
    crabpot::compile_modules(sources, &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")))
        .into_iter()
        .map(|c| c.code)
        .collect()
}

fn promotes(code: &str) -> bool {
    ["_JsObj(", "_js_ob_build(", "_js_ob_null_proto("]
        .iter()
        .any(|form| code.contains(form))
}

/// Row 1 (K1-K4): in a unit that makes symbols, a computed-key write is a site only when its key may be a symbol and
/// its receiver a plain object.
#[test]
fn keyed_writes_that_are_no_symbol_write() {
    agree(vec![fixture!("k_keys", "mjs")]);
    let unit = |body: &str| {
        let src = format!("const tag = Symbol('t');\nexport {{ tag }};\n{body}\n");
        emitted(&[("src/m.mjs", &src)]).remove(0)
    };
    for body in [
        // K1: a name bound only to strings, whatever the receiver.
        "const a = 'x', b = a; export function f(o) { o[a] = 1; o[b] = 2; return { z: 1 }; }",
        // K2: an array or typed array, also through a chained assignment.
        "const re = tag.re = [], w = new Uint8Array(9); export function f(k) { re[k] = 1; w[k] = 1; return { z: 1 }; }",
        // K3: a numeric key.
        "export function f(o) { let i = 0; o[i++] = 1; o[i + 1] = 2; return { z: 1 }; }",
        "export function f(o, p) { for (const k in p) o[k] = p[k]; return { z: 1 }; }",
    ] {
        let code = unit(body);
        assert!(!promotes(&code), "{body}\n{code}");
    }
    // K4: followed through the chain: that literal alone.
    let code = unit(
        "const box = {}; const t = box.t = {}; export function f(k) { t[k] = 1; return { z: 1 }; }",
    );
    assert!(code.contains("return {\"z\": 1}"), "{code}");
    assert_eq!(code.matches("_JsObj(").count(), 1, "{code}");
    // Still sites: a key that is a symbol on some path, and a parameter.
    for body in [
        "let k = 'x'; export function g() { k = tag; } export function f(o) { o[k] = 1; return { z: 1 }; }",
        "export function f(o, k) { o[k] = 1; return { z: 1 }; }",
    ] {
        let code = unit(body);
        assert!(code.contains("return _JsObj({\"z\": 1})"), "{body}\n{code}");
    }
}

/// Row 1 (V1, V3): an `Object` / `Reflect` value is a site only where it goes somewhere, also when it is read off
/// another object.
#[test]
fn builtin_values_that_go_nowhere() {
    agree(vec![
        fixture!("v_reads", "mjs"),
        fixture!("v_global_routes", "mjs"),
        fixture!("v_global_destructured", "mjs"),
        fixture!("q12_root_object_dp", "cjs"),
        fixture!("q13_globalthis_object_dp", "mjs"),
    ]);
    let idle = "var R = typeof Reflect === 'object' ? Reflect : null;\n\
                var apply = R && typeof R.apply === 'function' ? R.apply : null;\n\
                export function f(o) { return [R.ownKeys(o), apply, globalThis.Object === Object, { z: 1 }]; }\n";
    let code = emitted(&[("src/m.mjs", idle)]).remove(0);
    assert!(!promotes(&code), "{code}");
    for body in [
        "export function f(k) { const R = Reflect; return [R[k], { z: 1 }]; }",
        "export function f() { const R = Reflect; return [R.defineProperty, { z: 1 }]; }",
        "export function f(g) { return [g.Object, { z: 1 }]; }",
        "export function f(g) { const R = g.Reflect; return [R.set, { z: 1 }]; }",
    ] {
        let code = emitted(&[("src/m.mjs", body)]).remove(0);
        assert!(code.contains("_JsObj({\"z\": 1})"), "{body}\n{code}");
    }
    // `globalThis.Reflect` is no member of the runtime's global object yet: loud.
    let (name, sources, node) = fixture!("v_global_reflect_loud", "mjs");
    let stderr = run(name, sources).expect_err(node);
    assert!(stderr.contains("is outside the subset"), "{stderr}");
}

/// Row 1: a unit that names no `Symbol` may still be handed one by its caller, compiled in another unit (events'
/// `emitter.on(sym, f)`): the `Object.create(null)` tables that leave their function take a key given from outside;
/// a table only ever written with strings, and every object literal, stay as they are.
#[test]
fn tables_take_a_symbol_of_another_unit() {
    let store = "export function store() { return { at: Object.create(null), n: { z: 1 } }; }\n\
        export function put(s, k, v) { const at = s.at; at[k] = v; return Reflect.ownKeys(at).length; }\n";
    let code = emitted(&[("src/m.mjs", store)]).remove(0);
    assert!(
        code.contains("{\"at\": _js_ob_null_proto(), \"n\": {\"z\": 1}}"),
        "{code}"
    );
    for body in [
        "export function f(o) { const t = Object.create(null); t.a = 1; o['b'] = 2; return t.a; }",
        "export function store() { const t = Object.create(null); t.a = 1; return t; }",
        "export function f(k, v) { const t = Object.create(null); t.a = v; const o = {}; o.b = k; return t.a; }",
    ] {
        let code = emitted(&[("src/m.mjs", body)]).remove(0);
        assert!(!promotes(&code), "{body}\n{code}");
    }
}

/// Row 2 (E1-E4): a literal that can reach the write answers as Node, however it gets there.
#[test]
fn escaping_literals_are_promoted() {
    agree(vec![
        fixture!("e_loop_instances", "mjs"),
        fixture!("e_sibling_blocks", "mjs"),
        fixture!("e_recursion", "mjs"),
        fixture!("e_closure", "mjs"),
        fixture!("e_stored", "mjs"),
        fixture!("e_this_and_hooks", "mjs"),
        fixture!("e_arguments_spread_rest", "cjs"),
        fixture!("e_control_forms", "mjs"),
        fixture!("e_modules", "mjs", ["lib.mjs"]),
        fixture!("e_modules_cjs", "cjs", ["lib.cjs", "whole.cjs"]),
        fixture!("d_proto_read_back", "mjs"),
    ]);
}

/// Row 2 (D1-D4): a literal that cannot stays a `dict`, with the reads a `dict` has, in a unit on rule P.3.
#[test]
fn literals_that_stay_dicts() {
    agree(vec![fixture!("d_shapes", "mjs")]);
    let promoted = "const O: any = Object;\nexport function useO(): unknown { return O; }\n\
        export function sum(i: number): any { const o: any = { a: i, b: 1 }; return o.a + o.b; }\n\
        export function keys(i: number): number { const o: any = { a: i }; return Object.keys(o).length; }\n\
        function get(p: any): any { return p.a; }\n\
        export function param(i: number): any { return get({ a: i }); }\n\
        export function out(i: number): any { return { a: i }; }\n\
        export function same(o: any): any { const p = { a: 1 }; const q = p; o(q); return 1; }\n";
    let plain = "export function sum(i: number): any { const o: any = { a: i }; return o.a; }\n";
    let code = emitted(&[("src/plain.ts", plain), ("src/promoted.ts", promoted)]);
    assert!(!promotes(&code[0]), "{}", code[0]);
    let code = &code[1];
    assert!(code.contains("o = {\"a\": i, \"b\": 1}"), "{code}");
    assert!(
        code.contains("(o[\"a\"] if \"a\" in o else _JS_UNDEFINED)"),
        "{code}"
    );
    assert!(code.contains("o = {\"a\": i}"), "{code}");
    assert!(code.contains("_get({\"a\": i})"), "{code}");
    assert!(code.contains("return _JsObj({\"a\": i})"), "{code}");
    assert!(code.contains("p = _JsObj({\"a\": 1})"), "{code}");
}

/// Row 3 (M3): `new Object()` and `Object.fromEntries(...)` are allocation sites, followed (P.2) and not (P.3).
#[test]
fn allocation_sites_that_are_no_literal() {
    agree(vec![
        fixture!("m_allocations", "mjs"),
        fixture!("q07_dp_value_on_new_object", "mjs"),
        fixture!("q26_p3_param_new_object", "mjs"),
        fixture!("q04_dp_on_from_entries", "mjs"),
        fixture!("q06_dp_value_on_from_entries", "mjs"),
        fixture!("q27_p3_param_from_entries", "mjs"),
    ]);
}

/// Row 4: a number or string literal compared with `undefined` or `null` compiles to its answer: Python prints a
/// SyntaxWarning on stderr for `1 is _JS_UNDEFINED`.
#[test]
fn a_literal_against_undefined_makes_no_python_warning() {
    let fixture = fixture!("w_undefined_literal", "mjs");
    let code = emitted(&fixture.1).remove(0);
    agree(vec![fixture]);
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let done = Command::new(python)
        .args([
            "-W",
            "error",
            "-c",
            "import sys; compile(sys.argv[1], 'm', 'exec')",
        ])
        .arg(&code)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{stderr}\n{code}");
}

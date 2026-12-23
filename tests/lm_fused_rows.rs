//! J105-LM9 (M30, M20; owner question Q-LP-2 = A): a fused builtin phrase is recognised by the lowering and keyed by
//! the rows of the dictionary it is made of. The compiled text is the same as before, so what is proven here is that
//! the ROW decides: a site records its row, a row whose `py` changes changes the output, and a phrase whose row no
//! longer takes its argument count is not fused.

mod lm_support;

use lm_support::{compile, options, row_decides};

/// `body` is written `py` and records `id`; when the row's `arity` no longer takes the site, the site is
/// refused in the row's phrase, `js`.
fn row_gates(body: &str, id: &str, py: &str, (arity, other): (&str, &str), js: &str) {
    let (code, ids) = compile(body, &[]).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(code.contains(py), "{body}: no {py} in {code}");
    assert!(ids.iter().any(|i| i == id), "{body}: {ids:?}");
    let text = compile(body, &[(id, arity, other)]).unwrap_err();
    let refusal = format!("unsupported argument count for {js}: ");
    assert!(text.contains(&refusal), "{body}: no {refusal} in {text}");
}

/// `Array(n)` and `new Array(n)`: the helper is the row's.
#[test]
fn an_array_of_a_length_is_its_row() {
    for (body, id) in [
        ("Array(x)", "global.Array.call.one"),
        ("new Array(x)", "global.Array.new.one"),
    ] {
        row_decides(
            body,
            id,
            "return _js_array_holey(x)",
            "_js_array_holey",
            "_js_freeze",
            "return _js_freeze(x)",
        );
    }
}

/// `Array(n).fill(v)`: the row of `.fill` over the row of the array of a length.
#[test]
fn a_filled_array_is_fused_where_both_rows_answer() {
    let py = "_js_array_filled(x, y)";
    for (body, array) in [
        ("Array(x).fill(y)", "global.Array.call.one"),
        ("new Array(x).fill(y)", "global.Array.new.one"),
    ] {
        let fill = "method.fill";
        row_gates(
            body,
            fill,
            py,
            ("arity   = [0, 3]", "arity   = [2, 3]"),
            ".fill",
        );
        let edit = (array, "id      = ", "id      = \"global.Array.other\" # ");
        let (code, _) = compile(body, &[edit]).unwrap();
        assert!(!code.contains("_js_array_filled("), "{code}");
    }
}

/// `Object.prototype.hasOwnProperty.call(o, k)`, `k` a proven string or number: `Object.hasOwn`'s row. Any other `k`
/// is converted before `o`: `_js_has_own`, which no row names.
#[test]
fn has_own_property_call_is_the_has_own_row() {
    for key in ["'a'", "1"] {
        let body = format!("Object.prototype.hasOwnProperty.call(x, {key})");
        row_decides(
            &body,
            "object.hasOwn",
            "_js_object_has_own(x, ",
            "_js_object_has_own",
            "_js_get",
            "_js_get(x, ",
        );
    }
    let (code, ids) = compile("Object.prototype.hasOwnProperty.call(x, y)", &[]).unwrap();
    assert!(code.contains("return _js_has_own(x, y)"), "{code}");
    assert!(ids.is_empty(), "{ids:?}");
}

/// `Object.hasOwn(o, k) ? o[k] : undefined`: one read, where the row of the test answers.
#[test]
fn an_own_read_is_fused_where_the_has_own_row_answers() {
    row_gates(
        "Object.hasOwn(x, y) ? x[y] : undefined",
        "object.hasOwn",
        "_js_own_get(x, y)",
        ("arity   = [2, 2]", "arity   = [3, 3]"),
        "Object.hasOwn",
    );
}

/// `new Map(Object.entries(x))`, written out or through a module `const` arrow.
#[test]
fn a_map_of_entries_is_fused_where_the_entries_row_answers() {
    row_gates(
        "new Map(Object.entries(x))",
        "object.entries",
        "_js_map_entries(x)",
        ("arity   = [1, 1]", "arity   = [2, 2]"),
        "Object.entries",
    );
}

const SORT_HOST: &str = r#"
adapter_source = "adapters.py"

[[adapter]]
module = "src/helpers.ts"
name = "cmp"
py_name = "cmp"
kind = "function"
contract = "compare-codepoints"
why = "code-point order"
"#;

/// `Object.keys(o).sort(cmp)`, `cmp` an adapter that promises code-point order: the source of the sort is the call
/// the `object.keys` row wrote, whatever its helper.
#[test]
fn the_keys_source_is_the_keys_row() {
    let src = "import { cmp } from './helpers.js';\nexport function f(x: any): unknown {\n  return Object.keys(x).sort(cmp);\n}\n";
    let dir = std::env::temp_dir().join(format!("crabpot-lm-fused-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("adapters.py"),
        "def cmp(a, b, *_):\n    return 0\n",
    )
    .unwrap();
    for edits in [
        &[][..],
        &[("object.keys", "_js_object_keys", "_js_object_values")][..],
    ] {
        let host = crabpot::Host::parse(SORT_HOST, &dir).unwrap();
        let modules =
            crabpot::compile_modules(&[("src/a.ts", src)], &options(host, edits)).unwrap();
        let code = &modules[0].code;
        assert!(code.contains("return _js_sorted_keys(x, cmp)"), "{code}");
        assert_eq!(modules[0].selected_rows[0].2, "object.keys");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `Atomics.wait` on a fresh buffer: the row's helper with the timeout alone; any other wait is refused in the words
/// of the `atomics.wait` row, a spread timeout included.
#[test]
fn a_sleep_is_its_row() {
    let fresh = "new Int32Array(new SharedArrayBuffer(4))";
    row_decides(
        &format!("Atomics.wait({fresh}, 0, 0, x)"),
        "atomics.wait.sleep",
        "return _js_sleep_ms(x)",
        "_js_sleep_ms",
        "_js_json_stringify",
        "return _js_json_stringify(x)",
    );
    let why = "Atomics.wait other than a sleep on a fresh buffer";
    for args in [
        "x, 0, 0, y".to_string(),
        format!("{fresh}, 0, 0"),
        format!("{fresh}, 0, 1, x"),
        format!("{fresh}, 0, 0, ...x"),
    ] {
        let body = format!("(Atomics as any).wait({args})");
        for (edits, words) in [
            (&[][..], why),
            (
                &[("atomics.wait", why, "the row's own words")][..],
                "the row's own words",
            ),
        ] {
            let text = compile(&body, edits).unwrap_err();
            assert_eq!(text, format!("src/a.ts:2:10: unsupported {words}: {body}"));
        }
    }
}

/// J105-LM9b: the buffer is the globals' own. Node throws a TypeError where a class, a local, a parameter, a function,
/// a caught value or an import of the name makes the array or its buffer (`Atomics.wait` takes the builtin's alone).
#[test]
fn a_sleep_is_on_the_builtin_buffer() {
    let wait = "Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 1)";
    let class = |name: &str| format!("class {name} {{\n  constructor(v: any) {{}}\n}}\n");
    let f = |params: &str, body: &str| {
        format!("export function f({params}): unknown {{\n  {body}\n}}\n")
    };
    let compile = |src: &str| {
        crabpot::compile_modules(
            &[
                (
                    "src/b.ts",
                    "export class Int32Array {\n  constructor(v: any) {}\n}\n",
                ),
                ("src/a.ts", src),
            ],
            &options(crabpot::Host::default(), &[]),
        )
    };
    let returned = f("x: any", &format!("return {wait};"));
    let global = compile(&returned).unwrap();
    let code = &global
        .iter()
        .find(|m| m.code.contains("def f("))
        .unwrap()
        .code;
    assert!(code.contains("return _js_sleep_ms(1)"), "{code}");
    let why = "unsupported Atomics.wait other than a sleep on a fresh buffer: ";
    for src in [
        class("Int32Array") + &returned,
        class("SharedArrayBuffer") + &returned,
        format!("import {{ Int32Array }} from './b.js';\n{returned}"),
        f("Int32Array: any", &format!("return {wait};")),
        f("SharedArrayBuffer: any", &format!("return {wait};")),
        f(
            "x: any",
            &format!("const Int32Array: any = x; return {wait};"),
        ),
        f(
            "x: any",
            &format!("try {{ return x(); }} catch (Int32Array: any) {{ return {wait}; }}"),
        ),
        format!("function Int32Array(v: any): void {{}}\n{returned}"),
    ] {
        let text = compile(&src).map(|_| src.clone()).unwrap_err().join("\n");
        assert!(text.contains(why), "{src}{text}");
    }
}

/// `Math.max` / `Math.min` of a spread: the helper is the row's (it was before J105-LM9 too).
#[test]
fn an_extreme_of_a_spread_is_its_row() {
    for (name, helper) in [("max", "_js_max"), ("min", "_js_min")] {
        row_decides(
            &format!("Math.{name}(y, ...x)"),
            &format!("math.{name}"),
            &format!("{helper}(y, *_js_spread_args(x, "),
            helper,
            "_js_abs",
            "_js_abs(y, *_js_spread_args(x, ",
        );
    }
}

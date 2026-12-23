//! J105-LM9b (M16; owner question Q-LP-2 = A): the callback forms the lowering recognises by their shape (the inline
//! `every` / `some` / `map` / `filter`, the sort comparators, `reduce`) are keyed by the core row of their method. The
//! compiled text is the same as before, so what is proven here is that the ROW decides: with another row in the core
//! row's place the form is not fused, and what the site claims of its answer is the row's `returns`.

mod lm_support;

use lm_support::{compile, options, row_decides};

/// The edit that puts another row, equal but for its id, in the place of the core row `id`.
fn other(id: &str) -> [(&str, &'static str, &'static str); 1] {
    [(id, "id      = \"", "id      = \"other.")]
}

/// `body` is written with `fused` and records `id`; under another row it is written with `general` instead.
fn fuses(body: &str, id: &str, fused: &str, general: &str) {
    let (code, ids) = compile(body, &[]).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(code.contains(fused), "{body}: no {fused} in {code}");
    assert!(ids.iter().any(|i| i == id), "{body}: {ids:?}");
    let (code, _) = compile(body, &other(id)).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(!code.contains(fused), "{body}: {fused} in {code}");
    assert!(code.contains(general), "{body}: no {general} in {code}");
}

/// The inline comprehension of `every`, `some`, `map` and `filter`.
#[test]
fn an_inline_callback_is_fused_where_its_row_answers() {
    for (name, fused) in [
        ("every", "return all("),
        ("some", "return any("),
        ("map", "_js_bounded_map("),
        ("filter", "in _js_bounded("),
    ] {
        let body = format!("x.{name}((v: any) => v > y)");
        let (id, general) = (format!("method.{name}"), format!("return _js_m_{name}(x, "));
        fuses(&body, &id, fused, &general);
    }
}

/// The shape checks of `every`: the row of `.every`, and for the integers the row of `Number.isInteger` too.
#[test]
fn a_shape_check_is_fused_where_its_rows_answer() {
    let integers = "x.every((v: any) => Number.isInteger(v))";
    let strings = "x.every((v: any) => typeof v === 'string')";
    let general = "return _js_m_every(x, ";
    fuses(integers, "method.every", "_js_every_integer(x)", general);
    fuses(strings, "method.every", "_js_every_string(x)", general);
    fuses(
        integers,
        "number.isInteger",
        "_js_every_integer(x)",
        "return all(",
    );
}

/// What the site claims of its answer is the row's `returns`: a boolean needs no `_js_truthy`.
#[test]
fn an_inline_callback_claims_what_its_row_returns() {
    for (test, id, py) in [
        ("x.every((v: any) => v)", "method.every", "all("),
        ("x.some((v: any) => v)", "method.some", "any("),
        (
            "x.every((v: any) => Number.isInteger(v))",
            "method.every",
            "_js_every_integer(",
        ),
    ] {
        row_decides(
            &format!("{test} ? 1 : 2"),
            id,
            &format!("if {py}"),
            "returns = \"boolean\"",
            "returns = \"any\"",
            &format!("if _js_truthy({py}"),
        );
    }
}

/// The comparators the lowering reads: a Float64Array's keys, one key, the item itself, several keys.
#[test]
fn a_comparator_is_fused_where_the_sort_row_answers() {
    for (cmp, fused) in [
        ("(a: any, b: any) => a - b", "_js_sort_num("),
        ("(a: any, b: any) => b.k - a.k", "_js_sort_keyed("),
        (
            "(a: any, b: any) => a.k - b.k || a.j - b.j",
            "_js_sort_lex(",
        ),
    ] {
        let body = format!("x.sort({cmp})");
        fuses(&body, "method.sort", fused, "return _js_m_sort(x, ");
    }
    let src = "export function f(x: any, n: number): unknown {\n  const t = new Float64Array(n);\n  return x.sort((a: number, b: number) => t[b]! - t[a]! || a - b);\n}\n";
    decides(
        crabpot::Host::default(),
        src,
        "_js_sort_by_f64(x, t, True, ",
        "_js_m_sort(x, ",
    );
}

/// `src` is written with `fused`, and with `general` instead under another `.sort` row.
fn decides(host: crabpot::Host, src: &str, fused: &str, general: &str) {
    let code = |edits: &[(&str, &str, &str)]| {
        crabpot::compile_modules(&[("src/a.ts", src)], &options(host.clone(), edits)).unwrap()[0]
            .code
            .clone()
    };
    let (core, edited) = (code(&[]), code(&other("method.sort")));
    assert!(core.contains(fused), "{core}");
    assert!(!edited.contains(fused), "{edited}");
    assert!(edited.contains(general), "{edited}");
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

/// `[...new Set(xs)].sort(cmp)` and `Object.keys(o).sort(cmp)`, `cmp` an adapter that promises code-point order. Under
/// another row the adapter is still handed over as it is.
#[test]
fn a_code_point_sort_is_fused_where_the_sort_row_answers() {
    let dir = std::env::temp_dir().join(format!("crabpot-lm-callback-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("adapters.py"),
        "def cmp(a, b, *_):\n    return 0\n",
    )
    .unwrap();
    for (source, fused, general) in [
        (
            "[...new Set(x)]",
            "_js_sort_unique(x, cmp)",
            "_js_m_sort([*",
        ),
        (
            "Object.keys(x)",
            "_js_sorted_keys(x, cmp)",
            "_js_m_sort(_js_object_keys(x), cmp)",
        ),
    ] {
        let src = format!(
            "import {{ cmp }} from './helpers.js';\nexport function f(x: any): unknown {{\n  return {source}.sort(cmp);\n}}\n"
        );
        let host = crabpot::Host::parse(SORT_HOST, &dir).unwrap();
        decides(host, &src, fused, general);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `xs.reduce((a, b) => a + b)`: the answer is made an int-when-exact once, where the core row answers; under another
/// row each step is.
#[test]
fn a_sum_is_wrapped_once_where_the_reduce_row_answers() {
    fuses(
        "x.reduce((a: number, v: number) => a + v * 0.5, 0)",
        "method.reduce",
        "return _js_double_out(_js_m_reduce(x, ",
        "return _js_m_reduce(x, ",
    );
}

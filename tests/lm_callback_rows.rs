//! J105-LM9b (M16; owner question Q-LP-2 = A): the callback forms the lowering recognises by their shape (the inline
//! `every` / `some` / `map` / `filter`, the sort comparators, `reduce`) are keyed by the core row of their method. The
//! compiled text is the same as before, so what is proven here is that the ROW decides: with another row in the core
//! row's place the form is not fused, and what the site claims of its answer is the row's `returns`.

mod lm_support;

use lm_support::{compile, row_decides};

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

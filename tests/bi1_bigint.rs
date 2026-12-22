//! J105-BI1: the BigInt value model (docs/compiler/bigint.md). Each fixture under
//! `tests/fixtures/bi1/` returns a text from `probe()`; the `.node.txt` beside it is Node
//! v26.13.0's answer (the fixture run as written).
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

macro_rules! node_case {
    ($test:ident, $name:literal, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/bi1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/bi1/", $file, ".node.txt"));
            let got = b3_support::run($name, &[(concat!("src/", $file, ".ts"), src)], $file);
            assert_eq!(got, node);
        }
    };
}

// `**` with an operand proven a BigInt: exact, Node's RangeErrors, the mixing TypeError.
node_case!(bigint_exponent_answers_as_node, "bi1-t01", "t01_pow");
// Decimal text past Python's 4,300-digit `int` / `str` limit, both ways, and `Number()` of it.
node_case!(
    bigint_long_decimal_text_answers_as_node,
    "bi1-t02",
    "t02_long_text"
);
// `<` and friends between a BigInt and a string (StringToBigInt, undefined where it is none).
node_case!(
    bigint_compared_with_a_string_answers_as_node,
    "bi1-t03",
    "t03_compare"
);
// `BigInt` read as a value, `BigInt.prototype`, `BigInt.asIntN` / `asUintN`.
node_case!(
    bigint_global_value_and_static_methods_answer_as_node,
    "bi1-t04",
    "t04_value"
);
// `valueOf`, `toLocaleString`, `JSON.stringify`, `~` and the bitwise operators through ToNumeric.
node_case!(
    bigint_methods_and_bitwise_answer_as_node,
    "bi1-t05",
    "t05_methods"
);
// DataView's BigInt64 / BigUint64 getters and setters.
node_case!(
    dataview_bigint_elements_answer_as_node,
    "bi1-t06",
    "t06_dataview"
);

// J105-BIX (B1): a BigInt against an object whose primitive is a string, V8's ToNumber reading.
node_case!(
    bigint_compared_with_a_string_object_answers_as_node,
    "bix-t07",
    "t07_object_compare"
);
// J105-BIX (M1): a BigInt as an array or string index.
node_case!(bigint_index_answers_as_node, "bix-t08", "t08_index");
// J105-BIX (M2): a sort comparator's answer through ToNumber (a BigInt is the TypeError).
node_case!(sort_comparator_answer_is_to_number, "bix-t09", "t09_sort");
// J105-BIX (M3): huge values in every radix, and the exponent past V8's limit refused up front.
node_case!(
    huge_bigint_text_and_pow_answer_as_node,
    "bix-t10",
    "t10_huge"
);
// J105-BIX (m2): ToBigInt of a Symbol is V8's TypeError with the Symbol's text.
node_case!(symbol_to_bigint_answers_as_node, "bix-t11", "t11_texts");

/// J105-BIX (m1): `toFixed` on a BigInt is Node's `<source text> is not a function`, which the
/// runtime cannot word: a named refusal, not another TypeError's text.
#[test]
fn number_method_on_a_bigint_is_loud() {
    let src = "export function probe(): string {\n  try {\n    return (1n as any).toFixed(2);\n  } catch (e) {\n    return String(e);\n  }\n}\n";
    let err = b3_support::try_run("bix-tofixed", &[("src/app.ts", src)], "app")
        .expect_err("a BigInt's toFixed must not answer");
    assert!(
        err.contains(".toFixed() on _JsBigInt is outside the subset"),
        "{err}"
    );
}

/// `**` of a proven BigInt is `_js_pow`, and its answer is proven a BigInt (the next `+` is inline).
#[test]
fn bigint_exponent_writes_js_pow() {
    let c = code("export function f(): bigint {\n  const p = 2n ** 3n;\n  return p + 1n;\n}\n");
    assert!(c.contains("_js_pow(_JsBigInt(2), _JsBigInt(3))"), "{c}");
    assert!(c.contains("_JsBigInt(p.value + 1)"), "{c}");
}

/// J105-BIX (owner ruling 2026-12-22, lifts J87-3): a number `**` is `_js_pow` (V8's `math::pow`
/// bit for bit), as `**=` is; two integer literals with an exact answer still fold.
#[test]
fn number_exponent_is_js_pow() {
    let c = code(
        "export function f(a: number, b: number): number {\n  let c = a;\n  c **= b;\n  return a ** b + c + 2 ** 10;\n}\n",
    );
    assert!(c.contains("_js_pow(a, b)"), "{c}");
    assert!(c.contains("1024"), "{c}");
    assert!(!c.contains("_js_pow(2, 10)"), "{c}");
}

// J105-BIX: `**` of operands not proven numbers or BigInts, through `_js_pow`, as Node answers.
node_case!(
    exponent_of_any_operands_answers_as_node,
    "bix-t12",
    "t12_pow_any"
);

/// `BigInt` read as a value is the runtime's one `_JS_BIGINT_FN`; a call stays `_js_bigint`.
#[test]
fn bigint_global_value_is_one_object() {
    let c =
        code("export function f(): unknown {\n  const B = BigInt;\n  return [B, BigInt(1)];\n}\n");
    assert!(c.contains("_JS_BIGINT_FN"), "{c}");
    assert!(!c.contains("_js_bigint(_JS_BIGINT_FN"), "{c}");
}

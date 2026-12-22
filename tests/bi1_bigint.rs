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

/// `**` of a proven BigInt is `_js_pow`, and its answer is proven a BigInt (the next `+` is inline).
#[test]
fn bigint_exponent_writes_js_pow() {
    let c = code("export function f(): bigint {\n  const p = 2n ** 3n;\n  return p + 1n;\n}\n");
    assert!(c.contains("_js_pow(_JsBigInt(2), _JsBigInt(3))"), "{c}");
    assert!(c.contains("_JsBigInt(p.value + 1)"), "{c}");
}

/// A number `**` stays refused (J87-3: V8's pow and CPython's part in the last bit).
#[test]
fn number_exponent_stays_refused() {
    b3_support::refused(
        &[("src/app.ts", "export function f(a: number, b: number): number {\n  return a ** b;\n}\n")],
        "operator ** other than of two integer literals",
    );
}

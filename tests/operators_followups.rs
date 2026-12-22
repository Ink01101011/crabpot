//! J105-OPX: follow-ups of job OP's review (J105-OPR). Each fixture under `tests/fixtures/opx/`
//! returns a text from `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the fixture
//! run as written).
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

const SUB: &str = include_str!("fixtures/opx/t01_sub.ts");
const SUB_NODE: &str = include_str!("fixtures/opx/t01_sub.node.txt");

/// M1: `o.k -= v` and `o[k] -= v`, as a statement and as a value, answer as Node for a string, null,
/// undefined, an array, a boolean, two BigInts and a mix (the catchable TypeError); the key is
/// evaluated once.
#[test]
fn member_subtraction_answers_as_node() {
    let got = b3_support::run("opx-t01", &[("src/t01.ts", SUB)], "t01");
    assert_eq!(got, SUB_NODE);
}

/// M1: a member's `-=` goes through `_js_sub`; a proven-number `-` elsewhere keeps its text.
#[test]
fn member_subtraction_writes_js_sub() {
    let c = code(
        "export function a(o: Record<string, number>, xs: number[], i: number, n: number, m: number): number {\n  o.k -= 1;\n  xs[i] -= 2;\n  const v = (o.k -= n);\n  return v + (n - m);\n}\n",
    );
    has_line(&c, "    _js_put(o, \"k\", _js_sub(_js_get(o, \"k\"), 1))");
    has_line(&c, "    _js_put(xs, i, _js_sub(_js_get(xs, i), 2))");
    assert!(
        c.contains("_js_set(o, \"k\", _js_sub(_js_get(o, \"k\"), n))"),
        "{c}"
    );
    assert!(c.contains("n - m"), "{c}");
}

const BIG_EQ: &str = include_str!("fixtures/opx/t02_big_eq_long.ts");
const BIG_EQ_NODE: &str = include_str!("fixtures/opx/t02_big_eq_long.node.txt");

/// M2: a BigInt against a decimal string of more than 4,300 digits (Python's int-string limit)
/// answers as Node, without `int()`.
#[test]
fn bigint_against_a_long_decimal_string_answers_as_node() {
    let got = b3_support::run("opx-t02", &[("src/t02.ts", BIG_EQ)], "t02");
    assert_eq!(got, BIG_EQ_NODE);
}

const BIG_BITWISE: &str = include_str!("fixtures/opx/t03_big_bitwise.ts");
const BIG_BITWISE_NODE: &str = include_str!("fixtures/opx/t03_big_bitwise.node.txt");

/// M3: `& | ^ << >> >>>` (and their compound forms) and `++` / `--` on an unproven BigInt answer as
/// Node: two BigInts exactly, a mix and `>>>` the catchable TypeError; numbers are as before.
#[test]
fn bigint_bitwise_and_update_answer_as_node() {
    let got = b3_support::run("opx-t03", &[("src/t03.ts", BIG_BITWISE)], "t03");
    assert_eq!(got, BIG_BITWISE_NODE);
}

const PUT_ERRORS: &str = include_str!("fixtures/opx/t04_put_errors.ts");
const PUT_ERRORS_NODE: &str = include_str!("fixtures/opx/t04_put_errors.node.txt");

/// M4: a write through a string, a primitive, null / undefined or a Map's / Set's `size`, as a
/// statement and as a value, throws Node's catchable TypeError with Node's sentence.
#[test]
fn writes_that_js_rejects_throw_a_catchable_type_error() {
    let got = b3_support::run("opx-t04", &[("src/t04.ts", PUT_ERRORS)], "t04");
    assert_eq!(got, PUT_ERRORS_NODE);
}

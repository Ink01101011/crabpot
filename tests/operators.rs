//! J105-OP1: operators as rows of the meaning dictionary (`dictionary/ecma/operator.toml`,
//! docs/compiler/dictionary.md 2.2 `op:`, 2.3 `binop`). Each fixture under `tests/fixtures/op1/`
//! returns a JSON text from `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the
//! fixture run as written). The compiled-text tests pin what each row writes.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

const LOOSE_EQ: &str = include_str!("fixtures/op1/t01_loose_eq.ts");
const LOOSE_EQ_NODE: &str = include_str!("fixtures/op1/t01_loose_eq.node.txt");

/// `==` and `!=` answer as Node: null and undefined, number against string and boolean, BigInt
/// against number and string, objects through ToPrimitive (a class's `valueOf`) and by identity.
#[test]
fn loose_equality_answers_as_node() {
    let got = b3_support::run("op1-t01", &[("src/t01.ts", LOOSE_EQ)], "t01");
    assert_eq!(got, LOOSE_EQ_NODE);
}

/// Two proven strings, numbers or booleans compare natively (the `binop` rows); anything else
/// through `_js_loose_eq` / `_js_loose_ne`; `== null` keeps its text.
#[test]
fn loose_equality_writes_binop_rows_helpers_and_the_null_test() {
    let c = code(
        "export function a(s: string, t: string, n: number, m: number, b: boolean, c: boolean): boolean[] {\n  return [s == t, n != m, b == c];\n}\nexport function b(x: unknown, y: unknown): boolean[] {\n  return [x == y, x != y, x == null, null != x];\n}\n",
    );
    has_line(&c, "    return [s == t, n != m, b == c]");
    has_line(
        &c,
        "    return [_js_loose_eq(x, y), _js_loose_ne(x, y), _js_is_nullish(x), not _js_is_nullish(x)]",
    );
}

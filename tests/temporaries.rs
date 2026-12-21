//! J105-OP2: assignments that need temporaries (`src/lower/temps.rs`). Each fixture under
//! `tests/fixtures/op2/` returns a JSON text from `probe()`; the `.node.txt` beside it is Node
//! v26.13.0's answer (the fixture run as written). The compiled-text tests pin the lowering, and
//! the refusal tests what stays refused.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

/// TS's non-null `!` on a member target is erased, for every assignment kind; a name under `!`
/// stays refused.
#[test]
fn non_null_member_targets() {
    let c = code(
        "export function a(o: Record<string, number>, xs: number[], i: number, phase: string | undefined): void {\n  o[\"k\"]! += 1;\n  o.j! = 2;\n  xs[i]!++;\n  o[phase!]! -= 1;\n}\n",
    );
    has_line(&c, "    _js_put(o, \"k\", _js_add(_js_get(o, \"k\"), 1))");
    has_line(&c, "    _js_put(o, \"j\", 2)");
    has_line(&c, "    _js_update_at(xs, i, 1, False)");
    has_line(
        &c,
        "    _js_put(o, phase, _js_num(_js_num(_js_get(o, phase)) - 1))",
    );
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(x: number | undefined): number {\n  x! = 3;\n  return x;\n}\n",
        )],
        "assignment target: x!",
    );
}

const COMPOUND: &str = include_str!("fixtures/op2/t01_compound.ts");
const COMPOUND_NODE: &str = include_str!("fixtures/op2/t01_compound.node.txt");

/// Every compound operator answers as Node: `%` takes the dividend's sign, `/` by zero, `**` with
/// NaN, -0 and overflow, int32/uint32 wrapping of the shifts and bitwise operators, BigInts and
/// their RangeErrors; a member's receiver and key evaluated once, before the right side.
#[test]
fn compound_assignment_answers_as_node() {
    let got = b3_support::run("op2-t01", &[("src/t01.ts", COMPOUND)], "t01");
    assert_eq!(got, COMPOUND_NODE);
}

/// `o.k op= v` / `o[k] op= v` with any receiver and key: a temporary for each that is not a name
/// or a literal, then one `_js_put` of the operator's helper.
#[test]
fn compound_assignment_holds_receiver_and_key() {
    let c = code(
        "export function a(o: Record<string, number>, f: () => Record<string, number>, k: () => string, n: number): void {\n  o[k()] %= n;\n  f().x **= 2;\n  o.y >>>= 1;\n  n |= 0;\n}\n",
    );
    has_line(&c, "    _js_t3 = k()");
    has_line(&c, "    _js_put(o, _js_t3, _js_mod(_js_get(o, _js_t3), n))");
    has_line(&c, "    _js_t4 = f()");
    has_line(
        &c,
        "    _js_put(_js_t4, \"x\", _js_pow(_js_get(_js_t4, \"x\"), 2))",
    );
    has_line(&c, "    _js_put(o, \"y\", _js_ushr(_js_get(o, \"y\"), 1))");
    has_line(&c, "    n = _js_bor(n, 0)");
}

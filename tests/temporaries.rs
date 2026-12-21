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

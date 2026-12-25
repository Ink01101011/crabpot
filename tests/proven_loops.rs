//! Proven shapes for JSON-derived arrays (docs/compiler/subset.md): a counted loop may stride
//! (`j += S`), read `x[j + c]`, read an array only as a value (bounds-checked, never
//! number-checked) and hold a counted loop of its own; the guard made once before the loop is what
//! proves every read in range and every operand a number, so a value that fails it takes the general
//! loop. The answers are what Node v26.13.0 printed for `tests/fixtures/strided_loops.ts`
//! (`probe()` and `fuzz(3000)`, in `strided_loops.node.txt`).

mod node_probe;
use node_probe::{PROBE_AND_FUZZ, compile, mutated, run};

const SOURCE: &str = include_str!("fixtures/strided_loops.ts");
const NODE: &str = include_str!("fixtures/strided_loops.node.txt");

#[test]
fn strided_loops_are_taken_and_answer_like_node() {
    let code = compile("m", SOURCE).code;
    for taken in [
        // the stride from a module `const`, the last group in range, elements checked once
        "(m <= j or j + (m - 1 - j) // 5 * 5 + 4 < len(seg)) and _js_doubles(seg, j, len(seg))",
        "for j in range(j, m, 5):",
        "(m <= j or j + (m - 1 - j) // 3 * 3 + 2 < len(xs)) and _js_doubles(xs, j, len(xs))",
        // read only as values: bounds alone
        "type(vals) is list and (m <= j or j + (m - 1 - j) // 2 * 2 + 1 < len(vals))",
        "m <= len(xs) and _js_doubles(xs, j, m)",
        // the nested run, proven again inside the copy
        "for i in range(i, end):",
    ] {
        assert!(code.contains(taken), "`{taken}` missing in:\n{code}");
    }
    assert!(
        !code.contains("_js_doubles(keys") && !code.contains("_js_doubles(vals"),
        "{code}"
    );
    let runtime = crabpot::runtime_single();
    assert_eq!(
        run("strided", runtime, &code, PROBE_AND_FUZZ),
        NODE.trim_end()
    );
    // Each half of the guard matters: without the number check, or without the last read's bound,
    // the copy answers something else.
    for (test, from, to) in [
        ("strided-doubles", " and _js_doubles(xs, j, len(xs))", ""),
        (
            "strided-bound",
            " and (m <= j or j + (m - 1 - j) // 3 * 3 + 2 < len(xs))",
            "",
        ),
    ] {
        let mutant = mutated(&code, from, to);
        assert_ne!(
            run(test, runtime, &mutant, PROBE_AND_FUZZ),
            NODE.trim_end(),
            "{test}"
        );
    }
}

#[test]
fn only_the_proven_shape_is_copied() {
    let head = "const S = 2;\nlet L = 2;\nfunction g(x: number): number {\n  return x;\n}\nexport function f(xs: number[], k: number, out: unknown[]): unknown {\n  const m = xs.length;\n  const acc: unknown[] = [];\n  for (let j = 0; j < m; ";
    let function = |update: &str, body: &str| {
        let source = format!("{head}{update}) {{\n    {body}\n  }}\n  return acc;\n}}\n");
        compile("m", &source).code
    };
    for (update, body) in [
        // a stride that is a parameter, a module `let`, a fraction, zero
        ("j += k", "acc.push([xs[j]! + 1]);"),
        ("j += L", "acc.push([xs[j]! + 1]);"),
        ("j += 1.5", "acc.push([xs[j]! + 1]);"),
        ("j += 0", "acc.push([xs[j]! + 1]);"),
        // a read before the variable, or at an offset that is no constant
        ("j += S", "acc.push([xs[j - 1]! + 1]);"),
        ("j += S", "acc.push([xs[j + k]! + 1]);"),
        // a call of compiled code, a computed throw, a spread, a push onto a parameter, a nested
        // loop that is not counted
        ("j += S", "acc.push([g(xs[j]!)]);"),
        ("j += S", "if (xs[j]! < 0) throw new Error(String(j));"),
        ("j += S", "acc.push([...xs]);"),
        ("j += S", "out.push(xs[j]);"),
        ("j += S", "for (const x of xs) acc.push([x + xs[j]!]);"),
    ] {
        let code = function(update, body);
        assert!(!code.contains(" in range("), "{update} / {body}:\n{code}");
    }
    // An element that reaches an operand through a `let`, or is returned, is checked a number.
    for body in [
        "let v = xs[j]; v = v + 1; acc.push([v]);",
        "return xs[j];",
        "const v = xs[j]; const w = v; acc.push([w]);",
    ] {
        let code = function("j += S", body);
        assert!(
            code.contains(" in range(j, m, 2):") && code.contains("_js_doubles(xs, j, len(xs))"),
            "{body}:\n{code}"
        );
    }
}

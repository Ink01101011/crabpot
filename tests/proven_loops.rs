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

const INTS: &str = include_str!("fixtures/int_loops.ts");
const INTS_NODE: &str = include_str!("fixtures/int_loops.node.txt");

/// J105-PT4: a counted loop over bytes or code units that computes with whole numbers alone is Python's own operators
/// under one guard. The answers are Node v26.13.0's for `tests/fixtures/int_loops.ts` (`probe()`: arrays, strings,
/// numbers and other typed arrays behind the annotation, a write between two loops, recursion, a closure; and
/// `fuzz(3000)`).
#[test]
fn loops_over_bytes_and_units_are_plain_python_and_answer_like_node() {
    let code = compile("m", INTS).code;
    for taken in [
        // sums: any whole number that leaves room for 2^32 terms
        "type(n) is int and -2251799813685248 <= n <= 2251799813685248 and len(_js_view0) <= 4294967296:",
        "            n = n + _js_view0[i]\n",
        "            h = (h * 31 + _js_view2[i]) % 65521\n",
        "            h = h * 31 + _js_view5[i] & 4294967295\n",
        // the units, made once
        "            h = (h * 31 + ord(_jsu_s[i])) % 65521\n",
        // of a value no proof says is a string, under the guard
        " = _js_code_units(t) if type(t) is str else None\n",
        // the other array is as long as the bound
        "_js_view10 is not None and _js_view11 is not None and len(_js_view10) <= 4294967296 and len(_js_view10) <= len(_js_view11):",
        "for i in range(i, n, 2):",
    ] {
        assert!(code.contains(taken), "`{taken}` missing in:\n{code}");
    }
    let runtime = crabpot::runtime_single();
    let answers = |test: &str, code: &str| run(test, runtime, code, PROBE_AND_FUZZ);
    assert_eq!(answers("ints", &code), INTS_NODE.trim_end());
    // Each part of the guard matters.
    for (test, from, to) in [
        // an array behind the annotation is no bytes
        (
            "ints-bytes",
            "_js_view0 = b if type(b) is bytes or",
            "_js_view0 = b if type(b) is list or type(b) is bytes or",
        ),
        // a Uint32Array has a view too
        (
            "ints-kind",
            " and type(b).__name__ in (\"_JsBinUint8Array\", \"_JsBinBuffer\")",
            "",
        ),
        // a sum past 2^53 rounds
        (
            "ints-sum",
            " and -2251799813685248 <= n <= 2251799813685248",
            "",
        ),
        // a read past the end is `undefined`
        ("ints-bound", " and len(_js_view10) <= len(_js_view11)", ""),
    ] {
        let mut mutant = mutated(&code, from, to);
        if matches!(test, "ints-sum" | "ints-kind") {
            mutant = mutant.replace(from, to);
        }
        assert_ne!(answers(test, &mutant), INTS_NODE.trim_end(), "{test}");
    }
}

/// J105-PT4: the forms whose answer Python's int operators would not give, or that this copy has no word for.
#[test]
fn a_loop_an_int_cannot_answer_is_not_copied() {
    let function = |types: &str, body: &str| {
        let source = format!(
            "export function f(b: {types}, k: number, s: string): unknown {{\n  let n = 0;\n  for (let i = 0; i < b.length; i++) {{\n    {body}\n  }}\n  return n;\n}}\n"
        );
        compile("m", &source).code
    };
    let copied = |code: &str| code.contains("len(_js_view");
    for types in [
        "Uint8Array",
        "Buffer",
        "Uint8Array | null",
        "(Buffer | Uint8Array)",
    ] {
        assert!(copied(&function(types, "n += b[i]!;")), "{types}");
    }
    for types in ["any", "unknown[] | Uint8Array", "number[]", "Uint32Array"] {
        assert!(!copied(&function(types, "n += b[i] as number;")), "{types}");
    }
    for body in [
        // -0
        "n = b[i]! * (b[i]! - 9);",
        "n = -b[i]!;",
        "n = (b[i]! - 9) % 3;",
        // a fraction, a power, past 2^53, past an int32
        "n = b[i]! / 2;",
        "n = b[i]! ** 2;",
        "n = n * 31 + b[i]!;",
        "n = (n + b[i]!) | 0;\n    n = n << 8;",
        "n += 0.5 * b[i]!;",
        // a sum of terms that are not small
        "n += k * b[i]!;",
        // a zero divisor, a shift by a value
        "n = 7 % b[i]!;",
        "n = 1 << b[i]!;",
        // another index, the variable written, a write at a place the bytes say, a call, a string
        "n += b[i + 1]!;",
        "n += b[i]!; i++;",
        "n += b[i]!; b[b[i]!] = 0;",
        "n += Math.max(b[i]!, k);",
        "n = b[i]! + (s as any);\n    n = b[i]! + ('1' as any);",
        // a value of the test, a loop in the loop
        "n = (b[i]! || 3) as number;",
        "for (let j = 0; j < 3; j++) n += b[i]!;",
        // the units of the bytes, the bytes of a string
        "n += (b as any).charCodeAt(i);",
        "n += (s as any)[i] + b[i]!;",
        // `var` lives past the body
        "var q = b[i]!; n += q;",
    ] {
        let code = function("Uint8Array", body);
        assert!(!copied(&code), "{body}:\n{code}");
    }
    // A dead zone: `n` is bound after the loop.
    let late = "export function f(b: Uint8Array): unknown {\n  const g = () => m;\n  for (let i = 0; i < b.length; i++) m += b[i]!;\n  let m = 0;\n  return g();\n}\n";
    if let Ok(modules) =
        crabpot::compile_modules(&[("src/m.ts", late)], &crabpot::Options::default())
    {
        assert!(!copied(&modules[0].code), "{}", modules[0].code);
    }
}

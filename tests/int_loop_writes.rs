//! J105-PT102: a counted loop that writes whole numbers into bytes, `out[at + i] = ...`, is Python's own operators
//! under one guard made before it (docs/compiler/subset.md, *Loops over bytes and code units*). The answers are what
//! Node v26.13.0 printed for `tests/fixtures/int_loop_writes.ts` (`probe()`: two names of one buffer, places past the
//! end and before the start, other values behind the annotation; and `fuzz(3000)`).

mod node_probe;
use node_probe::{PROBE_AND_FUZZ, compile, mutated, run};

const SOURCE: &str = include_str!("fixtures/int_loop_writes.ts");
const NODE: &str = include_str!("fixtures/int_loop_writes.node.txt");

#[test]
fn writes_at_whole_places_are_plain_python_and_answer_like_node() {
    let code = compile("m", SOURCE).code;
    for taken in [
        // The rows of an image: one guard, each inner loop over stretches of its rows.
        " and width + rows * width <= len(_js_view1) and ",
        "                    left = 0 if i < pixel else _js_view1s0[i - pixel]\n",
        "                                pa = abs(b - c)\n",
        // The low eight bits, where the value can leave them.
        " = 0 if i < pixel else ",
        " & 255\n",
    ] {
        assert!(code.contains(taken), "`{taken}` missing in:\n{code}");
    }
    let runtime = crabpot::runtime_single();
    let answers = |test: &str, code: &str| run(test, runtime, code, PROBE_AND_FUZZ);
    assert_eq!(answers("writes", &code), NODE.trim_end());
    // Each part of the proof matters.
    for (test, from, to) in [
        // a place before the start is the end of the array in Python
        ("writes-start", " and back <= 0", ""),
        // a write past the end is dropped, a read there is undefined
        (
            "writes-end",
            " and n <= len(_js_view",
            " and -n <= len(_js_view",
        ),
        // ToUint8
        ("writes-byte", " & 255\n", "\n"),
        // a stretch of the outer loop under the name of the inner one's
        ("writes-names", "s0", "r0"),
        // an array of numbers behind the annotation
        (
            "writes-kind",
            " if isinstance(b, _JsTypedBase) and type(b).__name__ in (\"_JsBinUint8Array\", \"_JsBinBuffer\") else None",
            " if isinstance(b, _JsTypedBase) else b if type(b) is list else None",
        ),
    ] {
        let mutant = mutated(&code, from, to).replace(from, to);
        assert_ne!(answers(test, &mutant), NODE.trim_end(), "{test}");
    }
}

/// The function's own loop has a copy under a guard (a loop inside it may have one of its own).
fn copied(code: &str) -> bool {
    code.contains("\n    if _js_view")
}

/// One function whose loop runs `body` for `i` from 0 below `n`.
fn function(body: &str) -> String {
    let source = format!(
        "export function f(b: Uint8Array, k: number, n: number, s: string): unknown {{\n  const out = new Uint8Array(n);\n  let t = 0;\n  for (let i = 0; i < n; i++) {{\n    {body}\n  }}\n  return [out, t];\n}}\n"
    );
    compile("m", &source).code
}

#[test]
fn a_write_the_guard_cannot_hold_is_not_copied() {
    for body in [
        "out[i] = b[i]!;",
        "out[i + k] = b[k * i]!;",
        "const at = i * k; out[at + 1] = b[at]! + 300;",
        "for (let j = 0; j < k; j++) out[i * k + j] = b[j]!;",
        "out[i] = i > 0 ? out[i - 1]! ^ b[i]! : 0;",
        "out[i]! |= Math.abs(b[i]! - 9);",
    ] {
        assert!(copied(&function(body)), "{body}");
    }
    for body in [
        // a fraction, -0, past 2^53
        "out[i] = b[i]! / 2;",
        "out[i] = b[i]! * -1;",
        "out[i] = t; t = t * 31 + b[i]!;",
        // a place that is no sum of products, changes in the loop, or is always outside
        "out[b[i]!] = 1;",
        "out[t] = b[i]!; t = (t + 1) & 7;",
        "out[i >> 1] = b[i]!;",
        "out[i - 1] = b[i]!;",
        "out[out.length] = b[i]!;",
        // a call, a closure, the value of an assignment, a third loop
        "out[i] = b[i]!; b.fill(0);",
        "out[i] = [b[i]!].map((x) => x + out[0]!)[0]!;",
        "t = out[i] = b[i]!;",
        "for (let j = 0; j < 20; j++) for (let l = 0; l < 20; l++) out[j + l] = b[i]!;",
        // a sum of an inner loop turns more often than the proof counts, the outer variable written inside
        "for (let j = 0; j < k; j++) t += out[j]!;",
        "for (let j = 0; j < k; j++) { out[j] = 1; i++; }",
        // no array of bytes
        "(s as any)[i] = 1;",
    ] {
        let code = function(body);
        assert!(!copied(&code), "{body}:\n{code}");
    }
    // `Math` of the function's own.
    let own = "export function f(b: Uint8Array, Math: any): void {\n  for (let i = 0; i < b.length; i++) b[i] = Math.abs(b[i]);\n}\n";
    assert!(!copied(&compile("m", own).code));
}

const ROWS: &str = include_str!("fixtures/int_loop_rows.ts");
const ROWS_NODE: &str = include_str!("fixtures/int_loop_rows.node.txt");

/// J105-PT111: a stretch cut for a read under a condition (`r > 0`) is no stretch for a read where that does not hold;
/// `i !== k` moves a loop's start only where it starts at `k`.
#[test]
fn a_stretch_is_shared_only_where_its_start_is_proven() {
    let code = compile("m", ROWS).code;
    // Both reads of `above` have a stretch of their own; `below` cuts `r * 16` first, and the other starts before it.
    assert!(code.contains("s1[i]"), "{code}");
    let runtime = crabpot::runtime_single();
    let script = "from pkg import m\nprint(m.probe())\n";
    assert_eq!(run("rows", runtime, &code, script), ROWS_NODE.trim_end());
}

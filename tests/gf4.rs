//! J105-GF4: a closure captures its own iteration's binding through every function between the loop and it (R2.9).
//! Each `.node.txt` under `tests/fixtures/gf4/` was recorded once by running Node v26.13.0 on the fixture as written.
mod b3_support;

#[test]
fn a_closure_made_in_a_callback_reads_its_own_iteration() {
    let main = include_str!("fixtures/gf4/callbacks.mjs");
    let node = include_str!("fixtures/gf4/callbacks.node.txt");
    let sources = [("src/callbacks.mjs", main)];
    let got = b3_support::try_run_entry("gf4-callbacks", &sources, "callbacks", "probe");
    assert_eq!(got.as_deref(), Ok(node));
}

/// What a Python function cannot bind is refused: a binding not there yet, one of the loop's own head.
#[test]
fn what_the_callback_cannot_bind_is_refused() {
    let cases = [
        (
            "for (const x of xs) { const r = xs.map(() => { fs.push(() => r); return x; }); }",
            "it reads `r` before its declaration is complete",
        ),
        (
            "for (let i = 0; xs.every(() => { fs.push(() => i); return i < 3; }); i++) { }",
            "it reads `i`, a binding of a `for (;;)` head",
        ),
        (
            "for (let k in { a: 1 }) { fs.push(() => k); xs.forEach(() => { k += 'z'; }); }",
            "a binding of this loop head that a later write changes",
        ),
    ];
    for (body, expected) in cases {
        let source = format!("export function f(xs, fs) {{\n  {body}\n}}\n");
        b3_support::refused(&[("src/r.mjs", &source)], expected);
    }
}

/// A callback that makes no function that outlives it closes over the function's own local: no default, no cell.
#[test]
fn a_callback_that_makes_no_closure_binds_nothing() {
    let source = "export function f(xs, fs) {\n  let s = 0;\n  for (let i = 0; i < 9; i++) {\n    let low = 9;\n    xs.forEach((x) => { if (x * i < low) low = x; xs.forEach((y) => { s += i + y; }); });\n    fs.push(() => low);\n  }\n  return s;\n}\n";
    let code = crabpot::compile(source, "src/m.mjs", &b3_support::options()).unwrap();
    assert!(!code.contains("i=i") && !code.contains("_jsc"), "{code}");
    assert!(code.contains("nonlocal low"), "{code}");
    assert!(code.contains("low=low"), "{code}");
}

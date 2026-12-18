//! ADLC B3 (#27), X6 bug 1: a closure that writes a loop-scoped binding is refused, naming it.
mod b3_support;

#[test]
fn x6_closure_writing_a_per_iteration_binding_is_refused() {
    let cases: [&str; 12] = [
        "for (const i of [1, 2]) { let j = i; fs.push(() => { j = 3; }); gs.push(() => j); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { j += 3; }); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { j++; }); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { --j; }); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { [j] = [3]; }); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { ({ j } = { j: 3 }); }); }",
        "const o: Record<string, number> = { a: 1 }; for (const k in o) { let j = k; fs.push(() => { j = 'z'; }); }",
        "let n = 0; while (n < 2) { n++; let j = n; fs.push(() => { j = 3; }); }",
        "for (let i = 0; i < 2; i++) { fs.push(() => { i = 3; }); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { const h = () => { j = 3; }; h(); }); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => j = 3); }",
        "for (const i of [1, 2]) { let j = i; fs.push(() => { j = 3; }); gs.push(() => { j += 1; }); }",
    ];
    for body in cases {
        let source = format!(
            "export function probe(): string {{\n  const fs: Array<() => any> = [];\n  const gs: Array<() => any> = [];\n  {body}\n  return String(fs.length + gs.length);\n}}\n"
        );
        match crabpot::compile_modules(&[("src/x6a.ts", &source)], &b3_support::options()) {
            Ok(_) => panic!("compiled, not refused: {body}"),
            // Any refusal is exact; the ones this unit adds name the binding.
            Err(lines) => assert!(
                lines.iter().any(|l| l.contains("assigns `j`")
                    || l.contains("assigns `i`")
                    || l.contains("unsupported assignment")
                    || l.contains("unsupported for-in")),
                "{body}: {lines:?}"
            ),
        }
    }
}

const HOST: &str = r#"[[async_kept]]
module = "src/x6b.ts"
name = "leaf"
why = "test"
[[async_kept]]
module = "src/x6b.ts"
name = "scenario"
public = "boundary"
why = "test"
"#;

/// A promise handler made in a loop and writing the iteration's `let` is refused too.
#[test]
fn x6_promise_handler_writing_a_per_iteration_binding_is_refused() {
    let source = "async function leaf(n: number): Promise<number> { await null; return n; }\n\
export async function scenario(): Promise<string> {\n\
  let out = 0;\n\
  for (const x of [1, 2]) {\n\
    let j = x;\n\
    out += await leaf(x).then((v) => { j = v + 1; return v; });\n\
    out += j;\n\
  }\n\
  return String(out);\n\
}\n";
    let host = crabpot::host::Host::parse(HOST, std::path::Path::new(".")).unwrap();
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: std::sync::Arc::new(host),
        ..crabpot::Options::default()
    };
    let Err(lines) = crabpot::compile_modules(&[("src/x6b.ts", source)], &options) else {
        panic!("a handler writing `j` compiled");
    };
    assert!(lines.iter().any(|l| l.contains("assigns `j`")), "{lines:?}");
}

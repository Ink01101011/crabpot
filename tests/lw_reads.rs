//! J105-LM4 (M04, M06): the property reads `.constructor`, `.size` and `.length` are read rows of the
//! meaning dictionary (`docs/compiler/dictionary.md` 2.7, P and T). The compiled text is the same as before
//! the move, so what is proven here is that the ROW decides: each site records its row, and a row that is
//! changed changes the output.

mod lm_support;
use lm_support::{compile, row_decides};

/// A host with one read row of `js` (its helper `_js_structured_clone`), `when.receiver` as given.
fn host(js: &str, receiver: &str) -> crabpot::Options {
    let text = format!(
        "[[meaning]]\nid = \"t.read\"\njs = \"{js}\"\nwhen = {{ position = \"value\", receiver = \"{receiver}\" }}\npy = \"_js_structured_clone\"\narity = [0, 0]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\noverride = true\n"
    );
    let host = crabpot::Host::parse_named(&text, std::path::Path::new("."), "t.toml", false)
        .unwrap_or_else(|e| panic!("{e}"));
    lm_support::options(host, &[])
}

/// The Python of `return <body>` in a function of `x`, with the host's rows.
fn hosted(body: &str, js: &str, receiver: &str) -> String {
    let src = format!("export function f(x: any): unknown {{\n  return {body};\n}}\n");
    let modules = crabpot::compile_modules(&[("src/a.ts", &src)], &host(js, receiver))
        .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    modules[0].code.clone()
}

#[test]
fn m04_constructor_is_its_row() {
    let id = "method.constructor.value";
    row_decides(
        "x.constructor",
        id,
        "return _js_constructor_of(x)",
        "_js_constructor_of",
        "_js_structured_clone",
        "return _js_structured_clone(x)",
    );
    // `.constructor.name` is one phrase over the row, and records it.
    let (code, ids) = compile("x.constructor.name", &[]).unwrap();
    assert!(code.contains("return _js_constructor_name(x)"), "{code}");
    assert_eq!(ids, [id]);
}

/// A receiver no round proves anything of (a call that never answers) leaves the read an ordinary value.
#[test]
fn m04_an_optimistic_receiver_claims_nothing() {
    let src = "function rec(n: number): any { return rec(n); }\nexport const f = () => rec(1).constructor > 0;\n";
    let options = lm_support::options(crabpot::Host::default(), &[]);
    let modules = crabpot::compile_modules(&[("src/a.ts", src)], &options).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("_js_gt(_js_constructor_of("), "{code}");
}

/// A host row of `.constructor` answers some receivers itself: the name is then read of what it answers.
#[test]
fn m04_a_host_row_ends_the_fused_name() {
    let code = hosted("x.constructor.name", ".constructor", "string");
    let parts = "_js_get(_js_constructor_of(x), \"name\")";
    assert!(code.contains(parts), "{code}");
    let code = hosted("`${x}`.constructor", ".constructor", "string");
    assert!(code.contains("_js_structured_clone("), "{code}");
}

#[test]
fn m06_size_is_its_row() {
    for body in ["x.size", "new Map(x).size"] {
        row_decides(
            body,
            "method.size.value",
            "return _js_size(",
            "_js_size",
            "_js_structured_clone",
            "return _js_structured_clone(",
        );
    }
}

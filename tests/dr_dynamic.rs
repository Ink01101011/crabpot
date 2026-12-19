//! DR-T4 (#48): `new RegExp(p, f)` lowers to `_js_regexp_new`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/dr/d01_dynamic.ts");
const NODE: &str = include_str!("fixtures/dr/d01_dynamic.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-d01", &[("src/d01.ts", SOURCE)], "d01");
    assert_eq!(got, NODE);
}

#[test]
fn lowers_to_the_runtime_constructor() {
    let src = "export function f(p: string, v: string): boolean {\n  return new RegExp(p, \"u\").test(v);\n}\n";
    let modules = crabpot::compile_modules(&[("src/lw.ts", src)], &b3_support::options()).unwrap();
    assert!(
        modules[0]
            .code
            .contains("_js_m_test(_js_regexp_new(p, \"u\"), v)"),
        "{}",
        modules[0].code
    );
}

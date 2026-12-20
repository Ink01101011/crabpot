//! DR-TT1 (#48): the J86 template `new RegExp(`a{${n}}`)` builds a `_JsRegExp`, so every method
//! and property answers as Node.
mod b3_support;
mod dr_support;

const SOURCE: &str = include_str!("fixtures/dr/tt1_template.ts");
const NODE: &str = include_str!("fixtures/dr/tt1_template.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-tt1", &[("src/tt1.ts", SOURCE)], "tt1");
    assert_eq!(got, NODE);
}

#[test]
fn keeps_the_template_form() {
    let src = "export function f(n: number): boolean {\n  return new RegExp(`a{${n}}`).test(\"aaa\");\n}\n";
    let modules = crabpot::compile_modules(&[("src/lw.ts", src)], &b3_support::options()).unwrap();
    assert!(
        modules[0]
            .code
            .contains("_js_regexp_dynamic(\"a{\", n, \"}\")"),
        "{}",
        modules[0].code
    );
}

#[test]
fn bad_counts_still_refuse() {
    for count in [
        "1.5",
        "65536",
        "1e9",
        "-1",
        "float('nan')",
        "float('inf')",
        "'3'",
        "None",
    ] {
        let code = format!(
            "try:\n    rt._js_regexp_dynamic('a{{', {count}, '}}')\n    print('answered')\nexcept TypeError as e:\n    print(str(e))"
        );
        let got = dr_support::rt(&code).unwrap();
        assert!(
            got.trim().starts_with("crabpot: a RegExp repeat count")
                && got.contains("outside the subset"),
            "{count}: {got}"
        );
    }
}

#[test]
fn the_answer_is_a_regexp_object() {
    let got = dr_support::rt(
        "r = rt._js_regexp_dynamic('a{', 2, '}')\nprint(type(r).__name__, rt._js_m_test(r, 'aaa'), rt._js_regexp_get(r, 'source'))",
    )
    .unwrap();
    assert_eq!(got.trim(), "_JsRegExp True a{2}");
}

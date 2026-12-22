//! J105-CFX: the fixes of J105-CFR's findings on job CF (C10 control flow). Each fixture under
//! `tests/fixtures/cfx/` returns a text from `probe()`; the `.node.txt` beside it is Node v26.13.0's
//! answer (the fixture run as written, recorded by J105-CFR or J105-CFX). The compiled-text tests
//! pin what each row writes.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/cfx/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/cfx/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("cfx-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ------------------------------------------------------- row 1 (CFR B1): the discriminant, once

node_probe!(
    switch_reads_a_module_let_discriminant_once,
    "r01_switch_disc_mutated"
);
node_probe!(
    switch_reads_a_parameter_discriminant_once,
    "r03_switch_disc_param"
);
node_probe!(
    chain_switch_reads_its_discriminant_once,
    "r42_switch_chain_disc_mutated"
);

/// A case test that calls a function: the discriminant is read into `_js_switchN` before the
/// first test, in both the if-chain and the general form. A parameter nothing assigns needs no
/// temporary (`h`): no test can write it.
#[test]
fn switch_binds_the_discriminant_when_a_case_test_runs_code() {
    let c = code(
        "let x = 1;\nfunction bump(): number {\n  x = 2;\n  return 0;\n}\nexport function f(): string {\n  switch (x) {\n    case bump():\n      return \"zero\";\n    case 1:\n      return \"one\";\n    default:\n      return \"d\";\n  }\n}\nexport function g(n: number): number {\n  let r = 0;\n  const k = (): number => {\n    n = 1;\n    return 0;\n  };\n  switch (n) {\n    case k():\n      r += 1;\n    case 1:\n      r += 2;\n  }\n  return r;\n}\n",
    );
    has_line(&c, "    _js_switch0 = _x");
    assert!(
        c.lines()
            .any(|l| l.starts_with("    _js_switch") && l.ends_with(" = n")),
        "{c}"
    );
    let h = code(
        "function bump(): number {\n  return 0;\n}\nexport function h(n: number): number {\n  switch (n) {\n    case bump():\n      return 1;\n    default:\n      return 2;\n  }\n}\n",
    );
    assert!(!h.contains("_js_switch"), "{h}");
}

/// Case tests that are literals or binding reads run no code: the discriminant is compared in
/// place, as before (no temporary).
#[test]
fn switch_keeps_the_discriminant_in_place_when_every_test_is_inert() {
    let c = code(
        "const ONE = 1;\nexport function f(n: number): string {\n  switch (n) {\n    case 0:\n      return \"zero\";\n    case ONE:\n      return \"one\";\n    case -2:\n      return \"m\";\n    default:\n      return \"d\";\n  }\n}\n",
    );
    assert!(!c.contains("_js_switch"), "{c}");
}

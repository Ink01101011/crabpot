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

// ------------------------------------- row 2 (CFR B2 + M1): the own keys of a RegExp match array

node_probe!(for_in_over_an_exec_match_array, "r40_forin_exec_keys");
node_probe!(
    for_in_over_match_and_match_all_arrays,
    "r41_forin_split_match"
);
node_probe!(object_keys_of_an_exec_match_array, "r43_keys_exec");
node_probe!(
    for_in_over_a_d_flag_match_and_its_indices,
    "r40b_forin_match_d"
);

/// A `list` subclass other than the runtime's holey and match arrays may carry keys of its own:
/// `Object.keys` and for-in refuse it loudly instead of answering its indices.
#[test]
fn keys_of_another_list_subclass_are_refused() {
    let dir = std::env::temp_dir().join(format!("crabpot-cfx-m1-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    let script = r#"
from pkg import _crabpot_runtime as r

class Bag(list):
    pass

for fn in (r._js_object_keys, lambda v: list(r._js_for_in(v))):
    try:
        print(fn(Bag([1, 2])))
    except TypeError as e:
        print(e)
print(r._js_object_keys([1, 2]))
"#;
    let out = std::process::Command::new(
        std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()),
    )
    .current_dir(&dir)
    .args(["-c", script])
    .output()
    .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let refused = "crabpot: the keys of Bag are outside the subset\n";
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("{refused}{refused}['0', '1']\n")
    );
}

// ------------------------------------------------------ row 3 (CFR m1): for-in over a class value

node_probe!(
    for_in_over_a_class_with_methods_visits_nothing,
    "r57_forin_class_value"
);
node_probe!(
    for_in_over_a_class_with_fields_accessors_and_async_methods,
    "r57b_forin_class_members"
);

/// V8 visits an Error class's inherited `Error.stackTraceLimit`: refused loudly at run time (it
/// visited nothing before, a silent difference).
#[test]
fn for_in_over_an_error_class_stops_loudly() {
    let src = include_str!("fixtures/cfx/r57c_forin_error_class.ts");
    let err = b3_support::try_run("cfx-r57c", &[("src/r57c.ts", src)], "r57c").unwrap_err();
    assert!(
        err.contains("crabpot: for-in over an Error class is outside the subset"),
        "{err}"
    );
}

// ------------------------------------- row 4 (CFR m2): V8's text for a literal for-of operand

node_probe!(for_of_over_a_boolean_literal_throws_as_node, "r30_4");
node_probe!(for_of_over_a_number_literal_throws_as_node, "r30_5");
node_probe!(
    for_of_over_literal_operands_throws_as_node,
    "r30b_forof_literal_operands"
);

/// A literal V8 prints in a form the subset does not reproduce (an exponent, a BigInt) keeps the
/// run-time refusal (`None` text).
#[test]
fn for_of_over_other_literals_keeps_the_refusal() {
    let c = code(
        "export function f(): void {\n  let x: unknown;\n  for (x of 1e-7 as any) {\n  }\n  for (x of 1e21 as any) {\n  }\n  for (x of 10n as any) {\n  }\n  for (x of 5 as any) {\n  }\n}\n",
    );
    assert_eq!(c.matches(", None, False):").count(), 3, "{c}");
    assert!(c.contains(", \"5\", False):"), "{c}");
}

// --------------------------- row 6 (CFR r32): an array pattern over a value that does not iterate

node_probe!(
    destructuring_null_throws_as_node,
    "r32_destructure_neighbours"
);
node_probe!(
    destructuring_a_callback_parameter_throws_as_node,
    "r32c_destructure_callback_param"
);
node_probe!(
    destructuring_forms_v8_words_by_kind,
    "r32d_destructure_kind_forms"
);

/// A class instance does not iterate either, but V8's wording of it is not reproduced: a
/// run-time refusal rather than a guessed text.
#[test]
fn destructuring_a_class_instance_stops_loudly() {
    let src = "class C {\n  x = 1;\n}\nexport function probe(): string {\n  const [a] = new C() as any;\n  return String(a);\n}\n";
    let err = b3_support::try_run("cfx-r32e", &[("src/r32e.ts", src)], "r32e").unwrap_err();
    assert!(
        err.contains("crabpot: destructuring this value is outside the subset"),
        "{err}"
    );
}

//! J105-SCX: the review findings of J105-SCR on job SC (block scoping and bindings, C09). Each
//! fixture under `tests/fixtures/scx/` returns a text from `probe()`; the `.node.txt` beside it is
//! Node v26.13.0's answer (recorded by J105-SCR or J105-SCX). Grouped by finding.
mod b3_support;

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/scx/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/scx/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("scx-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// B2: a catch binding hidden inside two shadowing blocks puts the renames back where they stood.
node_probe!(
    b2_catch_inside_two_shadow_blocks,
    "i01_catch_hide_reorders_renames"
);
node_probe!(
    b2_catch_inside_two_shadow_loop_heads,
    "n01_catch_inside_head_rename"
);

// M1 (and m6 j01): a default reads a later binding only through an identifier reference, not a
// string, a member name or an object key of that spelling.
node_probe!(
    m1_default_object_key_names_a_binding,
    "e13_word_count_false_refusal"
);
node_probe!(
    m1_default_string_names_a_later_binding,
    "e13b_default_string_names_later_binding"
);
node_probe!(
    m1_default_member_names_a_later_binding,
    "e13c_default_member_names_later_binding"
);
node_probe!(
    m1_parameter_default_string_names_a_later_binding,
    "j01_param_default_string_names_later"
);

#[test]
fn m1_a_default_reading_a_later_binding_stays_refused() {
    for src in [
        "export function f(o: any): number {\n  const { a = b, b } = o;\n  return a + b;\n}\n",
        "export function f(o: any): number {\n  const { a = `${b}`, b } = o;\n  return a + b;\n}\n",
        "export function f({ a = b, b }: any): number {\n  return a + b;\n}\n",
        "export function f(o: any): number {\n  const { a = { k: b }, b } = o;\n  return a + b;\n}\n",
    ] {
        b3_support::refused(&[("src/m1.ts", src)], "default");
    }
}

// B3 (with m3 and m1's empty nested object): a nested pattern's `null` / `undefined` is worded as
// V8 words it: with the default's source, the declaration's initializer, or the value's kind.
node_probe!(
    b3_nested_default_null_texts,
    "h01_nested_default_value_null_text"
);
node_probe!(
    b3_nested_default_null_texts_decl,
    "h01b_nested_default_value_null_text_decl"
);
node_probe!(
    b3_nested_default_null_decl_only,
    "h01c_nested_default_null_decl_only"
);
node_probe!(
    b3_parameter_nested_default_null,
    "h02_param_nested_default_null"
);
node_probe!(b3_null_is_not_defaulted, "c04_null_not_defaulted_nested");
node_probe!(b3_default_sources_as_v8_prints_them, "n03_render_more");
node_probe!(
    m3_nested_array_without_default_texts,
    "n04_nested_no_default_texts"
);
node_probe!(
    m1_empty_object_element_of_an_array_pattern,
    "n06_empty_in_array"
);

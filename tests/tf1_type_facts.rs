//! J105-TF1: `.concat`, `.shift`, the two-argument `split` / `includes`, and
//! `Object.prototype.hasOwnProperty.call` with any key. Each fixture under `tests/fixtures/tf1/`
//! returns a text from `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the fixture
//! run as written, recorded by J105-TF1). The compiled-text tests pin what each row writes.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/tf1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/tf1/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("tf1-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

node_probe!(h01_has_arr_str, "h01_has_arr_str");
node_probe!(h02_has_arr_num, "h02_has_arr_num");
node_probe!(h03_has_arr_length, "h03_has_arr_length");
node_probe!(h04_has_string_index, "h04_has_string_index");
node_probe!(h05_has_negzero, "h05_has_negzero");
node_probe!(h06_has_object_key, "h06_has_object_key");
node_probe!(h07_has_symbol, "h07_has_symbol");
node_probe!(h08_has_null_receiver, "h08_has_null_receiver");
node_probe!(h09_has_order, "h09_has_order");
node_probe!(h10_has_undefined_null_bool, "h10_has_undefined_null_bool");
node_probe!(h11_has_array_key, "h11_has_array_key");
node_probe!(h12_has_float_key, "h12_has_float_key");
node_probe!(h13_has_class_instance, "h13_has_class_instance");
node_probe!(h14_has_key_loop, "h14_has_key_loop");
node_probe!(h15_has_inherited, "h15_has_inherited");
node_probe!(h16_has_bigint_key, "h16_has_bigint_key");
node_probe!(h17_has_symbol_null, "h17_has_symbol_null");
node_probe!(h18_has_class_unassigned, "h18_has_class_unassigned");
node_probe!(n04_object_has_own_instance, "n04_object_has_own_instance");

/// A key not proven a string or a number goes through `_js_has_own` (the key converted first); a
/// proven string key keeps `_js_object_has_own`.
#[test]
fn has_own_property_call_with_any_key_is_js_has_own() {
    let c = code(
        "export function f(o: any, k: any, s: string): boolean {\n  return Object.prototype.hasOwnProperty.call(o, k) && Object.prototype.hasOwnProperty.call(o, s);\n}\n",
    );
    assert!(c.contains("_js_has_own(o, k)"), "{c}");
    assert!(c.contains("_js_object_has_own(o, s)"), "{c}");
}

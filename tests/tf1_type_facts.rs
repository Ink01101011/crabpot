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

node_probe!(c01_concat_undefined, "c01_concat_undefined");
node_probe!(c02_concat_null, "c02_concat_null");
node_probe!(c03_concat_string, "c03_concat_string");
node_probe!(c04_concat_arraylike, "c04_concat_arraylike");
node_probe!(c05_concat_any_any, "c05_concat_any_any");
node_probe!(c06_concat_string_receiver, "c06_concat_string_receiver");
node_probe!(c07_concat_null_receiver, "c07_concat_null_receiver");
node_probe!(c08_concat_own_method, "c08_concat_own_method");
node_probe!(c11_target_concat, "c11_target_concat");
node_probe!(c12_concat_fresh_copy, "c12_concat_fresh_copy");
node_probe!(c14_concat_nan_negzero, "c14_concat_nan_negzero");
node_probe!(c15_concat_typed_list_ops, "c15_concat_typed_list_ops");
node_probe!(c16_concat_map_set, "c16_concat_map_set");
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
node_probe!(i01_includes_nan, "i01_includes_nan");
node_probe!(i02_includes_neg, "i02_includes_neg");
node_probe!(i03_includes_str_pos, "i03_includes_str_pos");
node_probe!(i04_includes_def_position, "i04_includes_def_position");
node_probe!(i05_includes_regex_needle, "i05_includes_regex_needle");
node_probe!(
    i06_includes_regex_needle_pos,
    "i06_includes_regex_needle_pos"
);
node_probe!(i07_includes_frac_inf, "i07_includes_frac_inf");
node_probe!(i08_includes_holey_pos, "i08_includes_holey_pos");
node_probe!(n01_split_len_limit, "n01_split_len_limit");
node_probe!(n02_unshift_pop_neighbours, "n02_unshift_pop_neighbours");
node_probe!(
    n03_includes_one_arg_str_list,
    "n03_includes_one_arg_str_list"
);
node_probe!(n04_object_has_own_instance, "n04_object_has_own_instance");
node_probe!(n05_startswith_regex, "n05_startswith_regex");
node_probe!(p01_split_minus1, "p01_split_minus1");
node_probe!(p02_split_zero, "p02_split_zero");
node_probe!(p03_split_frac, "p03_split_frac");
node_probe!(p04_split_regex_capture, "p04_split_regex_capture");
node_probe!(p05_split_undefined_sep, "p05_split_undefined_sep");
node_probe!(p06_split_any_limit, "p06_split_any_limit");
node_probe!(p07_split_limit_object, "p07_split_limit_object");
node_probe!(p08_split_limit_big, "p08_split_limit_big");
node_probe!(p12_split_undefined_limit, "p12_split_undefined_limit");
node_probe!(p09_split_regex_limit_sticky, "p09_split_regex_limit_sticky");
node_probe!(p10_split_astral_limit, "p10_split_astral_limit");
node_probe!(p11_split_bigint_limit, "p11_split_bigint_limit");
node_probe!(s01_shift_empty, "s01_shift_empty");
node_probe!(s02_shift_values, "s02_shift_values");
node_probe!(s03_shift_any, "s03_shift_any");
node_probe!(s05_shift_spread_copy, "s05_shift_spread_copy");
node_probe!(s07_shift_frozen, "s07_shift_frozen");
// J105-TF1X (B2): TF1R's frozen arrays with holes; the first failing step of shift decides.
node_probe!(r25_shift_frozen_holey2, "r25_shift_frozen_holey2");
node_probe!(r26_shift_frozen_holey1, "r26_shift_frozen_holey1");
node_probe!(r27_shift_frozen_hole_at1, "r27_shift_frozen_hole_at1");
node_probe!(r74_shift_frozen_hole_first, "r74_shift_frozen_hole_first");
// J105-TF1X (B3): ToPrimitive answers a Symbol where ECMA-262 does (a Symbol is a primitive);
// each conversion then throws its own TypeError (ToString, ToNumber) or uses it (a property key).
node_probe!(r37_split_symbol_limit, "r37_split_symbol_limit");
node_probe!(r55_has_tostring_symbol_key, "r55_has_tostring_symbol_key");
node_probe!(r63_concat_tostring_symbol, "r63_concat_tostring_symbol");
node_probe!(
    r64_split_sep_tostring_symbol,
    "r64_split_sep_tostring_symbol"
);
node_probe!(r71_tmpl_tostring_symbol, "r71_tmpl_tostring_symbol");
node_probe!(tp_symbol_conversions, "tp_symbol_conversions");
node_probe!(tp_rows, "tp_rows");
node_probe!(tp_symbol_plus, "tp_symbol_plus");
// J105-TF1X (M1): the ASCII-needle fast paths answer by UTF-16 unit on astral text too.
node_probe!(m1_nonascii, "m1_nonascii");
// J105-TF1X (M2): concat keeps each spread array's holes.
node_probe!(r08_isarray_concat_holey, "r08_isarray_concat_holey");
node_probe!(
    r66_concat_unproven_holey_recv,
    "r66_concat_unproven_holey_recv"
);
node_probe!(m2_concat_holes, "m2_concat_holes");
// J105-TF1X (M3): own properties of an Error, a RegExp, a Map, a Set and a Date.
node_probe!(r47_has_regex_lastindex, "r47_has_regex_lastindex");
node_probe!(r50_has_map_date, "r50_has_map_date");
node_probe!(r51_has_error, "r51_has_error");
node_probe!(m3_own, "m3_own");
node_probe!(m3_error_cause, "m3_error_cause");
// J105-TF1X (m1): split / includes call a receiver's own method.
node_probe!(r72_own_split_includes, "r72_own_split_includes");
node_probe!(m1_own_split_includes, "m1_own_split_includes");
// J105-TF1X (m3): split with a limit stops after `limit` parts.
node_probe!(m3_split_limit_stop, "m3_split_limit_stop");
node_probe!(s08_shift_holey, "s08_shift_holey");
node_probe!(s09_shift_loop, "s09_shift_loop");
node_probe!(s10_shift_null, "s10_shift_null");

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

/// `.concat` and `.shift` are rows: the helper, called with the receiver and the arguments.
#[test]
fn concat_and_shift_call_their_helpers() {
    let c = code(
        "export function f(a: any, b: any): any {\n  const x = a.shift();\n  return [x, a.concat(b, 1), 'p'.concat(b)];\n}\n",
    );
    assert!(c.contains("_js_m_shift(a)"), "{c}");
    assert!(c.contains("_js_m_concat(a, b, 1)"), "{c}");
    assert!(c.contains("_js_m_concat(\"p\", b)"), "{c}");
}

/// A proven array's `concat` answers a list (row `method.concat.array`): its `length` is `len`.
#[test]
fn concat_of_a_proven_array_is_a_list() {
    let c = code("export function f(b: any): number {\n  return [1].concat(b).length;\n}\n");
    assert!(c.contains("len(_js_m_concat([1], b))"), "{c}");
}

/// `s.split(sep, limit)` is its own row's helper (`method.split.limit`), so `_js_m_split` and the
/// one-argument `.length` rewrite (`_js_split_len`) are unchanged; its `.length` is the list's.
#[test]
fn split_length_keeps_the_limit() {
    let c = code("export function f(s: string): number {\n  return s.split(',', 2).length;\n}\n");
    assert!(c.contains("len(_js_split_limit(s, \",\", 2))"), "{c}");
}

//! J105-SC1: block scoping and bindings (C09). Each fixture under `tests/fixtures/sc1/` returns a
//! text from `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the fixture run as
//! written, recorded by J105-SC1). The compiled-text tests pin what each row writes.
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
            let src = include_str!(concat!("fixtures/sc1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/sc1/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("sc1-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ------------------------------------------------- rows 3-4: rest, nested and defaulted patterns

node_probe!(array_rest_is_a_new_array_of_what_is_left, "d01_rest_array");
node_probe!(
    array_rest_of_a_string_takes_code_points,
    "d02_rest_string_astral"
);
node_probe!(array_rest_of_a_set_or_map_walks_it, "d03_rest_set_map");
node_probe!(array_rest_reads_a_hole_as_undefined, "d04_rest_holes");
node_probe!(array_rest_of_short_or_null_input, "d06_rest_short_and_null");
node_probe!(nested_object_pattern_reads_as_v8, "d08_nested_object");
node_probe!(nested_object_pattern_parameter, "d09_nested_param");
node_probe!(
    defaults_apply_to_undefined_not_null,
    "d10_defaults_undefined_not_null"
);
node_probe!(defaults_read_earlier_bindings, "d11_default_reads_earlier");
node_probe!(
    nested_array_pattern_errors_by_kind,
    "d12_nested_array_errors"
);
node_probe!(
    nested_array_pattern_in_object_pattern,
    "d14_nested_array_in_object"
);
node_probe!(array_rest_of_a_rest_parameter, "d16_rest_arguments_like");
node_probe!(
    object_rest_with_a_string_key_keeps_key_order,
    "d17_object_rest_order_assigned"
);
node_probe!(
    array_default_runs_before_the_next_step,
    "d18_default_mutates_source"
);
node_probe!(
    array_default_side_effect_on_a_live_set,
    "d19_set_live_default"
);

/// `[a, ...r] = xs` is one `_js_destructure` with `rest=True`; a default or a nested pattern is
/// stepped (`_js_destructure_open`), with V8's IteratorClose on a throw.
#[test]
fn rest_and_stepped_patterns_write_their_helpers() {
    let c = code(
        "export function f(xs: any): number {\n  const [a, ...r] = xs;\n  const [b = 1, { c }] = xs;\n  return a + r.length + b + c;\n}\n",
    );
    has_line(&c, "    a, r = _js_destructure(xs, 1, \"xs\", rest=True)");
    has_line(&c, "    _js_it0 = _js_destructure_open(xs, \"xs\")");
    has_line(&c, "    except BaseException:");
}

/// A default naming a binding of its own declaration bound after it reads it in its TDZ.
#[test]
fn a_default_naming_a_later_binding_stays_refused() {
    b3_support::refused(
        &[(
            "src/r1.ts",
            "export function probe(): string {\n  const [a = b, b] = [undefined, 1] as any[];\n  return String(a);\n}\n",
        )],
        "destructuring default that names its own binding",
    );
    b3_support::refused(
        &[(
            "src/r2.ts",
            "export function probe(): string {\n  const { a = c, o: { c } } = { o: { c: 1 } } as any;\n  return String(a);\n}\n",
        )],
        "destructuring default that names its own binding",
    );
}

// ------------------------------------------- row 5: a closure over a `for (let ...;;)` binding

node_probe!(
    for_let_closure_reads_its_iteration,
    "l01_closure_per_iteration"
);
node_probe!(
    for_let_body_write_before_the_closure,
    "l03_body_assigns_before_closure"
);
node_probe!(for_let_closure_with_continue, "l04_continue");
node_probe!(for_let_nested_loops_each_with_a_closure, "l05_nested_loops");
node_probe!(
    for_let_callbacks_nested_in_callbacks,
    "l06_callback_called_at_once"
);
node_probe!(for_let_closure_beside_body_const, "l09_const_body_and_head");

/// A write in the body after the closure is made (or in a loop around both), and a closure in
/// the head itself, stay refused: the iteration's copy would not see the write.
#[test]
fn for_let_closures_that_a_default_cannot_bind_stay_refused() {
    let cases = [
        "for (let i = 0; i < 6; i++) { fs.push(() => i); i += 1; }",
        "for (let i = 0; i < 20; i++) { for (let k = 0; k < 2; k++) { fs.push(() => i); i += 1; } }",
        "for (let i = 0, g = () => i; i < 2; i++) { fs.push(g); }",
    ];
    for body in cases {
        let source = format!(
            "export function probe(): string {{\n  const fs: Array<() => any> = [];\n  {body}\n  return String(fs.length);\n}}\n"
        );
        b3_support::refused(&[("src/r5.ts", &source)], "function defined inside a loop");
    }
}

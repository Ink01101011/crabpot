//! J105-CFX2: job CF's last silent forms (driver rulings 2026-12-22, "CFX leftovers"). Each fixture
//! under `tests/fixtures/cfx2/` returns a text from `probe()`; the `.node.txt` beside it is Node
//! v26.13.0's answer (the fixture run as written, recorded by J105-CFX or J105-CFX2). The
//! compiled-text tests pin what each row writes.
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
            let src = include_str!(concat!("fixtures/cfx2/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/cfx2/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("cfx2-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ------------------------------------------ row 1 (row 6b, ruling 1): V8 names a bare initializer

node_probe!(
    destructuring_names_a_bare_initializer_that_does_not_iterate,
    "r32b_destructure_not_iterable"
);
node_probe!(
    destructuring_words_a_wrapped_initializer_by_its_kind,
    "r32f_destructure_wrapped_forms"
);

/// A declaration whose initializer is a bare name hands its source text to `_js_destructure`; a
/// call of a bare name adds `True` (V8's "is not a function or its return value is not
/// iterable"); a member, a parenthesized value or an assignment pattern passes no text (V8 words
/// those by the value's kind).
#[test]
fn destructuring_passes_the_bare_initializer_text() {
    let c = code(
        "function mk(x: any): any {\n  return x;\n}\nexport function f(n: any, o: any): number {\n  const [a, b] = n;\n  const [c, d] = mk(n);\n  const [e] = o.v;\n  const [g] = (n);\n  let h: any;\n  let i: any;\n  [h, i] = n;\n  return a + b + c + d + e + g + h + i;\n}\n",
    );
    has_line(&c, "    a, b = _js_destructure(n, 2, \"n\")");
    has_line(&c, "    c, d = _js_destructure(_mk(n), 2, \"mk\", True)");
    has_line(&c, "    [e] = _js_destructure(_js_get(o, \"v\"), 1)");
    has_line(&c, "    [g] = _js_destructure(n, 1)");
    has_line(&c, "    h, i = _js_destructure(n, 2)");
}

// ------------------------- row 2 (ruling 2): a declaration-head for-of over an unproven iterable

node_probe!(
    for_of_const_head_over_a_number_throws_v8s_error,
    "x1_forof_decl_any"
);
node_probe!(
    for_of_const_head_over_a_plain_object_throws_v8s_error,
    "x2_forof_decl_any_obj"
);
node_probe!(
    for_of_const_head_neighbours_iterate_or_throw_as_node_does,
    "f1_forof_decl_neighbours"
);

/// A declaration head over a value not proven an array, a string or a Map goes through
/// `_js_for_of`: a bare name tests its exact type inline first, any other operand calls the
/// wrapper (a destructuring head inside `_js_rows`); a proven array stays a raw loop.
#[test]
fn for_of_const_head_wraps_an_unproven_operand() {
    let c = code(
        "export function f(xs: any, o: any): number {\n  const ys = [1, 2];\n  let t = 0;\n  for (const x of xs) t += x;\n  for (const [a, b] of o.rows) t += a + b;\n  for (const { k } of xs) t += k;\n  for (const y of ys) t += y;\n  return t;\n}\n",
    );
    has_line(
        &c,
        "    for x in (xs if type(xs) in _JS_FOR_OF_TYPES else _js_for_of(xs, \"xs\", False)):",
    );
    has_line(
        &c,
        "    for a, b in _js_rows(_js_for_of(_js_get(o, \"rows\"), \"o.rows\", False), 2, (0, 1)):",
    );
    assert!(
        c.lines().any(|l| l.starts_with("    for _js_item")
            && l.ends_with(
                " in (xs if type(xs) in _JS_FOR_OF_TYPES else _js_for_of(xs, \"xs\", False)):"
            )),
        "{c}"
    );
    has_line(&c, "    for y in ys:");
}

/// A typed entry whose body differs from its typed twin only by the wrapper (the twin proves the
/// operand an array) is one body, the wrapped one, as before the wrapper: no new twin.
#[test]
fn a_twin_that_differs_only_by_the_wrapper_stays_one_body() {
    let c = code(
        "export function f(paths: readonly string[], g: any): string | null {\n  for (const p of paths) {\n    if (p === g) return p;\n  }\n  return null;\n}\n",
    );
    has_line(&c, "_f__typed = f");
    assert!(!c.contains("def _f__typed("), "{c}");
    has_line(
        &c,
        "    for p in (paths if type(paths) in _JS_FOR_OF_TYPES else _js_for_of(paths, \"paths\", False)):",
    );
}

// ---------------------------------- row 3 (cross CF x CM): for-in over inferred class members

node_probe!(
    for_in_over_inferred_class_members_answers_as_node,
    "c2_forin_inferred_members"
);

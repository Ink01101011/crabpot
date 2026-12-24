//! DR-T13 (#48): runtime callback slots and `+`, as Node answers them.
mod b3_support;
mod dr_support;

use dr_support::rt;

const CALLBACKS: &str = include_str!("fixtures/dr/t13_callbacks.ts");
const CALLBACKS_NODE: &str = include_str!("fixtures/dr/t13_callbacks.node.txt");
const PLUS: &str = include_str!("fixtures/dr/t13_plus.ts");
const PLUS_NODE: &str = include_str!("fixtures/dr/t13_plus.node.txt");

#[test]
fn callback_slots_call_declared_functions_as_js_does() {
    // Declared functions with more parameters than the slot passes (and fewer), by name, through
    // `map`, `filter`, `find`, `findIndex`, `some`, `every`, `flatMap`, `sort`, `reduce`,
    // `forEach` (array, Map and Set), `Array.from`, and the `JSON.stringify` replacer (the
    // reviewer's DR-TX1F1R Important finding), with defaults and a rest parameter too.
    let got = b3_support::run("dr-t13-cb", &[("src/t13.ts", CALLBACKS)], "t13");
    assert_eq!(got, CALLBACKS_NODE);
}

#[test]
fn plus_answers_as_node() {
    // 24 x 24 operand kinds, `1 + true`, null and undefined, `+=`, a string-valued `valueOf`.
    let got = b3_support::run("dr-t13-plus", &[("src/t13p.ts", PLUS)], "t13p");
    assert_eq!(got, PLUS_NODE);
}

#[test]
fn function_under_plus_answers_its_source() {
    // DR20 supersedes DR-T13's refusal: `1 + f` is "1" and the function's source text, the
    // TypeScript with its types blanked as Node's stripper does (pinned from Node 26.13.0).
    let got = b3_support::run(
        "dr-t13-fn",
        &[(
            "src/f.ts",
            "function f(): number {\n  return 1;\n}\nexport function probe(): string {\n  return String(1 + (f as unknown as number));\n}\n",
        )],
        "f",
    );
    assert_eq!(got, "1function f()         {\n  return 1;\n}\n");
}

#[test]
fn bare_function_values_reach_every_slot() {
    // A Python function of six parameters handed straight to the runtime (no lowering in
    // between) is called as JS calls a callback: the slots pass 3 (2, 4) arguments.
    let got = rt(r#"
def six(a, b, c, d, e, f):
    return "|".join("U" if x is rt._JS_UNDEFINED else str(x) for x in (a, b, c, d, e, f))
def one(a):
    return "one:" + str(a)
arr = [3, 1]
print(rt._js_m_map(list(arr), six), rt._js_m_map(list(arr), one))
print(rt._js_m_filter(list(arr), six), rt._js_m_find(list(arr), six), rt._js_m_findIndex(list(arr), six))
print(rt._js_m_some(list(arr), six), rt._js_m_every(list(arr), six), rt._js_m_flatMap(list(arr), six))
print(rt._js_m_reduce(list(arr), lambda a, b, c, d, e, f: a + b, 0))
print(rt._js_m_sort([2, 1, 3], lambda a, b, c: a - b))
print(rt._js_array_from("ab", six), rt._js_array_from("ab", one))
print(rt._js_json_stringify_with({"a": 1}, lambda k, v, x, y: 2 if v == 1 else v))
out = []
rt._js_m_forEach(list(arr), lambda a, b, c, d: out.append(d is rt._JS_UNDEFINED))
rt._js_m_forEach(rt._JsMap([[1, 2]]), six)
print(out)
"#)
    .unwrap();
    assert_eq!(
        got,
        "['3|0|[3, 1]|U|U|U', '1|1|[3, 1]|U|U|U'] ['one:3', 'one:1']\n\
         [3, 1] 3 0\n\
         True True ['3|0|[3, 1]|U|U|U', '1|1|[3, 1]|U|U|U']\n\
         4\n\
         [1, 2, 3]\n\
         ['a|0|U|U|U|U', 'b|1|U|U|U|U'] ['one:a', 'one:b']\n\
         {\"a\":2}\n\
         [True, True]\n"
    );
}

#[test]
fn named_function_values_in_other_slots_stay_compile_refusals() {
    // J105-FM2: a function value by name (`map(alias)`) compiles now, through `_js_callback`
    // (cut to its declared arguments, a loud stop on a non-function; `tests/fm2_functions.rs`).
    // J105-FM2b row 5: a value read off an object there compiles too (`_js_callback_member`,
    // `tests/fm2b_functions.rs`); a builtin namespace's member with no value row
    // stays refused (J105-GF6: `Math.max` has one, `tests/oc2.rs`).
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function g(): number[] {\n  return [1].map(Math.sumPrecise);\n}\n",
        )],
        "callback that is not an inline arrow function",
    );
}

#[test]
fn ordinary_to_primitive_answers_as_node() {
    // 85 objects (valueOf x toString over nine answer kinds each, and plain objects) under the
    // hints default (`+`), string (template, String, join) and number (`*`, `<`): a non-primitive
    // answer falls through to the next method, and only when neither answers a primitive is it
    // Node's TypeError.
    let source = include_str!("fixtures/dr/t13_primitive.ts");
    let node = include_str!("fixtures/dr/t13_primitive.node.txt");
    let got = b3_support::run("dr-t13-prim", &[("src/p.ts", source)], "p");
    assert_eq!(got, node);
}

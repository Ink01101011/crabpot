//! J105-LMF2: a fast form evaluates its operands in JS's order, once each, and reads every form of a
//! parameter (`src/lower/order.rs`). Each fixture's `probe()` answers one line per program; the
//! pinned lines are Node 26.13.0's. What is written is asserted beside it: the fast words stay where
//! the operands are harmless.

mod b3_support;
#[allow(dead_code)]
mod lm_support;

use lm_support::compile;

/// The two answers, line by line, so a failure names its program.
fn answers_as_node(name: &str, source: &str, node: &str) {
    let out = b3_support::try_run(name, &[("src/t.ts", source)], "t").unwrap();
    let (python, node): (Vec<&str>, Vec<&str>) = (out.lines().collect(), node.lines().collect());
    for (p, n) in python.iter().zip(&node) {
        assert_eq!(p, n);
    }
    assert_eq!(python.len(), node.len());
}

#[test]
fn a_push_evaluates_its_items_before_it_tests_the_array() {
    answers_as_node(
        "lm_order_push",
        include_str!("fixtures/lm_order/push.ts"),
        include_str!("fixtures/lm_order/push.node.txt"),
    );
}

#[test]
fn an_includes_evaluates_the_array_before_the_argument() {
    answers_as_node(
        "lm_order_includes",
        include_str!("fixtures/lm_order/includes.ts"),
        include_str!("fixtures/lm_order/includes.node.txt"),
    );
}

#[test]
fn a_fused_phrase_evaluates_each_operand_once_and_in_order() {
    answers_as_node(
        "lm_order_phrases",
        include_str!("fixtures/lm_order/phrases.ts"),
        include_str!("fixtures/lm_order/phrases.node.txt"),
    );
}

/// The Python of `stmt` in a function of an unproven `r` and a function `g`.
fn body(stmt: &str) -> String {
    let src = format!(
        "export function f(r: any, g: any): unknown {{\n  const xs = [`${{r}}`];\n  let ys = [`${{r}}`];\n  const s = `${{r}}!`;\n  {stmt}\n  return [xs, ys, s, () => {{ ys = xs; }}];\n}}\n"
    );
    let options = lm_support::options(crabpot::Host::default(), &[]);
    let modules = crabpot::compile_modules(&[("src/a.ts", &src)], &options)
        .unwrap_or_else(|e| panic!("{stmt}: {e:?}"));
    modules[0].code.clone()
}

const TEST: &str = "_JS_FROZEN and _js_frozen_write(xs, len(xs))\n    xs.";

/// Literals, names, displays of them and pure arithmetic: the words with nothing bound.
#[test]
fn a_harmless_item_keeps_the_plain_words() {
    for (stmt, words) in [
        ("xs.push(s);", "append(s)"),
        ("xs.push('q); z');", "append(\"q); z\")"),
        ("(xs as any).push([r, 1]);", "append([r, 1])"),
        ("(xs as any).push(xs.length + 1);", "append("),
        ("xs.push(s, 'b');", "extend((s, \"b\",))"),
    ] {
        let code = body(stmt);
        assert!(code.contains(&format!("{TEST}{words}")), "{stmt}: {code}");
    }
    let code = body("for (let i = 0; i < 2; i++) { r.push(s); }");
    assert!(code.contains("r.append(s)"), "{code}");
    assert!(!code.contains("_js_v"), "{code}");
}

/// Any other item is bound first, where nothing assigns the receiver; else the helper takes both.
#[test]
fn an_item_that_runs_code_is_bound_first() {
    for (stmt, words) in [
        (
            "xs.push(g());",
            format!("_js_v1 = g()\n    {TEST}append(_js_v1)"),
        ),
        (
            "xs.push(g(), s);",
            format!("_js_v1 = (g(), s,)\n    {TEST}extend(_js_v1)"),
        ),
        ("ys.push(g());", "_js_m_push(ys, g())".to_string()),
        ("ys.push(g(), s);", "_js_m_push(ys, g(), s)".to_string()),
        (
            "for (let i = 0; i < 2; i++) { r.push(g()); }",
            "_js_v1 = g()\n        if type(r) is list and".to_string(),
        ),
    ] {
        let code = body(stmt);
        assert!(code.contains(&words), "{stmt}: no {words} in {code}");
    }
}

#[test]
fn an_includes_is_in_where_neither_side_changes_the_other() {
    for (stmt, words) in [
        ("return xs.includes(s);", "s in xs"),
        ("return ys.includes(s);", "s in ys"),
        ("return xs.includes(`${g()}`);", " in xs"),
        ("return ys.includes(`${g()}`);", "_js_m_includes(ys, "),
    ] {
        let code = body(stmt);
        assert!(code.contains(words), "{stmt}: no {words} in {code}");
    }
}

/// A default parameter is refused, as in every other callback, where the test used to drop it.
#[test]
fn a_default_parameter_is_not_dropped() {
    for test in ["Number.isInteger(v)", "typeof v === 'string'"] {
        let error = compile(&format!("x.every((v: any = 5) => {test})"), &[]).unwrap_err();
        assert!(
            error.contains("unsupported default parameter in a callback"),
            "{error}"
        );
    }
}

/// The sleep's buffer length is written as a literal that holds an Int32: any other is evaluated.
#[test]
fn a_sleep_reads_the_length_of_its_buffer() {
    let sleep = |n: &str| {
        let args = format!("new Int32Array(new SharedArrayBuffer({n})), 0, 0, 1");
        compile(&format!("Atomics.wait({args})"), &[])
    };
    assert!(sleep("8").unwrap().0.contains("_js_sleep_ms(1)"));
    for n in ["0", "3", "x()", ""] {
        assert!(sleep(n).unwrap_err().contains("fresh buffer"), "{n}");
    }
}

//! J105-LMF2: a fast form evaluates its operands in JS's order, once each, and reads every form of a
//! parameter (`src/lower/order.rs`). Each fixture's `probe()` answers one line per program; the
//! pinned lines are Node 26.13.0's. What is written is asserted beside it: the fast words stay where
//! the operands are harmless.

mod b3_support;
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
    compiled(stmt, crabpot::Host::default()).unwrap_or_else(|e| panic!("{stmt}: {e}"))
}

fn compiled(stmt: &str, host: crabpot::Host) -> Result<String, String> {
    let src = format!(
        "export function g(x?: any): any {{ return x; }}\nexport function f(r: any): unknown {{\n  const xs = [`${{r}}`];\n  let ys = [`${{r}}`];\n  const s = `${{r}}!`;\n  {stmt}\n  return [xs, ys, s, () => {{ ys = xs; }}];\n}}\n"
    );
    crabpot::compile_modules(&[("src/a.ts", &src)], &lm_support::options(host, &[]))
        .map(|modules| modules[0].code.clone())
        .map_err(|lines| lines.join("\n"))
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

/// A read before the declaration throws before the array is tested; a closure's read runs later.
#[test]
fn an_item_read_in_its_dead_zone_is_the_throw() {
    let code = body("xs.push(z); const z = `${r}`; xs.push(z);");
    assert!(
        code.contains(&format!(
            "_js_v1 = _js_tdz(\"z\")\n    {TEST}append(_js_v1)"
        )),
        "{code}"
    );
    assert!(code.contains(&format!("{TEST}append(z)")), "{code}");
    let code = body("const h = () => { xs.push(z); }; const z = `${r}`; h();");
    assert!(!code.contains("_js_tdz("), "{code}");
}

/// J105-LMF1's rule holds for the forms of this file: a host row with the core row's id is honoured, with quiet items
/// and with items the core's template would bind first, straight and in a loop.
#[test]
fn a_host_row_in_the_place_of_a_template_is_honoured() {
    const HELPER: &str = "_js_px_revocable";
    for (id, js, when, arity, sites) in [
        (
            "method.push.append",
            ".push",
            "receiver = \"array\", position = \"statement\", arity = [1, 1]",
            "[1, 1]",
            &[
                "xs.push(s);",
                "xs.push(g());",
                "for (const c of s) { xs.push(g(c)); }",
            ][..],
        ),
        (
            "method.push.extend",
            ".push",
            "receiver = \"array\", position = \"statement\", arity = [2, \"inf\"]",
            "[2, \"inf\"]",
            &[
                "xs.push(s, 'b');",
                "xs.push(g(), s);",
                "for (const c of s) { xs.push(c, g()); }",
                "ys.push(g(), s);",
            ][..],
        ),
        (
            "method.includes.array",
            ".includes",
            "receiver = \"array\", args = [\"string\"], arity = [1, 1]",
            "[1, 1]",
            &["return xs.includes(s);", "return xs.includes(`${g()}`);"][..],
        ),
    ] {
        for refuse in [true, false] {
            let end = if refuse {
                "status = \"refuse\"".to_string()
            } else {
                format!(
                    "status = \"verified\"\npy = \"{HELPER}\"\nreturns = \"any\"\nnode = \"{}\"",
                    crabpot::dictionary::NODE
                )
            };
            let row: toml::Table = format!(
                "id = \"{id}\"\njs = \"{js}\"\nwhen = {{ {when} }}\narity = {arity}\noverride = true\nproof = \"p.jsonl\"\nwhy = \"HOSTREFUSED\"\n{end}\n"
            )
            .parse()
            .unwrap();
            let layer = crabpot::dictionary::host_layer(
                "t.toml",
                &[toml::Value::Table(row)],
                std::path::Path::new("."),
                false,
            )
            .unwrap_or_else(|e| panic!("{id}: {e}"));
            let host = || crabpot::Host {
                dictionary: Some(layer.clone()),
                ..crabpot::Host::default()
            };
            for stmt in sites {
                match (refuse, compiled(stmt, host())) {
                    (true, Err(lines)) => assert!(lines.contains("HOSTREFUSED"), "{stmt}: {lines}"),
                    (false, Ok(code)) => {
                        assert!(code.contains(&format!("{HELPER}(")), "{stmt}: {code}");
                        assert!(!code.contains("_js_v1"), "{stmt}: {code}");
                    }
                    (_, got) => panic!("{id} {stmt}: refuse {refuse}: {got:?}"),
                }
            }
        }
    }
}

/// A default parameter is applied (J105-GY2: the callback is a `def`), where the test used to drop it.
#[test]
fn a_default_parameter_is_not_dropped() {
    for test in ["Number.isInteger(v)", "typeof v === 'string'"] {
        let (code, _) = compile(&format!("x.every((v: any = 5) => {test})"), &[]).unwrap();
        let applied = "if v is _JS_UNDEFINED:\n            v = 5\n";
        assert!(code.contains(applied), "{code}");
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

/// J105-LMX2: a store in a counted loop's copy evaluates its value before the frozen array throws: a name in its dead
/// zone throws first, and a function of the host has run. J105-LMX3: that one keeps its words where nobody can have
/// frozen the array.
#[test]
fn a_store_evaluates_its_value_before_a_frozen_array_throws() {
    let source = "function f(n: number, frozen: boolean): any {\n  const xs: any[] = [0, 0, 0];\n  if (frozen) Object.freeze(xs);\n  const early = (): any => { try { for (let i = 0; i < n; i++) { xs[i] = [q]; } } catch (e: any) { return e.name; } return xs.length; };\n  const a = early();\n  const q = 5;\n  return [a, early(), xs];\n}\nexport function probe(): string { return JSON.stringify([f(3, true), f(3, false)]); }\n";
    // Node 26.13.0's answer.
    let out = b3_support::try_run("lm_order_store", &[("src/t.ts", source)], "t").unwrap();
    assert_eq!(
        out.trim_end(),
        "[[\"ReferenceError\",\"TypeError\",[0,0,0]],[\"ReferenceError\",3,[[5],[5],[5]]]]"
    );
    let host = "generator = \"g\"\nshipped_note = \"# s\"\nadapter_source = \"adapters.py\"\n\n[[adapter]]\nmodule = \"src/helpers.ts\"\nname = \"next\"\npy_name = \"next_one\"\nkind = \"function\"\nwhy = \"the test's\"\n";
    let base = std::env::temp_dir().join(format!("crabpot-lm-order-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("adapters.py"), "def next_one(n):\n    return n\n").unwrap();
    let host = crabpot::Host::parse_named(host, &base, "crabpot.toml", false).unwrap();
    let store_in = |before: &str, value: &str, end: &str| {
        let src = format!(
            "import {{ next }} from './helpers.js';\nexport function f(n: number): any {{\n  const xs: any[] = [0, 0, 0];\n  {before}\n  for (let i = 0; i < n; i++) {{ xs[i] = {value}; }}\n  {end}\n}}\n"
        );
        let options = lm_support::options(host.clone(), &[]);
        crabpot::compile(&src, "src/a.ts", &options).unwrap_or_else(|e| panic!("{e:?}"))
    };
    let store = |value: &str| store_in("", value, "return xs;");
    let test = "_JS_FROZEN and _js_frozen_write(xs, i)\n";
    for (before, end) in [
        ("if (n > 2) Object.freeze(xs);", "return xs;"),
        ("const g = () => xs; g();", "return xs;"),
        ("const o = { xs };", "return o;"),
        ("(xs[0] as any)();", "return xs;"),
        (
            "for (const y of [1]) { if (n > 9) return xs; }",
            "return xs[0];",
        ),
    ] {
        let code = store_in(before, "next(i)", end);
        let (before, after) = code.split_once(test).expect("the loop's copy");
        assert!(before.trim_end().ends_with(" = next_one(i)"), "{code}");
        assert!(after.trim_start().starts_with("xs[i] = _js_t"), "{code}");
    }
    for (before, end) in [
        ("", "return xs;"),
        ("xs[1] = xs.length + xs[0];", "return [xs[0], xs[1]];"),
    ] {
        let code = store_in(before, "next(i)", end);
        let (_, after) = code.split_once(test).expect("the loop's copy");
        assert!(
            after.trim_start().starts_with("xs[i] = next_one(i)\n"),
            "{code}"
        );
    }
    for (value, words) in [
        ("i", "i"),
        ("'a'", "\"a\""),
        ("[i]", "[i]"),
        ("i / 3", "_js_div(i, 3)"),
    ] {
        let code = store(value);
        let (_, after) = code.split_once(test).expect("the loop's copy");
        assert!(
            after
                .trim_start()
                .starts_with(&format!("xs[i] = {words}\n")),
            "{code}"
        );
    }
}

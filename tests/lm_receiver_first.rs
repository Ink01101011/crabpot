//! J105-LMF5: a method call on `null` / `undefined` throws before its arguments run
//! (`src/lower/receiver.rs`), and a receiver the program's own order proves keeps the plain words
//! (`src/lower/receiver_flow.rs`). The pinned lines are Node 26.13.0's.

mod b3_support;
mod lm_support;

fn answers_as_node(name: &str, source: &str, node: &str) {
    let out = b3_support::try_run(name, &[("src/t.ts", source)], "t").unwrap();
    let (python, node): (Vec<&str>, Vec<&str>) = (out.lines().collect(), node.lines().collect());
    for (p, n) in python.iter().zip(&node) {
        assert_eq!(p, n);
    }
    assert_eq!(python.len(), node.len());
}

/// Guards, loops, blocks, closures, shadowed names, optional chains: none proves a receiver it does not.
#[test]
fn a_nullish_receiver_throws_before_an_argument_runs() {
    answers_as_node(
        "lm_receiver_order",
        include_str!("fixtures/lm_receiver/order.ts"),
        include_str!("fixtures/lm_receiver/order.node.txt"),
    );
}

/// J105-LMF5b: the receiver bound where it is tested, in recursion, generators, closures, comprehensions, class bodies,
/// default values, nested calls and loops.
#[test]
fn a_bound_receiver_is_its_own_in_every_scope() {
    answers_as_node(
        "lm_receiver_scopes",
        include_str!("fixtures/lm_receiver/scopes.ts"),
        include_str!("fixtures/lm_receiver/scopes.node.txt"),
    );
}

#[test]
fn every_kind_of_method_name_tests_its_receiver_first() {
    answers_as_node(
        "lm_receiver_names",
        include_str!("fixtures/lm_receiver/names.ts"),
        include_str!("fixtures/lm_receiver/names.node.txt"),
    );
}

fn compiled(stmt: &str, host: crabpot::Host) -> Result<String, String> {
    let src = format!(
        "export function g(x?: any): any {{ return x; }}\nexport function f(r: any): unknown {{\n  {stmt}\n}}\n"
    );
    crabpot::compile_modules(&[("src/a.ts", &src)], &lm_support::options(host, &[]))
        .map(|modules| modules[0].code.clone())
        .map_err(|lines| lines.join("\n"))
}

fn body(stmt: &str) -> String {
    compiled(stmt, crabpot::Host::default()).unwrap_or_else(|e| panic!("{stmt}: {e}"))
}

const TEST: &str = "r if r is not None and r is not _JS_UNDEFINED else _js_get(r, \"slice\")";

#[test]
fn the_receiver_is_tested_in_its_own_position() {
    for (stmt, words) in [
        ("return r.slice(g());", format!("_js_m_slice({TEST}, g())")),
        (
            "return r.b.slice(g());",
            "_js_m_slice(_js_o1 if (_js_o1 := _js_get(r, \"b\")) is not None and _js_o1 is not _JS_UNDEFINED else _js_get(_js_o1, \"slice\"), g())".to_string(),
        ),
        // No `:=` may stand in a comprehension's iterable.
        (
            "return r.b.concat(g()).map((x: any) => x);",
            "_js_m_concat(_js_recv(_js_get(r, \"b\"), \"concat\"), g())".to_string(),
        ),
        (
            "for (const k of [1]) { r.push(g()); }",
            "if r is None or r is _JS_UNDEFINED:\n            _js_get(r, \"push\")\n        _js_v"
                .to_string(),
        ),
    ] {
        let code = body(stmt);
        assert!(code.contains(&words), "{stmt}: no {words} in {code}");
    }
}

/// An argument that does nothing, or a receiver that is proven: no test.
#[test]
fn a_site_that_needs_no_test_keeps_its_words() {
    for stmt in [
        "return r.slice(1, 2);",
        "return r.map((x: any) => g(x));",
        "return `${r}`.slice(g());",
        "const s = new Set(r); return s.has(g());",
        "return [r].includes(g());",
        "r.length; return r.slice(g());",
        "if (!r) return 0; return r.slice(g());",
        "return r && r.slice(g());",
        "return r?.slice(g());",
        "r.k; const h = () => r.slice(g()); return h;",
    ] {
        let code = body(stmt);
        assert!(
            !code.contains("is not None and") && !code.contains("_js_recv("),
            "{stmt}: {code}"
        );
    }
}

/// The number of a bound receiver is no difference between a function's two bodies.
#[test]
fn a_bound_receiver_makes_no_typed_twin() {
    let src = "export function f(root: string, r: any, g: any): void {\n  r.b.push(g(root));\n}\n";
    let modules = crabpot::compile_modules(
        &[("src/a.ts", src)],
        &lm_support::options(crabpot::Host::default(), &[]),
    );
    let code = modules.unwrap()[0].code.clone();
    assert!(
        code.contains(" := _js_get(r, \"b\"))") && !code.contains("def _f__typed"),
        "{code}"
    );
}

/// A host's row in the core row's place is given the tested receiver, or refuses the site.
#[test]
fn a_host_row_is_given_the_tested_receiver() {
    const HELPER: &str = "_js_px_revocable";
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
            "id = \"method.slice\"\njs = \".slice\"\narity = [0, 2]\noverride = true\nproof = \"p.jsonl\"\nwhy = \"HOSTREFUSED\"\n{end}\n"
        )
        .parse()
        .unwrap();
        let layer = crabpot::dictionary::host_layer(
            "t.toml",
            &[toml::Value::Table(row)],
            std::path::Path::new("."),
            false,
        )
        .unwrap();
        let host = crabpot::Host {
            dictionary: Some(layer),
            ..crabpot::Host::default()
        };
        match (refuse, compiled("return r.slice(g());", host)) {
            (true, Err(lines)) => assert!(lines.contains("HOSTREFUSED"), "{lines}"),
            (false, Ok(code)) => {
                assert!(code.contains(&format!("{HELPER}({TEST}, g())")), "{code}");
            }
            (_, got) => panic!("refuse {refuse}: {got:?}"),
        }
    }
}

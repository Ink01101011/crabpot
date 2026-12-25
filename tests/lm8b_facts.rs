//! J105-LM8b (docs/compiler/dictionary.md 2.7, *Whose object it may be*): a site claims what a builtin answers
//! only where its receiver is proven a builtin's, whoever imports the module; where it claims nothing, the
//! text in a loop tests the usual case in line and answers what Node does in the other.
//!
//! `tests/fixtures/lm8b_facts/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26's answer,
//! recorded once by running Node on it.
mod b3_support;
mod lm_support;

use std::path::Path;

use crabpot::dictionary;

fn text(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lm8b_facts");
    std::fs::read_to_string(dir.join(name)).unwrap()
}

fn compile(source: &str) -> String {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".into()),
        ..crabpot::Options::default()
    };
    crabpot::compile(source, "src/m.ts", &options).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn what_another_file_makes_answers_as_in_node() {
    for (name, with) in [
        ("ways", vec!["maker"]),
        ("shadows", vec!["own_set"]),
        ("own_set", vec![]),
        ("proxies", vec!["proxy_maker"]),
    ] {
        let sources: Vec<(String, String)> = std::iter::once(name)
            .chain(with)
            .map(|n| (format!("src/{n}.ts"), text(&format!("{n}.ts"))))
            .collect();
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, s)| (p.as_str(), s.as_str()))
            .collect();
        let got = b3_support::try_run(&format!("lm8bfacts-{name}"), &sources, name)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            got.trim_end(),
            text(&format!("{name}.node.txt")).trim_end(),
            "{name}"
        );
    }
}

#[test]
fn a_builtin_set_keeps_its_claim_whoever_imports_the_module() {
    let py = compile(
        "const S = new Set(['a']);\nexport const f = (k: string): number => { if (S.has(k)) return 1; return 0; };",
    );
    assert!(py.contains("_js_m_has(_S, k)"), "{py}");
    assert!(!py.contains("_js_truthy"), "{py}");
}

#[test]
fn a_value_that_comes_from_outside_claims_nothing() {
    for body in [
        "if (o.has('a')) return 1; return 0;",
        "if (o.includes('a')) return 1; return 0;",
        "if (o.inner.has('a')) return 1; return 0;",
    ] {
        let py = compile(&format!("export function f(o: any): number {{ {body} }}"));
        assert!(py.contains("_js_truthy(_js_m_"), "{body}\n{py}");
    }
}

#[test]
fn a_loop_tests_the_usual_answer_in_line() {
    let looped = |body: &str| {
        compile(&format!(
            "export function f(o: any, s: any): any {{ let c: any = 0; for (let i = 0; i < 9; i++) {{ {body} }} return c; }}"
        ))
    };
    for (body, text) in [
        (
            "if (o.has('a')) c++;",
            "else _js_truthy(_js_m_has(o, \"a\")))",
        ),
        ("if (o.includes('a')) c++;", "is True or "),
        (
            "c += s.split(',').length;",
            "_js_split_len(s, \",\") if type(s) is str else _js_len(",
        ),
        (
            "for (const p of s.split(',')) c = p;",
            "if type(s) is str else _js_for_of(",
        ),
        (
            "for (const k of o.keys()) c = k;",
            "if type(o) in _JS_FOR_OF_TYPES else _js_for_of(",
        ),
        ("if (o.a - s.b > 0) c++;", " is int else _js_gt("),
        ("c += o.a & s.b;", " is int and -"),
    ] {
        let py = looped(body);
        assert!(py.contains(text), "{body}\n{py}");
    }
}

/// A host's row of the operator is the host's meaning: nothing of it is told in line.
#[test]
fn a_hosts_operator_is_not_told_in_line() {
    let core = dictionary::CORE_FILES
        .iter()
        .find_map(|(_, text)| {
            let file: toml::Table = text.parse().unwrap();
            let rows = file.get("meaning")?.as_array()?.clone();
            rows.into_iter()
                .find(|row| row["id"].as_str() == Some("op.gt"))
        })
        .unwrap();
    let mut row = core.as_table().unwrap().clone();
    row.insert("override".into(), true.into());
    row.insert("proof".into(), "p.jsonl".into());
    row.insert("why".into(), "the host's words".into());
    let source = "export function f(o: any): number { let c = 0; for (let i = 0; i < 9; i++) { if (o.a - o.b > 0) c++; } return c; }";
    let compiled = |dictionary| {
        let host = crabpot::Host {
            dictionary,
            ..crabpot::Host::default()
        };
        crabpot::compile_modules(&[("src/a.ts", source)], &lm_support::options(host, &[]))
            .unwrap_or_else(|e| panic!("{e:?}"))
            .remove(0)
            .code
    };
    let layer = dictionary::host_layer("t.toml", &[toml::Value::Table(row)], Path::new("."), false)
        .unwrap();
    assert!(compiled(None).contains(" is int else _js_gt("));
    let hosts = compiled(Some(layer));
    assert!(hosts.contains("_js_gt(_js_sub("), "{hosts}");
    assert!(!hosts.contains(" is int else _js_gt("), "{hosts}");
}

/// J105-LMR5 M1: another file of the compile makes a Proxy, so the test is asked of the runtime and proves no list.
#[test]
fn an_array_test_proves_a_list_where_no_file_makes_a_proxy() {
    let user =
        "export function f(x: any): any { if (Array.isArray(x)) return x.length; return 0; }";
    let code = |other: &str| {
        crabpot::compile_modules(
            &[("src/a.ts", user), ("src/b.ts", other)],
            &lm_support::options(crabpot::Host::default(), &[]),
        )
        .unwrap_or_else(|e| panic!("{e:?}"))
        .remove(0)
        .code
    };
    let alone = code("export const b = 1;");
    assert!(
        alone.contains("isinstance(x, list)") && alone.contains("return len(x)"),
        "{alone}"
    );
    let beside = code("export const b = (x: any[]): any => new Proxy(x, {});");
    assert!(
        beside.contains("_js_is_array(x)") && !beside.contains("return len(x)"),
        "{beside}"
    );
}

/// An own `toString` may answer any value: nothing of it is claimed a string (J105-G1R3 B1).
#[test]
fn the_answer_of_an_unproven_to_string_is_no_string() {
    for (body, native) in [
        ("return x.toString() == '42';", " == \"42\""),
        ("return x.toString() ? 1 : 2;", "!= \"\""),
        ("return 'x' + x.toString();", "\"x\" + _js_m_toString"),
        ("return `<${x.toString()}>`;", "+ _js_m_toString"),
    ] {
        let py = compile(&format!("export function f(x: any): any {{ {body} }}"));
        assert!(
            py.contains("_js_m_toString(x") && !py.contains(native),
            "{body}\n{py}"
        );
    }
}

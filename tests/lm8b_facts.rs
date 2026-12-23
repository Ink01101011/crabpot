//! J105-LM8b (docs/compiler/dictionary.md 2.7, *Whose object it may be*): a site claims what a builtin answers
//! only where its receiver is proven a builtin's, whoever imports the module; where it claims nothing, the
//! text in a loop tests the usual case in line and answers what Node does in the other.
//!
//! `tests/fixtures/lm8b_facts/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26's answer,
//! recorded once by running Node on it.
mod b3_support;

use std::path::Path;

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

//! J105-LM8c (review J105-LMR6): what proves a receiver not nullish or a builtin's, and what does not.
//!
//! `tests/fixtures/lm8c_proofs/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26's answer,
//! recorded once by running Node on it.
mod b3_support;

fn text(name: &str) -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lm8c_proofs");
    std::fs::read_to_string(dir.join(name)).unwrap()
}

fn as_in_node(name: &str, with: &[&str]) {
    let sources: Vec<(String, String)> = std::iter::once(&name)
        .chain(with)
        .map(|n| (format!("src/{n}.ts"), text(&format!("{n}.ts"))))
        .collect();
    let sources: Vec<(&str, &str)> = sources
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    let got = b3_support::try_run(&format!("lm8c-{name}"), &sources, name)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(got.trim_end(), text(&format!("{name}.node.txt")).trim_end());
}

fn compile(source: &str) -> String {
    crabpot::compile(source, "src/m.ts", &b3_support::options()).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn an_own_has_instance_does_not_prove_a_receiver() {
    as_in_node("instance", &["own"]);
}

#[test]
fn a_nullish_object_ends_the_chain_before_its_key() {
    as_in_node("chain_key", &[]);
}

/// A builtin constructor and a class of the module keep the proof: the call tests nothing.
#[test]
fn a_plain_constructor_proves_a_receiver() {
    let tested = |head: &str, class: &str| {
        let py = compile(&format!(
            "{head}\nexport function f(v: any, g: any): any {{ if (v instanceof {class}) return v.concat(g()); return 0; }}"
        ));
        py.contains("else _js_get(v, \"concat\")")
    };
    assert!(!tested("", "Array"));
    assert!(!tested("class A {}", "A"));
    assert!(!tested(
        "class A {} class B extends A { static of(): any { return 1; } }",
        "B"
    ));
    assert!(!tested("class E extends Error {}", "E"));
    assert!(tested(
        "const A: any = { [Symbol.hasInstance]: () => true };",
        "A"
    ));
    let user = "import { Array } from './a.ts'; export function f(v: any, g: any): any { if (v instanceof Array) return v.concat(g()); return 0; }";
    let modules = [("src/a.ts", "export class Array {}"), ("src/b.ts", user)];
    let modules = crabpot::compile_modules(&modules, &b3_support::options()).unwrap();
    let py = &modules
        .iter()
        .find(|m| m.path.ends_with("b.ts"))
        .unwrap()
        .code;
    assert!(py.contains("else _js_get(v, \"concat\")"), "{py}");
    let inside = compile(
        "export class A { x = 1; same(v: any, g: any): any { if (v instanceof A) return v.concat(g()); return 0; } }",
    );
    assert!(!inside.contains("else _js_get(v, \"concat\")"), "{inside}");
}

/// A key that neither runs code nor throws stays an argument.
#[test]
fn a_still_key_is_an_argument() {
    let read = |key: &str| {
        compile(&format!(
            "export function f(v: any, k: any, g: any): any {{ return v?.[{key}]; }}"
        ))
    };
    assert!(read("k").contains("_js_opt_get(v, k)"));
    assert!(read("'a b'").contains("_js_opt_get(v, \"a b\")"));
    let acts = read("g()");
    assert!(
        acts.contains("_JS_UNDEFINED if v is None or v is _JS_UNDEFINED else _js_get(v, "),
        "{acts}"
    );
}

/// LMR6 M1: the Set is filled, and then something else can reach it.
/// LMR6 M2: a body whose typed copy differs in a temporary's number alone has no typed copy.
/// LMR6 group 1: `BigInt(x)` is a BigInt or throws.

//! J105-MA3: the corpus's C14 "other" lines that compile now, each against Node v26.13.0's answer
//! (the `.node.txt` beside its fixture under `tests/fixtures/ma3/`): ambient declarations,
//! abstract classes, integer-like keys in an object literal, `_`-prefixed class members, names
//! whose Python spellings collide, and an exported `let` that its module never assigns.
mod b3_support;

const AMBIENT: &str = include_str!("fixtures/ma3/t33_ambient_declare.ts");
const AMBIENT_NODE: &str = include_str!("fixtures/ma3/t33_ambient_declare.node.txt");

/// An ambient `declare const` / `declare let` binds nothing and emits nothing; a type may name it.
#[test]
fn t33_an_ambient_declaration_emits_nothing() {
    let got = b3_support::run("t33", &[("src/t33.ts", AMBIENT)], "t33");
    assert_eq!(got, AMBIENT_NODE);
    let modules = crabpot::compile_modules(&[("src/t33.ts", AMBIENT)], &b3_support::options())
        .unwrap();
    assert!(!modules[0].code.contains("dummy"), "{}", modules[0].code);
}

/// A value read of an ambient name (Node: a ReferenceError, nothing binds it) stays refused.
#[test]
fn a_value_read_of_an_ambient_name_stays_refused() {
    let src = "declare const ghost: number;\nexport function probe(): number { return ghost + 1; }\n";
    match crabpot::compile_modules(&[("src/g.ts", src)], &b3_support::options()) {
        Ok(m) => panic!("compiled:\n{}", m[0].code),
        Err(lines) => assert!(lines.iter().any(|l| l.contains("ghost")), "{lines:?}"),
    }
}

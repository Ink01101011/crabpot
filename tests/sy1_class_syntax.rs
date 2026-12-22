//! J105-SY1 (C04): class syntax. Each fixture is a directory under `tests/fixtures/sy1/` whose
//! `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's answer, recorded by running
//! Node on the fixture as written (a throw that escapes `probe` recorded as
//! `THROW <name>: <message>`). A fixture the subset refuses is pinned by its refusal sentence;
//! one refused at run time (loud) by the runtime's message.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sy1")
        .join(probe)
}

/// The fixture's modules, as `(src/<file>, text)`, sorted by file name.
fn sources(probe: &str) -> Vec<(String, String)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir(probe))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ts"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            (format!("src/{name}"), std::fs::read_to_string(&p).unwrap())
        })
        .collect()
}

fn refs(owned: &[(String, String)]) -> Vec<(&str, &str)> {
    owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect()
}

fn answers_as_node(probe: &str) {
    let owned = sources(probe);
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    assert_eq!(
        b3_support::run(probe, &refs(&owned), "main"),
        node,
        "{probe}"
    );
}

#[allow(dead_code)]
fn refused(probe: &str, expected: &str) {
    let owned = sources(probe);
    b3_support::refused(&refs(&owned), expected);
}

#[allow(dead_code)]
fn loud(probe: &str, expected: &str) {
    let owned = sources(probe);
    match b3_support::try_run(probe, &refs(&owned), "main") {
        Ok(out) => panic!("{probe}: answered {out:?}, not refused at run time"),
        Err(stderr) => assert!(stderr.contains(expected), "{probe}: {stderr}"),
    }
}

// ---------------------------------------------------------------- row 1: erasures

/// Method, static and constructor overload signatures are erased.
#[test]
fn r1_overloads() {
    answers_as_node("r1_overloads");
}

/// A `declare` field: no own property until written, undefined before, `in` after.
#[test]
fn r1_declare_in() {
    answers_as_node("r1_declare_in");
}

/// Object.keys / entries / spread order with `declare` fields written after the others.
#[test]
fn r1_declare_keys_order() {
    answers_as_node("r1_declare_keys_order");
}

/// A `declare` member in a subclass of an Error class.
#[test]
fn r1_declare_error_sub() {
    answers_as_node("r1_declare_error_sub");
}

/// A type-only `declare namespace` merged with a class, and a non-exported one: erased.
#[test]
fn r1_declare_namespace_merge() {
    answers_as_node("r1_declare_namespace_merge");
}

/// A value read of a name only an ambient namespace binds is Node's ReferenceError.
#[test]
fn r1_declare_namespace_value() {
    answers_as_node("r1_declare_namespace_value");
}

/// `typeof` of that name is "undefined", from a function declared before the namespace.
#[test]
fn r1_ambient_typeof() {
    answers_as_node("r1_ambient_typeof");
}

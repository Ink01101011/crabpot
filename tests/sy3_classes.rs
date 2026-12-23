//! J105-SY3 (C04/C06): the class rows SY2 left. Each fixture is a directory under `tests/fixtures/sy3/` whose
//! `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's answer, recorded by running
//! Node on the fixture as written (a throw that escapes `probe` recorded as
//! `THROW <name>: <message>`). A fixture the subset refuses is pinned by its refusal sentence;
//! one refused at run time (loud) by the runtime's message.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sy3")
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

/// A fixture whose module throws as it loads: Node recorded `THROW <Name>: <message>`; Python raises
/// the runtime's `_Js<Name>` with that message.
fn throws_as_node(probe: &str) {
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    let thrown = node
        .trim_end()
        .strip_prefix("THROW ")
        .unwrap_or_else(|| panic!("{probe}: Node did not throw: {node}"));
    let owned = sources(probe);
    match b3_support::try_run(probe, &refs(&owned), "main") {
        Ok(out) => panic!("{probe}: answered {out:?}, Node threw {thrown}"),
        Err(stderr) => assert!(
            stderr.contains(&format!("_Js{thrown}")),
            "{probe}: {stderr}"
        ),
    }
}

// J105-SY3 (driver note after SY2X): a base constructor's returned object is `this` of every compiled
// class whose `super()` reaches it: their public fields are defined on it, in order, and `new` answers
// it. Ordinary constructors are unchanged.
#[test]
fn a_base_constructor_object_is_this_of_each_subclass() {
    for probe in [
        "cr01_ctor_return_three_levels",
        "cr04_ctor_return_other_instance",
        "cr05_ctor_return_frozen",
        "cr06_ctor_return_conditional",
        "cr07_ctor_return_no_fields_sub",
        "cr10_ordinary_ctor_unchanged",
    ] {
        answers_as_node(probe);
    }
}

// A subclass that needs more of `this` than its public fields stays loud: statements after `super()`,
// a private member, or an object that is neither a plain object nor a class instance.
#[test]
fn a_base_constructor_object_a_subclass_cannot_take_stays_loud() {
    loud(
        "cr11_ctor_return_derived_body_declared",
        "a derived constructor that uses this after a base constructor returned another object",
    );
    loud(
        "cr08_ctor_return_private_field_sub",
        "a derived constructor that uses this after a base constructor returned another object",
    );
    loud(
        "cr09_ctor_return_array",
        "a class field defined on an object a base constructor returned",
    );
    refused(
        "cr02_ctor_return_derived_body_uses_this",
        "this.w for a member the class does not declare",
    );
    refused(
        "cr03_ctor_return_field_uses_this",
        "this.z for a member the class does not declare",
    );
}

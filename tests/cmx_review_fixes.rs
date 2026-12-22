//! J105-CMX: the review findings on job CM (J105-CMR). Each fixture is a directory under
//! `tests/fixtures/cmx/` whose `main.ts` exports `probe()`; `main.node.txt` is Node v26.13.0's
//! answer, recorded by the reviewer running Node on the fixture as written. A fixture whose
//! silent answer the fix turns into a refusal is pinned by its refusal sentence.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/cmx")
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

fn refused(probe: &str, expected: &str) {
    let owned = sources(probe);
    b3_support::refused(&refs(&owned), expected);
}

/// B1: `stack` on an Error subclass is not a bag member (V8's own, non-enumerable `stack`):
/// reading it before any assignment answered `undefined` where Node answers a string.
#[test]
fn b1_r03_error_stack_read() {
    refused(
        "r03_error_stack_read_in_class",
        "this.stack for a member the class does not declare",
    );
}

/// B1: an assigned `stack` was listed in own keys and spread; Node keeps it out.
#[test]
fn b1_s02_error_stack_keys() {
    refused(
        "s02_error_stack_keys",
        "this.stack for a member the class does not declare",
    );
}

/// B1: `'stack' in this` before the assignment answered false; Node answers true.
#[test]
fn b1_s03_error_stack_in_before() {
    refused(
        "s03_error_stack_in_before",
        "this.stack for a member the class does not declare",
    );
}

/// B2: `'mro' in inst` answered true before `this.mro` was assigned (`type.mro` through the
/// metaclass); Node answers false.
#[test]
fn b2_s01_mro_in() {
    answers_as_node("s01_mro_in");
}

/// B3: writing an instance property named like a static getter ran the getter (`_js_put`'s
/// `getattr` invoked the descriptor); Node never calls it.
#[test]
fn b3_y01_static_get_outside_write() {
    answers_as_node("y01_static_get_outside_write");
}

/// B3: a throwing static getter made the instance write throw; Node writes the property.
#[test]
fn b3_y02_static_get_throw_outside_write() {
    answers_as_node("y02_static_get_throw_outside_write");
}

/// B4: a bag member `then` made the instance a thenable in JS (`await` calls it, Node answers
/// `number`); crabpot's `await` answered the instance (`object`).
#[test]
fn b4_s10_then_member() {
    refused(
        "s10_then_member",
        "this.then for a member the class does not declare",
    );
}

/// B4: the same through an async function's return.
#[test]
fn b4_s11_then_member_resolve() {
    refused(
        "s11_then_member_resolve",
        "this.then for a member the class does not declare",
    );
}

/// B5: a write to a frozen Error-subclass instance named the receiver `#<Sub>`; V8 names it by
/// its no-side-effect ErrorToString (`Error: s`).
#[test]
fn b5_s21_member_inherited_freeze() {
    answers_as_node("s21_member_inherited_freeze");
}

/// B5: the same for a declared field (pre-existing at the base).
#[test]
fn b5_t02_frozen_error_declared_field() {
    answers_as_node("t02_frozen_error_declared_field");
}

/// B5: the reviewer's four `nodecheck.mjs` cases (a message, none, a `name`, an empty message),
/// an empty `name`, a user `toString` (not called) and an inherited `name`; the "not extensible"
/// text is unchanged.
#[test]
fn b5_error_texts() {
    answers_as_node("b5_error_texts");
}

/// B5: the name and message are read as data, no code run: a non-string `name` (a number,
/// `undefined`, a getter) or `message` counts as empty, and a static getter `name` is the
/// constructor's, not the instance's.
#[test]
fn b5_error_data() {
    answers_as_node("b5_error_data");
}

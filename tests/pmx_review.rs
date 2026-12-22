//! J105-PMX: the prototype model's review findings (J105-PMR B1-B6, SY2R B3, the merge with main),
//! each a regression test on generic fixtures under `tests/fixtures/pmx/`. Each fixture's
//! `.node.txt` was recorded once by running Node v26.13.0 on the fixture as written, and is never
//! edited. At the start SHA (`be98f98`, the merge of main into the prototype model) every test here
//! answered differently from Node (silently), except where its comment says otherwise.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/pmx/", $name, ".mjs")),
            include_str!(concat!("fixtures/pmx/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        match b3_support::try_run_entry(&format!("pmx-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// The merge: a static method that reads `this` in a closure is written as a module-level
/// function (mypyc's closure rule), and its keyword-only `this` is handed on by name.
#[test]
fn static_this_in_hoisted_method() {
    agree(&[fixture!("static_this_closure")]);
}

/// PMR B1: `new.target` is the constructor only for the call `new` made: not for
/// `Parent.call(this)` inside a constructor, a method called from one, or `F.call(this)` inside
/// `F` (which recursed at the start).
#[test]
fn new_target_under_parent_call() {
    agree(&[
        fixture!("new_target_parent_call"),
        fixture!("new_target_call_inside_ctor"),
        fixture!("new_target_method_from_ctor"),
    ]);
}

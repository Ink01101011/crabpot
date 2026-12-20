//! J105-HP1, CPR F2: a host subclass of the runtime's `_JsMap` or `_JsSet` that builds its own
//! storage and skips the base `__init__` leaves the `_watch` slot unset. Every read of the slot must
//! tolerate that: the live walk, `delete` and `clear` answer as for a built-in Map or Set, which are
//! Node v26.13.0's answers (`tests/fixtures/runtime_watch/scenario.node.txt`, from `scenario.mjs`). `forEach`
//! on a subclass (with or without the base `__init__`) answers as on a subclass of Map or Set (J105-HPX).
mod dr_support;

use dr_support::rt;

const SCENARIO: &str = include_str!("fixtures/runtime_watch/scenario.py");
const NODE: &str = include_str!("fixtures/runtime_watch/scenario.node.txt");

#[test]
fn a_subclass_that_skips_init_walks_and_mutates_as_node_does() {
    let out = rt(SCENARIO).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, NODE);
}

//! DR-T10 (#48): `match`, `matchAll`, `replace`, `replaceAll` and `split` on `new RegExp` values,
//! and the `d` flag.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/dr/m01_methods.ts");
const NODE: &str = include_str!("fixtures/dr/m01_methods.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-m01", &[("src/m01.ts", SOURCE)], "m01");
    assert_eq!(got, NODE);
}

const STATE_SOURCE: &str = include_str!("fixtures/dr/m02_v8_and_state.ts");
const STATE_NODE: &str = include_str!("fixtures/dr/m02_v8_and_state.node.txt");

#[test]
fn state_and_v8_split_answer_as_node() {
    // `lastIndex` side effects of each method, the `d` flag on `matchAll`, an absent group, and
    // V8's split (a plain search without `y`, the sticky algorithm with it).
    let got = b3_support::run("dr-m02", &[("src/m02.ts", STATE_SOURCE)], "m02");
    assert_eq!(got, STATE_NODE);
}

const LOOPS_SOURCE: &str = include_str!("fixtures/dr/rx01_loops.ts");
const LOOPS_NODE: &str = include_str!("fixtures/dr/rx01_loops.node.txt");

#[test]
fn whole_loop_shortcuts_answer_as_node() {
    // J105-RX1: a `g` loop run by `finditer` / `findall` up to its first empty match (and, under
    // `u`, up to an end before a trail surrogate), `test` / `exec` without `g` searching from 0
    // and leaving `lastIndex` alone, and a `str` replacement searched before it is planned.
    let got = b3_support::run("dr-rx01", &[("src/rx01.ts", LOOPS_SOURCE)], "rx01");
    assert_eq!(got, LOOPS_NODE);
}

const GUARD_SOURCE: &str = include_str!("fixtures/dr/rx02_guard.ts");
const GUARD_NODE: &str = include_str!("fixtures/dr/rx02_guard.node.txt");

#[test]
fn shortcut_edges_answer_as_node() {
    // J105-RXX (m3 of J105-RXR): what rx01 lacks, J105-RXR's probes and Node 26.13.0 record (and two
    // astral `findall` runs without `u`, recorded here):
    // `match` with `g` on a non-ASCII or astral subject (`findall`, then `_js_from_units`), a
    // regex without `g` with `lastIndex` preset, a `gu` loop whose match ends before a lone trail
    // surrogate (the cut in `_js_regexp_all`), and an astral or lone-surrogate literal replacement.
    let got = b3_support::run("dr-rx02", &[("src/rx02.ts", GUARD_SOURCE)], "rx02");
    assert_eq!(got, GUARD_NODE);
}

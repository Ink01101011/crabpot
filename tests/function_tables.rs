//! A function table built by a spread, or held in a `let` that is assigned again: each call reads
//! the table when it runs. The answers are what Node v26.13.0 printed for
//! `tests/fixtures/function_tables.ts` (`probe()`, in `function_tables.node.txt`).

mod node_probe;
use node_probe::{compile, mutated, run};

const SOURCE: &str = include_str!("fixtures/function_tables.ts");
const NODE: &str = include_str!("fixtures/function_tables.node.txt");

const PROBE: &str =
    "from pkg import _crabpot_runtime as r, m\nprint(r._js_json_stringify(m.probe()))\n";

#[test]
fn spread_and_let_tables_answer_like_node() {
    let code = compile("m", SOURCE).code;
    let runtime = crabpot::runtime_single();
    assert_eq!(run("tables", runtime, &code, PROBE), NODE.trim_end());
    // The `let` table read once, before the loop that reassigns it, not at each call.
    let early = mutated(&code, "    i = 0\n", "    first = held\n    i = 0\n");
    let early = mutated(
        &early,
        "_js_v4 = _js_call_member(held, ",
        "_js_v4 = _js_call_member(first, ",
    );
    assert_ne!(run("tables-early", runtime, &early, PROBE), NODE.trim_end());
    // The spread as the object itself, not a copy of it.
    let alias = mutated(
        &code,
        "spread: _JsAny = {**_js_spread(_base)}",
        "spread: _JsAny = _base",
    );
    assert_ne!(run("tables-alias", runtime, &alias, PROBE), NODE.trim_end());
    // Each mutant ran to an answer: a mutant that only crashes shows nothing.
    for (test, mutant) in [("tables-early-ran", &early), ("tables-alias-ran", &alias)] {
        assert!(run(test, runtime, mutant, PROBE).starts_with('['), "{test}");
    }
}

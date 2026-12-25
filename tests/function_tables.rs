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
    // The table read once, at the function's start, not at each call.
    let mutant = mutated(&code, "def probe():\n", "def probe():\n    first = held\n");
    let mutant = mutated(&mutant, "held = ", "_unused = ");
    assert_ne!(
        run("tables-early", runtime, &mutant, PROBE),
        NODE.trim_end()
    );
}

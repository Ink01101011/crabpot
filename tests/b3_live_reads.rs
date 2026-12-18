//! ADLC B3 (#27), B3-X1: an array callback that grows, shrinks or overwrites its receiver, and
//! `flat(Infinity)` over deep nesting. The expected values are Node 26.13.0's.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t24_live_reads.ts");
const NODE: &str = include_str!("fixtures/b3/t24_live_reads.node.txt");

#[test]
fn callbacks_read_the_receiver_live_as_node() {
    let got = b3_support::run("t24", &[("src/t24.ts", SOURCE)], "t24");
    assert_eq!(got, NODE);
}

const BOUNDED: &str = include_str!("fixtures/b3/t26_inline_bounded.ts");
const BOUNDED_NODE: &str = include_str!("fixtures/b3/t26_inline_bounded.node.txt");

#[test]
fn inline_callbacks_reaching_the_receiver_answer_as_node() {
    let got = b3_support::run("t26", &[("src/t26.ts", BOUNDED)], "t26");
    assert_eq!(got, BOUNDED_NODE);
}

/// Node answers `[2,4,null]` (and the like) with a hole where the receiver shrank; crabpot
/// refuses loudly rather than hand out a holey list typed `number[]`.
#[test]
fn map_over_a_shrinking_receiver_is_refused() {
    for entry in ["mapShrinks", "mapShrinksGetter", "mapShrinksBlock"] {
        let source =
            format!("{BOUNDED}\nexport function probe2(): string {{ return {entry}(); }}\n");
        let shrunk =
            b3_support::try_run_entry("t26c", &[("src/t26c.ts", &source)], "t26c", "probe2")
                .unwrap_err();
        assert!(shrunk.contains("shrunk during map"), "{entry}: {shrunk}");
    }
}

fn flat_source(depth: usize) -> String {
    format!(
        "export function probe(): string {{\n  let a: unknown[] = [1];\n  for (let i = 0; i < {depth}; i++) {{\n    a = [a];\n  }}\n  return JSON.stringify(a.flat(Infinity));\n}}\n"
    )
}

#[test]
fn flat_infinity_is_iterative() {
    // Node 26.13.0: depth 999 answers `[1]`.
    let got = b3_support::run("t24b", &[("src/t24b.ts", &flat_source(999))], "t24b");
    assert_eq!(got, "[1]\n");
}

#[test]
fn flat_past_1000_levels_is_refused() {
    // Node's RangeError depends on its stack; crabpot refuses past a depth Node always handles.
    let err =
        b3_support::try_run("t24c", &[("src/t24c.ts", &flat_source(1001))], "t24c").unwrap_err();
    assert!(
        err.contains("flat() deeper than 1000 levels is outside the subset"),
        "{err}"
    );
}

#[test]
fn flat_of_a_cycle_is_refused() {
    let source = "export function probe(): string {\n  const a: unknown[] = [1];\n  a.push(a);\n  return JSON.stringify(a.flat(Infinity));\n}\n";
    let err = b3_support::try_run("t24d", &[("src/t24d.ts", source)], "t24d").unwrap_err();
    assert!(
        err.contains("flat() of a cyclic array is outside the subset"),
        "{err}"
    );
}

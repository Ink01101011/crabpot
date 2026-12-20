//! ADLC B3 (#27), R2.15: block case bodies and the last clause of a `switch`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t15_switch_block.ts");
const NODE: &str = include_str!("fixtures/b3/t15_switch_block.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t15", &[("src/t15.ts", SOURCE)], "t15");
    assert_eq!(got, NODE);
}

const EDGES: &str = include_str!("fixtures/b3/t15e_switch_block_edges.ts");
const EDGES_NODE: &str = include_str!("fixtures/b3/t15e_switch_block_edges.node.txt");

#[test]
fn edges_answer_as_node() {
    let got = b3_support::run("t15e", &[("src/t15e.ts", EDGES)], "t15e");
    assert_eq!(got, EDGES_NODE);
}

fn wrap(body: &str) -> String {
    format!("export function probe(): string {{\n{body}\nreturn '';\n}}\n")
}

fn stays_refused(name: &str, body: &str, construct: &str) {
    let src = wrap(body);
    b3_support::refused(&[(&format!("src/{name}.ts"), &src)], construct);
}

#[test]
fn a_clause_that_falls_through_stays_refused() {
    stays_refused(
        "fall",
        "const o: string[] = []; const n = 1;\nswitch (n) { case 1: { o.push('a'); } case 2: o.push('b'); break; }",
        "switch case that falls through",
    );
}

#[test]
fn a_default_that_is_not_last_stays_refused() {
    stays_refused(
        "deflt",
        "let r = ''; const n = 1;\nswitch (n) { default: r = 'd'; break; case 1: r = 'one'; break; }",
        "default that is not the last",
    );
}

#[test]
fn a_declaration_without_braces_that_another_clause_names_is_refused() {
    // Node: ReferenceError reading `a` in case 2 (its `let` is bound for the whole switch body but
    // not initialized); Python would raise UnboundLocalError.
    stays_refused(
        "tdz",
        "let r = ''; const n = 2;\nswitch (n) { case 1: let a = 1; r += a; break; case 2: r += String(a); break; }",
        "declaration shared by the clauses of a switch",
    );
}

const CASE_LOOP: &str = include_str!("fixtures/b3/t15l_case_blocks_loop.ts");
const CASE_LOOP_NODE: &str = include_str!("fixtures/b3/t15l_case_blocks_loop.node.txt");

/// J105-MA2 (CPR F1): it was refused while the loop's declarations were folded by name (the
/// second `const l` ended after the first closure); each closure now reads its own declaration.
#[test]
fn a_closure_over_a_name_two_case_blocks_declare_answers_in_a_loop() {
    let got = b3_support::run("t15l", &[("src/t15l.ts", CASE_LOOP)], "t15l");
    assert_eq!(got, CASE_LOOP_NODE);
}

#[test]
fn a_break_that_does_not_end_the_last_clause_stays_refused() {
    stays_refused(
        "midbreak",
        "const n = 1; let r = 0;\nswitch (n) { case 1: { if (r === 0) break; r = 2; } }",
        "break that does not end its switch case",
    );
}

const REDECLARED: &str = "closure over a block-scoped binding whose name is declared again";

fn captured(name: &str, body: &str) {
    let src = format!(
        "export function probe(): string {{\n  const o: string[] = [];\n  let f: () => string = () => 'none';\n{body}\n  o.push(f());\n  return JSON.stringify(o);\n}}\n"
    );
    b3_support::refused(&[(&format!("src/{name}.ts"), &src)], REDECLARED);
}

#[test]
fn a_closure_over_a_case_block_binding_declared_again_later_is_refused() {
    // Node: "a" (the closure keeps its own block's `y`); Python's one function-wide `y` is "later".
    captured(
        "c1",
        "  switch (o.length) { case 0: { let y = 'a'; f = () => y; break; } case 1: { o.push('t'); break; } }\n  let y = 'later';\n  o.push(y);",
    );
    captured(
        "c5",
        "  switch (o.length) { case 0: { let y = 'a'; f = () => y; break; } case 1: { o.push('t'); break; } }\n  for (let y = 0; y < 1; y++) { o.push('loop' + y); }",
    );
}

#[test]
fn a_closure_over_a_brace_less_case_binding_declared_again_later_is_refused() {
    captured(
        "g3",
        "  switch (o.length) { case 0: let y = 'a'; f = () => y; break; case 1: o.push('t'); break; }\n  const y = 'later';\n  o.push(y);",
    );
}

#[test]
fn a_closure_over_a_plain_block_binding_declared_again_later_is_refused() {
    captured(
        "d1",
        "  if (o.length === 0) { let y = 'a'; f = () => y; }\n  let y = 'later';\n  o.push(y);",
    );
    captured(
        "d2",
        "  { let y = 'a'; f = () => y; }\n  let y = 'later';\n  o.push(y);",
    );
}

#[test]
fn a_block_binding_declared_once_is_still_captured_as_node() {
    let src = "export function probe(): string {\n  const o: string[] = [];\n  let f: () => string = () => 'none';\n  switch (o.length) { case 0: { const y = 'a'; f = () => y; break; } default: { o.push('t'); } }\n  { const z = 'z'; const g = () => z; o.push(g()); }\n  o.push(f());\n  return JSON.stringify(o);\n}\n";
    let got = b3_support::run("once", &[("src/once.ts", src)], "once");
    assert_eq!(got.trim(), "[\"z\",\"a\"]");
}

#[test]
fn a_labelled_continue_in_a_case_stays_refused() {
    stays_refused(
        "lcont",
        "outer: for (const x of [1, 2]) { switch (x) { case 1: continue outer; default: break; } }",
        "labelled",
    );
}

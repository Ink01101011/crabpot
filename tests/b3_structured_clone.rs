//! ADLC B3 (#27), R2.22: `structuredClone` (owner ruling 2026-12-18).
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t22_structured_clone.ts");
const NODE: &str = include_str!("fixtures/b3/t22_structured_clone.node.txt");

#[test]
fn t22_structured_clone() {
    let got = b3_support::run("t22", &[("src/t22.ts", SOURCE)], "t22");
    assert_eq!(got, NODE);
}

#[test]
fn class_instance_and_function_are_refused_at_run_time() {
    let source = "class C { x = 1; }\n\
        export function probe(): string { return JSON.stringify(structuredClone(new C())); }\n";
    let err = b3_support::try_run("t22b", &[("src/t22b.ts", source)], "t22b").unwrap_err();
    assert!(
        err.contains("structuredClone of C is outside the subset"),
        "{err}"
    );
    let source =
        "export function probe(): string { return String(structuredClone({ f: () => 1 })); }\n";
    let err = b3_support::try_run("t22c", &[("src/t22c.ts", source)], "t22c").unwrap_err();
    assert!(
        err.contains("structuredClone of function is outside the subset"),
        "{err}"
    );
}

#[test]
fn keeps_holes_cycles_sets_and_drops_frozen() {
    let source = "export function probe(): string {\n\
        const a: number[] = new Array(3);\n\
        a[1] = 5;\n\
        const o = { x: 1, y: [1] };\n\
        const f = Object.freeze({ k: 1 });\n\
        const s = new Set<object>([o]);\n\
        const c = structuredClone(s);\n\
        const items = [...c];\n\
        const g = structuredClone(f);\n\
        const b = structuredClone(a);\n\
        return JSON.stringify([Object.isFrozen(g), items[0] === o, structuredClone(5), structuredClone(null), 0 in b, 1 in b, b.length]);\n\
        }\n";
    let got = b3_support::run("t22d", &[("src/t22d.ts", source)], "t22d");
    assert_eq!(got.trim(), "[false,false,5,null,false,true,3]");
}

#[test]
fn an_options_argument_is_refused_at_compile_time() {
    let source = "export function probe(): string { return JSON.stringify(structuredClone({ a: 1 }, {})); }\n";
    b3_support::refused(
        &[("src/t22e.ts", source)],
        "argument count for structuredClone()",
    );
}

#[test]
fn other_uses_of_global_this_stay_refused() {
    let source = "export function probe(): string { return String(globalThis.parseInt(\"1\")); }\n";
    b3_support::refused(&[("src/t22f.ts", source)], "globalThis");
}

#[test]
fn deep_nesting_is_cloned_as_node_does() {
    const DEEP: &str = include_str!("fixtures/b3/t22_structured_clone_deep.ts");
    const DEEP_NODE: &str = include_str!("fixtures/b3/t22_structured_clone_deep.node.txt");
    let got = b3_support::run("t22g", &[("src/t22g.ts", DEEP)], "t22g");
    assert_eq!(got, DEEP_NODE);
}

/// Node throws a RangeError for a clone nested ~2385 levels (an object chain; ~1194 with a 500 KB
/// stack); the subset never answers where Node throws, so it refuses past 1000 levels (the root
/// is level 1). The limit itself answers as Node does; one more is refused.
const CHAIN: &str = "interface N { next?: N }\n\
    export function probe(): string {\n\
      const root: N = {};\n\
      let cur = root;\n\
      for (let i = 0; i < LINKS; i++) { const nx: N = {}; cur.next = nx; cur = nx; }\n\
      const c = structuredClone(root);\n\
      let d = 1;\n\
      let p = c;\n\
      while (p.next !== undefined) { p = p.next; d++; }\n\
      return JSON.stringify([d, c === root]);\n\
    }\n";

#[test]
fn nesting_at_the_depth_limit_answers_as_node() {
    let source = CHAIN.replace("LINKS", "999");
    let got = b3_support::run("t22h", &[("src/t22h.ts", &source)], "t22h");
    assert_eq!(got.trim(), "[1000,false]");
}

#[test]
fn nesting_past_the_depth_limit_is_refused() {
    let source = CHAIN.replace("LINKS", "1000");
    let err = b3_support::try_run("t22j", &[("src/t22j.ts", &source)], "t22j").unwrap_err();
    assert!(
        err.contains("structuredClone nesting deeper than 1000 levels is outside the subset"),
        "{err}"
    );
}

/// B3-T22F1: Python has function scope, so a block-scoped binding named like a global function
/// the compiler maps to a runtime helper (`structuredClone`, `parseInt`, ...) would leak into
/// the calls after the block. Refused at compile time, naming the binding.
#[test]
fn block_scoped_shadows_of_global_functions_are_refused() {
    let bodies = [
        ("forof", "for (const NAME of [f]) { a = NAME(ARG); }"),
        ("block", "{ const NAME = f; a = NAME(ARG); }"),
        ("if", "if (a === 0) { const NAME = f; a = NAME(ARG); }"),
        (
            "for",
            "for (let NAME = f, i = 0; i < 1; i++) { a = NAME(ARG); }",
        ),
        (
            "catch",
            "try { throw new Error('x'); } catch (NAME) { a = 1; }",
        ),
        (
            "switch",
            "switch (a) { case 0: { const NAME = f; a = NAME(ARG); } }",
        ),
    ];
    for (name, arg) in [("structuredClone", "[1]"), ("parseInt", "\"7\"")] {
        for (shape, body) in bodies {
            let body = body.replace("NAME", name).replace("ARG", arg);
            let source = format!(
                "export function probe(): string {{\n  const f = (x: unknown): number => 8;\n  let a = 0;\n  {body}\n  const b = {name}({arg});\n  return JSON.stringify([a, b]);\n}}\n"
            );
            let file = format!("src/t22s{}{shape}.ts", name.len());
            b3_support::refused(&[(file.as_str(), &source)], &format!("`{name}`"));
        }
    }
}

/// A name declared at the function's own level is function-scoped in JS too: it stays accepted,
/// and answers as Node does (the call is to the local; so are those after it).
#[test]
fn function_scoped_declaration_of_a_global_name_still_answers_as_node() {
    let source = "export function probe(): string {\n\
        const structuredClone = (x: number[]): number => 8;\n\
        const parseInt = (x: string): number => 99;\n\
        return JSON.stringify([structuredClone([1]), parseInt(\"7\")]);\n\
        }\n";
    let got = b3_support::run("t22i", &[("src/t22i.ts", source)], "t22i");
    assert_eq!(got.trim(), "[8,99]");
}

/// B3-T22F2: V8 walks depth-first, so a DAG whose nodes are all one level from the root but
/// chained to each other is as deep as the chain. A breadth-first depth measure answers where
/// Node throws a RangeError.
const DAG: &str = "interface N { next?: N }\n\
    export function probe(): string {\n\
      const nodes: N[] = [];\n\
      for (let i = 0; i <= COUNT; i++) { nodes.push({}); }\n\
      for (let i = 0; i < COUNT; i++) { nodes[i].next = nodes[i + 1]; }\n\
      const c = structuredClone({ all: nodes });\n\
      return JSON.stringify([c.all.length, c.all[0].next === c.all[1]]);\n\
    }\n";

#[test]
fn dag_depth_is_measured_along_the_depth_first_walk() {
    let source = DAG.replace("COUNT", "5000");
    let err = b3_support::try_run("t22k", &[("src/t22k.ts", &source)], "t22k").unwrap_err();
    assert!(
        err.contains("structuredClone nesting deeper than 1000 levels is outside the subset"),
        "{err}"
    );
}

#[test]
fn dag_within_the_limit_answers_as_node() {
    const DAG_TS: &str = include_str!("fixtures/b3/t22_structured_clone_dag.ts");
    const DAG_NODE: &str = include_str!("fixtures/b3/t22_structured_clone_dag.node.txt");
    let got = b3_support::run("t22l", &[("src/t22l.ts", DAG_TS)], "t22l");
    assert_eq!(got, DAG_NODE);
}

#[test]
fn float64_array_binding_in_a_block_is_refused() {
    let source = "export function probe(): string {\n  let a = 0;\n  { const Float64Array = 1; a = Float64Array; }\n  return String(a);\n}\n";
    b3_support::refused(&[("src/t22m.ts", source)], "`Float64Array`");
}

/// B3-T22F3: V8 visits an object's array-index keys (up to 2^32 - 2) first, ascending, then the
/// rest in insertion order; a depth measure must follow, not Python's insertion order.
const KEYS: &str = "interface N { next?: N }\n\
    export function probe(): string {\n\
      const nodes: N[] = [];\n\
      for (let i = 0; i <= 5000; i++) { nodes.push({}); }\n\
      for (let i = 0; i < 5000; i++) { nodes[i].next = nodes[i + 1]; }\n\
      const root: Record<string, N[]> = {};\n\
      root[\"late\"] = nodes.slice().reverse();\n\
      root[\"KEY\"] = [nodes[0]];\n\
      const c = structuredClone(root);\n\
      return JSON.stringify([c[\"late\"].length, Object.keys(c)]);\n\
    }\n";

#[test]
fn index_keys_are_walked_first_as_v8_does() {
    for key in ["0", "1", "4294967294"] {
        let source = KEYS.replace("KEY", key);
        let name = format!("t22n{}", key.len());
        let file = format!("src/{name}.ts");
        let err = b3_support::try_run(&name, &[(file.as_str(), &source)], &name).unwrap_err();
        assert!(
            err.contains("structuredClone nesting deeper than 1000 levels is outside the subset"),
            "{key}: {err}"
        );
    }
}

#[test]
fn a_key_that_is_not_an_index_keeps_insertion_order() {
    // Node 26.13.0 answers: "late" is walked first, so the head's chain is already copied.
    let source = KEYS.replace("KEY", "4294967295");
    let got = b3_support::run("t22o", &[("src/t22o.ts", &source)], "t22o");
    assert_eq!(got.trim(), "[5001,[\"late\",\"4294967295\"]]");
}

#[test]
fn integer_keys_within_the_limit_answer_as_node() {
    const KEYS_TS: &str = include_str!("fixtures/b3/t22_structured_clone_keys.ts");
    const KEYS_NODE: &str = include_str!("fixtures/b3/t22_structured_clone_keys.node.txt");
    let got = b3_support::run("t22p", &[("src/t22p.ts", KEYS_TS)], "t22p");
    assert_eq!(got, KEYS_NODE);
}

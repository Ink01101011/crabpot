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

/// Node throws a RangeError somewhere past ~2000 levels (its stack size); the subset answers at
/// any depth, so there is no Node answer to pin at 10000: only that it does not crash.
#[test]
fn very_deep_nesting_does_not_overflow_the_python_stack() {
    const DEEP: &str = include_str!("fixtures/b3/t22_structured_clone_deep.ts");
    let source = DEEP.replace("[1500]", "[10000]");
    let got = b3_support::run("t22h", &[("src/t22h.ts", &source)], "t22h");
    assert_eq!(got.trim(), "[10000,false]");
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

//! J105-CP1: a name declared in two blocks of one function. Python gives the function one binding
//! per name, JS one per block: a write is checked against the declaration it reaches in JS, a
//! thunk (`&&`, `||`, `??`) reads the binding that stands, and a closure over a block's `const`
//! binds its own copy. What one Python binding cannot answer as Node stays refused.
mod b3_support;

const TWINS: &str = include_str!("fixtures/b3/t23_block_twins.ts");
const TWINS_NODE: &str = include_str!("fixtures/b3/t23_block_twins.node.txt");
const CAPTURE: &str = include_str!("fixtures/b3/t24_block_capture.ts");
const CAPTURE_NODE: &str = include_str!("fixtures/b3/t24_block_capture.node.txt");

/// A `let` twin of a `const` (sibling blocks, two loops, a block `const` before the function's own
/// `let`, a block `let` before the function's own `const`, switch case blocks) is assigned as Node
/// assigns it.
#[test]
fn t23_a_let_twin_of_a_const_is_assigned() {
    let got = b3_support::run("t23", &[("src/t23.ts", TWINS)], "t23");
    assert_eq!(got, TWINS_NODE);
}

/// A thunk reads a block binding whose name is declared again; a closure over a block `const`
/// (stored and called after the function's own `let` of the name is assigned, in a case block,
/// nested) answers the `const`'s value.
#[test]
fn t24_thunks_and_closures_over_a_block_const() {
    let got = b3_support::run("t24", &[("src/t24.ts", CAPTURE)], "t24");
    assert_eq!(got, CAPTURE_NODE);
}

/// The closure binds the block `const` as a keyword-only default, after `*_js_extra`, when every
/// declaration of the name is a `const`. J105-MA2: a name also declared `let` gives each block
/// declaration its own Python local instead (`_jsb<n>_<name>`), as `label` in t24.
#[test]
fn t24_the_closure_binds_the_const_as_a_default() {
    let src = "export function probe(): string {\n  const n = Number(\"1\");\n  const fs: Array<() => string> = [];\n  if (n > 0) { const label = \"a\"; fs.push(() => label); }\n  else { const label = \"b\"; fs.push(() => label); }\n  return fs.map((f) => f()).join();\n}\n";
    let modules = crabpot::compile_modules(&[("src/c.ts", src)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("*_js_extra, label=label)"), "{code}");
    let modules =
        crabpot::compile_modules(&[("src/t24.ts", CAPTURE)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(
        code.contains("_label = \"second\"") && code.contains("        _jsb"),
        "{code}"
    );
}

fn wrap(body: &str) -> String {
    format!(
        "export function probe(): string {{\n  const n = 1;\n  const fs: Array<() => number> = [];\n  {body}\n  return String(fs.length);\n}}\n"
    )
}

const REDECLARED: &str =
    "closure over a block-scoped binding whose name is declared again in this function";

/// A write to the `const` itself stays refused, whatever its twins are.
#[test]
fn a_write_to_the_const_twin_stays_refused() {
    let cases = [
        "if (n > 0) { const w = 1;\n  // @ts-ignore\n  w = 2; fs.push(() => w); } else { let w = 0; w++; }",
        "if (n > 0) { let w = 1; w++; }\n  const w = 2;\n  // @ts-ignore\n  w += 1;",
        "for (const x of [1]) {\n  // @ts-ignore\n  x++; }\n  for (let x = 0; x < 1; x++) { fs.push(() => 0); }",
        "if (n > 0) { const w = 1; const g = (): void => {\n  // @ts-ignore\n  w = 3; }; g(); }\n  let w = 0; w++;",
    ];
    for (i, body) in cases.iter().enumerate() {
        let name = format!("src/w{i}.ts");
        b3_support::refused(&[(&name, &wrap(body))], "const binding `");
    }
}

/// What a keyword default cannot bind stays refused: a closure made before the `const`'s
/// declaration ends (it might run in the TDZ), and one over a `const` declared directly in a
/// `switch` case (a jump may enter the case past it). J105-MA2: a closure over a block `let`,
/// one that assigns the binding and one over the function's own `let` beside a block `const`
/// now read the block declaration's own Python local (`tests/scopes_ma2.rs`, t30).
#[test]
fn closures_a_default_cannot_bind_stay_refused() {
    let cases = [
        "if (n > 0) { const g = (): number => x; const x = 1; fs.push(g); }\n  let x = 2; x++;",
        "switch (n) { case 0: const x = 1; fs.push(() => x); break; default: }\n  { let x = 3; x++; }",
    ];
    for (i, body) in cases.iter().enumerate() {
        let name = format!("src/r{i}.ts");
        b3_support::refused(&[(&name, &wrap(body))], REDECLARED);
    }
}

//! J105-MA2: scopes and closures. Function declarations bound before the module's statements run
//! (#52), arrow default parameters (#51), loop closures resolved per declaration, block twins with
//! their own Python locals, and the destructuring forms of C09.
mod b3_support;

const HOISTING: &str = include_str!("fixtures/b3/t27_function_hoisting.ts");
const HOISTING_NODE: &str = include_str!("fixtures/b3/t27_function_hoisting.node.txt");

/// #52: a module-level `const`, an object literal, an array, a call and an arrow run at module
/// time each read a function declared below them, as Node reads it.
#[test]
fn t27_a_module_statement_reads_a_later_function() {
    let got = b3_support::run("t27", &[("src/t27.ts", HOISTING)], "t27");
    assert_eq!(got, HOISTING_NODE);
}

/// #52: the issue's module: the `def` is emitted before the binding that reads it, and a module
/// that reads no function early keeps its order.
#[test]
fn t27_the_def_moves_only_when_read_early() {
    let src = "export const a = later;\nexport function later(): string { return \"ok\"; }\n";
    let modules = crabpot::compile_modules(&[("src/b.ts", src)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    let def = code.find("def later(").expect("def");
    let read = code.find("a: _JsAny = later").expect("binding");
    assert!(def < read, "{code}");
    let src = "export function f(): number { return K; }\nexport const K = 1;\n";
    let modules = crabpot::compile_modules(&[("src/c.ts", src)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(
        code.find("def f(").unwrap() < code.find("K: _JsAny = 1").unwrap(),
        "{code}"
    );
}

/// #52: a function declaration nested in a function body is never a `NameError` at run time.
/// J105-FM2 (FM1 spec 8.1): one at the top level of the body is hoisted (made before the body's
/// first statement, so `inner` is read before its line as Node reads it); one in a block stays
/// refused at compile time.
#[test]
fn a_nested_function_declaration_stays_refused() {
    let src = "export function outer(): string {\n  const a = inner;\n  function inner(): string { return \"in\"; }\n  return a();\n}\n";
    let modules = crabpot::compile_modules(&[("src/n.ts", src)], &b3_support::options())
        .expect("a body-level declaration compiles (J105-FM2)");
    let code = &modules[0].code;
    assert!(
        code.find("def inner(").unwrap() < code.find("a = inner").unwrap(),
        "{code}"
    );
    let block = "export function outer(n: number): string {\n  if (n) {\n    function inner(): string { return \"in\"; }\n    return inner();\n  }\n  return \"out\";\n}\n";
    b3_support::refused(&[("src/n.ts", block)], "nested function declaration");
}

const ARROW_DEFAULT: &str = include_str!("fixtures/b3/t28_arrow_default.ts");
const ARROW_DEFAULT_NODE: &str = include_str!("fixtures/b3/t28_arrow_default.node.txt");

/// #51: an arrow default (one that captures nothing, one that reads an earlier parameter, two
/// defaults the second calling the first, a pattern property's default, a method's default, a
/// fresh array per call) is made when the argument is missing, as Node makes it.
#[test]
fn t28_an_arrow_default_is_made_when_the_argument_is_missing() {
    let got = b3_support::run("t28", &[("src/t28.ts", ARROW_DEFAULT)], "t28");
    assert_eq!(got, ARROW_DEFAULT_NODE);
}

/// #51: the issue's function: the arrow is a nested `def` inside the `if cb is _JS_UNDEFINED:`.
#[test]
fn t28_the_default_def_is_emitted_where_it_is_bound() {
    let src = "export function d(cb: (s: string) => string = (s) => s + \"?\"): string { return cb(\"x\"); }\n";
    let modules = crabpot::compile_modules(&[("src/a.ts", src)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(
        code.contains("    if cb is _JS_UNDEFINED:\n        def _js_fn0("),
        "{code}"
    );
    assert!(code.contains("        cb = _js_fn0\n"), "{code}");
}

const LOOP_TWINS: &str = include_str!("fixtures/b3/t29_loop_twins.ts");
const LOOP_TWINS_NODE: &str = include_str!("fixtures/b3/t29_loop_twins.node.txt");

/// CPR F1: a closure in a loop over one block's binding, whose twin in a sibling block (bare
/// blocks, if/else, try/catch) the loop assigns, reads its own declaration, as Node reads it.
#[test]
fn t29_a_loop_closure_reads_its_own_declaration() {
    let got = b3_support::run("t29", &[("src/t29.ts", LOOP_TWINS)], "t29");
    assert_eq!(got, LOOP_TWINS_NODE);
}

fn loop_wrap(body: &str) -> String {
    format!(
        "export function probe(): string {{\n  const fs: Array<() => number> = [];\n  for (let k = 0; k < 2; k++) {{\n  {body}\n  }}\n  return String(fs.length);\n}}\n"
    )
}

/// CPR F1: what one declaration cannot answer stays refused: a closure over the `let` the loop
/// assigns after it (beside a `const` twin), and one made before its own declaration ends.
#[test]
fn loop_closures_one_declaration_cannot_answer_stay_refused() {
    let cases = [
        (
            "{ let v = k; fs.push(() => v); v += 1; }\n  { const v = 2; fs.push(() => v); }",
            "it reads `v`, a `let` the loop assigns after declaring it",
        ),
        (
            "{ const g = (): number => q; const q = k; fs.push(g); }\n  { let q = 1; q++; }",
            "it reads `q` before its declaration is complete",
        ),
        (
            "{ const v = k; fs.push(() => v); }\n  { let v = 0; fs.push(() => { v = 3; return v; }); }",
            "it assigns `v`, declared in the loop",
        ),
    ];
    for (i, (body, expected)) in cases.iter().enumerate() {
        let name = format!("src/l{i}.ts");
        b3_support::refused(&[(&name, &loop_wrap(body))], expected);
    }
}

const TWIN_LOCALS: &str = include_str!("fixtures/b3/t30_block_twin_locals.ts");
const TWIN_LOCALS_NODE: &str = include_str!("fixtures/b3/t30_block_twin_locals.node.txt");

/// CP1's cause B, the `let` side: a closure over the function's own `let` beside a block `const`,
/// over a block `let` the function declares again, one that assigns it, sibling blocks, a block
/// in a loop, try/catch blocks, switch case blocks, and UTF-16 views of each twin answer as Node.
#[test]
fn t30_each_block_declaration_has_its_own_local() {
    let got = b3_support::run("t30", &[("src/t30.ts", TWIN_LOCALS)], "t30");
    assert_eq!(got, TWIN_LOCALS_NODE);
}

/// The block declarations get distinct `_jsb<n>_` locals (the `_js` prefix is the compiler's, so
/// no source name is spelled so), and a body lowered twice (typed and guarded) keeps them.
#[test]
fn t30_block_locals_never_collide() {
    let src = "export function f(n: number): number {\n  const fs: Array<() => number> = [];\n  if (n > 0) { const x = n * 2; fs.push(() => x); }\n  else { let x = 5; x++; fs.push(() => x); }\n  let x = 2; fs.push(() => x); x = 3;\n  return fs.length;\n}\n";
    let modules = crabpot::compile_modules(&[("src/f.ts", src)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("_jsb0_x = "), "{code}");
    assert!(code.contains("_jsb1_x = "), "{code}");
    assert!(!code.contains("_jsb2_x"), "{code}");
    let src = "export function g(): number {\n  const _jsb0_x = 1;\n  return _jsb0_x;\n}\n";
    let modules = crabpot::compile_modules(&[("src/g.ts", src)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("    _jsv_jsb0_x = 1\n"), "{code}");
    assert!(!code.contains("    _jsb0_x"), "{code}");
}

const FOR_OF_OBJECT: &str = include_str!("fixtures/b3/t31_for_of_object_pattern.ts");
const FOR_OF_OBJECT_NODE: &str = include_str!("fixtures/b3/t31_for_of_object_pattern.node.txt");

/// C09: a for-of over an object pattern (`for (const { id, patch } of items)`, renamed, defaulted
/// and rest properties, a closure per item) answers as Node, and an item that is `undefined` or
/// `null` throws V8's TypeError (worded `.for`, or as a property read after a default).
#[test]
fn t31_a_for_of_object_pattern_answers_as_node() {
    let got = b3_support::run("t31", &[("src/t31.ts", FOR_OF_OBJECT)], "t31");
    assert_eq!(got, FOR_OF_OBJECT_NODE);
}

const RESERVED: &str = include_str!("fixtures/b3/t32_reserved_prefix.ts");
const RESERVED_NODE: &str = include_str!("fixtures/b3/t32_reserved_prefix.node.txt");

/// C09: source names with the reserved `_js` prefix (a local named like a compiler temporary, a
/// runtime helper's name, a module `const`, an exported function and its parameter) compile under
/// `_jsv...` and answer as Node.
#[test]
fn t32_reserved_prefix_names_answer_as_node() {
    let got = b3_support::run("t32", &[("src/t32.ts", RESERVED)], "t32");
    assert_eq!(got, RESERVED_NODE);
    let modules =
        crabpot::compile_modules(&[("src/t32.ts", RESERVED)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("def _jsv_js_helper(_jsv_js_arg"), "{code}");
    assert!(code.contains("def _jsv_js_fn0("), "{code}");
}

/// J105-MAX (J105-MAR B2, M1): a closure made before the declaration it reads ends, in a function
/// that declares the name again (a block twin with its own local, a loop-body twin, a `for`
/// head), may be called in that declaration's TDZ, where Node throws a ReferenceError. Refused, as
/// for a block twin. At 589410f each compiled: t35, t36 and t39 silently read the loop twin's
/// value, t31 raised a NameError its `catch` did not see.
#[test]
fn a_closure_made_before_its_declaration_beside_a_twin_is_refused() {
    let cases = [
        (
            "t31",
            "export function probe(): string {\n  const n = Number(\"1\");\n  const g = () => y;\n  let r = \"none\";\n  if (n) { let y = 2; try { r = String(g()); } catch (e) { r = \"TDZ\"; } y = 3; }\n  let y = 7;\n  return JSON.stringify([r, g()]);\n}\n",
        ),
        (
            "t35",
            "export function probe(): string {\n  const g = (): number => y;\n  const out: string[] = [];\n  for (const k of [1, 2]) { const y = k * 100; out.push(String(y)); try { out.push(String(g())); } catch (e) { out.push(\"TDZ\"); } }\n  const y = 5;\n  out.push(String(g()));\n  return JSON.stringify(out);\n}\n",
        ),
        (
            "t36",
            "export function probe(): string {\n  const g = (): number => y;\n  const out: number[] = [];\n  for (const k of [1, 2]) { const y = k * 100; out.push(g()); }\n  const y = 5;\n  out.push(g());\n  return JSON.stringify(out);\n}\n",
        ),
        (
            "t39",
            "export function probe(): string {\n  const g = (): number => y;\n  const out: number[] = [];\n  for (const y of [7, 8]) { out.push(y); out.push(g()); }\n  const y = 1;\n  return JSON.stringify(out);\n}\n",
        ),
    ];
    for (name, src) in cases {
        b3_support::refused(
            &[(&format!("src/{name}.ts"), src)],
            "closure over a block-scoped binding whose name is declared again in this function",
        );
    }
}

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

/// #52: a function declaration nested in a function body stays refused at compile time (never a
/// `NameError` at run time).
#[test]
fn a_nested_function_declaration_stays_refused() {
    let src = "export function outer(): string {\n  const a = inner;\n  function inner(): string { return \"in\"; }\n  return a();\n}\n";
    b3_support::refused(&[("src/n.ts", src)], "nested function declaration");
}

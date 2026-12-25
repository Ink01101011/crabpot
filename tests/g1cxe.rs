//! J105-G1CXe: a class called without `new` through a value; a static method whose closure reads `this`. Each probe under `tests/fixtures/g1cxe/` answers as
//! Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on the fixture as written and is
//! never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        fixture!($name, $ext, [])
    };
    ($name:literal, $ext:literal, [$($other:literal),*]) => {
        (
            $name,
            vec![
                (concat!("src/main.", $ext), include_str!(concat!("fixtures/g1cxe/", $name, ".", $ext))),
                $((concat!("src/", $other), include_str!(concat!("fixtures/g1cxe/", $name, ".", $other))),)*
            ],
            include_str!(concat!("fixtures/g1cxe/", $name, ".node.txt")),
        )
    };
}

type Fixture = (
    &'static str,
    Vec<(&'static str, &'static str)>,
    &'static str,
);

fn agree(fixtures: Vec<Fixture>) {
    for (name, sources, node) in fixtures {
        match b3_support::try_run_entry(&format!("g1cxe-{name}"), &sources, "main", "probe") {
            Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

fn emitted(sources: &[(&str, &str)]) -> Vec<String> {
    crabpot::compile_modules(sources, &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")))
        .into_iter()
        .map(|c| c.code)
        .collect()
}

/// Row 2: a class called through a name that holds it (a parameter, a variable, an import handed on, a loop's, a
/// closure's) throws Node's TypeError once the arguments are evaluated, and constructs nothing; a function or a
/// builtin that needs no `new` still runs.
#[test]
fn a_class_is_not_called_without_new() {
    agree(vec![
        fixture!("c01_param", "mjs"),
        fixture!("c02_modules", "mjs", ["lib.mjs"]),
        fixture!("c03_builtins", "mjs"),
        fixture!("c04_instances", "mjs"),
        fixture!("c05_kinds", "mjs"),
        fixture!("c06_typed", "ts"),
        fixture!("c07_alias", "mjs"),
        fixture!("c08_order", "mjs"),
        fixture!("c09_closure", "mjs"),
        fixture!("c10_returned", "mjs"),
    ]);
}

/// Row 2: the check is written per call, only where a class may get to it. J105-G1IN: a caller in another compile
/// unit may hand over a class, so a call of a parameter is checked in every module; one of a function the module
/// names is not.
#[test]
fn only_a_call_a_class_may_reach_is_checked() {
    let checks = |source: &str| {
        let code = emitted(&[("src/m.mjs", source)]).remove(0);
        code.matches("isinstance(").count()
    };
    let call = "export function run(f, x) { return f(x); }\n";
    assert_eq!(checks(call), 1);
    // A function of the module by its name, or by a variable that holds only it.
    let inner = "const g = (a) => a; export function go(x) { let h = g; return [g(x), h(x)]; }\n";
    assert_eq!(checks(inner), 0);
    // A class that is only constructed, extended, exported, tested or read adds none.
    let own = "export class A { static n = 1 } class B extends A { }\n\
               export function make(x) { return [new B(), x instanceof A, A.n]; }\n";
    assert_eq!(checks(&format!("{call}{own}")), 1);
    assert_eq!(checks(&format!("{inner}{own}")), 0);
    // One that is handed on, and a call of a function of the module beside it.
    let handed = "class A { } export function get() { return A; }\n\
                  function plain(x) { return x; } export function other(x) { return plain(x); }\n";
    assert_eq!(checks(&format!("{call}{handed}")), 1);
    // One handed only to a function of the module that calls nothing.
    let followed = "class A { } function make(C) { return new C(); } export function get() { return make(A); }\n";
    assert_eq!(checks(&format!("{call}{followed}")), 1);
    assert_eq!(checks(&format!("{inner}{followed}")), 0);
}

/// Row 3: a static method that reads `this` in a closure forwards it by name, whatever parameters it has (none left
/// a bare `*` in the call, which Python does not parse).
#[test]
fn a_static_method_hands_its_this_to_a_closure() {
    agree(vec![
        fixture!("s01_static_arrow", "ts"),
        fixture!("s02_static_new", "ts"),
        fixture!("s03_static_js", "mjs"),
    ]);
}

/// Row 4: a function a TypeScript module declares, called with a parameter missing (or one too many) where the
/// type checker does not see it: through an `any`, a cast, a namespace, another module's parameter, or from a
/// JavaScript module.
#[test]
fn an_imported_function_is_called_as_js_calls_it() {
    agree(vec![
        fixture!("f01_ts_value", "ts", ["lib.ts"]),
        fixture!("f02_cast", "ts", ["lib.ts"]),
        fixture!("f03_js_importer", "mjs", ["lib.ts"]),
        fixture!("f04_namespace", "ts", ["lib.ts"]),
        fixture!("f05_callbacks", "ts", ["lib.ts"]),
        fixture!("f07_reexport", "ts", ["lib.ts", "barrel.ts"]),
        fixture!("f08_reads_default", "ts", ["lib.ts"]),
        fixture!("f09_passed_to_import", "ts", ["lib.ts", "run.ts"]),
        fixture!("f10_instances", "ts", ["lib.ts"]),
    ]);
}

/// Row 4: a function the type checker sees called keeps its parameters as written.
#[test]
fn a_checked_function_keeps_its_parameters() {
    let lib = "export function two(a: number, b: string): string { return a + b; }\n";
    let head = |main: &str| emitted(&[("src/lib.ts", lib), ("src/main.ts", main)]).remove(0);
    for main in [
        "import { two } from './lib.ts'; export function f(): string { return two(1, 'b'); }",
        "import { two } from './lib.ts'; function run(g: (a: number, b: string) => string): string { return g(1, 'b'); }\n\
         export function f(): string { return run(two); }",
    ] {
        let code = head(main);
        assert!(code.contains("def two(a, b):"), "{main}\n{code}");
    }
    let code = head("import { two } from './lib.ts'; export const g: any = two;");
    assert!(
        code.contains("def two(a=_JS_UNDEFINED, b=_JS_UNDEFINED, *_js_extra):"),
        "{code}"
    );
}

/// Row 1: a write past the end of a `[]`, its key not proven, leaves holes as in JS, wherever the array came from.
#[test]
fn an_empty_array_grows_past_its_end() {
    agree(vec![
        fixture!("h01_past_end", "mjs"),
        fixture!("h02_two_modules", "mjs", ["lib.mjs"]),
        fixture!("h03_instances", "mjs"),
        fixture!("h04_path_set", "mjs"),
        fixture!("h06_stays_plain", "mjs"),
        fixture!("h08_ts", "ts"),
        fixture!("h09_methods", "mjs"),
    ]);
}

/// Row 1: per site: only a `[]` such a write can reach is an array that can hold holes.
#[test]
fn only_a_reached_empty_array_is_holey() {
    let holey = |source: &str, path: &str| {
        let code = emitted(&[(path, source)]).remove(0);
        code.matches("_js_array_holey(0)").count()
    };
    let put = "function put(o, k, v) { o[k] = v; return o; }\n";
    // Two sites of one function: the one handed to `put`, and one only filled, read and iterated.
    let two = "export function f(k) { const a = [], b = []; b.push(1); for (const x of b) k += x; put(a, k, b.length); return k; }\n";
    assert_eq!(holey(&format!("{put}{two}"), "src/m.mjs"), 1);
    // The arguments of an `apply` are only read.
    let apply =
        "export function g(f, x) { const args = []; args.push(x); return f.apply(null, args); }\n";
    assert_eq!(holey(&format!("{put}{apply}"), "src/m.mjs"), 0);
    // No write whose key may be anything: none, a counted index, a string.
    for body in [
        "export function f() { return []; }",
        "export function f(o) { for (let i = 0; i < o.length; i++) o[i] = i; return []; }",
        "export function f(o, k) { o[`k${k}`] = 1; return []; }",
    ] {
        assert_eq!(holey(body, "src/m.mjs"), 0, "{body}");
    }
    // In TypeScript a key's written type counts, unless it is `any`.
    let typed = "export function f(o: Record<string, number>, k: string): number[] { o[k] = 1; return []; }";
    assert_eq!(holey(typed, "src/m.ts"), 0);
    let any = "export function f(o: any, k: any): number[] { o[k] = 1; return []; }";
    assert_eq!(holey(any, "src/m.ts"), 1);
}

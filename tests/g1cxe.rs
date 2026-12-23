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

/// Row 2: the check is written per call, only where a class may get to it.
#[test]
fn only_a_call_a_class_may_reach_is_checked() {
    let checks = |source: &str| {
        let code = emitted(&[("src/m.mjs", source)]).remove(0);
        code.matches("isinstance(").count()
    };
    let call = "export function run(f, x) { return f(x); }\n";
    // No class, or one that is only constructed, extended, exported, tested or read.
    assert_eq!(checks(call), 0);
    let own = "export class A { static n = 1 } class B extends A { }\n\
               export function make(x) { return [new B(), x instanceof A, A.n]; }\n";
    assert_eq!(checks(&format!("{call}{own}")), 0);
    // One that is handed on, and a call of a function of the module beside it.
    let handed = "class A { } export function get() { return A; }\n\
                  function plain(x) { return x; } export function other(x) { return plain(x); }\n";
    assert_eq!(checks(&format!("{call}{handed}")), 1);
    // One handed only to a function of the module that calls nothing.
    let followed = "class A { } function make(C) { return new C(); } export function get() { return make(A); }\n";
    assert_eq!(checks(&format!("{call}{followed}")), 0);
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

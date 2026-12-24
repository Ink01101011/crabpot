//! J105-G1IN: the patches the owner accepted on 2026-12-24. Each probe under `tests/fixtures/g1in/` answers as Node
//! v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on the fixture and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/g1in/", $name, ".mjs")),
            include_str!(concat!("fixtures/g1in/", $name, ".node.txt")),
        )
    };
}

fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, source, node) in fixtures {
        let sources = [("src/main.mjs", *source)];
        match b3_support::try_run_entry(&format!("g1in-{name}"), &sources, "main", "probe") {
            Ok(got) => assert_eq!(got, *node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// The runtime half of a class called without `new`: read off a map, an array, a field or an optional call, or
/// through `call` and `apply`, it throws Node's TypeError, where it was a stop outside the subset.
#[test]
fn the_runtime_words_a_class_called_without_new() {
    agree(&[
        fixture!("n02_map"),
        fixture!("n03_element"),
        fixture!("n21_instance_field"),
        fixture!("n24_default_optional"),
        fixture!("n28_call_apply_no_bind"),
    ]);
}

/// `s.concat(...)` of ten items or more, with surrogate halves on both sides of every boundary.
#[test]
fn concat_of_many_items_answers_as_node() {
    agree(&[fixture!("k01_concat_many")]);
}

/// ... joins the items once: the text is not copied again for each of them.
#[test]
fn concat_of_many_items_joins_once() {
    let check = "
import crabpot._rare as r
calls = []
cat = r._js_cat
r._js_cat = lambda a, b: calls.append(1) or cat(a, b)
assert r._js_m_concat('a', *['b'] * 1000) == 'a' + 'b' * 1000
print(len(calls))
";
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let out = std::process::Command::new(python)
        .args(["-B", "-c", check])
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("python"))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "1\n", "{err}");
}

/// A default that only stores a function reads the function's names when it is called, so a later parameter is no
/// early read.
#[test]
fn a_default_stores_a_function_that_reads_a_later_parameter() {
    agree(&[fixture!("d04_stored_functions")]);
}

/// ... but not where the function may run before that parameter is bound: called or handed on in the default, or
/// with code (a call, a getter, a conversion, a pattern) in a default between the two.
#[test]
fn a_function_that_may_run_before_the_parameter_is_bound_is_refused() {
    for params in [
        "o = { f: b }, b = 2",
        "o = { b, f: () => b }, b = 2",
        "o = { [b]: () => 1 }, b = 2",
        "o = { f: (() => b)() }, b = 2",
        "o = [1].map(() => b), b = 2",
        "o = { ...{ get v() { return b; } } }, b = 2",
        "o = { f: () => b }, c = o.f(), b = 2",
        "o = { get v() { return b; } }, c = o.v, b = 2",
        "o = { toString: () => b }, c = `${o}`, b = 2",
        "o = { f: () => b }, b = o.f()",
        "o = { get v() { return b; } }, { v } = o, b = 2",
    ] {
        let source = format!("export function probe({params}) {{ return o; }}");
        b3_support::refused(
            &[("src/main.mjs", &source)],
            "parameter default that reads a later binding",
        );
    }
}

/// `Reflect.apply` of a builtin error class makes the error, as a call without `new` does; of a compiled class it
/// throws.
#[test]
fn reflect_apply_of_an_error_class_makes_the_error() {
    agree(&[fixture!("r01_reflect_apply_error")]);
}

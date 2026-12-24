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

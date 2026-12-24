//! J105-OC2: builtins ordinary programs use. Each fixture under `tests/fixtures/oc2/` answers as Node v26.13.0 does: the
//! `.node.txt` beside it was recorded once by running Node on the fixture and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/oc2/", $name, ".mjs")),
            include_str!(concat!("fixtures/oc2/", $name, ".node.txt")),
        )
    };
}

fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, source, node) in fixtures {
        let own = include_str!("fixtures/oc2/own.mjs");
        let sources = [("src/main.mjs", *source), ("src/own.mjs", own)];
        match b3_support::try_run_entry(&format!("oc2-{name}"), &sources, "main", "probe") {
            Ok(got) => assert_eq!(got, *node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

#[test]
fn math_constants_and_number_parse_float_answer_as_node() {
    agree(&[fixture!("constants"), fixture!("parse_float")]);
}

/// A name the program binds itself (a parameter, a local, an import, a class of the module) is never the builtin.
#[test]
fn a_shadowed_math_or_number_is_the_programs_own() {
    agree(&[
        fixture!("shadow_names"),
        fixture!("shadow_import"),
        fixture!("shadow_class"),
    ]);
}

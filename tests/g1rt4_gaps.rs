//! J105-G1RT4: the findings of J105-LMR6 (B3, B4) and J105-LMX2 (item 3) on the runtime. Each probe under
//! `tests/fixtures/g1rt4/` has beside it the `.node.txt` recorded once by running Node v26.13.0 on the fixture as
//! written; it is never edited.
mod b3_support;

/// Runs `probe` of each fixture in the single-file runtime and in the shipped split layout, and compares it with Node's
/// answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        let (sources, entry) = ([(path.as_str(), *src)], *name);
        let label = format!("g1rt4-{name}");
        for (layout, got) in [
            (
                "one file",
                b3_support::try_run_entry(&label, &sources, entry, "probe"),
            ),
            ("split", b3_support::try_run_split(&label, &sources, entry)),
        ] {
            match got {
                Ok(got) => assert_eq!(&got, node, "{name} ({layout}): crabpot is not Node"),
                Err(stderr) => panic!("{name} ({layout}) raised where Node answers:\n{stderr}"),
            }
        }
    }
}

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/g1rt4/", $name, ".mjs")),
            include_str!(concat!("fixtures/g1rt4/", $name, ".node.txt")),
        )
    };
}

/// `s.split(o)`, `match`, `matchAll`, `replace`, `replaceAll` and `search` of an object with an own or inherited symbol
/// method; without one, of its ToString.
#[test]
fn a_symbol_method_of_the_pattern_answers() {
    agree(&[fixture!("symbol_methods")]);
}

/// `for..in`, `Object.keys`, `values`, `entries`, spread and `Object.assign` agree on a class's own and inherited statics.
#[test]
fn the_statics_of_a_class_are_listed_alike() {
    agree(&[fixture!("class_statics")]);
}

/// `o in a`, `delete a[o]` and `null[o]` with an object `o` whose property key is a symbol, or that has none.
#[test]
fn an_object_key_may_be_a_symbol() {
    agree(&[fixture!("symbol_keys")]);
}

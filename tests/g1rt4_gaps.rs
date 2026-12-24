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

/// The array methods of a proxied array: their answers, a trap that answers, one that refuses, a proxy of a proxy.
#[test]
fn the_array_methods_run_on_a_proxied_array() {
    agree(&[fixture!("proxied_array")]);
}

/// The traps an array method runs, in Node's order.
#[test]
fn an_array_method_runs_the_traps_in_order() {
    agree(&[fixture!("proxied_array_traps")]);
}

/// J105-SZ2: with no `deleteProperty` trap the elements go with the length, so a `set` trap that keeps the length would
/// keep them where Node has deleted them: a loud stop, whether the trap answers false, throws or lies.
#[test]
fn a_set_trap_that_keeps_the_length_stops() {
    for trap in ["return false", "throw new RangeError('no')", "return true"] {
        for call in ["pop()", "shift()", "splice(0, 1)"] {
            let src = format!(
                "export function probe() {{\n  const t = [3, 1, 2];\n  const p = new Proxy(t, {{ set(o, k, v) {{ if (k === 'length') {trap}; o[k] = v; return true; }} }});\n  p.{call};\n  return String(t.length);\n}}\n"
            );
            let got = b3_support::try_run("g1rt4-kept", &[("src/kept.mjs", &src)], "kept");
            let stop = "of a proxy whose 'set' trap keeps the length is outside the subset";
            assert!(
                got.as_ref().is_err_and(|e| e.contains(stop)),
                "{trap}, {call}: {got:?}"
            );
        }
    }
}

/// J105-SZ2: a write `null[k] = v`, `k` an object, is worded as the read is, and runs none of the key's code.
#[test]
fn a_write_to_null_names_an_object_key() {
    agree(&[fixture!("null_writes")]);
}

/// J105-SZ2: `s.match(p)`, `p` a string: the source of a RegExp, a new match each time.
#[test]
fn a_string_pattern_of_match_is_a_regexp_source() {
    agree(&[fixture!("match_strings")]);
}

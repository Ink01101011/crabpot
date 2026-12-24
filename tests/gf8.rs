//! J105-GF8: a proxied array inside a plain one is an array to `flat` and `flatMap`. Each `.node.txt` under
//! `tests/fixtures/gf8/` was recorded once by running Node v26.13.0 on the fixture as written.
mod b3_support;

/// Runs `probe` of each fixture in the single-file runtime and in the split layout, and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        let sources = [(path.as_str(), *src)];
        let label = format!("gf8-{name}");
        let one = b3_support::try_run_entry(&label, &sources, name, "probe");
        assert_eq!(one.as_deref(), Ok(*node), "{name}: one file");
        let split = b3_support::try_run_split(&label, &sources, name);
        assert_eq!(split.as_deref(), Ok(*node), "{name}: split");
    }
}

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/gf8/", $name, ".mjs")),
            include_str!(concat!("fixtures/gf8/", $name, ".node.txt")),
        )
    };
}

#[test]
fn flat_and_flat_map_spread_a_proxied_array() {
    agree(&[
        fixture!("flat_alias"),
        fixture!("flat_many"),
        fixture!("flat_nested"),
        fixture!("flat_traps"),
        fixture!("flat_getonly"),
        fixture!("flat_revoked"),
        fixture!("flat_cycle"),
    ]);
}

#[test]
fn what_is_no_proxied_array_stays_as_it_was() {
    agree(&[fixture!("flat_notarray"), fixture!("flat_plain")]);
}

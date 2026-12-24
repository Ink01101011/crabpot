//! J105-GF8: a proxied array inside a plain one is an array to `flat` and `flatMap`, and
//! `toSorted`, `toReversed`, `toSpliced` and `with` read a proxied array as Node does. Each `.node.txt` under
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
        fixture!("grow_root"),
        fixture!("grow_last"),
        fixture!("grow_inner"),
        fixture!("grow_later"),
        fixture!("grow_shrink"),
        fixture!("grow_length"),
        fixture!("grow_map_cb"),
    ]);
}

#[test]
fn what_is_no_proxied_array_stays_as_it_was() {
    agree(&[
        fixture!("flat_notarray"),
        fixture!("flat_plain"),
        fixture!("plain_levels"),
    ]);
}

#[test]
fn a_copy_method_asks_for_no_index_and_reads_only_what_it_keeps() {
    agree(&[
        fixture!("copy_traps"),
        fixture!("copy_traps_nested"),
        fixture!("copy_proxy_holes"),
        fixture!("copy_order"),
        fixture!("copy_throws"),
    ]);
}

#[test]
fn a_copy_of_a_plain_array_is_what_it_was() {
    agree(&[
        fixture!("copy_with_idx"),
        fixture!("copy_spliced_idx"),
        fixture!("copy_spliced_one"),
        fixture!("copy_spliced_none"),
        fixture!("copy_many"),
        fixture!("copy_own"),
    ]);
}

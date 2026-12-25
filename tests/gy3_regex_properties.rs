//! J105-GY3: `\p{...}` and `\P{...}` in a regex literal (`src/lower/regex_properties.rs`). The fixture's expected text
//! is what Node v26.13.0 prints for the same file.
mod b3_support;

#[test]
fn a_literal_with_properties_answers_as_node() {
    let sources = [(
        "src/regex_properties.ts",
        include_str!("fixtures/gy3/regex_properties.ts"),
    )];
    let node = include_str!("fixtures/gy3/regex_properties.node.txt");
    assert_eq!(
        b3_support::run("gy3-prop", &sources, "regex_properties"),
        node
    );
    assert_eq!(
        b3_support::try_run_split("gy3-prop-split", &sources, "regex_properties").unwrap(),
        node
    );
    assert_eq!(
        b3_support::try_run_inlined("gy3-prop-inlined", &sources, "regex_properties").unwrap(),
        node
    );
}

/// The runtime knows no properties: a pattern it parses itself refuses in words, never with another answer.
#[test]
fn a_pattern_the_runtime_parses_refuses_a_property() {
    for (name, value) in [
        ("text", "new RegExp('\\\\p{Lu}', 'u').test('A')"),
        ("copy", "new RegExp(/\\p{Lu}/u).test('A')"),
        ("split", "'a1b'.split(/\\p{Nd}/u)"),
    ] {
        let src = format!("export function probe(): string {{ return String({value}); }}\n");
        let error = b3_support::try_run(name, &[("src/a.ts", &src)], "a").unwrap_err();
        assert!(
            error.contains("crabpot: a RegExp property escape \\p{...} is outside the subset"),
            "{error}"
        );
    }
}

/// oxc takes the script `Hrkt`, Node does not.
#[test]
fn a_property_node_does_not_know_is_refused() {
    b3_support::refused(
        &[("src/a.ts", "export const R = /\\p{Script=Hrkt}/u;\n")],
        "regex property escape \\p",
    );
}

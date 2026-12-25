//! J105-GY3: `\p{...}` and `\P{...}` in a regex literal (`src/lower/regex_properties.rs`). The fixture's expected text
//! is what Node v26.13.0 prints for the same file.
mod b3_support;

fn answers_as_node(name: &str, source: &str, node: &str) {
    let path = format!("src/{name}.ts");
    let sources = [(path.as_str(), source)];
    assert_eq!(b3_support::run(name, &sources, name), node);
    let split = b3_support::try_run_split(&format!("{name}-split"), &sources, name);
    assert_eq!(split.unwrap(), node);
    let inlined = b3_support::try_run_inlined(&format!("{name}-inlined"), &sources, name);
    assert_eq!(inlined.unwrap(), node);
}

#[test]
fn a_literal_with_properties_answers_as_node() {
    answers_as_node(
        "regex_properties",
        include_str!("fixtures/gy3/regex_properties.ts"),
        include_str!("fixtures/gy3/regex_properties.node.txt"),
    );
}

/// J105-GY4: the copy the runtime makes runs the pattern the compiler wrote out.
#[test]
fn a_copy_of_a_literal_with_properties_answers_as_node() {
    answers_as_node(
        "regex_property_copies",
        include_str!("fixtures/gy3/regex_property_copies.ts"),
        include_str!("fixtures/gy3/regex_property_copies.node.txt"),
    );
}

/// The runtime knows no properties: a pattern made of a string refuses in words, whatever literal of the same source
/// was copied before it.
#[test]
fn a_pattern_made_of_a_string_refuses_a_property() {
    let property = "crabpot: a RegExp property escape \\p{...} is outside the subset";
    for (name, value, refusal) in [
        ("text", "new RegExp('\\\\p{Lu}', 'u').test('A')", property),
        ("source", "new RegExp(L.source, 'u').test('A')", property),
        (
            "again",
            "new RegExp(new RegExp(L.source, ''), 'u').test('A')",
            property,
        ),
        (
            "sets",
            "new RegExp(L, 'v').test('A')",
            "crabpot: the RegExp flag v is outside the subset",
        ),
    ] {
        let src = format!(
            "const L = /\\p{{Lu}}/u;\nexport function probe(): string {{ if (!new RegExp(L).test('A') || new RegExp(L, '').test('A')) return 'copy'; return String({value}); }}\n"
        );
        let error = b3_support::try_run(name, &[("src/a.ts", &src)], "a").unwrap_err();
        assert!(error.contains(refusal), "{name}: {error}");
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

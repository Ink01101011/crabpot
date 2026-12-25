//! J105-GY3: an object method or accessor in a concise callback makes the callback a `def`. The fixture's expected
//! text is what Node v26.13.0 prints for the same file.
mod b3_support;

#[test]
fn an_object_method_in_a_callback_answers_as_node() {
    let got = b3_support::run(
        "gy3-methods",
        &[(
            "src/object_methods.ts",
            include_str!("fixtures/gy3/object_methods.ts"),
        )],
        "object_methods",
    );
    assert_eq!(got, include_str!("fixtures/gy3/object_methods.node.txt"));
}

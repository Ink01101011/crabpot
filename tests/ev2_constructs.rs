//! J105-EV2: the constructs zod-v4-core needed, each in general: `tests/fixtures/ev2_constructs/<name>.ts` has a
//! `probe()`; the `.node.txt` beside it is Node v26.13.0's answer.
mod b3_support;

use std::path::Path;

fn text(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ev2_constructs");
    std::fs::read_to_string(dir.join(name)).unwrap()
}

fn agrees(name: &str) {
    let source = text(&format!("{name}.ts"));
    let path = format!("src/{name}.ts");
    let got = b3_support::try_run(&format!("ev2-{name}"), &[(&path, &source)], name)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(
        got.trim_end(),
        text(&format!("{name}.node.txt")).trim_end(),
        "{name}"
    );
}

#[test]
fn an_arrow_called_where_it_is_written() {
    agrees("arrow_called");
}

#[test]
fn file_read_as_a_value_and_tested() {
    agrees("file_value");
}

#[test]
fn members_of_the_error_constructors() {
    agrees("error_members");
}

#[test]
fn generator_function_expressions() {
    agrees("generator_expression");
}

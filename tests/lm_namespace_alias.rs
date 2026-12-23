//! J105-LMX1: a builtin namespace bound to another name (`const R = Reflect`, a parameter, an import) answers as itself.
//! `Reflect` as a value is an object whose own functions carry the names of builtin methods (`has`, `apply`, `get`,
//! `set`), so a call of one asks the receiver (`object_methods.rs`). The pinned lines are Node 26.13.0's.

mod b3_support;

const NS: &str = include_str!("fixtures/lm_namespace_alias/ns.ts");

#[test]
fn a_namespace_under_another_name_answers_as_node() {
    let sources = [
        ("src/ns.ts", NS),
        ("src/t.ts", include_str!("fixtures/lm_namespace_alias/t.ts")),
    ];
    let out = b3_support::try_run("lm_namespace_alias", &sources, "t").unwrap();
    let node = include_str!("fixtures/lm_namespace_alias/t.node.txt");
    let (python, node): (Vec<&str>, Vec<&str>) = (out.lines().collect(), node.lines().collect());
    assert_eq!(python, node);
}

//! #106: concurrent first use must not observe a partly constructed runtime cache.
mod dr_support;

#[test]
fn compiled_metadata_is_published_only_after_construction() {
    let code = include_str!("fixtures/runtime_cache/metadata.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(
        out,
        "metadata concurrent first use: complete\nmissing source: refused and cached\n"
    );
}

#[test]
fn object_write_names_are_published_together() {
    let code = include_str!("fixtures/runtime_cache/write_names.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(out, "object write names: complete, without duplicates\n");
}

#[test]
fn object_literal_names_are_published_together() {
    let code = include_str!("fixtures/runtime_cache/class_names.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(out, "object literal names: complete, without duplicates\n");
}

#[test]
fn class_prototypes_are_complete_and_keep_their_identity() {
    let code = include_str!("fixtures/runtime_cache/prototypes.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(out, "class prototypes: complete, same identity\n");
}

#[test]
fn inspect_width_tables_are_not_duplicated_by_concurrent_first_use() {
    let code = include_str!("fixtures/runtime_cache/inspect_width.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(out, "inspect width: complete, without duplicates\n");
}

#[test]
fn process_argv_is_not_duplicated_by_concurrent_first_use() {
    let code = include_str!("fixtures/runtime_cache/argv.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(out, "process argv: complete, same identity\n");
}

#[test]
fn navigator_languages_are_not_duplicated_by_concurrent_first_use() {
    let code = include_str!("fixtures/runtime_cache/languages.py");
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("{stderr}"));
    assert_eq!(out, "navigator languages: complete, same frozen identity\n");
}

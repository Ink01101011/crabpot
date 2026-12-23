//! J105-LM6: the lowering's name lists are the core's `[[names]]` lists (`dictionary/ecma/names.toml`).
//! `tests/fixtures/lw_schema/n/names.toml` holds them as the Rust lists had them, in source order.

use crabpot::dictionary::{self, NamesKind};

const BEFORE: &str = include_str!("fixtures/lw_schema/n/names.toml");

/// The core's list of `kind` is the Rust list it replaces, and the reader answers for each name.
fn moved(kind: NamesKind) {
    let fixture = dictionary::load(&[("n.toml", BEFORE)], "").unwrap();
    let want = &fixture.names.iter().find(|l| l.kind == kind).unwrap().names;
    let core = dictionary::core();
    let have = &core.names.iter().find(|l| l.kind == kind).unwrap().names;
    assert_eq!(have, want, "{kind:?}");
    for name in want {
        assert!(core.is_listed(kind, name), "{kind:?} {name}");
    }
}

#[test]
fn node_globals() {
    moved(NamesKind::NodeGlobals);
}

#[test]
fn scoped_globals() {
    moved(NamesKind::ScopedGlobals);
}

#[test]
fn this_arg_callbacks() {
    moved(NamesKind::ThisArgCallbacks);
}

#[test]
fn legacy_html() {
    moved(NamesKind::LegacyHtml);
}

#[test]
fn pure_builtins() {
    moved(NamesKind::PureBuiltins);
}

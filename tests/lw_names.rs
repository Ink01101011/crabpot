//! J105-LM0c (N): the `[[names]]` kinds job LM moves the lowering's name lists into
//! (`docs/compiler/dictionary.md` 2.6): how a list loads, how the lowering reads it, and what
//! `dict verify` (5.6) says of it against a live Node. `tests/fixtures/lw_schema/n/names.toml` holds
//! one full list of each kind, copied from the lowering's Rust lists.

use std::process::Command;

use crabpot::dictionary::{self, Dictionary, NamesKind};
use crabpot::dictverify::{self, Tools};

const FULL: &str = include_str!("fixtures/lw_schema/n/names.toml");

fn load(text: &str) -> Result<Dictionary, String> {
    dictionary::load(&[("n.toml", text)], "")
}

fn list(kind: &str, names: &str) -> String {
    format!("[[names]]\nkind = \"{kind}\"\nnode = \"26.13.0\"\nnames = [{names}]\n")
}

/// The pinned Node; `None` (said aloud) where `node` is another one, as `tests/dict_verify.rs`.
fn tools() -> Option<Tools> {
    let node = std::env::var("CRABPOT_NODE").unwrap_or_else(|_| "node".to_string());
    let version = Command::new(&node).arg("--version").output();
    if !version.is_ok_and(|v| String::from_utf8_lossy(&v.stdout).trim() == "v26.13.0") {
        eprintln!("skipped: {node} is not Node v26.13.0");
        return None;
    }
    Some(Tools {
        node,
        python: "python3".to_string(),
    })
}

/// What `dict verify` says against each list of `text`: its problems, in list order.
fn problems(text: &str, tools: &Tools) -> Vec<Vec<String>> {
    let d = load(text).unwrap();
    dictverify::verify_names_lists(&d.names, tools)
        .unwrap()
        .into_iter()
        .map(|o| o.failures.into_iter().map(|f| f.case).collect())
        .collect()
}

#[test]
fn a_listed_name_is_read_by_its_kind() {
    let d = load(FULL).unwrap();
    for (kind, name) in [
        (NamesKind::NodeGlobals, "structuredClone"),
        (NamesKind::ScopedGlobals, "navigator"),
        (NamesKind::ThisArgCallbacks, "findLast"),
        (NamesKind::LegacyHtml, "blink"),
        (NamesKind::PureBuiltins, "Math.PI"),
        (NamesKind::PureBuiltins, "Array.isArray()"),
    ] {
        assert!(d.is_listed(kind, name), "{kind:?} {name}");
        assert!(!d.is_listed(kind, "lwNoName"), "{kind:?}");
    }
    // A name of one kind is none of another; a call is not a read.
    assert!(!d.is_listed(NamesKind::LegacyHtml, "findLast"));
    assert!(!d.is_listed(NamesKind::PureBuiltins, "Array.isArray"));
    // An older kind's names have their own readers.
    assert!(!dictionary::core().is_listed(NamesKind::ReservedGlobals, "globalThis"));
}

#[test]
fn load_rules() {
    let e = |text: &str| load(text).unwrap_err();
    for kind in [
        "node-globals",
        "scoped-globals",
        "this-arg-callbacks",
        "legacy-html",
        "pure-builtins",
    ] {
        load(&list(kind, "")).unwrap();
        let proto = list(kind, "").replace("node =", "proto = \"Array\"\nnode =");
        assert_eq!(
            e(&proto),
            "crabpot: dictionary: n.toml: names: proto is for builtin-methods lists only"
        );
        let bad = if kind == "pure-builtins" {
            "names: \"a.b.c\": a pure-builtins name is Ns.name (a constant) or Ns.name() (a call), Ns one of Array, Math, Number, Object, String".to_string()
        } else {
            format!("names: \"a.b.c\": a {kind} name is an identifier")
        };
        assert_eq!(
            e(&list(kind, "\"a.b.c\"")),
            format!("crabpot: dictionary: n.toml: {bad}")
        );
    }
    for name in ["PI", "process.exit()", "Math.", "Math.PI()()"] {
        let err = e(&list("pure-builtins", &format!("\"{name}\"")));
        assert!(err.contains("a pure-builtins name is"), "{name}: {err}");
    }
}

#[test]
fn the_lowerings_lists_agree_with_node() {
    let Some(tools) = tools() else { return };
    assert_eq!(problems(FULL, &tools), vec![Vec::<String>::new(); 5]);
}

#[test]
fn a_list_that_disagrees_with_node_fails() {
    let Some(tools) = tools() else { return };
    let without = |name: &str| FULL.replace(&format!("    \"{name}\",\n"), "");
    // A name left out of a list that must be exact.
    for (name, at) in [("structuredClone", 0), ("findLastIndex", 2), ("sup", 3)] {
        assert_eq!(
            problems(&without(name), &tools)[at],
            [format!("missing: {name}")]
        );
    }
    // A name Node does not answer so. `fs` is a global of `node -e` only.
    for (kind, name, want) in [
        ("node-globals", "fs", "not a global: fs"),
        ("scoped-globals", "eval", "no block may bind: eval"),
        ("scoped-globals", "lwNoName", "no global row: lwNoName"),
        (
            "this-arg-callbacks",
            "reduce",
            "takes no callback this: reduce",
        ),
        ("legacy-html", "trim", "answers no HTML: trim"),
        ("pure-builtins", "Math.max", "not a constant: Math.max"),
        ("pure-builtins", "Math.PI()", "not a function: Math.PI()"),
        (
            "pure-builtins",
            "Math.random()",
            "takes no argument: Math.random()",
        ),
        (
            "pure-builtins",
            "Math.abs()",
            "runs code of its argument: Math.abs()",
        ),
        (
            "pure-builtins",
            "Object.isFrozen()",
            "runs code of its argument: Object.isFrozen()",
        ),
        (
            "pure-builtins",
            "Object.lwNoName",
            "no own property: Object.lwNoName",
        ),
    ] {
        let found = problems(&list(kind, &format!("\"{name}\"")), &tools);
        assert!(found[0].contains(&want.to_string()), "{name}: {found:?}");
    }
}

/// What `dict verify` cannot say of the core's lists: a `scoped-globals` name is a claim about the lowering, and a
/// constant `pure-builtins` leaves out is only slower. The core holds what the lowering's Rust lists held.
#[test]
fn the_lists_node_cannot_check_are_the_lowerings_own() {
    let full = load(FULL).unwrap();
    for kind in [NamesKind::ScopedGlobals, NamesKind::PureBuiltins] {
        let names = |d: &Dictionary| {
            d.names
                .iter()
                .find(|l| l.kind == kind)
                .unwrap()
                .names
                .clone()
        };
        assert_eq!(names(dictionary::core()), names(&full), "{kind:?}");
    }
}

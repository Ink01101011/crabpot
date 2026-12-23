//! J105-LM1: values and constants written by dictionary rows (job LM, M01, M02, M03, M05). A move is
//! output-neutral, so these tests check who writes the site: the row selected there, and that the
//! row's own text reaches the output (a dictionary whose row says something else writes that).

use std::sync::Arc;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};

const PY: &str = "._crabpot_runtime";

fn options(host: crabpot::Host) -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some(PY.to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    }
}

/// The rows chosen in `source`, in source order.
fn selected(source: &str) -> Vec<String> {
    let modules =
        crabpot::compile_modules(&[("src/v.ts", source)], &options(crabpot::Host::default()))
            .unwrap_or_else(|e| panic!("{e:?}"));
    modules[0]
        .selected_rows
        .iter()
        .map(|(_, _, id)| id.clone())
        .collect()
}

fn refused(source: &str) -> String {
    crabpot::compile(source, "src/v.ts", &options(crabpot::Host::default()))
        .expect_err("the source must be refused")
        .join("\n")
}

/// `source` compiled over a core whose text has `from` replaced by `to` (once).
fn with_row(from: &str, to: &str, source: &str) -> String {
    let mut found = 0;
    let texts: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(file, text)| {
            found += text.matches(from).count();
            (*file, text.replace(from, to))
        })
        .collect();
    assert_eq!(found, 1, "{from}");
    let files: Vec<(&str, &str)> = texts.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let changed = dictionary::load(&files, crabpot::runtime_single()).unwrap();
    let host = crabpot::Host {
        dictionary: Some(HostLayer {
            rows: Vec::new(),
            dictionary: Box::leak(Box::new(changed)),
        }),
        ..crabpot::Host::default()
    };
    crabpot::compile(source, "src/v.ts", &options(host)).unwrap_or_else(|e| panic!("{e:?}"))
}

// ---- M01: the Number constants -------------------------------------------------------------------

#[test]
fn m01_number_constants_are_rows() {
    for name in [
        "MAX_SAFE_INTEGER",
        "MIN_SAFE_INTEGER",
        "POSITIVE_INFINITY",
        "NaN",
        "EPSILON",
        "MAX_VALUE",
        "MIN_VALUE",
    ] {
        assert_eq!(
            selected(&format!("export const x = Number.{name};")),
            [format!("number.{name}.value")]
        );
    }
    let code = with_row(
        "py      = \"9007199254740991\"",
        "py      = \"9007199254740990\"",
        "export const x = Number.MAX_SAFE_INTEGER;",
    );
    assert!(code.contains("= 9007199254740990"), "{code}");
}

#[test]
fn m01_other_reads_of_number_are_unchanged() {
    // Shadowed, computed: no constant's row. Through an alias: the refusal of before.
    assert!(selected("const Number: any = { NaN: 1 }; export const x = Number.NaN;").is_empty());
    let alias = refused("const N = Number; export const x = N.NaN;");
    assert!(alias.contains("global Number"), "{alias}");
    assert_eq!(
        selected("export const x = Number.isInteger;"),
        ["number.isInteger.value"]
    );
}

// ---- M02: NaN, Infinity --------------------------------------------------------------------------

#[test]
fn m02_constant_globals_are_rows() {
    for name in ["NaN", "Infinity"] {
        assert_eq!(
            selected(&format!("export const x = [{name}];")),
            [format!("global.{name}.value")]
        );
    }
    let code = with_row(
        "id      = \"global.Infinity.value\"\njs      = \"Infinity\"\nwhen    = { position = \"value\" }\nemit    = \"value\"\npy      = \"_JS_INFINITY\"",
        "id      = \"global.Infinity.value\"\njs      = \"Infinity\"\nwhen    = { position = \"value\" }\nemit    = \"value\"\npy      = \"_JS_NAN\"",
        "export const x = [Infinity];",
    );
    assert!(code.contains("[_JS_NAN]"), "{code}");
}

#[test]
fn m02_a_binding_of_the_name_is_no_row() {
    assert!(
        selected("export function f(NaN: any, Infinity: any) { return [NaN, Infinity]; }")
            .is_empty()
    );
}

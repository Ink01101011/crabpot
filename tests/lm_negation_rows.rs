//! J105-LM5d: negation and truth are rows (`docs/compiler/dictionary.md` 2.3 `not`, 5.4e): `!x`, `a !== b` and
//! `x != null` are `emit = "not"` rows, and each still says `not` of what the row it negates says at the site.

mod lm_support;
use lm_support::{compile, options, row_decides};

const REFUSE: (&str, &str) = (
    "status  = \"verified\"\nwhy     = \"",
    "status  = \"refuse\"\nwhy     = \"the row's own words, ",
);

/// `body` is refused with the words of the row `id` where that row is a `refuse` one.
fn refused_by(body: &str, id: &str) {
    let text = compile(body, &[(id, REFUSE.0, REFUSE.1)])
        .err()
        .unwrap_or_else(|| panic!("{body}: compiled"));
    assert!(
        text.contains("unsupported the row's own words, "),
        "{body}: {text}"
    );
}

/// The Python of `return <body>` under the host file `rows`.
fn hosted(body: &str, rows: &str) -> String {
    let host = crabpot::Host::parse_named(rows, std::path::Path::new("."), "t.toml", false)
        .unwrap_or_else(|e| panic!("{e}"));
    let src = format!("export function f(x: any, y: any): unknown {{\n  return {body};\n}}\n");
    let modules = crabpot::compile_modules(&[("src/a.ts", &src)], &options(host, &[]))
        .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    modules[0].code.clone()
}

/// A verified host row `id` in the place of a core row, or beside one: `keys` are its `js`, `when` and `py`.
fn row(id: &str, keys: &str) -> String {
    format!(
        "[[meaning]]\nid = \"{id}\"\n{keys}\nreturns = \"boolean\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\noverride = true\n"
    )
}

/// The negated operators: the row, its text, and the text with another helper in it.
#[test]
fn a_negated_operator_is_its_row() {
    for (body, id, py, args) in [
        ("!x", "op.not", "_js_truthy", "(x)"),
        ("!x.k", "op.not", "_js_truthy", "(_js_get(x, \"k\"))"),
        ("x !== y", "op.strict-ne", "_js_strict_eq", "(x, y)"),
    ] {
        let (from, to) = (format!("\"{py}\""), "\"_js_loose_eq\"");
        let line = format!("return not {py}{args}\n");
        row_decides(
            body,
            id,
            &line,
            &from,
            to,
            &format!("return not _js_loose_eq{args}\n"),
        );
        refused_by(body, id);
    }
    for body in ["x != null", "null != x", "x != undefined", "undefined != x"] {
        row_decides(
            body,
            "op.loose-ne.null",
            "return not _js_is_nullish(x)\n",
            "\"_js_is_nullish\"",
            "\"_js_strict_eq\"",
            "return not _js_strict_eq(x, None)\n",
        );
        refused_by(body, "op.loose-ne.null");
    }
}

/// `!x` is `not` of the `op:truthy` row, `a !== b` of the `op:===` one, `x != null` of `op:==`'s: a changed row
/// of the positive operator changes the negated site too.
#[test]
fn a_negation_follows_the_row_it_negates() {
    for (body, id, from, line) in [
        (
            "x !== y",
            "op.strict-eq",
            "_js_strict_eq",
            "not _js_boolean(x, y)",
        ),
        (
            "x != null",
            "op.loose-eq.null",
            "_js_is_nullish",
            "not _js_boolean(x, None)",
        ),
    ] {
        let from = format!("\"{from}\"");
        let (code, _) = compile(body, &[(id, &from, "\"_js_boolean\"")]).unwrap();
        assert!(code.contains(&format!("return {line}\n")), "{body}: {code}");
        refused_by(body, id);
    }
}

/// A host's own row with a core row's id takes its place, with `emit = "not"` and without.
#[test]
fn a_host_row_of_a_negated_operator_takes_the_site() {
    for (keys, line) in [
        (
            "js = \"op:!\"\npy = \"_js_boolean\"",
            "return _js_boolean(x)\n",
        ),
        (
            "js = \"op:!\"\nemit = \"not\"\npy = \"_js_boolean\"",
            "return not _js_boolean(x)\n",
        ),
    ] {
        let code = hosted("!x", &row("op.not", keys));
        assert!(code.contains(line), "{code}");
    }
    let code = hosted(
        "[!x, !(x === y)]",
        &row(
            "h.not.boolean",
            "js = \"op:!\"\nwhen = { operand = \"boolean\" }\nemit = \"not\"\npy = \"_js_boolean\"",
        ),
    );
    assert!(
        code.contains("return [not _js_truthy(x), not _js_boolean(_js_strict_eq(x, y))]"),
        "{code}"
    );
}

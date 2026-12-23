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
        ("!x", "op.truthy", "_js_truthy", "not _js_boolean(x)"),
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

/// Every site that tests a value asks the `op:truthy` row: the body, the core's text, the text with another helper.
const TESTS: &[(&str, &str, &str)] = &[
    (
        "x ? 1 : 2",
        "1 if _js_truthy(x) else 2",
        "1 if _js_boolean(x) else 2",
    ),
    (
        "x && y",
        "_js_and_value(x, y)",
        "(y if _js_boolean(_js_u1 := x) else _js_u1)",
    ),
    (
        "x || y.k",
        "_js_or(x, lambda: _js_get(y, \"k\"))",
        "(_js_u1 if _js_boolean(_js_u1 := x) else _js_get(y, \"k\"))",
    ),
    (
        "x && (y = 1)",
        "((y := 1) if _js_truthy(_js_u1 := x) else _js_u1)",
        "((y := 1) if _js_boolean(_js_u1 := x) else _js_u1)",
    ),
    (
        "(x === null) && (y === null)",
        "x is None and y is None",
        "(y is None if _js_boolean(_js_u1 := x is None) else _js_u1)",
    ),
    (
        "[1].filter((v) => x)",
        "if _js_truthy(x)]",
        "if _js_boolean(x)]",
    ),
    (
        "[1].some((v) => x)",
        "any(_js_truthy(x) for",
        "any(_js_boolean(x) for",
    ),
    (
        "[1].every((v) => !x)",
        "all(not _js_truthy(x) for",
        "all(_js_boolean(not _js_boolean(x)) for",
    ),
];

#[test]
fn every_tested_value_asks_the_truth_row() {
    for (body, core, other) in TESTS {
        row_decides(
            body,
            "op.truthy",
            core,
            "\"_js_truthy\"",
            "\"_js_boolean\"",
            other,
        );
        refused_by(body, "op.truthy");
    }
    // The statements that test.
    for test in [
        "if (x) { return 1; }",
        "while (x) { x = 0; }",
        "for (; x; ) { x = 0; }",
        "do { x = 0; } while (x);",
    ] {
        let src = format!("export function f(x: any): unknown {{\n  {test}\n  return 2;\n}}\n");
        let edit = ("op.truthy", "\"_js_truthy\"", "\"_js_boolean\"");
        let modules = crabpot::compile_modules(
            &[("src/a.ts", &src)],
            &options(crabpot::Host::default(), &[edit]),
        )
        .unwrap_or_else(|e| panic!("{test}: {e:?}"));
        let code = &modules[0].code;
        assert!(
            code.contains("_js_boolean(x)") && !code.contains("_js_truthy"),
            "{test}: {code}"
        );
    }
}

/// A host row for one type holds where the operand is proven it, and only there; a host's `&&` row tests its left
/// operand itself.
#[test]
fn a_host_truth_row_for_one_type_holds_for_that_type() {
    let boolean = "js = \"op:truthy\"\nwhen = { operand = \"boolean\" }\npy = \"_js_boolean\"";
    let code = hosted(
        "[(x === y) && y, x && y]",
        &row("h.truthy.boolean", boolean),
    );
    assert!(
        code.contains(
            "(y if _js_boolean(_js_u1 := _js_strict_eq(x, y)) else _js_u1), _js_and_value(x, y)]"
        ),
        "{code}"
    );
    let rows = [
        row("op.truthy", "js = \"op:truthy\"\npy = \"_js_boolean\""),
        row("op.and", "js = \"op:&&\"\npy = \"_js_loose_eq\"")
            .replace("returns = \"boolean\"", "returns = \"any\""),
    ];
    let code = hosted("x && y", &rows.concat());
    assert!(
        code.contains("return _js_loose_eq(x, lambda: y)\n"),
        "{code}"
    );
    // Beside a host's `&&` row that does not hold here, the core's `&&` cannot test with the host's row: refused.
    let rows = [
        row("op.truthy", "js = \"op:truthy\"\npy = \"_js_boolean\""),
        row(
            "h.and.boolean",
            "js = \"op:&&\"\nwhen = { left = \"boolean\" }\npy = \"_js_loose_eq\"",
        )
        .replace("returns = \"boolean\"", "returns = \"any\""),
    ]
    .concat();
    let host =
        crabpot::Host::parse_named(&rows, std::path::Path::new("."), "t.toml", false).unwrap();
    let src = "export const f = (x: any, y: any) => x && y;\n";
    let text = crabpot::compile_modules(&[("src/a.ts", src)], &options(host, &[]))
        .err()
        .unwrap()
        .join("\n");
    assert!(
        text.contains("its test is the row op.truthy, which cannot be written inline here"),
        "{text}"
    );
}

/// Python warns (a SyntaxWarning on stderr) of `is` beside a constant, and Node prints nothing: a literal is
/// compared with `null` and `undefined` by `==`, anything else by identity as before.
#[test]
fn a_literal_is_not_compared_by_identity() {
    for (body, line) in [
        ("1 === undefined", "1 == _JS_UNDEFINED"),
        ("null !== -1", "-1 != None"),
        ("1e21 === null", "1e21 == None"),
        ("\"a\" === null", "\"a\" == None"),
        ("null === \"a\"", "None == \"a\""),
        (
            "\"it's \\\" x\" !== undefined",
            "\"it's \\\" x\" != _JS_UNDEFINED",
        ),
        ("typeof 1 === \"undefined\"", "1 == _JS_UNDEFINED"),
        ("typeof \"a\" !== \"undefined\"", "\"a\" != _JS_UNDEFINED"),
        // No constant of Python's that warns.
        ("null === undefined", "None is _JS_UNDEFINED"),
        ("true === null", "True is None"),
        ("[1] === null", "[1] is None"),
        ("`${x}` === null", " is None"),
        ("x === undefined", "x is _JS_UNDEFINED"),
        ("typeof x === \"undefined\"", "x is _JS_UNDEFINED"),
    ] {
        let (code, _) = compile(body, &[]).unwrap_or_else(|e| panic!("{body}: {e}"));
        assert!(code.contains(&format!("{line}\n")), "{body}: {code}");
    }
}

/// A host's `op:==` row guarded by a literal `null` on the right answers `x == null`, `null == x` and
/// `x == undefined`: the three are one site (5.4e). A value that is `null` is no literal.
#[test]
fn a_host_row_of_a_literal_null_answers_either_side_and_undefined() {
    let guard = "when = { literal = [{ arg = 1, kind = \"null\" }] }";
    for py in ["_js_strict_eq", "_js_loose_eq"] {
        let rows = row(
            "op.loose-eq.null",
            &format!("js = \"op:==\"\n{guard}\npy = \"{py}\""),
        );
        for body in ["x == null", "null == x", "x == undefined", "undefined == x"] {
            let code = hosted(body, &rows);
            assert!(
                code.contains(&format!("return {py}(x, None)\n")),
                "{body}: {code}"
            );
            let code = hosted(&body.replace("==", "!="), &rows);
            assert!(
                code.contains(&format!("return not {py}(x, None)\n")),
                "{body}: {code}"
            );
        }
        let code = hosted("x == y", &rows);
        assert!(code.contains("return _js_loose_eq(x, y)\n"), "{code}");
    }
    let refuse = format!(
        "[[meaning]]\nid = \"op.loose-eq.null\"\njs = \"op:==\"\n{guard}\nstatus = \"refuse\"\nwhy = \"the host's words\"\nproof = \"p.jsonl\"\noverride = true\n"
    );
    let host =
        crabpot::Host::parse_named(&refuse, std::path::Path::new("."), "t.toml", false).unwrap();
    let src = "export const f = (x: any) => [null == x, x == undefined];\n";
    let text = crabpot::compile_modules(&[("src/a.ts", src)], &options(host, &[]))
        .err()
        .unwrap();
    assert_eq!(
        text.iter()
            .filter(|l| l.contains("the host's words"))
            .count(),
        2,
        "{text:?}"
    );
}

/// `xs.every((v) => typeof v === 'string')` is one helper only while the rows of `typeof` and `===` are the core's.
#[test]
fn an_every_test_of_typeof_asks_its_rows() {
    for body in [
        "x.every((v: any) => typeof v === \"string\")",
        "x.every((v: any) => \"string\" == typeof v)",
    ] {
        let (code, _) = compile(body, &[]).unwrap();
        assert!(code.contains("return _js_every_string(x)\n"), "{code}");
        refused_by(body, "op.typeof");
        let host = row(
            "h.typeof.object",
            "js = \"op:typeof\"\nwhen = { operand = \"object\" }\npy = \"_js_typeof\"",
        )
        .replace("returns = \"boolean\"", "returns = \"string\"");
        let code = hosted(body, &host);
        assert!(!code.contains("_js_every_string"), "{code}");
    }
    refused_by(
        "x.every((v: any) => typeof v === \"string\")",
        "op.strict-eq.same-string",
    );
}

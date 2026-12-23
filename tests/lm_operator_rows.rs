//! J105-LM5 (M21, M23): `instanceof`, `typeof`, `delete`, `-x` and `~x` are operator rows of the meaning
//! dictionary; J105-LM5b (M22): so are equality and the logical operators;
//! J105-LM10 (M24): and comparison, arithmetic and the bitwise operators. The compiled text is the same as before the move, so what is proven here is that the ROW
//! decides: each site records its row, and a row whose `py` is changed changes the output.

use std::sync::Arc;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};

fn options(edits: &[(&str, &str, &str)]) -> crabpot::Options {
    let mut host = crabpot::Host::default();
    if !edits.is_empty() {
        let mut files: Vec<(&str, String)> = CORE_FILES
            .iter()
            .map(|(f, t)| (*f, t.to_string()))
            .collect();
        for (id, from, to) in edits {
            let head = format!("id      = \"{id}\"\n");
            let (_, text) = files
                .iter_mut()
                .find(|(_, t)| t.contains(&head))
                .unwrap_or_else(|| panic!("no row {id}"));
            let at = text.find(&head).unwrap();
            let end = text[at..].find("\n[[").map_or(text.len(), |n| at + n);
            let row = text[at..end].to_string();
            assert!(row.contains(from), "{id}: no {from} in {row}");
            text.replace_range(at..end, &row.replacen(from, to, 1));
        }
        let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
        let loaded = dictionary::load(&files, crabpot::runtime_single()).unwrap();
        host.dictionary = Some(HostLayer {
            dictionary: Box::leak(Box::new(loaded)),
            rows: Vec::new(),
        });
    }
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    }
}

fn compile(body: &str, edits: &[(&str, &str, &str)]) -> Result<(String, Vec<String>), String> {
    let src = format!("export function f(x: any, y: any): unknown {{\n  return {body};\n}}\n");
    match crabpot::compile_modules(&[("src/a.ts", &src)], &options(edits)) {
        Ok(modules) => {
            let ids = modules[0].selected_rows.iter().map(|r| r.2.clone());
            Ok((modules[0].code.clone(), ids.collect()))
        }
        Err(lines) => Err(lines.join("\n")),
    }
}

/// `body` selects the row `id` and writes `py`; with the row's `from` changed to `to`, it writes `changed`.
fn row_decides(body: &str, id: &str, py: &str, from: &str, to: &str, changed: &str) {
    let (code, ids) = compile(body, &[]).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(code.contains(py), "{body}: no {py} in {code}");
    assert!(ids.iter().any(|i| i == id), "{body}: {ids:?}");
    let (code, _) = compile(body, &[(id, from, to)]).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(code.contains(changed), "{body}: no {changed} in {code}");
}

fn refused(body: &str, edits: &[(&str, &str, &str)]) -> String {
    compile(body, edits)
        .err()
        .unwrap_or_else(|| panic!("{body}: compiled"))
}

/// Every `op:instanceof` row with `when.right`: the global, its helper, and the right operand it is given.
const INSTANCEOF: &[(&str, &str, &str)] = &[
    ("Object", "_js_instanceof_builtin", ", \"Object\""),
    ("Function", "_js_instanceof_builtin", ", \"Function\""),
    ("String", "_js_instanceof_builtin", ", \"String\""),
    ("Number", "_js_instanceof_builtin", ", \"Number\""),
    ("Boolean", "_js_instanceof_builtin", ", \"Boolean\""),
    ("Array", "_js_instanceof_builtin", ", \"Array\""),
    ("Map", "_js_instanceof", ", _JsMap"),
    ("Set", "_js_instanceof_builtin", ", \"Set\""),
    ("Date", "_js_is_date", ""),
    ("RegExp", "_js_instanceof", ", _JsRegExp"),
    ("Error", "_js_instanceof", ", _JsError"),
    ("TypeError", "_js_instanceof", ", _JsTypeError"),
    ("RangeError", "_js_instanceof", ", _JsRangeError"),
    ("SyntaxError", "_js_instanceof", ", _JsSyntaxError"),
    ("EvalError", "_js_instanceof", ", _JsEvalError"),
    ("ReferenceError", "_js_instanceof", ", _JsReferenceError"),
    ("URIError", "_js_instanceof", ", _JsUriError"),
    ("AggregateError", "_js_instanceof", ", _JsAggregateError"),
    ("ArrayBuffer", "_js_instanceof_builtin", ", \"ArrayBuffer\""),
    ("DataView", "_js_instanceof_builtin", ", \"DataView\""),
    ("Uint8Array", "_js_instanceof_builtin", ", \"Uint8Array\""),
    ("Uint32Array", "_js_instanceof_builtin", ", \"Uint32Array\""),
    ("URL", "_js_instanceof", ", _JsURL"),
    ("URLSearchParams", "_js_instanceof", ", _JsURLSearchParams"),
];

#[test]
fn instanceof_a_builtin_is_the_row_of_its_name() {
    for (name, py, right) in INSTANCEOF {
        let id = format!("op.instanceof.{name}");
        row_decides(
            &format!("x instanceof {name}"),
            &id,
            &format!("return {py}(x{right})"),
            &format!("\"{py}\""),
            "\"_js_boolean\"",
            &format!("return _js_boolean(x{right})"),
        );
    }
    let rows = dictionary::core().rows_of("op:instanceof").count();
    assert_eq!(rows, INSTANCEOF.len() + 1, "a row this list does not name");
}

/// J105-LM5c: the right operand is the row's word (`bind`), a runtime class or the builtin's name.
#[test]
fn the_right_operand_is_the_word_of_its_row() {
    for (name, from, to, line) in [
        (
            "Map",
            "[\"_JsMap\"]",
            "[\"_JsRegExp\"]",
            "_js_instanceof(x, _JsRegExp)",
        ),
        (
            "Set",
            "'\"Set\"'",
            "'\"Map\"'",
            "_js_instanceof_builtin(x, \"Map\")",
        ),
    ] {
        let id = format!("op.instanceof.{name}");
        let (code, _) = compile(&format!("x instanceof {name}"), &[(&id, from, to)]).unwrap();
        assert!(code.contains(&format!("return {line}")), "{name}: {code}");
    }
}

#[test]
fn instanceof_a_value_of_the_program_is_the_unguarded_row() {
    for right in ["y", "y.K", "y[0]"] {
        let (code, ids) = compile(&format!("x instanceof {right}"), &[]).unwrap();
        assert!(code.contains("return _js_ob_instance_of(x, "), "{code}");
        assert_eq!(ids, ["op.instanceof"], "{right}");
    }
    let edit = ("op.instanceof", "_js_ob_instance_of", "_js_loose_eq");
    let (code, _) = compile("x instanceof y", &[edit]).unwrap();
    assert!(code.contains("return _js_loose_eq(x, y)"), "{code}");
}

/// A `refuse` row refuses the site with its own words; a builtin with no row keeps its refusal.
#[test]
fn a_refused_instanceof_is_refused_by_its_row() {
    let text = refused(
        "x instanceof Map",
        &[(
            "op.instanceof.Map",
            "status  = \"verified\"\nwhy     = \"",
            "status  = \"refuse\"\nwhy     = \"the row's own words, ",
        )],
    );
    assert!(text.contains("unsupported the row's own words, "), "{text}");
    for name in ["Uint16Array", "WeakMap", "Buffer", "undefined"] {
        let text = refused(&format!("x instanceof {name}"), &[]);
        assert!(
            text.contains("unsupported instanceof anything but a compiled or Error class"),
            "{text}"
        );
    }
}

/// The rows an `x instanceof <right>` of `files` (the first one holds it) selects, and the line written.
fn instance_line(files: &[(&str, &str)]) -> (Vec<String>, String) {
    let modules =
        crabpot::compile_modules(files, &options(&[])).unwrap_or_else(|e| panic!("{e:?}"));
    let ids = modules[0].selected_rows.iter().map(|r| r.2.clone());
    let line = modules[0].code.lines().find(|l| l.contains("return _js_"));
    (
        ids.filter(|id| id.starts_with("op.instanceof")).collect(),
        line.unwrap_or_else(|| panic!("{}", modules[0].code))
            .trim()
            .to_string(),
    )
}

/// Which global the right operand names is the lowering's to recognise: a parameter, a class of the module, an
/// import and a module's own binding of the name are the program's, a `const` alias is the builtin.
#[test]
fn the_right_operand_is_the_global_only_where_nothing_shadows_it() {
    let other = "export class K {}\nexport const v: any = null;\n";
    for name in ["Map", "Date", "Array", "Error", "URL"] {
        for (what, src, row) in [
            (
                "a parameter",
                format!("export const f = (x: any, {name}: any) => x instanceof {name};\n"),
                true,
            ),
            (
                "a const of the module",
                format!(
                    "const {name}: any = null;\nexport const f = (x: any) => x instanceof {name};\n"
                ),
                true,
            ),
            (
                "an imported value",
                format!(
                    "import {{ v as {name} }} from './other.ts';\nexport const f = (x: any) => x instanceof {name};\n"
                ),
                true,
            ),
            (
                "a namespace import",
                format!(
                    "import * as {name} from './other.ts';\nexport const f = (x: any) => x instanceof ({name} as any);\n"
                ),
                true,
            ),
            (
                "a class of the module",
                format!("class {name} {{}}\nexport const f = (x: any) => x instanceof {name};\n"),
                false,
            ),
            (
                "an imported class",
                format!(
                    "import {{ K as {name} }} from './other.ts';\nexport const f = (x: any) => x instanceof {name};\n"
                ),
                false,
            ),
        ] {
            let (ids, line) = instance_line(&[("src/a.ts", &src), ("src/other.ts", other)]);
            if row {
                assert_eq!(ids, ["op.instanceof"], "{what} {name}: {line}");
                assert!(
                    line.starts_with("return _js_ob_instance_of(x, "),
                    "{what} {name}: {line}"
                );
            } else {
                assert!(ids.is_empty(), "{what} {name}: {ids:?}");
                assert!(
                    line.starts_with("return _js_instanceof(x, "),
                    "{what} {name}: {line}"
                );
            }
        }
    }
    for (name, line) in [
        ("Array", "return _js_instanceof_builtin(x, \"Array\")"),
        ("TypeError", "return _js_instanceof(x, _JsTypeError)"),
        ("Map", "return _js_instanceof(x, _JsMap)"),
        ("Date", "return _js_is_date(x)"),
    ] {
        let src = format!("const A = {name};\nexport const f = (x: any) => x instanceof A;\n");
        let (ids, got) = instance_line(&[("src/a.ts", &src)]);
        assert_eq!(
            (ids, got.as_str()),
            (vec![format!("op.instanceof.{name}")], line)
        );
    }
}

#[test]
fn a_unary_operator_is_its_row() {
    for (body, id, py) in [
        ("typeof x", "op.typeof", "_js_typeof"),
        ("-x", "op.unary-minus", "_js_neg"),
        ("-(x as any).a", "op.unary-minus", "_js_neg"),
        ("-BigInt(3)", "op.unary-minus.bigint", "_js_neg"),
        ("~x", "op.bitwise-not", "_js_bnot"),
        ("~BigInt(3)", "op.bitwise-not.bigint", "_js_big_not"),
    ] {
        row_decides(
            body,
            id,
            &format!("return {py}("),
            &format!("\"{py}\""),
            "\"_js_boolean\"",
            "return _js_boolean(",
        );
    }
    // A signed number is a literal: no row is asked.
    let (code, ids) = compile("[-5, -0.5]", &[]).unwrap();
    assert!(code.contains("return [-5, -0.5]"), "{code}");
    assert!(ids.is_empty(), "{ids:?}");
}

/// The row names strict code's helper; a sloppy script writes its sloppy twin.
#[test]
fn delete_is_its_row_in_strict_and_sloppy_code() {
    for (body, args) in [("delete x.a", "(x, \"a\")"), ("delete x[y]", "(x, y)")] {
        row_decides(
            body,
            "op.delete",
            &format!("return _js_delete{args}"),
            "\"_js_delete\"",
            "\"_js_loose_eq\"",
            &format!("return _js_loose_eq{args}"),
        );
    }
    let src = "module.exports = function (o) { return delete o.a; };\n";
    let modules = crabpot::compile_modules(&[("src/a.js", src)], &options(&[])).unwrap();
    let code = &modules[0].code;
    assert!(
        code.contains("return _js_delete_sloppy(o, \"a\")"),
        "{code}"
    );
}

/// Where the lowering fuses `typeof` with a comparison or a member read, the row still has its say.
#[test]
fn a_refused_typeof_refuses_the_fused_forms_too() {
    let refuse = (
        "op.typeof",
        "status  = \"verified\"\nwhy     = \"",
        "status  = \"refuse\"\nwhy     = \"the row's own words, ",
    );
    // J105-LM5b: a comparison is also the row of `===` / `!==` on two strings.
    let compared = |id| vec!["op.typeof", id];
    for (body, fused, rows) in [
        (
            "typeof x === \"string\"",
            "isinstance(x, str)",
            compared("op.strict-eq.same-string"),
        ),
        (
            "\"number\" !== typeof x",
            "not _js_is_number(x)",
            compared("op.strict-ne.same-string"),
        ),
        (
            "typeof x.toString",
            "_js_typeof_get(x, \"toString\")",
            vec!["op.typeof"],
        ),
        (
            "typeof x?.toString",
            "_js_typeof_opt_get(x, \"toString\")",
            vec!["op.typeof"],
        ),
        ("typeof x", "_js_typeof(x)", vec!["op.typeof"]),
    ] {
        let (code, ids) = compile(body, &[]).unwrap();
        assert!(code.contains(&format!("return {fused}")), "{body}: {code}");
        let mut ids = ids;
        ids.sort_by_key(|id| id != "op.typeof");
        assert_eq!(ids, rows, "{body}");
        let text = refused(body, &[refuse]);
        assert!(text.contains("unsupported the row's own words, "), "{text}");
    }
}

/// The refusing copy of the core row `id`, whose `why` starts with `why`.
fn refusing(id: &str) -> (&str, &str, &str) {
    (
        id,
        "status  = \"verified\"\nwhy     = \"",
        "status  = \"refuse\"\nwhy     = \"the row's own words, ",
    )
}

/// J105-LM5b: `===` and `!==`: the row, its text, and the text with the row's `py` changed.
#[test]
fn strict_equality_is_its_row() {
    for (body, id, line, from, to, changed) in [
        (
            "x === y",
            "op.strict-eq",
            "_js_strict_eq(x, y)",
            "\"_js_strict_eq\"",
            "\"_js_loose_eq\"",
            "_js_loose_eq(x, y)",
        ),
        // `a !== b` is `!(a === b)`.
        (
            "x !== y",
            "op.strict-eq",
            "not _js_strict_eq(x, y)",
            "\"_js_strict_eq\"",
            "\"_js_loose_eq\"",
            "not _js_loose_eq(x, y)",
        ),
        // J105-LM5d: one proven string, on either side: written in the source's order.
        (
            "\"a\" === x",
            "op.strict-eq.string",
            "\"a\" == x",
            "emit    = \"binop\"\npy      = \"==\"",
            "py      = \"_js_loose_eq\"",
            "_js_loose_eq(\"a\", x)",
        ),
        (
            "x !== \"a\"",
            "op.strict-ne.string",
            "x != \"a\"",
            "emit    = \"binop\"\npy      = \"!=\"",
            "py      = \"_js_loose_ne\"",
            "_js_loose_ne(x, \"a\")",
        ),
        // J105-LM5d: two proven booleans.
        (
            "(x === null) === !y",
            "op.strict-eq.same-boolean",
            "(x is None) == (not _js_truthy(y))",
            "emit    = \"binop\"\npy      = \"==\"",
            "py      = \"_js_loose_eq\"",
            "_js_loose_eq(x is None, not _js_truthy(y))",
        ),
        (
            "!x !== (y === null)",
            "op.strict-ne.same-boolean",
            "(not _js_truthy(x)) != (y is None)",
            "emit    = \"binop\"\npy      = \"!=\"",
            "py      = \"_js_loose_ne\"",
            "_js_loose_ne(not _js_truthy(x), y is None)",
        ),
        (
            "x === null",
            "op.strict-eq.null",
            "x is None",
            "\"is\"",
            "\"is not\"",
            "x is not None",
        ),
        (
            "null === x",
            "op.strict-eq.null",
            "x is None",
            "\"is\"",
            "\"is not\"",
            "x is not None",
        ),
        (
            "undefined !== x",
            "op.strict-ne.undefined",
            "x is not _JS_UNDEFINED",
            "\"is not\"",
            "\"is\"",
            "x is _JS_UNDEFINED",
        ),
        (
            "x === undefined",
            "op.strict-eq.undefined",
            "x is _JS_UNDEFINED",
            "\"is\"",
            "\"is not\"",
            "x is not _JS_UNDEFINED",
        ),
        (
            "null === undefined",
            "op.strict-eq.undefined",
            "None is _JS_UNDEFINED",
            "\"is\"",
            "\"is not\"",
            "None is not _JS_UNDEFINED",
        ),
        (
            "x !== null",
            "op.strict-ne.null",
            "x is not None",
            "\"is not\"",
            "\"is\"",
            "x is None",
        ),
        (
            "typeof x === typeof y",
            "op.strict-eq.same-string",
            "_js_typeof(x) == _js_typeof(y)",
            "\"==\"",
            "\"<=\"",
            "_js_typeof(x) <= _js_typeof(y)",
        ),
        (
            "[x].length !== 1",
            "op.strict-ne.same-number",
            "len([x]) != 1",
            "\"!=\"",
            "\"<=\"",
            "len([x]) <= 1",
        ),
    ] {
        let (line, changed) = (format!("return {line}\n"), format!("return {changed}\n"));
        row_decides(body, id, &line, from, to, &changed);
    }
}

/// The literal decides, not the proof: a value only proven `undefined` or `null`, and a name `undefined` of
/// the program's, are compared as any other.
#[test]
fn identity_is_for_the_written_null_and_undefined() {
    for (src, line) in [
        (
            "export const f = (x: any) => { const u = void 0; return x === u; };\n",
            "return _js_strict_eq(x, u)",
        ),
        (
            "export const f = (x: any) => { const n = null; return n !== x; };\n",
            "return not _js_strict_eq(n, x)",
        ),
        (
            "export const f = (x: any, undefined: any) => x === undefined;\n",
            "return _js_strict_eq(x, ",
        ),
    ] {
        let modules = crabpot::compile_modules(&[("src/a.ts", src)], &options(&[])).unwrap();
        assert!(modules[0].code.contains(line), "{}", modules[0].code);
        let ids: Vec<&str> = modules[0]
            .selected_rows
            .iter()
            .map(|r| r.2.as_str())
            .collect();
        assert!(ids.contains(&"op.strict-eq"), "{ids:?}");
        assert!(!ids.iter().any(|id| id.contains("undefined")), "{ids:?}");
    }
}

/// A `switch` compares its subject with the rows of `===`.
#[test]
fn a_switch_asks_the_rows_of_strict_equality() {
    let src = "export function f(x: any, y: any): number {\n  switch (x) {\n    case null: return 1;\n    case undefined: return 2;\n    case y: return 3;\n    default: return 4;\n  }\n}\n";
    let modules = crabpot::compile_modules(&[("src/a.ts", src)], &options(&[])).unwrap();
    let ids: Vec<&str> = modules[0]
        .selected_rows
        .iter()
        .map(|r| r.2.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "op.strict-eq.null",
            "global.undefined.value",
            "op.strict-eq.undefined",
            "op.strict-eq"
        ]
    );
}

#[test]
fn a_refused_strict_equality_refuses_its_sites() {
    for (id, bodies) in [
        ("op.strict-eq", &["x === y", "x !== y"][..]),
        ("op.strict-eq.string", &["x === \"a\"", "\"a\" === x"]),
        ("op.strict-ne", &["x !== y"]),
        ("op.strict-ne.string", &["x !== \"a\"", "\"a\" !== x"]),
        ("op.strict-eq.null", &["x === null", "null === x"]),
        ("op.strict-ne.undefined", &["x !== undefined"]),
        (
            "op.strict-eq.same-string",
            &["typeof x === \"string\"", "typeof x === typeof y"],
        ),
        ("op.strict-ne.same-string", &["\"number\" !== typeof x"]),
    ] {
        for body in bodies {
            let text = refused(body, &[refusing(id)]);
            assert!(
                text.contains("unsupported the row's own words, "),
                "{body}: {text}"
            );
        }
    }
}

/// J105-LM5b: `== null` and `== undefined`, on either side, are one row; `!=` is its negation. Its helper takes
/// the tested value, any other helper both.
#[test]
fn loose_equality_with_null_is_its_row() {
    for (body, not) in [
        ("x == null", ""),
        ("null == x", ""),
        ("x == undefined", ""),
        ("undefined == x", ""),
        ("x != null", "not "),
        ("undefined != x", "not "),
    ] {
        row_decides(
            body,
            "op.loose-eq.null",
            &format!("return {not}_js_is_nullish(x)\n"),
            "\"_js_is_nullish\"",
            "\"_js_strict_eq\"",
            &format!("return {not}_js_strict_eq(x, None)\n"),
        );
        let text = refused(body, &[refusing("op.loose-eq.null")]);
        assert!(
            text.contains("unsupported the row's own words, "),
            "{body}: {text}"
        );
    }
    // A value that is `null` is no written `null`.
    let (code, ids) = compile("x == (y ?? null)", &[]).unwrap();
    assert!(code.contains("return _js_loose_eq(x, "), "{code}");
    assert!(!ids.contains(&"op.loose-eq.null".to_string()), "{ids:?}");
}

/// The core rows of the logical operators: the operator, its row, its helper, the text of two
/// booleans, and the text of a right side that assigns.
const LOGICAL: &[(&str, &str, &str, &str, &str)] = &[
    (
        "||",
        "op.or",
        "_js_or",
        "x is None or y is None",
        "(_js_u1 if _js_truthy(_js_u1 := x) else (y := 3))",
    ),
    (
        "&&",
        "op.and",
        "_js_and",
        "x is None and y is None",
        "((y := 3) if _js_truthy(_js_u1 := x) else _js_u1)",
    ),
    (
        "??",
        "op.coalesce",
        "_js_coalesce",
        "_js_coalesce(x is None, lambda: y is None)",
        "(_js_u1 if not _js_is_nullish(_js_u1 := x) else (y := 3))",
    ),
];

/// J105-LM5b: the row decides every form the lowering has for it. Another helper is given the right operand as a
/// function; where that operand assigns, no function can be written, so the site is refused, not kept.
#[test]
fn a_logical_operator_is_its_row() {
    for (op, id, py, booleans, assigns) in LOGICAL {
        let (from, to) = (format!("\"{py}\""), "\"_js_strict_eq\"");
        for (right, core, other) in [
            ("y", format!("{py}_value(x, y)"), "lambda: y"),
            (
                "y.k",
                format!("{py}(x, lambda: _js_get(y, \"k\"))"),
                "lambda: _js_get(y, \"k\")",
            ),
        ] {
            row_decides(
                &format!("x {op} {right}"),
                id,
                &format!("return {core}\n"),
                &from,
                to,
                &format!("return _js_strict_eq(x, {other})\n"),
            );
        }
        for (body, text) in [
            (format!("(x === null) {op} (y === null)"), booleans),
            (format!("x {op} (y = 3)"), assigns),
        ] {
            let (code, ids) = compile(&body, &[]).unwrap();
            assert!(code.contains(&format!("return {text}\n")), "{body}: {code}");
            assert!(ids.iter().any(|i| i == id), "{body}: {ids:?}");
            let text = refused(&body, &[refusing(id)]);
            assert!(text.contains("unsupported the row's own words, "), "{text}");
        }
        let text = refused(&format!("x {op} (y = 3)"), &[(id, &from, to)]);
        assert!(
            text.contains(&format!(
                "unsupported operator {op} by row {id} (its right operand assigns or awaits, so it is no function)"
            )),
            "{text}"
        );
    }
}

/// J105-LM10: `<`, `<=`, `>` and `>=`: two proven numbers are the `same-number` row, whatever wraps them; the rest
/// is the general one.
#[test]
fn a_comparison_is_its_row() {
    for (op, name, py) in [
        ("<", "lt", "_js_lt"),
        ("<=", "le", "_js_le"),
        (">", "gt", "_js_gt"),
        (">=", "ge", "_js_ge"),
    ] {
        let general = format!("op.{name}");
        for (left, right) in [("x", "y"), ("\"a\"", "\"b\""), ("x", "1")] {
            row_decides(
                &format!("{left} {op} {right}"),
                &general,
                &format!("return {py}({left}, {right})\n"),
                &format!("\"{py}\""),
                "\"_js_loose_eq\"",
                &format!("return _js_loose_eq({left}, {right})\n"),
            );
        }
        for (left, right) in [("[x].length", "1"), ("2.5", "[y].length")] {
            let written = |e: &str| match e {
                "[x].length" => "len([x])".to_string(),
                "[y].length" => "len([y])".to_string(),
                e => e.to_string(),
            };
            let (l, r) = (written(left), written(right));
            row_decides(
                &format!("{left} {op} {right}"),
                &format!("{general}.same-number"),
                &format!("return {l} {op} {r}\n"),
                &format!("\"{op}\""),
                "\"!=\"",
                &format!("return {l} != {r}\n"),
            );
        }
        for (body, id) in [
            ("x", general.clone()),
            ("[x].length", format!("{general}.same-number")),
        ] {
            let text = refused(&format!("{body} {op} 1"), &[refusing(&id)]);
            assert!(text.contains("unsupported the row's own words, "), "{text}");
        }
    }
}

/// J105-LM10: `+ - * / %`: the general row, whose helper the lowering writes with its facts.
#[test]
fn arithmetic_is_its_row() {
    for (op, name, py) in [
        ("+", "add", "_js_add"),
        ("-", "sub", "_js_sub"),
        ("*", "mul", "_js_mul"),
        ("/", "div", "_js_div"),
        ("%", "mod", "_js_mod"),
    ] {
        let id = format!("op.{name}");
        for (left, right) in [("x", "y"), ("x", "1"), ("\"a\"", "1")] {
            row_decides(
                &format!("{left} {op} {right}"),
                &id,
                &format!("{py}({left}, {right})"),
                &format!("\"{py}\""),
                "\"_js_loose_eq\"",
                &format!("return _js_loose_eq({left}, {right})\n"),
            );
        }
        let text = refused(&format!("x {op} y"), &[refusing(&id)]);
        assert!(text.contains("unsupported the row's own words, "), "{text}");
    }
}

/// J105-LM10: two proven numbers and two proven strings: the row says the operator (or the helper), the number model
/// how the answer is spelled: int-when-exact, native beside a proven float or between two indices.
#[test]
fn the_number_model_spells_the_row_of_two_numbers() {
    for (body, id, line, from, to, changed) in [
        (
            "[x].length + 1",
            "op.add.same-number",
            "len([x]) + 1",
            "\"+\"",
            "\"-\"",
            "len([x]) - 1",
        ),
        (
            "[x].length - 0.5",
            "op.sub.same-number",
            "_js_double_out(len([x]) - 0.5)",
            "\"-\"",
            "\"*\"",
            "_js_double_out(len([x]) * 0.5)",
        ),
        (
            "Math.abs(x) + 1",
            "op.add.same-number",
            "_js_num(_js_abs(x) + 1)",
            "\"+\"",
            "\"-\"",
            "_js_num(_js_abs(x) - 1)",
        ),
        (
            "[x].length * 0.5",
            "op.mul.same-number",
            "_js_double_out(len([x]) * 0.5)",
            "\"*\"",
            "\"+\"",
            "_js_double_out(len([x]) + 0.5)",
        ),
        (
            "0.5 / [x].length",
            "op.div.same-number",
            "_js_double_out(_js_fdiv(0.5, len([x])))",
            "\"_js_fdiv\"",
            "\"_js_loose_eq\"",
            "_js_loose_eq(0.5, len([x]))",
        ),
        (
            "typeof x + typeof y",
            "op.add.same-string",
            "_js_cat(_js_typeof(x), _js_typeof(y))",
            "\"_js_cat\"",
            "\"_js_loose_eq\"",
            "_js_loose_eq(_js_typeof(x), _js_typeof(y))",
        ),
    ] {
        let (line, changed) = (format!("return {line}\n"), format!("return {changed}\n"));
        row_decides(body, id, &line, from, to, &changed);
        let text = refused(body, &[refusing(id)]);
        assert!(text.contains("unsupported the row's own words, "), "{text}");
    }
    // Neither a proven float: int-when-exact, in the word of the general row.
    for (op, id, general, py) in [
        ("*", "op.mul.same-number", "op.mul", "_js_mul"),
        ("/", "op.div.same-number", "op.div", "_js_div"),
    ] {
        let body = format!("[x].length {op} 2");
        let (code, mut ids) = compile(&body, &[]).unwrap();
        ids.retain(|id| id.starts_with("op."));
        assert!(
            code.contains(&format!("return {py}(len([x]), 2)\n")),
            "{code}"
        );
        assert_eq!(ids, [id]);
        let edit = (general, py, "_js_mod");
        let (code, _) = compile(&body, &[edit]).unwrap();
        assert!(code.contains("return _js_mod(len([x]), 2)\n"), "{code}");
    }
}

/// J105-LM10: `**` with another helper in its row (the core's own word was written whatever the row said).
#[test]
fn a_power_is_its_row() {
    for body in ["x ** y", "2 ** 3"] {
        let (l, r) = body.split_once(" ** ").unwrap();
        let (code, ids) = compile(body, &[]).unwrap();
        let core = if l == "2" { "8" } else { "_js_pow(x, y)" };
        assert!(code.contains(&format!("return {core}\n")), "{code}");
        assert_eq!(ids, ["op.pow"]);
        let edit = ("op.pow", "\"_js_pow\"", "\"_js_loose_eq\"");
        let (code, _) = compile(body, &[edit]).unwrap();
        assert!(
            code.contains(&format!("return _js_loose_eq({l}, {r})\n")),
            "{code}"
        );
    }
}

/// The bitwise operators: the operator, its row, its helper, its BigInt helper, and `6 <op> 3` as it is written.
const BITWISE: &[(&str, &str, &str, &str, &str)] = &[
    ("&", "op.bitwise-and", "_js_band", "_js_big_and", "2"),
    ("|", "op.bitwise-or", "_js_bor", "_js_big_or", "7"),
    ("^", "op.bitwise-xor", "_js_bxor", "_js_big_xor", "5"),
    ("<<", "op.shift-left", "_js_shl", "_js_big_shl", "48"),
    (
        ">>",
        "op.shift-right",
        "_js_sar",
        "_js_big_sar",
        "_js_sar(6, 3)",
    ),
    (
        ">>>",
        "op.shift-right-zero",
        "_js_ushr",
        "_js_big_ushr",
        "_js_ushr(6, 3)",
    ),
];

/// J105-LM10: a bitwise operator is its row, folded literals included.
#[test]
fn a_bitwise_operator_is_its_row() {
    for (op, id, py, _, folded) in BITWISE {
        let (from, to) = (format!("\"{py}\""), "\"_js_loose_eq\"");
        for (left, right) in [("x", "y"), ("x", "3"), ("6", "3")] {
            let core = match left {
                "6" => folded.to_string(),
                _ => format!("{py}({left}, {right})"),
            };
            row_decides(
                &format!("{left} {op} {right}"),
                id,
                &format!("return {core}\n"),
                &from,
                to,
                &format!("return _js_loose_eq({left}, {right})\n"),
            );
            let text = refused(&format!("{left} {op} {right}"), &[refusing(id)]);
            assert!(text.contains("unsupported the row's own words, "), "{text}");
        }
    }
}

/// J105-LM10: two proven BigInts are the row `op.<name>.bigint`. Where one is, the general row answers in that row's
/// helper (the operator is the BigInt one, or its TypeError).
#[test]
fn an_operator_of_a_bigint_is_its_bigint_row() {
    let big = "BigInt(3)";
    for (op, id, _, py, _) in BITWISE {
        let (row, from, to) = (
            format!("{id}.bigint"),
            format!("\"{py}\""),
            "\"_js_loose_eq\"",
        );
        for (body, id) in [
            (format!("{big} {op} {big}"), row.as_str()),
            (format!("{big} {op} x"), id),
            (format!("x {op} {big}"), id),
        ] {
            let args = body
                .replace(big, "_JsBigInt(3)")
                .replace(&format!(" {op} "), ", ");
            let (code, ids) = compile(&body, &[]).unwrap();
            assert!(
                code.contains(&format!("return {py}({args})\n")),
                "{body}: {code}"
            );
            assert!(ids.iter().any(|i| i == id), "{body}: {ids:?}");
            let (code, _) = compile(&body, &[(&row, &from, to)]).unwrap();
            assert!(
                code.contains(&format!("return _js_loose_eq({args})\n")),
                "{body}: {code}"
            );
            let text = refused(&body, &[refusing(&row)]);
            assert!(
                text.contains("unsupported the row's own words, "),
                "{body}: {text}"
            );
        }
    }
    for (op, id, line, py) in [
        ("+", "op.add.bigint", "_JsBigInt(3 + 3)", "_js_add"),
        (
            "**",
            "op.pow.bigint",
            "_js_pow(_JsBigInt(3), _JsBigInt(3))",
            "_js_pow",
        ),
    ] {
        row_decides(
            &format!("{big} {op} {big}"),
            id,
            &format!("return {line}\n"),
            &format!("\"{py}\""),
            "\"_js_loose_eq\"",
            "return _js_loose_eq(_JsBigInt(3), _JsBigInt(3))\n",
        );
    }
}

/// J105-LM10: a type known only as "that, unless nullish, and not nullish" is not told to the row: the general row and
/// the text before the rows.
#[test]
fn a_type_known_through_nn_only_keeps_the_general_row() {
    let operand = |v: &str| format!("(typeof {v} === \"bigint\" ? {v} : BigInt(5))");
    let (code, ids) = compile(&format!("{} & {}", operand("x"), operand("y")), &[]).unwrap();
    assert!(code.contains("return _js_band("), "{code}");
    assert!(ids.iter().any(|i| i == "op.bitwise-and"), "{ids:?}");
}

//! J105-LM5 (M21, M23): `instanceof`, `typeof`, `delete`, `-x` and `~x` are operator rows of the meaning
//! dictionary. The compiled text is the same as before the move, so what is proven here is that the ROW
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
            "return _js_boolean(x)",
        );
    }
    let rows = dictionary::core().rows_of("op:instanceof").count();
    assert_eq!(rows, INSTANCEOF.len() + 1, "a row this list does not name");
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
    for (body, fused) in [
        ("typeof x === \"string\"", "isinstance(x, str)"),
        ("\"number\" !== typeof x", "not _js_is_number(x)"),
        ("typeof x.toString", "_js_typeof_get(x, \"toString\")"),
        ("typeof x?.toString", "_js_typeof_opt_get(x, \"toString\")"),
        ("typeof x", "_js_typeof(x)"),
    ] {
        let (code, ids) = compile(body, &[]).unwrap();
        assert!(code.contains(&format!("return {fused}")), "{body}: {code}");
        assert_eq!(ids, ["op.typeof"], "{body}");
        let text = refused(body, &[refuse]);
        assert!(text.contains("unsupported the row's own words, "), "{text}");
    }
}

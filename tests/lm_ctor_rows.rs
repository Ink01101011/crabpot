//! J105-LM2 (M12, M15): the builtin constructors called without `new` and `new X(...)` are rows of the meaning
//! dictionary. The compiled text is the same as before the move, so what is proven here is that the ROW decides:
//! each site records its row, and a row whose `py` or `why` is changed changes the output.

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

#[test]
fn a_builtin_called_without_new_is_its_call_row() {
    for (body, id, py, value) in [
        (
            "Array(x, y)",
            "global.Array.call",
            "_JS_V_ARRAY(x, y)",
            "_JS_V_ARRAY",
        ),
        (
            "Array()",
            "global.Array.call.empty",
            "_JS_V_ARRAY()",
            "_JS_V_ARRAY",
        ),
        (
            "RegExp(x, y)",
            "global.RegExp.call",
            "_JS_V_REGEXP(x, y)",
            "_JS_V_REGEXP",
        ),
        (
            "(Map as any)(x)",
            "global.Map.call",
            "_JS_V_MAP(x)",
            "_JS_V_MAP",
        ),
        (
            "(Set as any)()",
            "global.Set.call",
            "_JS_V_SET()",
            "_JS_V_SET",
        ),
    ] {
        let changed = py.replace(value, "_JS_V_DATE");
        row_decides(body, id, py, value, "_JS_V_DATE", &changed);
    }
}

/// A spread argument keeps its refusal: the row holds, the argument is what is refused.
#[test]
fn a_spread_into_a_constructor_call_is_refused_as_the_argument() {
    for name in ["Object", "Array", "RegExp", "Map", "Set"] {
        let text = refused(&format!("({name} as any)(...x)"), &[]);
        assert!(
            text.ends_with("unsupported spread argument: ...x"),
            "{text}"
        );
    }
}

/// A binding of the name is the program's own value, not the row's.
#[test]
fn a_shadowed_constructor_name_selects_no_row() {
    let src = "export function f(Array: any, Map: any): unknown {\n  return [Array(1, 2), Map(), new Map(3)];\n}\n";
    let modules = crabpot::compile_modules(&[("src/a.ts", src)], &options(&[])).unwrap();
    let rows = &modules[0].selected_rows;
    assert!(rows.iter().all(|r| !r.2.starts_with("global.")), "{rows:?}");
}

/// `new X(...)`: the class written is the row's `py`.
#[test]
fn a_new_expression_is_its_new_row() {
    for (body, id, py, class) in [
        ("new Map(x)", "global.Map.new", "_JsMap(x)", "_JsMap"),
        ("new Map()", "global.Map.new", "_JsMap()", "_JsMap"),
        ("new Set(x)", "global.Set.new", "_JsSet(x)", "_JsSet"),
        (
            "new Error(x)",
            "global.Error.new",
            "_JsError(x)",
            "_JsError",
        ),
        (
            "new TypeError(x)",
            "global.TypeError.new",
            "_JsTypeError(x)",
            "_JsTypeError",
        ),
        (
            "new RangeError()",
            "global.RangeError.new",
            "_JsRangeError()",
            "_JsRangeError",
        ),
        (
            "new WeakMap(x)",
            "global.WeakMap.new",
            "_JsWeakMap(x)",
            "_JsWeakMap",
        ),
        (
            "new WeakSet()",
            "global.WeakSet.new.empty",
            "_JsWeakSet()",
            "_JsWeakSet",
        ),
        (
            "new WeakSet(x)",
            "global.WeakSet.new",
            "_js_weak_set_new(x)",
            "_js_weak_set_new",
        ),
        (
            "new WeakRef(x)",
            "global.WeakRef.new",
            "_JsWeakRef(x)",
            "_JsWeakRef",
        ),
        (
            "new Proxy(x, y)",
            "global.Proxy.new",
            "_js_px_new(x, y)",
            "_js_px_new",
        ),
    ] {
        let changed = py.replace(class, "_JsBigInt");
        row_decides(body, id, py, class, "_JsBigInt", &changed);
    }
}

/// The fused phrases beside the rows stay as they were.
#[test]
fn the_fusions_beside_the_rows_stay() {
    let (code, ids) = compile("new Map(Object.entries(x))", &[]).unwrap();
    assert!(code.contains("return _js_map_entries(x)"), "{code}");
    assert!(!ids.contains(&"global.Map.new".to_string()), "{ids:?}");
    let (code, _) = compile("[...new Set(x as string[])].sort()", &[]).unwrap();
    assert!(code.contains("return _js_m_sort([*_JsSet(x)])"), "{code}");
}

/// `src` compiled with `rows` added to the core file `ecma/global.toml`.
fn with_core_rows(rows: &str, src: &str) -> Result<String, String> {
    let files: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(f, t)| match *f {
            "ecma/global.toml" => (*f, format!("{t}\n{rows}")),
            _ => (*f, t.to_string()),
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let loaded = dictionary::load(&files, crabpot::runtime_single()).unwrap();
    let mut options = options(&[]);
    options.host = Arc::new(crabpot::Host {
        dictionary: Some(HostLayer {
            dictionary: Box::leak(Box::new(loaded)),
            rows: Vec::new(),
        }),
        ..crabpot::Host::default()
    });
    crabpot::compile_modules(&[("src/a.ts", src)], &options)
        .map(|modules| modules[0].code.clone())
        .map_err(|lines| lines.join("\n"))
}

/// J105-LM2c: a core row of a global, or of a member of one, does not take the name from a block: the binding is
/// the program's own inside its block, and the row still answers for the global elsewhere.
#[test]
fn a_new_core_row_leaves_its_name_to_a_block() {
    let row = |js: &str, id: &str, when: &str| {
        format!(
            "[[meaning]]\nid = \"{id}\"\njs = \"{js}\"\nwhen = {{ {when} }}\narity = [0, \"inf\"]\nstatus = \"refuse\"\nwhy = \"the row's own words\"\n\n"
        )
    };
    let rows = row(
        "FinalizationRegistry",
        "global.FinalizationRegistry.new",
        "position = \"new\"",
    ) + &row("Intl.lm", "intl.lm", "spread = false");
    let src = "export function f(x: any): unknown {\n  {\n    const FinalizationRegistry = 1;\n    x = FinalizationRegistry;\n  }\n  for (const Intl of [2]) x = [x, Intl];\n  return x;\n}\n";
    let code = with_core_rows(&rows, src).unwrap();
    assert_eq!(code, with_core_rows("", src).unwrap());
    let text = with_core_rows(
        &rows,
        "export const a: any = new (FinalizationRegistry as any)();\n",
    );
    assert!(
        text.unwrap_err()
            .contains("unsupported the row's own words")
    );
    // A listed name is still refused.
    let text = with_core_rows(&rows, &src.replace("FinalizationRegistry", "Uint8Array"));
    let text = text.unwrap_err();
    assert!(
        text.contains("block-scoped binding `Uint8Array` shadows a global"),
        "{text}"
    );
}

/// `Proxy` and `WeakRef` have rows and are names a block may bind: inside the block the binding is read, and
/// another function's `new` of the global is its row.
#[test]
fn a_block_binding_of_proxy_or_weakref_still_compiles() {
    for (name, args, id) in [
        ("Proxy", "x, x", "global.Proxy.new"),
        ("WeakRef", "x", "global.WeakRef.new"),
    ] {
        let src = format!(
            "export function f(): unknown {{\n  {{\n    const {name} = 1;\n    return {name};\n  }}\n}}\nexport function g(x: any): unknown {{\n  return new {name}({args});\n}}\n"
        );
        let modules = crabpot::compile_modules(&[("src/a.ts", &src)], &options(&[]))
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let ids: Vec<&str> = modules[0]
            .selected_rows
            .iter()
            .map(|r| r.2.as_str())
            .collect();
        assert_eq!(ids, [id]);
        assert!(modules[0].code.contains(" = 1\n    return "), "{name}");
    }
}

/// The refusals of `new X(...)`: the text is the `refuse` row's `why`, before any argument is lowered.
#[test]
fn a_refused_new_expression_is_its_refuse_row() {
    for (body, id, why) in [
        (
            "new (Map as any)(x, y)",
            "global.Map.new.many",
            "argument count for new Map/Set",
        ),
        (
            "new (Set as any)(x, y)",
            "global.Set.new.many",
            "argument count for new Map/Set",
        ),
        (
            "new (Error as any)(x, y)",
            "global.Error.new.many",
            "argument count for new Error",
        ),
        (
            "new (TypeError as any)(x, y)",
            "global.TypeError.new.many",
            "argument count for new Error",
        ),
        (
            "new (RangeError as any)(x, y)",
            "global.RangeError.new.many",
            "argument count for new Error",
        ),
        (
            "new (WeakMap as any)(x, y)",
            "global.WeakMap.new.many",
            "argument count for new WeakMap",
        ),
        (
            "new (WeakSet as any)(...x, y)",
            "global.WeakSet.new.many",
            "argument count for new WeakSet",
        ),
        (
            "new (WeakRef as any)(x, y)",
            "global.WeakRef.new.many",
            "argument count for new WeakRef",
        ),
        (
            "new (Proxy as any)(...x, y, 1)",
            "global.Proxy.new.many",
            "argument count for new Proxy",
        ),
        (
            "new Float64Array(x)",
            "global.Float64Array.new",
            "new Float64Array anywhere but a const's initializer",
        ),
    ] {
        let text = refused(body, &[]);
        assert_eq!(text, format!("src/a.ts:2:10: unsupported {why}: {body}"));
        let text = refused(body, &[(id, why, "the row's own words")]);
        assert_eq!(
            text,
            format!("src/a.ts:2:10: unsupported the row's own words: {body}")
        );
    }
    // Only the count is refused: the arguments are not lowered first.
    let text = refused("new (Map as any)(x, import.meta)", &[]);
    assert!(!text.contains('\n'), "{text}");
}

/// J105-LM2c: `const t = new Float64Array(n)` writes its row's helper and takes its count refusals from their rows. The
/// same phrase anywhere else is refused in the general row's words, whatever its arguments.
#[test]
fn a_const_float64_array_is_its_row() {
    let id = "global.Float64Array.new.length";
    let run = |decl: &str, edits: &[(&str, &str, &str)]| {
        let src = format!(
            "export function f(x: any, y: any): unknown {{\n  {decl}\n  return t.length;\n}}\n"
        );
        crabpot::compile_modules(&[("src/a.ts", &src)], &options(edits))
            .map(|m| {
                let ids: Vec<String> = m[0].selected_rows.iter().map(|r| r.2.clone()).collect();
                (m[0].code.clone(), ids)
            })
            .map_err(|lines| lines.join("\n"))
    };
    let (code, ids) = run("const t = new Float64Array(x);", &[]).unwrap();
    assert!(code.contains("    t = _js_f64_new(x)\n"), "{code}");
    assert_eq!(ids, [id]);
    let edit = [(id, "\"_js_f64_new\"", "\"_js_trunc\"")];
    let (code, _) = run("const t = new Float64Array(x);", &edit).unwrap();
    assert!(code.contains("    t = _js_trunc(x)\n"), "{code}");
    let count = "argument count for new Float64Array";
    for (args, id, why) in [
        ("", Some("global.Float64Array.new.none"), count),
        ("x, y", Some("global.Float64Array.new.many"), count),
        ("...x, y", Some("global.Float64Array.new.many"), count),
        ("...x", None, "new Float64Array of a spread"),
    ] {
        let construct = format!("new (Float64Array as any)({args})");
        let decl = format!("const t = {construct};");
        let first = |text: String| text.lines().next().unwrap().to_string();
        let text = first(run(&decl, &[]).unwrap_err());
        assert_eq!(
            text,
            format!("src/a.ts:2:13: unsupported {why}: {construct}")
        );
        if let Some(id) = id {
            let text = first(run(&decl, &[(id, why, "the row's own words")]).unwrap_err());
            assert!(text.contains("unsupported the row's own words: "), "{text}");
        }
        // Not a const's initializer: the general row, before any count.
        let text = refused(&construct, &[]);
        let why = "new Float64Array anywhere but a const's initializer";
        assert_eq!(
            text,
            format!("src/a.ts:2:10: unsupported {why}: {construct}")
        );
    }
    let text = run("let t = new Float64Array(x);", &[]).unwrap_err();
    assert!(
        text.contains("unsupported a Float64Array bound by anything but a const"),
        "{text}"
    );
}

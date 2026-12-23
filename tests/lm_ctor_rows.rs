//! J105-LM2 (M12, M15): the builtin constructors called without `new` and `new X(...)` are rows of the meaning
//! dictionary. The compiled text is the same as before the move, so what is proven here is that the ROW decides:
//! each site records its row, and a row whose `py` or `why` is changed changes the output.

mod lm_support;

use lm_support::{compile, row_decides};

fn options(edits: &[(&str, &str, &str)]) -> crabpot::Options {
    lm_support::options(crabpot::Host::default(), edits)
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

/// The block bindings a new global row would refuse (`is_mapped_global`): `Proxy` and `WeakRef` have none.
#[test]
fn a_block_binding_of_proxy_or_weakref_still_compiles() {
    for name in ["Proxy", "WeakRef"] {
        let src = format!(
            "export function f(): unknown {{\n  {{\n    const {name} = 1;\n    return {name};\n  }}\n}}\n"
        );
        crabpot::compile_modules(&[("src/a.ts", &src)], &options(&[]))
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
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

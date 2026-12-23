//! J105-LM3 (M18, M11, M14, M09): static and global calls are rows of the meaning dictionary. The compiled text is the
//! same as before the move, so what is proven here is that the ROW decides: each site records its row, and a row
//! whose `py` or `why` is changed changes the output.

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

/// `JSON.stringify` with a replacer or a space, and `structuredClone` through `globalThis`.
#[test]
fn a_static_call_is_its_row() {
    row_decides(
        "JSON.stringify(x, y)",
        "json.stringify.with",
        "_js_json_stringify_with(x, y)",
        "_js_json_stringify_with",
        "_js_structured_clone",
        "_js_structured_clone(x, y)",
    );
    row_decides(
        "JSON.stringify(x, null, 2)",
        "json.stringify.with",
        "_js_json_stringify_with(x, None, 2)",
        "_js_json_stringify_with",
        "_js_structured_clone",
        "_js_structured_clone(x, None, 2)",
    );
    row_decides(
        "globalThis.structuredClone(x)",
        "globalthis.structuredClone",
        "_js_structured_clone(x)",
        "_js_structured_clone",
        "_js_json_stringify",
        "_js_json_stringify(x)",
    );
    // One argument is the general row's.
    let (code, ids) = compile("JSON.stringify(x)", &[]).unwrap();
    assert!(code.contains("return _js_json_stringify(x)"), "{code}");
    assert_eq!(ids, ["json.stringify"]);
}

/// The count refusals of `globalThis.structuredClone` are its `refuse` rows' words.
#[test]
fn a_refused_static_call_is_its_refuse_row() {
    for (body, id) in [
        (
            "(globalThis as any).structuredClone()",
            "globalthis.structuredClone.none",
        ),
        (
            "(globalThis as any).structuredClone(x, y)",
            "globalthis.structuredClone.many",
        ),
    ] {
        let why = "argument count for structuredClone()";
        let text = refused(body, &[]);
        assert_eq!(text, format!("src/a.ts:2:10: unsupported {why}: {body}"));
        let text = refused(body, &[(id, why, "the row's own words")]);
        assert_eq!(
            text,
            format!("src/a.ts:2:10: unsupported the row's own words: {body}")
        );
    }
}

/// A spread site meets no `arity` guard; the refusal is still that of the row its written count means.
#[test]
fn a_spread_static_call_keeps_its_refusal() {
    for (body, why) in [
        ("JSON.stringify(...x)", "spread argument: ...x"),
        ("(JSON as any).stringify(...x, 1)", "spread argument: ...x"),
        (
            "(JSON as any).stringify(...x, 1, 2, 3)",
            "argument count for JSON.stringify: (JSON as any).stringify(...x, 1, 2, 3)",
        ),
        (
            "(globalThis as any).structuredClone(...x)",
            "spread argument: ...x",
        ),
        (
            "(globalThis as any).structuredClone(...x, y)",
            "argument count for structuredClone(): (globalThis as any).structuredClone(...x, y)",
        ),
    ] {
        let text = refused(body, &[]);
        assert!(text.ends_with(&format!("unsupported {why}")), "{text}");
    }
}

/// `Proxy.revocable` (J105-LM2c): the row's helper, and its own count refusal, a spread counted as one.
#[test]
fn a_revocable_proxy_is_its_row() {
    row_decides(
        "Proxy.revocable(x, y)",
        "proxy.revocable",
        "_js_px_revocable(x, y)",
        "_js_px_revocable",
        "_js_px_new",
        "_js_px_new(x, y)",
    );
    for (body, why) in [
        ("(Proxy as any).revocable(x, y, 1)", None),
        ("(Proxy as any).revocable(...x, y, 1)", None),
        (
            "(Proxy as any).revocable(...x)",
            Some("spread argument: ...x"),
        ),
    ] {
        let count = format!("argument count for Proxy.revocable: {body}");
        let text = refused(body, &[]);
        assert_eq!(
            text.split_once("unsupported ").unwrap().1,
            why.unwrap_or(&count)
        );
    }
}

/// `Proxy` has rows and stays a name a block may bind.
#[test]
fn a_block_binding_of_proxy_still_compiles() {
    let src =
        "export function f(): unknown {\n  {\n    const Proxy = 1;\n    return Proxy;\n  }\n}\n";
    crabpot::compile_modules(&[("src/a.ts", src)], &options(&[])).unwrap();
}

/// A binding of the name is the program's own value, not the row's.
#[test]
fn a_shadowed_namespace_selects_no_row() {
    let src = "export function f(JSON: any, globalThis: any): unknown {\n  return [JSON.stringify(1, 2), globalThis.structuredClone(3)];\n}\n";
    let modules = crabpot::compile_modules(&[("src/a.ts", src)], &options(&[])).unwrap();
    let rows = &modules[0].selected_rows;
    assert!(rows.is_empty(), "{rows:?}");
}

/// `new Date().toISOString()` stays a fused phrase of the lowering; its clock is the `date.now` row's.
#[test]
fn the_fused_clock_is_the_date_now_row() {
    row_decides(
        "new Date().toISOString()",
        "date.now",
        "_js_date_to_iso(_js_now())",
        "_js_now",
        "_js_dt_utc",
        "_js_date_to_iso(_js_dt_utc())",
    );
}

/// `process.stdout.write(chunk)` as a statement: the row's helper after the row's bound descriptor. A class of the
/// program with a `write` of its own changes nothing.
#[test]
fn a_stream_write_statement_is_its_row() {
    let class = "class K {\n  write(v: any) {\n    return v;\n  }\n}\n";
    for (stream, fd) in [("stdout", 1), ("stderr", 2)] {
        let id = format!("process.{stream}.write");
        for head in ["", class] {
            let src = format!(
                "{head}export function f(x: any): void {{\n  process.{stream}.write(x);\n}}\n"
            );
            let written = |edits: &[(&str, &str, &str)]| {
                let modules =
                    crabpot::compile_modules(&[("src/a.ts", &src)], &options(edits)).unwrap();
                let ids: Vec<String> = modules[0]
                    .selected_rows
                    .iter()
                    .map(|r| r.2.clone())
                    .collect();
                (modules[0].code.clone(), ids)
            };
            let (code, ids) = written(&[]);
            assert!(
                code.contains(&format!("    _js_node_stream_write({fd}, x)\n")),
                "{code}"
            );
            assert_eq!(ids, std::slice::from_ref(&id));
            let bind = format!("bind    = [\"{fd}\"]");
            let (code, _) = written(&[(&id, &bind, "bind    = [\"7\"]")]);
            assert!(code.contains("    _js_node_stream_write(7, x)\n"), "{code}");
        }
    }
}

/// Its answer read as a value, a shadowed `process` and a held stream select no row.
#[test]
fn a_stream_write_elsewhere_selects_no_row() {
    for (params, body) in [
        ("x: any", "return process.stdout.write(x);"),
        ("x: any, process: any", "process.stdout.write(x);"),
        ("x: any", "const out = process.stdout; out.write(x);"),
    ] {
        let src = format!("export function f({params}): any {{\n  {body}\n}}\n");
        let modules = crabpot::compile_modules(&[("src/a.ts", &src)], &options(&[])).unwrap();
        let rows = &modules[0].selected_rows;
        assert!(
            rows.iter().all(|r| !r.2.starts_with("process.std")),
            "{body}: {rows:?}"
        );
        assert!(
            !modules[0].code.contains("_js_node_stream_write("),
            "{body}"
        );
    }
}

/// `BigInt(x)` of a proven number and of a proven int, and the fused `BigInt(Math.trunc(y))`.
#[test]
fn a_bigint_of_a_proven_number_is_its_row() {
    for (body, id, py) in [
        ("BigInt(5)", "global.BigInt.int", "_JsBigInt(5)"),
        ("BigInt(1.5)", "global.BigInt.number", "_js_bigint(1.5)"),
        ("BigInt(x)", "global.BigInt", "_js_bigint(x)"),
    ] {
        let helper = &py[..py.find('(').unwrap()];
        let changed = py.replace(helper, "_js_trunc");
        if id == "global.BigInt.int" {
            row_decides(
                body,
                id,
                py,
                helper,
                "_JsSet",
                &py.replace(helper, "_JsSet"),
            );
        } else {
            row_decides(body, id, py, helper, "_js_trunc", &changed);
        }
    }
    let src = "export function f(x: unknown): unknown {\n  if (typeof x !== 'number') return 0;\n  if (!Number.isFinite(x)) return 1;\n  return BigInt(Math.trunc(x));\n}\n";
    let code = |edits: &[(&str, &str, &str)]| {
        crabpot::compile_modules(&[("src/a.ts", src)], &options(edits)).unwrap()[0]
            .code
            .clone()
    };
    assert!(code(&[]).contains("return _JsBigInt(int(x))"));
    let edit = [("global.BigInt.int", "\"_JsBigInt\"", "\"_JsSet\"")];
    assert!(code(&edit).contains("return _JsSet(int(x))"));
}

/// The refusals of `BigInt(...)` and of `new BigInt(...)` keep their words and their order.
#[test]
fn the_refusals_of_bigint_stay() {
    for (body, why) in [
        ("(BigInt as any)()", "argument count for BigInt()"),
        ("(BigInt as any)(...x, 1)", "argument count for BigInt()"),
        (
            "(BigInt as any)(import.meta, 1)",
            "argument count for BigInt()",
        ),
        ("new (BigInt as any)(1)", "new (BigInt as any)"),
    ] {
        let text = refused(body, &[]);
        assert_eq!(text, format!("src/a.ts:2:10: unsupported {why}: {body}"));
    }
    assert!(refused("BigInt(...x)", &[]).ends_with("unsupported spread argument: ...x"));
}

//! J105-LM7 (M17): the fast methods of a receiver proven a list, a string or an index are rows of the
//! meaning dictionary (`docs/compiler/dictionary.md` 2.7, fast forms). The compiled text is the same as
//! before the move, so what is proven here is that the ROW decides: each site records its row, and a row
//! that is changed changes the output.

use std::sync::Arc;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};

/// The core dictionary, with the row `id` written by the runtime helper `helper` instead.
fn edited(id: &str, helper: &str) -> crabpot::Host {
    let mut files: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(f, t)| (*f, t.to_string()))
        .collect();
    let head = format!("id      = \"{id}\"\n");
    let (_, text) = files
        .iter_mut()
        .find(|(_, t)| t.contains(&head))
        .unwrap_or_else(|| panic!("no row {id}"));
    let at = text.find(&head).unwrap();
    let end = text[at..].find("\nwhy").map(|n| at + n).unwrap();
    let row: Vec<String> = text[at..end]
        .lines()
        .filter(|l| !l.starts_with("emit "))
        .map(|l| match l.starts_with("py ") {
            true => format!("py      = \"{helper}\""),
            false => l.to_string(),
        })
        .collect();
    text.replace_range(at..end, &row.join("\n"));
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let loaded = dictionary::load(&files, crabpot::runtime_single()).unwrap();
    crabpot::Host {
        dictionary: Some(HostLayer {
            dictionary: Box::leak(Box::new(loaded)),
            rows: Vec::new(),
        }),
        ..crabpot::Host::default()
    }
}

/// `stmt` in a function whose `xs` is a proven list, `s` and `t` proven strings, `n` an index and
/// `r` unproven: the program and the rows of its sites.
fn compile(stmt: &str, host: crabpot::Host) -> (String, Vec<String>) {
    let src = format!(
        "export function f(r: any, k: number): unknown {{\n  const xs = [`${{r}}`];\n  const s = `${{r}}!`;\n  const t = `${{r}}?`;\n  const n = xs.length;\n  {stmt}\n  return [xs, s, t, n];\n}}\n"
    );
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(&[("src/a.ts", &src)], &options)
        .unwrap_or_else(|e| panic!("{stmt}: {e:?}"));
    let ids = modules[0].selected_rows.iter().map(|r| r.2.clone());
    (modules[0].code.clone(), ids.collect())
}

/// `stmt` selects the row `id` and writes `py`; with the row's helper changed, it writes that.
fn row_decides(stmt: &str, id: &str, py: &str) {
    let (code, ids) = compile(stmt, crabpot::Host::default());
    assert!(code.contains(py), "{stmt}: no {py} in\n{code}");
    assert!(ids.iter().any(|i| i == id), "{stmt}: {ids:?}");
    assert!(!code.contains("_js_structured_clone("), "{stmt}");
    let (code, _) = compile(stmt, edited(id, "_js_structured_clone"));
    assert!(code.contains("_js_structured_clone("), "{stmt}:\n{code}");
}

/// `stmt` writes `py` and takes no fast form.
fn general(stmt: &str, py: &str) {
    let (code, ids) = compile(stmt, crabpot::Host::default());
    assert!(code.contains(py), "{stmt}: no {py} in\n{code}");
    let d = dictionary::core();
    let fast = |id: &String| d.meanings.iter().any(|m| m.id == *id && m.fast);
    assert!(!ids.iter().any(fast), "{stmt}: {ids:?}");
}

#[test]
fn push_includes_and_index_of_are_their_rows() {
    let frozen = "_JS_FROZEN and _js_frozen_write(xs, len(xs))\n    xs.";
    for (stmt, id, py) in [
        (
            "return xs.push(s);",
            "method.push.array",
            "_js_m_push(xs, s)",
        ),
        // The receiver is written more than once in the inline form.
        ("[s].push(t);", "method.push.array", "_js_m_push([s], t)"),
        (
            "xs.push(s);",
            "method.push.append",
            &format!("{frozen}append(s)"),
        ),
        (
            "xs.push(s, t);",
            "method.push.extend",
            &format!("{frozen}extend((s, t,))"),
        ),
        ("return xs.includes(s);", "method.includes.array", "s in xs"),
        (
            "return s.includes(t);",
            "method.includes.string",
            "_js_str_includes(s, t)",
        ),
        (
            "return s.indexOf(t, k);",
            "method.indexOf.string",
            "_js_str_index_of(s, t, k)",
        ),
    ] {
        row_decides(stmt, id, py);
    }
    for (stmt, py) in [
        ("return r.push(s);", "_js_m_push(r, s)"),
        ("r.push(s);", "_js_m_push(r, s)"),
        ("return r.includes(s);", "_js_m_includes(r, s)"),
        ("return xs.includes(r);", "_js_m_includes(xs, r)"),
        ("return xs.indexOf(s);", "_js_m_indexOf(xs, s)"),
        ("return s.indexOf(r);", "_js_m_indexOf(s, r)"),
    ] {
        general(stmt, py);
    }
}

#[test]
fn slice_and_join_are_their_rows() {
    for (stmt, id, py) in [
        (
            "return `${s}${t}`.slice(1, k);",
            "method.slice.string",
            "_js_str_slice(_js_cat(s, t), 1, k)",
        ),
        (
            "return xs.join(s);",
            "method.join.array",
            "_js_list_join(xs, s)",
        ),
        // The default separator is the row's bound literal.
        (
            "return xs.join();",
            "method.join.array.default",
            "_js_list_join(xs, \",\")",
        ),
    ] {
        row_decides(stmt, id, py);
    }
    for (stmt, py) in [
        ("return xs.slice(1);", "_js_m_slice(xs, 1)"),
        ("return r.slice(1);", "_js_m_slice(r, 1)"),
        ("return xs.join(r);", "_js_m_join(xs, r)"),
        ("return r.join('-');", "_js_m_join(r, \"-\")"),
    ] {
        general(stmt, py);
    }
}

#[test]
fn a_strings_and_an_indexs_words_are_their_rows() {
    let first = "(ord(s) if len(s) == 1 else _js_m_codePointAt(s, 0))";
    for (stmt, id, py) in [
        (
            "return s.startsWith(t);",
            "method.startsWith.string",
            "_js_str_starts_with(s, t)",
        ),
        (
            "return s.startsWith('a');",
            "method.startsWith.ascii",
            "s.startswith(\"a\")",
        ),
        (
            "return s.endsWith('a');",
            "method.endsWith.ascii",
            "s.endswith(\"a\")",
        ),
        (
            "return s.replace(/^[/ ]+/, '');",
            "method.replace.strip",
            "s.lstrip(\"/ \")",
        ),
        (
            "return s.replace(/[.]+$/, '');",
            "method.replace.strip",
            "s.rstrip(\".\")",
        ),
        (
            "return s.replace(/^[.]+|[.]+$/g, '');",
            "method.replace.strip",
            "s.strip(\".\")",
        ),
        (
            "return s.codePointAt(0);",
            "method.codePointAt.first",
            first,
        ),
        (
            "for (const c of s) { return c.codePointAt(0); }",
            "method.codePointAt.point",
            "return ord(c)",
        ),
        (
            "return n.toString(2);",
            "method.toString.binary",
            "_js_b_format(n, \"b\")",
        ),
        (
            "return n.toString(8);",
            "method.toString.octal",
            "_js_b_format(n, \"o\")",
        ),
        (
            "return n.toString(10);",
            "method.toString.decimal",
            "_js_b_format(n, \"d\")",
        ),
        (
            "return n.toString(16);",
            "method.toString.hex",
            "_js_b_format(n, \"x\")",
        ),
    ] {
        row_decides(stmt, id, py);
    }
    for (stmt, py) in [
        // Not proven a string: the test at run time is the lowering's own code, no row's.
        (
            "return r.startsWith('a');",
            "(r.startswith(\"a\") if type(r) is str else _js_m_startsWith(r, \"a\"))",
        ),
        (
            "return s.startsWith('a', 1);",
            "_js_m_startsWith(s, \"a\", 1)",
        ),
        ("return s.endsWith('\u{e9}');", "_js_m_endsWith(s, "),
        ("return s.endsWith(t);", "_js_m_endsWith(s, t)"),
        ("return s.replace(/^[a-z]+/, '');", "_js_m_replace(s, "),
        ("return s.replace(/^[/]+/, 'x');", "_js_m_replace(s, "),
        ("return s.replace(/^[/]+/g, '');", "_js_m_replace(s, "),
        ("return s.codePointAt(1);", "_js_m_codePointAt(s, 1)"),
        ("return r.codePointAt(0);", "_js_m_codePointAt(r, 0)"),
        ("return n.toString(36);", "_js_m_toString(n, 36)"),
        // More arguments than the form reads: the general row's.
        ("return n.toString(16, k);", "_js_m_toString(n, 16, k)"),
        ("return n.toString();", "_js_m_toString(n)"),
        ("return k.toString(16);", "_js_m_toString(k, 16)"),
    ] {
        general(stmt, py);
    }
}

/// A compiled class that declares the name may take more arguments: a site that passes them is
/// dispatched at run time, also on a proven receiver, and never a fast form with one left out.
#[test]
fn arguments_a_form_does_not_read_keep_the_general_call() {
    let class = "class K { toString(a: any, b: any) { return a + b; } codePointAt(a: any, b: any) { return a + b; } push() { return 0; } slice(a: any, b: any, c: any) { return a; } join(a: any, b: any) { return a; } startsWith(a: any, b: any, c: any) { return a; } }\n  const kk: any = new K(); kk.push();";
    for (stmt, py) in [
        (
            "n.toString(16, 1)",
            "_js_dispatch(n, \"toString\", _js_m_toString, 16, 1)",
        ),
        (
            "s.codePointAt(0, 1)",
            "_js_dispatch(s, \"codePointAt\", _js_m_codePointAt, 0, 1)",
        ),
        (
            "s.slice(0, 1, 2)",
            "_js_dispatch(s, \"slice\", _js_m_slice, 0, 1, 2)",
        ),
        (
            "s.startsWith('a', 1, 2)",
            "_js_dispatch(s, \"startsWith\", _js_m_startsWith, \"a\", 1, 2)",
        ),
    ] {
        general(&format!("{class}\n  return {stmt};"), py);
    }
}

/// A host row of a phrase is held against the general core row, not its fast forms, and where it holds
/// it is taken before them.
#[test]
fn a_host_row_wins_over_a_fast_form() {
    let host = |when: &str| {
        let text = format!(
            "[[meaning]]\nid = \"t.includes\"\njs = \".includes\"\nwhen = {when}\npy = \"_js_structured_clone\"\narity = [1, 1]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\noverride = true\n"
        );
        crabpot::Host::parse_named(&text, std::path::Path::new("."), "t.toml", false)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let when = "{ receiver = \"array\", arity = [1, 1] }";
    let (code, ids) = compile("return xs.includes(s);", host(when));
    assert!(code.contains("_js_structured_clone(xs, s)"), "{code}");
    assert!(ids.contains(&"t.includes".to_string()), "{ids:?}");
    // The phrase has a typed host row: its other sites are the general row's.
    let (code, _) = compile("return s.includes(t);", host(when));
    assert!(code.contains("_js_m_includes(s, t)"), "{code}");
    let when = "{ arity = [1, 1], literal = [{ arg = 0, kind = \"string\", value = \"q\" }] }";
    let (code, _) = compile("return [s.includes('q'), s.includes('z')];", host(when));
    assert!(code.contains("_js_structured_clone(s, \"q\")"), "{code}");
    assert!(code.contains("_js_str_includes(s, \"z\")"), "{code}");
}

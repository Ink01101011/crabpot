//! J105-LM5e: a compound assignment (`a += b`) and a logical one (`a ??= b`) ask the operator row the site of
//! `a + b` (`a ?? b`) would choose. The core's row is replaced, once by a
//! `verified` row with another helper and once by a `refuse` row: in a host file with the core row's id and
//! `override = true` where section 4.3 lets one, else in the core's text.

use std::path::Path;
use std::sync::Arc;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};

/// Every compound operator: its binary operator, the core's general row and that row's helper.
const COMPOUND: &[(&str, &str, &str)] = &[
    ("+", "op.add", "_js_add"),
    ("-", "op.sub", "_js_sub"),
    ("*", "op.mul", "_js_mul"),
    ("/", "op.div", "_js_div"),
    ("%", "op.mod", "_js_mod"),
    ("**", "op.pow", "_js_pow"),
    ("&", "op.bitwise-and", "_js_band"),
    ("|", "op.bitwise-or", "_js_bor"),
    ("^", "op.bitwise-xor", "_js_bxor"),
    ("<<", "op.shift-left", "_js_shl"),
    (">>", "op.shift-right", "_js_sar"),
    (">>>", "op.shift-right-zero", "_js_ushr"),
];

const WORDS: &str = "the host's own words for the operator it does not take";

/// A host file of one row: the row `id` of `op:<op>`, which replaces the core's where the core has that id. `py`: the
/// helper and its `returns`; `None` for a `refuse` row.
fn row(op: &str, id: &str, when: &str, py: Option<(&str, &str)>) -> String {
    let status = if py.is_some() { "verified" } else { "refuse" };
    let py = py.map_or(String::new(), |(py, returns)| {
        format!("py = \"{py}\"\nreturns = \"{returns}\"\n")
    });
    format!(
        "[[meaning]]\nid = \"{id}\"\njs = \"op:{op}\"\n{when}{py}node = \"26.13.0\"\nproof = \"proofs/x.jsonl\"\nstatus = \"{status}\"\noverride = true\nwhy = \"{WORDS}\"\n"
    )
}

/// The dictionary with the core row `id` changed. (A host file may not replace an unguarded row whose operator has
/// guarded ones, section 4.3 rule 3, so the general rows are changed in the core's text.)
fn edited(id: &str, from: &str, to: &str) -> crabpot::Host {
    let mut files: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(f, t)| (*f, t.to_string()))
        .collect();
    let head = format!("id      = \"{id}\"\n");
    let (_, text) = files.iter_mut().find(|(_, t)| t.contains(&head)).unwrap();
    let at = text.find(&head).unwrap();
    let end = text[at..].find("\n[[").map_or(text.len(), |n| at + n);
    let row = text[at..end].to_string();
    assert!(row.contains(from), "{id}: no {from} in {row}");
    text.replace_range(at..end, &row.replacen(from, to, 1));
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

/// The core with the helper `py` of `id` changed to `to`, and with `id` refusing in the words `WORDS`.
fn changed(id: &str, py: &str, to: &str) -> [Arc<crabpot::Host>; 2] {
    let verified = "status  = \"verified\"\nwhy     = \"";
    let refuse = format!("status  = \"refuse\"\nwhy     = \"{WORDS} ");
    [
        Arc::new(edited(id, &format!("\"{py}\""), &format!("\"{to}\""))),
        Arc::new(edited(id, verified, &refuse)),
    ]
}

fn core() -> Arc<crabpot::Host> {
    Arc::default()
}

fn host(text: &str) -> Arc<crabpot::Host> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let host = crabpot::Host::parse_named(text, base, "crabpot.toml", false);
    Arc::new(host.unwrap_or_else(|e| panic!("{e}\n{text}")))
}

fn compile(src: &str, host: &Arc<crabpot::Host>) -> Result<(String, Vec<String>), String> {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: host.clone(),
        ..crabpot::Options::default()
    };
    match crabpot::compile_modules(&[("src/a.ts", src)], &options) {
        Ok(modules) => {
            let ids = modules[0].selected_rows.iter().map(|r| r.2.clone());
            Ok((modules[0].code.clone(), ids.collect()))
        }
        Err(lines) => Err(lines.join("\n")),
    }
}

/// `body` in a function of `x`, `y` and `o`.
fn function(body: &str) -> String {
    format!("export function f(x: any, y: any, o: any): any {{\n  {body}\n}}\n")
}

/// `body` in a method of a class with a field, private fields, a static one, and a parameter `c` of the class.
fn method(body: &str) -> String {
    format!(
        "export class C {{\n  v: any = 1;\n  #p: any = 1;\n  static s: any = 1;\n  static #t: any = 1;\n  m(y: any, c: C): any {{\n    {body}\n  }}\n}}\n"
    )
}

/// Every kind of target, as a statement and as a value: the source (`@` the operator, `y` the right side) and how
/// Python reads the target.
fn targets() -> Vec<(String, &'static str)> {
    let mut all = Vec::new();
    for (target, read) in [
        ("x", "x"),
        ("o.k", "_js_get(o, \"k\")"),
        ("o[x]", "_js_get(o, x)"),
    ] {
        all.push((function(&format!("{target} @= y;\n  return x;")), read));
        all.push((function(&format!("return ({target} @= y);")), read));
    }
    for (target, read) in [
        ("this.v", "self.v"),
        ("this.#p", "self._js_p_"),
        ("c.#p", "_js_private_get(c, "),
        ("C.s", ""),
    ] {
        all.push((method(&format!("{target} @= y;")), read));
        all.push((method(&format!("return ({target} @= y);")), read));
    }
    all.push((method("C.#t @= y;"), ""));
    all.push((
        function("const t = new Float64Array(2);\n  t[0] @= y;\n  return t[0];"),
        "_js_ta_get(t, 0)",
    ));
    all.push((
        function("let [a, { b }] = o;\n  a @= y;\n  b @= y;\n  return [a, b];"),
        "b",
    ));
    all.push((function("return o.map((w: any) => (w.k @= y));"), ""));
    all
}

/// Item 4 of the brief: every compound operator, on every kind of target, against the host row of its operator.
#[test]
fn a_compound_assignment_is_the_row_of_its_operator() {
    for (op, id, py) in COMPOUND {
        let [other, refuse] = changed(id, py, "_js_strict_eq");
        for (src, read) in targets() {
            let src = src.replace('@', op);
            let (code, ids) = compile(&src, &core()).unwrap_or_else(|e| panic!("{src}{e}"));
            assert!(code.contains(&format!("{py}({read}")), "{src}{code}");
            assert!(ids.iter().any(|i| i == id), "{src}{ids:?}");
            let (code, _) = compile(&src, &other).unwrap_or_else(|e| panic!("{src}{e}"));
            assert!(
                code.contains(&format!("_js_strict_eq({read}")),
                "{src}{code}"
            );
            assert!(!code.contains(&format!("{py}(")), "{src}{code}");
            let text = compile(&src, &refuse).expect_err(&src);
            assert!(
                text.contains(&format!("unsupported {WORDS}")),
                "{src}{text}"
            );
        }
    }
}

/// The operands' types choose the row, as at the site of `a op b`. (Not the BigInt rows of `**`, `<<` and `>>`: the
/// lowering does not prove what `n **= m` writes a BigInt, so the binding `n` is not proven one.)
#[test]
fn the_operands_of_a_compound_assignment_choose_its_row() {
    for (op, id, types) in [
        ("+", "op.add.same-number", "number"),
        ("-", "op.sub.same-number", "number"),
        ("*", "op.mul.same-number", "number"),
        ("/", "op.div.same-number", "number"),
        ("+", "op.add.same-string", "string"),
        ("+", "op.add.bigint", "bigint"),
        ("&", "op.bitwise-and.bigint", "bigint"),
        ("|", "op.bitwise-or.bigint", "bigint"),
        ("^", "op.bitwise-xor.bigint", "bigint"),
    ] {
        let one = match types {
            "number" => "3",
            "string" => "'a'",
            _ => "3n",
        };
        let when = format!("when = {{ args = [\"{types}\", \"{types}\"] }}\n");
        let other = host(&row(op, id, &when, Some(("_js_coalesce", types))));
        let refuse = host(&row(op, id, &when, None));
        for write in [
            "n @= m;",
            "for (const w of a) { n @= m; }",
            "a.push(n @= m);",
        ] {
            let src = format!(
                "export function f(a: any[]): any {{\n  let n = {one};\n  const m = {one};\n  {write}\n  return n;\n}}\n"
            )
            .replace('@', op);
            let (_, ids) = compile(&src, &core()).unwrap_or_else(|e| panic!("{src}{e}"));
            assert!(ids.iter().any(|i| i == id), "{src}{ids:?}");
            let (code, _) = compile(&src, &other).unwrap_or_else(|e| panic!("{src}{e}"));
            assert!(code.contains("_js_coalesce(n, m)"), "{src}{code}");
            let text = compile(&src, &refuse).expect_err(&src);
            assert!(text.contains(WORDS), "{src}{text}");
        }
    }
}

/// `%` has one row, so a host file may replace it; a guard on a literal reads the right side.
#[test]
fn a_host_file_replaces_the_row_of_a_compound_assignment() {
    let src = function("x %= y;\n  o.k %= y;\n  return x;");
    let other = host(&row("%", "op.mod", "", Some(("_js_strict_eq", "any"))));
    let (code, _) = compile(&src, &other).unwrap();
    assert!(code.contains("x = _js_strict_eq(x, y)"), "{code}");
    let member = "_js_put(o, \"k\", _js_strict_eq(_js_get(o, \"k\"), y))";
    assert!(code.contains(member), "{code}");
    let text = compile(&src, &host(&row("%", "op.mod", "", None))).unwrap_err();
    assert_eq!(text.matches(WORDS).count(), 2, "{text}");
    let two = "when = { literal = [{ arg = 1, kind = \"number\", value = 2 }] }\n";
    let host = host(&row("%", "h.mod.two", two, None));
    for (right, refused) in [
        ("2", true),
        ("(2 as any)", true),
        ("3", false),
        ("y", false),
    ] {
        for target in ["x", "o.k"] {
            let src = function(&format!("{target} %= {right};\n  return x;"));
            let answer = compile(&src, &host);
            assert_eq!(answer.is_err(), refused, "{src}{answer:?}");
        }
    }
}

/// A counted loop writes its stride itself only while `+` of two numbers is the core's row; `i++` asks no row.
#[test]
fn the_stride_of_a_counted_loop_is_the_row_of_plus() {
    let when = "when = { args = [\"number\", \"number\"] }\n";
    let id = "op.add.same-number";
    let other = host(&row("+", id, when, Some(("_js_coalesce", "number"))));
    let refuse = host(&row("+", id, when, None));
    for update in ["i += 1", "i = i + 1", "i += 2", "i++", "++i"] {
        for body in ["o.push(i);", "t.push(a[i]);", "if (o) continue; o.push(i);"] {
            let src = format!(
                "export function f(a: number[], o: any): any {{\n  const t: number[] = [];\n  for (let i = 0; i < a.length; {update}) {{\n    {body}\n  }}\n  return t;\n}}\n"
            );
            compile(&src, &core()).unwrap_or_else(|e| panic!("{src}{e}"));
            if update.contains("++") {
                compile(&src, &refuse).unwrap_or_else(|e| panic!("{src}{e}"));
                continue;
            }
            let text = compile(&src, &refuse).expect_err(&src);
            assert!(text.contains(WORDS), "{src}{text}");
            let (code, _) = compile(&src, &other).unwrap();
            assert!(code.contains("i = _js_coalesce(i, "), "{src}{code}");
            assert!(!code.contains("i = i + "), "{src}{code}");
        }
    }
}

//! J105-LM0c (O): the operator rows job LM adds to the schema (`docs/compiler/dictionary.md` 2.7 O): the
//! operators a row may name, the guard keys `left`, `operand` and `right`, and the cases `dict verify`
//! writes for them. The sites that ask for them (LM5, LM10) have tests of their own; here the selection is
//! tested on `Dictionary::select` and the cases on the code the lowering has for them.

use std::process::Command;

use crabpot::dictionary::{self, ArgSite, Dictionary, Position, Site, V_ALL, V_INDEX, V_STR};
use crabpot::dictverify::{self, NodeSource, Setup, Tools};

const UNARY: [&str; 5] = ["typeof", "delete", "unary-", "~", "!"];
const BINARY: [&str; 21] = [
    "instanceof",
    "===",
    "!==",
    "??",
    "&&",
    "||",
    "<",
    "<=",
    ">",
    ">=",
    "+",
    "-",
    "*",
    "/",
    "%",
    "&",
    "|",
    "^",
    "<<",
    ">>",
    ">>>",
];

/// A verified row `id` of `op:<op>` with `when` (TOML, or empty). Its helper is never run here.
fn row(id: &str, op: &str, when: &str) -> String {
    let when = if when.is_empty() {
        String::new()
    } else {
        format!("when = {{ {when} }}\n")
    };
    format!(
        "[[meaning]]\nid = \"{id}\"\njs = \"op:{op}\"\n{when}py = \"_js_typeof\"\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"{id}.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
    )
}

fn load(rows: &[String]) -> Result<Dictionary, String> {
    dictionary::load(&[("o.toml", &rows.concat())], crabpot::runtime_single())
}

fn site(args: &[u16], right: Option<&str>) -> Site {
    Site {
        position: Position::Call,
        receiver: V_ALL,
        args: args
            .iter()
            .map(|&values| ArgSite {
                values,
                literal: None,
            })
            .collect(),
        spread: false,
        right: right.map(str::to_string),
    }
}

fn chosen<'d>(d: &'d Dictionary, op: &str, site: &Site) -> &'d str {
    d.select(&format!("op:{op}"), site)
        .map_or("none", |r| r.id.as_str())
}

#[test]
fn a_row_of_each_operator_loads_with_its_operand_count() {
    for (ops, count, key) in [(&UNARY[..], 1, "operand"), (&BINARY[..], 2, "left")] {
        for op in ops {
            let d = load(&[
                row("all", op, ""),
                row("typed", op, &format!("{key} = \"string\"")),
            ])
            .unwrap();
            assert_eq!(d.meanings[0].min_max(), (count, count), "{op}");
            let of = |values| site(&vec![values; count], None);
            assert_eq!(chosen(&d, op, &of(V_STR)), "typed", "{op}");
            assert_eq!(chosen(&d, op, &of(V_INDEX)), "all", "{op}");
            // An unproven operand satisfies no type.
            assert_eq!(chosen(&d, op, &of(V_ALL)), "all", "{op}");
        }
    }
}

#[test]
fn left_reads_the_left_operand_only() {
    let d = load(&[row("l", "+", "left = \"string\"")]).unwrap();
    assert_eq!(chosen(&d, "+", &site(&[V_STR, V_ALL], None)), "l");
    assert_eq!(chosen(&d, "+", &site(&[V_ALL, V_STR], None)), "none");
}

#[test]
fn right_chooses_by_the_global_it_names() {
    let d = load(&[
        row("any", "instanceof", ""),
        row("map", "instanceof", "right = \"Map\""),
        row("date", "instanceof", "right = \"Date\""),
        row(
            "map.string",
            "instanceof",
            "right = \"Map\", left = \"string\"",
        ),
    ])
    .unwrap();
    let of = |left, right| chosen(&d, "instanceof", &site(&[left, V_ALL], right)).to_string();
    assert_eq!(of(V_ALL, Some("Map")), "map");
    assert_eq!(of(V_ALL, Some("Date")), "date");
    assert_eq!(of(V_STR, Some("Map")), "map.string");
    assert_eq!(of(V_STR, Some("Date")), "date");
    // A shadowed name, an expression, another global.
    assert_eq!(of(V_ALL, None), "any");
    assert_eq!(of(V_ALL, Some("Set")), "any");
}

#[test]
fn load_rules() {
    let e = |op: &str, when: &str| load(&[row("t", op, when)]).unwrap_err();
    for (op, when, want) in [
        (
            "typeof",
            "left = \"string\"",
            "when.left is for rows of a binary operator only",
        ),
        (
            "===",
            "operand = \"string\"",
            "when.operand is for rows of a unary operator only",
        ),
        (
            "===",
            "right = \"Map\"",
            "when.right is for op:instanceof rows only",
        ),
        (
            "instanceof",
            "right = \"a.b\"",
            "when.right \"a.b\" is not the name of a global",
        ),
        (
            "instanceof",
            "right = \"Map\", args = [\"any\", \"any\"]",
            "when.right and when.args both name the right operand",
        ),
        (
            "+",
            "left = \"string\", args = [\"string\"]",
            "when.left and when.args both name args[0]",
        ),
        (
            "~",
            "operand = \"int\", args = [\"int\"]",
            "when.operand and when.args both name args[0]",
        ),
    ] {
        assert_eq!(
            e(op, when),
            format!("crabpot: dictionary: o.toml: row t: {want}")
        );
    }
    let method = row("t", "x", "left = \"string\"").replace("op:x", ".trim");
    let err = load(&[method.replace("returns", "arity = [0, 0]\nreturns")]).unwrap_err();
    assert!(
        err.ends_with("when.left is for rows of a binary operator only"),
        "{err}"
    );
    // Two rows of one operator that overlap, neither more specific.
    let err = load(&[
        row("a", "instanceof", "right = \"Map\""),
        row("b", "instanceof", "left = \"string\""),
    ])
    .unwrap_err();
    assert!(
        err.contains("rows a and b both apply to op:instanceof when = { right = \"Map\" }"),
        "{err}"
    );
}

/// A host row of an operator no site asks for would be ignored: a `refuse` row in silence.
#[test]
fn a_host_row_of_an_operator_without_a_site_is_a_load_error() {
    for op in UNARY.iter().chain(&BINARY) {
        if dictionary::consulted(op) {
            continue;
        }
        let text = format!(
            "[[meaning]]\nid = \"h\"\njs = \"op:{op}\"\nstatus = \"refuse\"\nwhy = \"w\"\n"
        );
        let err = crabpot::Host::parse_named(&text, std::path::Path::new("."), "h.toml", false)
            .unwrap_err();
        assert!(
            err.contains(&format!(
                "js \"op:{op}\": the lowering consults only the operators =="
            )),
            "{err}"
        );
    }
}

/// The cases `dict verify` writes for each operator, hand-written and generated, mean the operator:
/// Node answers them as the lowering's own code does (or that code refuses).
#[test]
fn the_cases_of_each_operator_agree_with_node() {
    let node = std::env::var("CRABPOT_NODE").unwrap_or_else(|_| "node".to_string());
    let version = Command::new(&node).arg("--version").output();
    if !version.is_ok_and(|v| String::from_utf8_lossy(&v.stdout).trim() == "v26.13.0") {
        eprintln!("skipped: {node} is not Node v26.13.0");
        return;
    }
    let tools = Tools {
        node,
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    };
    let dir = std::env::temp_dir().join(format!("crabpot-lw-operators-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let setup = Setup {
        selects: false,
        ..Setup::core()
    };
    let verify = |id: &str, op: &str, when: &str, cases: &[String]| {
        let lines: Vec<String> = cases
            .iter()
            .enumerate()
            .map(|(i, case)| format!("{{\"id\": \"h{i}\", {case}}}\n"))
            .collect();
        std::fs::write(dir.join(format!("{id}.jsonl")), lines.concat()).unwrap();
        let d = load(&[row(id, op, when)]).unwrap();
        dictverify::verify_row_with(&d.meanings[0], &dir, &tools, NodeSource::Record, &setup)
            .unwrap()
    };
    let one = ["1", "0", "\"a\"", "true", "2.5"].map(|a| format!("\"args\": [{a}]"));
    let two = ["3, 2", "2, 3", "1, 1", "0, 5", "2.5, 2"].map(|a| format!("\"args\": [{a}]"));
    // `delete` takes a reference: a value case is an error of the proof file.
    let outcome = verify("value", "delete", "", &one);
    assert!(
        outcome.failures[0]
            .reason
            .ends_with("line 1: an op:delete case is a `program` (its operand is a reference)"),
        "{outcome:?}"
    );
    let delete = [
        "const o: any = { a: 1 }; result = [delete o.a, o];",
        "const o: any = { a: 1 }; result = [delete o.b, o];",
        "const o: any = { a: 1 }; const p = o; result = [delete p[\\\"a\\\"], o];",
        "const o: any = { a: { b: 1 } }; result = [delete o.a.b, o];",
        "const out: any[] = []; for (const k of [\\\"a\\\", \\\"b\\\"]) { const o: any = { a: 1, b: 2 }; delete o[k]; out.push(o); } result = out;",
    ]
    .map(|p| format!("\"program\": \"{p}\""));
    for (n, op) in UNARY.iter().chain(&BINARY).enumerate() {
        let id = format!("op{n}");
        let hand = match *op {
            "delete" => &delete,
            op if UNARY.contains(&op) => &one,
            _ => &two,
        };
        let outcome = verify(&id, op, "", hand);
        assert!(outcome.ok(), "{op}: {outcome:?}");
        // Five hand-written cases, and each operand's hard values (`delete` has none).
        let least = match *op {
            "delete" => 5,
            op if UNARY.contains(&op) => 20,
            _ => 35,
        };
        assert!(outcome.matched >= least, "{op}: {outcome:?}");
    }
    // `when.right` writes the right operand: the cases have the left one.
    let mut hand = one.to_vec();
    hand.push("\"args\": [{\"$\": \"map\", \"v\": [[1, 2]]}]".to_string());
    hand.push(
        "\"program\": \"class Map {} result = new Map() instanceof Map;\", \"guard\": false"
            .to_string(),
    );
    let outcome = verify("right", "instanceof", "right = \"Map\"", &hand);
    assert!(outcome.ok() && outcome.matched >= 20, "{outcome:?}");
    let recorded = std::fs::read_to_string(dir.join("right.node.jsonl")).unwrap();
    assert!(
        recorded.contains("{\"id\": \"h5\", \"canon\": \"true\"}"),
        "{recorded}"
    );
    let outcome = verify("right", "instanceof", "right = \"Map\"", &two);
    assert!(
        outcome.failures[0]
            .reason
            .contains("has the left operand only in `args` (the right one is Map)"),
        "{outcome:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// J105-LM5c: `bind` of an `op:instanceof` row with `when.right` is its right operand: one word, a Python
/// literal or a class the runtime defines; no other `op:` row has a `bind`.
#[test]
fn b_load_rules_of_instanceof() {
    let row = |op: &str, when: &str, bind: &str| {
        load(&[format!(
            "[[meaning]]\nid = \"lw.t\"\njs = \"op:{op}\"\n{when}py = \"_js_instanceof\"\nbind = {bind}\nreturns = \"boolean\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        )])
    };
    let right = "when = { right = \"Map\" }\n";
    row("instanceof", right, "[\"_JsMap\"]").unwrap();
    row("instanceof", right, "['\"Map\"']").unwrap();
    let elsewhere = "bind is for emit = \"call\" rows of a method, a static, a global, a node: export or op:instanceof with when.right";
    let one = "bind of an op:instanceof row is one word, its right operand";
    for (op, when, bind, why) in [
        ("instanceof", "", "[\"_JsMap\"]", elsewhere),
        (
            "===",
            "when = { left = \"string\" }\n",
            "[\"1\"]",
            elsewhere,
        ),
        ("instanceof", right, "[]", "bind names at least one literal"),
        ("instanceof", right, "[\"_JsMap\", \"1\"]", one),
        (
            "instanceof",
            right,
            "[\"_JsNoSuch\"]",
            "bind \"_JsNoSuch\" is not defined by the runtime",
        ),
        (
            "instanceof",
            right,
            "[\"Map\"]",
            "bind \"Map\" is not a Python literal (a number, a double-quoted string, None, True, False)",
        ),
    ] {
        let err = row(op, when, bind).unwrap_err();
        assert!(err.ends_with(&format!("row lw.t: {why}")), "{bind}: {err}");
    }
}

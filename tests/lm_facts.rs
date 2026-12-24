//! J105-LM8 (docs/compiler/dictionary.md 2.7, R and R3): what a builtin's answer is made of (`returns` of the
//! receiver, `fresh`) and what a predicate proves (`narrows`) is what the row says. A wrong claim is a wrong
//! fast path, so `dict verify` fails it (5.3), and a host's row that does not make it proves nothing.
//!
//! Each `tests/fixtures/lm_facts/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26.13.0's answer,
//! recorded once by running Node on it.
mod b3_support;
mod lm_support;

use std::path::Path;
use std::process::Command;

use crabpot::dictionary::{self, NODE};
use crabpot::dictverify::{self, NodeSource, Outcome, Setup, Tools};

#[test]
fn the_answers_and_the_narrowed_bindings_are_nodes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lm_facts");
    let mut wrong = Vec::new();
    for name in [
        "answers",
        "bigint_answers",
        "classes",
        "narrowed",
        "own_methods",
        "shadow_class",
        "shadow_local",
    ] {
        let read = |ext: &str| std::fs::read_to_string(dir.join(format!("{name}.{ext}"))).unwrap();
        let file = format!("src/{name}.ts");
        let got = b3_support::try_run(&format!("lmfacts-{name}"), &[(&file, &read("ts"))], name)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let node = read("node.txt");
        for (python, node) in got.trim_end().lines().zip(node.trim_end().lines()) {
            if python != node {
                wrong.push(format!("{name}\n  python {python}\n  node   {node}"));
            }
        }
        assert_eq!(got.lines().count(), node.lines().count(), "{name}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- the row decides -----------------------------------------------------------------------------

const GET: &str = "const m = new Map<string, string>(); m.set('a', s); const v = m.get('a'); return v !== undefined ? v.length : 0;";
const FINITE: &str = "if (typeof x !== 'number') return 0; if (!Number.isFinite(x)) return 1; return BigInt(Math.trunc(x));";
const INTEGER: &str = "if (typeof x !== 'number') return 0; if (!Number.isInteger(x)) return 1; return BigInt(Math.trunc(x));";
const OBJECT: &str =
    "if (typeof x === 'object' && x !== null && !Array.isArray(x)) { return x.a; } return 0;";

/// A body, the core row whose claim it uses, that claim as the row writes it, the claim's fast path, and what is
/// written where the row does not make it.
const USED: &[(&str, &str, &str, &str, &str)] = &[
    (
        "const xs = [s, 'b']; const ys = xs.slice(1); return ys.join('-');",
        "method.slice.array",
        "same-as-receiver",
        "_js_list_join(",
        "_js_m_join(",
    ),
    (
        "const t = `${s}!`; const ys = t.split(','); return ys.join('-');",
        "method.split.string",
        "array-of-string",
        "_js_list_join(",
        "_js_m_join(",
    ),
    (
        "const xs = [s, 'b']; const ys = xs.sort(); return ys.join('-');",
        "method.sort",
        "same-as-receiver",
        "_js_list_join(",
        "_js_m_join(",
    ),
    (
        GET,
        "method.get",
        "element-of-receiver",
        "_js_str_len(v)",
        "_js_len(v)",
    ),
    (
        "if (Array.isArray(x)) return x.join('-'); return 0;",
        "array.isArray",
        "narrows",
        "_js_list_join(",
        "_js_m_join(",
    ),
    (
        FINITE,
        "number.isFinite",
        "narrows",
        "_JsBigInt(int(x))",
        "_js_bigint(",
    ),
    (
        INTEGER,
        "number.isInteger",
        "narrows",
        "_JsBigInt(int(x))",
        "_js_bigint(",
    ),
    (
        "if (typeof x === 'string') return x.length; return 0;",
        "op.typeof",
        "narrows",
        "_js_str_len(x)",
        "_js_len(x)",
    ),
    (
        OBJECT,
        "op.typeof",
        "narrows",
        "type(x) is dict",
        "_js_get(x, \"a\")",
    ),
    (
        OBJECT,
        "array.isArray",
        "narrows",
        "type(x) is dict",
        "_js_get(x, \"a\")",
    ),
];

fn compile(body: &str, host: crabpot::Host) -> Result<String, String> {
    let src = format!("export function f(x: any, s: string): unknown {{\n  {body}\n}}\n");
    crabpot::compile_modules(&[("src/a.ts", &src)], &lm_support::options(host, &[]))
        .map(|mut modules| modules.remove(0).code)
        .map_err(|lines| lines.join("\n"))
}

/// The core row `id`, as a table.
fn core_row(id: &str) -> toml::Table {
    dictionary::CORE_FILES
        .iter()
        .flat_map(|(_, text)| {
            let file: toml::Table = text.parse().unwrap();
            let rows = file.get("meaning").and_then(|m| m.as_array()).cloned();
            rows.unwrap_or_default()
        })
        .find(|row| row["id"].as_str() == Some(id))
        .and_then(|row| row.as_table().cloned())
        .unwrap_or_else(|| panic!("no row {id}"))
}

/// A host whose one row stands in the place of the core row `id`: that row, `edit`ed.
fn in_place_of(id: &str, edit: &dyn Fn(&mut toml::Table)) -> Result<crabpot::Host, String> {
    let mut row = core_row(id);
    row.insert("override".into(), true.into());
    row.insert("proof".into(), "p.jsonl".into());
    row.insert("why".into(), "the host's words".into());
    edit(&mut row);
    let row = toml::Value::Table(row);
    let layer = dictionary::host_layer("t.toml", &[row], Path::new("."), false)?;
    Ok(crabpot::Host {
        dictionary: Some(layer),
        ..crabpot::Host::default()
    })
}

fn without_claims(row: &mut toml::Table) {
    row.remove("fresh");
    row.remove("narrows");
    if row["returns"].as_str() != Some("boolean") && row["js"].as_str() != Some("op:typeof") {
        row.insert("returns".into(), "any".into());
    }
}

#[test]
fn the_fast_path_after_a_builtin_is_taken_on_the_rows_word() {
    for &(body, id, claim, fast, general) in USED {
        let code = compile(body, crabpot::Host::default()).unwrap();
        assert!(code.contains(fast), "{id}: no {fast} in {code}");
        // The core's own row without the claim.
        let whole = |row: &str| -> String {
            let kept = row.lines().filter(|line| {
                !line.starts_with("fresh") && !(claim == "narrows" && line.starts_with("narrows"))
            });
            let text = kept.collect::<Vec<_>>().join("\n") + "\n";
            text.replace(&format!("\"{claim}\""), "\"any\"")
        };
        let host = crabpot::Host {
            dictionary: Some(lm_support::core_changed(&[(id, Box::new(whole))])),
            ..crabpot::Host::default()
        };
        let code = compile(body, host).unwrap();
        assert!(!code.contains(fast), "{id}: {fast} still in {code}");
        assert!(code.contains(general), "{id}: no {general} in {code}");
    }
}

/// Item 4: the host's row answers in the core row's place, so only what the host's row says is proven.
#[test]
fn a_host_row_without_the_key_proves_nothing_and_with_it_the_same() {
    for &(body, id, _, fast, general) in USED {
        let code = compile(body, in_place_of(id, &without_claims).unwrap()).unwrap();
        assert!(!code.contains(fast), "{id}: {fast} still in {code}");
        assert!(code.contains(general), "{id}: no {general} in {code}");
        let code = compile(body, in_place_of(id, &|_| {}).unwrap()).unwrap();
        assert!(code.contains(fast), "{id}: no {fast} in {code}");
    }
    // A refusal proves nothing either: the site is refused, not narrowed past.
    let refuse = |row: &mut toml::Table| {
        for key in ["py", "returns", "node", "narrows", "fresh"] {
            row.remove(key);
        }
        row.insert("status".into(), "refuse".into());
    };
    for &(body, id, ..) in USED {
        let said = compile(body, in_place_of(id, &refuse).unwrap()).unwrap_err();
        assert!(said.contains("the host's words"), "{id}: {said}");
    }
}

/// Where rows of one phrase say different things, the one that answers is not known at the test: nothing is proven.
#[test]
fn two_rows_of_a_predicate_must_say_the_same() {
    let d = dictionary::core();
    for (js, to) in [
        ("Array.isArray", "array"),
        ("Number.isFinite", "finite-number"),
        ("Number.isInteger", "finite-number"),
        ("op:typeof", "typeof"),
    ] {
        assert_eq!(d.narrows(js).map(|n| n.to.name()), Some(to), "{js}");
    }
    assert!(d.narrows("Object.hasOwn").is_none());
    let beside = |row: &mut toml::Table| {
        row.insert("id".into(), "host.isArray.map".into());
        row.insert(
            "when".into(),
            toml::Value::Table("args = [\"map\"]".parse().unwrap()),
        );
        row.remove("narrows");
    };
    let host = in_place_of("array.isArray", &beside).unwrap();
    assert!(
        host.dictionary
            .as_ref()
            .unwrap()
            .dictionary
            .narrows("Array.isArray")
            .is_none()
    );
}

/// A host's adapter of the predicate means what the host says, so its answer proves nothing.
#[test]
fn an_adapter_of_the_predicate_proves_nothing() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lm_facts/host");
    for (body, name, fast, asked) in [
        (USED[4].0, "Array.isArray", "_js_list_join(", "h_test(x)"),
        (OBJECT, "Array.isArray", "type(x) is dict", "h_test(x)"),
        (FINITE, "Number.isFinite", "_JsBigInt(int(x))", "h_test(x)"),
    ] {
        let host = format!(
            "generator = \"test\"\nadapter_source = \"adapters.py\"\n[[adapter]]\nname = \"{name}\"\npy_name = \"h_test\"\nkind = \"function\"\nwhy = \"test\"\n"
        );
        let code = compile(body, crabpot::Host::parse(&host, &dir).unwrap()).unwrap();
        assert!(!code.contains(fast), "{name}: {fast} in {code}");
        assert!(code.contains(asked), "{name}: no {asked} in {code}");
    }
}

// ---- the load check ------------------------------------------------------------------------------

#[test]
fn a_claim_the_lowering_cannot_read_is_a_load_error() {
    let set = |key: &'static str, value: &'static str| {
        move |row: &mut toml::Table| {
            let value: toml::Table = format!("v = {value}").parse().unwrap();
            row.insert(key.into(), value["v"].clone());
        }
    };
    let returns = |kind: &'static str| set("returns", kind);
    let array = "{ arg = 0, to = \"array\" }";
    type Edit = Box<dyn Fn(&mut toml::Table)>;
    let cases: Vec<(&str, Edit, &str)> = vec![
        (
            "method.has",
            Box::new(set("own_method", "false")),
            "own_method is true or absent",
        ),
        (
            "method.slice",
            Box::new(set("own_method", "true")),
            "own_method is for emit = \"call\" rows of a method's call",
        ),
        (
            "object.keys",
            Box::new(set("own_method", "true")),
            "own_method is for emit = \"call\" rows of a method's call",
        ),
        (
            "method.slice",
            Box::new(set("own_symbol", "true")),
            "own_symbol is for emit = \"call\" rows of a method's call",
        ),
        (
            "method.slice.string",
            Box::new(set("own_method", "true")),
            "own_method needs a receiver that may be \"object\"",
        ),
        (
            "object.keys",
            Box::new(returns("\"same-as-receiver\"")),
            "returns = \"same-as-receiver\" is for emit = \"call\" rows of a method's call",
        ),
        (
            "method.length.array",
            Box::new(returns("\"element-of-receiver\"")),
            "returns = \"element-of-receiver\" is for emit = \"call\" rows of a method's call",
        ),
        (
            "method.slice.string",
            Box::new(returns("\"same-as-receiver\"")),
            "needs a receiver that may be \"array\"",
        ),
        (
            "method.slice.array",
            Box::new(returns("\"element-of-receiver\"")),
            "needs a receiver that may be \"map\"",
        ),
        (
            "method.shift",
            Box::new(returns("\"element-of-receiver\"")),
            "needs a receiver that may be \"map\"",
        ),
        (
            "method.split",
            Box::new(returns("\"array-of-string\"")),
            "needs a receiver that may be \"string\", proven so (when.receiver)",
        ),
        (
            "method.get",
            Box::new(set("fresh", "true")),
            "fresh is for returns = \"same-as-receiver\" or \"array-of-string\"",
        ),
        (
            "method.sort",
            Box::new(set("fresh", "false")),
            "fresh is true or absent",
        ),
        (
            "method.has",
            Box::new(set("narrows", array)),
            "narrows to \"array\" is for emit = \"call\" rows of a call Ns.name(...) with returns = \"boolean\"",
        ),
        (
            "object.keys",
            Box::new(set("narrows", array)),
            "narrows to \"array\" is for emit = \"call\" rows of a call Ns.name(...) with returns = \"boolean\"",
        ),
        (
            "array.isArray",
            Box::new(set("narrows", "{ arg = 1, to = \"array\" }")),
            "narrows.arg = 1: the row's arity does not require that argument",
        ),
        (
            "array.isArray",
            Box::new(set("narrows", "{ arg = 0, to = \"typeof\" }")),
            "narrows to \"typeof\" is for an emit = \"call\" row of op:typeof",
        ),
        (
            "op.typeof",
            Box::new(set("narrows", array)),
            "narrows to \"array\" is for emit = \"call\" rows of a call",
        ),
        (
            "array.isArray",
            Box::new(set("narrows", "{ arg = 0, to = \"map\" }")),
            "unknown variant `map`",
        ),
        (
            "array.isArray",
            Box::new(set("narrows", "{ arg = 0 }")),
            "missing field `to`",
        ),
    ];
    for (id, edit, why) in cases {
        match in_place_of(id, &*edit) {
            Ok(_) => panic!("{id}: loaded, not {why}"),
            Err(e) => assert!(e.contains(why), "{id}: {e}\n  not {why}"),
        }
    }
}

// ---- an object's own method -----------------------------------------------------------------------

/// Calls each helper on an object that holds its own function under the name: `1` where the answer is
/// that function's, `0` where the helper refuses.
const OWN: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import rt
mine = object()
for line in sys.stdin.read().split():
    name, helper, count = line.split(",")
    first = (lambda *a: True) if name in ("every", "some", "map", "filter", "flatMap", "findIndex") else "a"
    try:
        print(int(getattr(rt, helper)({name: lambda *a: mine}, *[first, "b"][: int(count)]) is mine))
    except Exception:
        print(0)
"#;

/// A row's helper refuses an object that holds its own method of the name, or passes on what that method answers; then
/// the row says so (`own_method`), and its `returns` is claimed only of a receiver proven a builtin's.
#[test]
fn a_row_whose_helper_passes_an_own_methods_answer_on_says_so() {
    use dictionary::{Emit, Status};
    let rows: Vec<_> = (dictionary::core().meanings.iter())
        .filter(|row| {
            row.js_text.starts_with('.')
                && row.emit == Emit::Call
                && row.status == Status::Verified
                && row.returns_name() != "any"
                && !row.is_read()
                // A guard's receiver is no object; a Date row claims nothing (DTX), `.get` only of a Map.
                && core_row(&row.id).get("when").is_none_or(|w| w.get("receiver").is_none())
                && row.protos != ["Date"]
                && row.returns_name() != "element-of-receiver"
        })
        .collect();
    let dir = std::env::temp_dir().join(format!("crabpot-lmfacts-own-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rt.py"), crabpot::runtime_single()).unwrap();
    std::fs::write(dir.join("own.py"), OWN).unwrap();
    let asked: String = (rows.iter())
        .map(|row| {
            let (min, max) = row.min_max();
            format!(
                "{},{},{}\n",
                &row.js_text[1..],
                row.helper(),
                min.max(max.min(1))
            )
        })
        .collect();
    std::fs::write(dir.join("asked"), &asked).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let out = Command::new(python)
        .arg(dir.join("own.py"))
        .arg(&dir)
        .stdin(std::fs::File::open(dir.join("asked")).unwrap())
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let told = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        told.lines().count(),
        rows.len(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut wrong = Vec::new();
    for (row, told) in rows.iter().zip(told.lines()) {
        // `toString` of a plain object makes the answer a string (J105-LMR3 m3), of an object with a prototype of its
        // own it does not: its proof has those.
        if (told == "1") != row.own_method && row.id != "method.toString" {
            wrong.push(format!("{}: {told}", row.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(rows.iter().filter(|row| row.own_method).count() > 9);
}

// ---- dict verify -----------------------------------------------------------------------------------

/// The core row `id` with `from` changed to `to`, verified with its own proof on live Node; `None`: skipped.
fn verified(id: &str, from: &str, to: &str) -> Option<Outcome> {
    let node = std::env::var("CRABPOT_NODE").unwrap_or_else(|_| "node".to_string());
    let version = Command::new(&node).arg("--version").output();
    if !version
        .is_ok_and(|v| String::from_utf8_lossy(&v.stdout).trim() == format!("v{NODE}").as_str())
    {
        eprintln!("skipped: {node} is not Node v{NODE}");
        return None;
    }
    let tools = Tools {
        node,
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    };
    // A claim is changed where the row says it, not in its guard.
    let narrows = ["array.isArray", "number.isFinite", "number.isInteger"].contains(&id);
    let key = |text: &str| format!("{} = {text}", if narrows { "to" } else { "returns" });
    let layer = lm_support::core_with(&[(id, &key(from), &key(to))]);
    let row = layer.dictionary.meanings.iter().find(|r| r.id == id);
    let row = row.unwrap().clone();
    let mut setup = Setup::core();
    setup.host.dictionary = Some(layer);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionary");
    Some(dictverify::verify_row_with(&row, &dir, &tools, NodeSource::Fresh, &setup).unwrap())
}

#[test]
fn dict_verify_fails_a_wrong_claim() {
    let narrows = |to: &str| format!("\"boolean\"\nnarrows = {{ arg = 0, to = \"{to}\" }}");
    let (array, finite) = (narrows("array"), narrows("finite-number"));
    let fresh = "\"same-as-receiver\"\nfresh = true";
    let same = "\"same-as-receiver\"";
    let false_claim = "but Node answers false where the claim holds with true";
    for (id, from, to, why) in [
        // `returns`: what the answer is made of
        ("method.map", "\"array\"", same, false_claim),
        ("method.concat.array", "\"array\"", same, false_claim),
        (
            "method.concat.string",
            "\"string\"",
            "\"array-of-string\"",
            false_claim,
        ),
        (
            "method.delete",
            "\"boolean\"",
            "\"element-of-receiver\"",
            false_claim,
        ),
        (
            "method.set",
            "\"any\"",
            "\"element-of-receiver\"",
            false_claim,
        ),
        (
            "method.pop",
            "\"any\"",
            "\"element-of-receiver\"",
            "no case of the claim matches Node",
        ),
        (
            "method.get",
            "\"element-of-receiver\"",
            same,
            "no case of the claim matches Node",
        ),
        (
            "method.sort",
            same,
            "\"array\"",
            "returns = \"array\", but Node's answer undefined",
        ),
        // `fresh`: whose array it is
        ("method.sort", same, fresh, false_claim),
        ("method.reverse", "\"array\"", fresh, false_claim),
        // `own_method`: whose answer it is
        (
            "method.search",
            "\"number\"\nown_symbol = true",
            "\"number\"",
            "returns = \"number\", but Node's answer",
        ),
        (
            "method.padStart",
            "\"string\"",
            "\"string\"\nown_symbol = true",
            "no program ends in the phrase with an argument whose own symbol method",
        ),
        (
            "method.split",
            "\"array\"\nown_method = true",
            "\"array\"",
            "returns = \"array\", but Node's answer",
        ),
        (
            "method.split.limit",
            "\"array\"\nown_method = true",
            "\"array\"",
            "returns = \"array\", but Node's answer",
        ),
        (
            "method.includes",
            "\"boolean\"\nown_method = true",
            "\"boolean\"",
            "returns = \"boolean\", but Node's answer",
        ),
        (
            "method.keys",
            "\"array\"\nown_method = true",
            "\"array\"",
            "returns = \"array\", but Node's answer",
        ),
        (
            "method.toString",
            "\"string\"\nown_method = true",
            "\"string\"",
            "returns = \"string\", but Node's answer",
        ),
        (
            "method.trim",
            "\"string\"",
            "\"string\"\nown_method = true",
            "no program ends in the phrase on an object whose own method",
        ),
        // `narrows`: what the argument is
        (
            "array.isArray",
            "\"array\"",
            "\"finite-number\"",
            "is of an argument that is not a finite number",
        ),
        (
            "number.isFinite",
            "\"finite-number\"",
            "\"array\"",
            "is of an argument that is not an array",
        ),
        (
            "number.isInteger",
            "\"finite-number\"",
            "\"array\"",
            "is of an argument that is not an array",
        ),
        (
            "object.isFrozen",
            "\"boolean\"",
            &array,
            "is of an argument that is not an array",
        ),
        (
            "number.isNaN",
            "\"boolean\"",
            &finite,
            "is of an argument that is not a finite number",
        ),
    ] {
        let Some(out) = verified(id, from, to) else {
            return;
        };
        assert!(
            out.failures.iter().any(|f| f.reason.contains(why)),
            "{id} {from} -> {to}: {out:?}"
        );
    }
    // Two claims that are true, so it is the claim that is told and not the key.
    for (id, from, to) in [
        ("method.reverse", "\"array\"", same),
        ("method.filter", "\"array\"", fresh),
    ] {
        let Some(out) = verified(id, from, to) else {
            return;
        };
        assert!(out.ok(), "{id} {to}: {out:?}");
    }
}

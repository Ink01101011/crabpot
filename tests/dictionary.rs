//! J105-DX2: the core meaning dictionary (`dictionary/`, `docs/compiler/dictionary.md`), the load
//! half of section 5.5: it loads (schema, ids, guards, specificity), every file is embedded, every
//! `py` is defined by the runtime, and every `[[names]]` list is what the lowering expects. The
//! proof half (every verified row's cases against Node's recorded answers) is DX3's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crabpot::dictionary::{self, CORE_FILES, Emit, Js, NamesKind, Status};

fn toml_files(dir: &Path, root: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            toml_files(&path, root, out);
        } else if path.extension().is_some_and(|e| e == "toml") {
            let rel = path.strip_prefix(root).unwrap();
            out.push(rel.to_str().unwrap().replace('\\', "/"));
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionary")
}

/// J105-VRX: the row `id` of `file` has `when = { spread = false }` and no other guard key.
fn spread_only_guard(file: &str, id: &str) -> bool {
    let text = CORE_FILES.iter().find(|(f, _)| *f == file).unwrap().1;
    let doc: toml::Table = text.parse().unwrap();
    let rows = doc["meaning"].as_array().unwrap();
    let row = rows.iter().find(|r| r["id"].as_str() == Some(id)).unwrap();
    let when = row.get("when").and_then(|w| w.as_table());
    when.is_some_and(|w| w.len() == 1 && w.get("spread").and_then(|v| v.as_bool()) == Some(false))
}

/// J105-NG2X (NG2R M1): the row's guard is an `arity` and `spread = false`, nothing else (a method
/// split by its argument count, `method.set.one`): a spread argument is still a builtin call (C12).
fn arity_spread_guard(file: &str, id: &str) -> bool {
    let text = CORE_FILES.iter().find(|(f, _)| *f == file).unwrap().1;
    let doc: toml::Table = text.parse().unwrap();
    let rows = doc["meaning"].as_array().unwrap();
    let row = rows.iter().find(|r| r["id"].as_str() == Some(id)).unwrap();
    let when = row.get("when").and_then(|w| w.as_table());
    when.is_some_and(|w| {
        w.len() == 2
            && w.get("spread").and_then(|v| v.as_bool()) == Some(false)
            && w.get("arity").is_some_and(|v| v.is_array())
    })
}

/// J105-NG2: the row's guard is `position = "value"` alone (an `Ns.name` read as a value).
fn position_value(file: &str, id: &str) -> bool {
    let text = CORE_FILES.iter().find(|(f, _)| *f == file).unwrap().1;
    let doc: toml::Table = text.parse().unwrap();
    let rows = doc["meaning"].as_array().unwrap();
    let row = rows.iter().find(|r| r["id"].as_str() == Some(id)).unwrap();
    let when = row.get("when").and_then(|w| w.as_table());
    when.is_some_and(|w| {
        w.len() == 1 && w.get("position").and_then(|v| v.as_str()) == Some("value")
    })
}

#[test]
fn the_core_dictionary_loads() {
    dictionary::check_core().unwrap();
    // The same files, loaded again from the embedded text, give the same rows.
    // J105-VR3: a row's helper may live in a runtime submodule (`_binary`), so the whole runtime.
    let again = dictionary::load(CORE_FILES, crabpot::runtime_single()).unwrap();
    assert_eq!(again.meanings.len(), dictionary::core().meanings.len());
}

#[test]
fn every_file_under_dictionary_is_embedded_as_it_is_on_disk() {
    let mut on_disk = Vec::new();
    toml_files(&root(), &root(), &mut on_disk);
    on_disk.sort();
    let listed: Vec<String> = CORE_FILES.iter().map(|(f, _)| f.to_string()).collect();
    let mut sorted = listed.clone();
    sorted.sort();
    assert_eq!(listed, sorted, "CORE_FILES is kept in path order");
    assert_eq!(
        listed, on_disk,
        "every dictionary/**/*.toml is listed in CORE_FILES"
    );
    for (file, text) in CORE_FILES {
        let disk = std::fs::read_to_string(root().join(file)).unwrap();
        assert_eq!(&disk, text, "{file}");
    }
}

/// J105-LM7 (M17): the fast forms (spec 2.7) and what each writes: a helper, or the end of its template.
const FAST_FORMS: &[(&str, &str)] = &[
    ("method.push.array", "_js_m_push"),
    ("method.push.append", "{x}.append({0})"),
    ("method.push.extend", "{x}.extend({*})"),
    ("method.includes.array", "{0} in {x}"),
    ("method.includes.string", "_js_str_includes"),
    ("method.indexOf.string", "_js_str_index_of"),
    ("method.slice.string", "_js_str_slice"),
    // J105-LM8: the general row's helper; the row says what the answer is made of.
    ("method.slice.array", "_js_m_slice"),
    ("method.split.string", "_js_m_split"),
    ("method.join.array", "_js_list_join"),
    ("method.join.array.default", "_js_list_join"),
    ("method.startsWith.string", "_js_str_starts_with"),
    ("method.startsWith.ascii", "{x}.startswith({0})"),
    ("method.endsWith.ascii", "{x}.endswith({0})"),
    ("method.replace.strip", "{x}.{strip}({chars})"),
    (
        "method.codePointAt.first",
        "(ord({x}) if len({x}) == 1 else _js_m_codePointAt({x}, 0))",
    ),
    ("method.codePointAt.point", "ord({x})"),
    ("method.toString.binary", "_js_b_format({x}, \"b\")"),
    ("method.toString.octal", "_js_b_format({x}, \"o\")"),
    ("method.toString.decimal", "_js_b_format({x}, \"d\")"),
    ("method.toString.hex", "_js_b_format({x}, \"x\")"),
];

/// J105-LM4 (M04, M06): the property-read rows (spec 2.7, P) and what each writes.
const READS: &[(&str, &str)] = &[
    ("method.constructor.value", "_js_constructor_of"),
    ("method.size.value", "_js_size"),
    ("method.length.value", "_js_len"),
    ("method.length.array", "len({x})"),
    ("method.length.string", "_js_str_len"),
];

/// J105-DT2: the method rows of `Date.prototype` (`ecma/date.toml`, `protos = ["Date"]`).
const DATE_METHODS: &[&str] = &[
    "getFullYear",
    "getMonth",
    "getDate",
    "getDay",
    "getHours",
    "getMinutes",
    "getSeconds",
    "getMilliseconds",
    "getUTCFullYear",
    "getUTCMonth",
    "getUTCDate",
    "getUTCDay",
    "getUTCHours",
    "getUTCMinutes",
    "getUTCSeconds",
    "getUTCMilliseconds",
    "getTimezoneOffset",
    "setMilliseconds",
    "setSeconds",
    "setMinutes",
    "setHours",
    "setDate",
    "setMonth",
    "setFullYear",
    "setUTCMilliseconds",
    "setUTCSeconds",
    "setUTCMinutes",
    "setUTCHours",
    "setUTCDate",
    "setUTCMonth",
    "setUTCFullYear",
    "setTime",
    "toUTCString",
    "toDateString",
    "toTimeString",
    "toLocaleDateString",
    "toLocaleTimeString",
    "toLocaleString",
];

/// J105-LM3: the static rows guarded by their argument count (M18; dictionary.md 2.5's own example) or by
/// `position = "statement"` (M09). J105-LM9: and the two of `Atomics.wait`.
const LM_STATICS: &[&str] = &[
    "json.stringify.with",
    "globalthis.structuredClone.none",
    "globalthis.structuredClone.many",
    "process.stdout.write",
    "process.stderr.write",
    // J105-LM9 (M20): guarded by its two literal zeros; every other wait is refused.
    "atomics.wait.sleep",
    "atomics.wait",
];

#[test]
fn every_row_has_the_keys_the_spec_requires() {
    for row in &dictionary::core().meanings {
        let id = &row.id;
        let (group, name) = id.split_once('.').expect("<group>.<name>");
        match &row.js {
            // J105-TF1: a receiver-guarded method row (`method.concat.array`) is named
            // `method.<name>.<receiver>`; J105-NG2X: an arity-split one `method.<name>.<count>`
            // (`arity_spread_guard`).
            Js::Method(m) => {
                assert_eq!(group, "method", "{id}");
                assert!(
                    name == m || (row.guarded && name.starts_with(&format!("{m}."))),
                    "{id}"
                );
            }
            // J105-NG2: a `position = "value"` row of `Ns.name` (`URL.canParse` read as a value) is
            // named `<ns>.<name>.value`, as a global's is.
            Js::Static(ns, m) => {
                let value = format!("{m}.value");
                // J105-LM3 (M09): a dotted path's row (`Ns.a.b`, 2.7 D) is named by the path
                // (J105-LM1: read as a value, `object.prototype.toString.value`).
                let ns = ns.to_lowercase();
                assert_eq!(group, ns.split('.').next().unwrap(), "{id}");
                let name = id.strip_prefix(&format!("{ns}.")).expect("<ns>.<name>");
                assert!(
                    name == m
                        || (row.guarded && position_value(&row.file, id) && name == value)
                        || LM_STATICS.contains(&id.as_str()),
                    "{id}"
                );
            }
            // J105-VR2: a guarded global row (`global.Function.new`, `global.Error.call`) is named
            // `global.<name>.<position>`.
            Js::Global(g) => {
                assert_eq!(group, "global", "{id}");
                assert!(
                    name == g || (row.guarded && name.starts_with(&format!("{g}."))),
                    "{id}"
                );
            }
            // J105-MO1: a `node:` row group's rows are `node.<module>.<name>[.<guard>]`.
            Js::Node(module, export) => {
                assert_eq!(group, "node", "{id}");
                assert!(
                    name == format!("{module}.{export}")
                        || (row.guarded && name.starts_with(&format!("{module}.{export}."))),
                    "{id}"
                );
            }
            // J105-OP1: operator rows are `op.<name>[.<guard>]`, guarded or not, without arity.
            Js::Op(_) => {
                assert_eq!(group, "op", "{id}");
                assert_eq!(row.status, Status::Verified, "{id}");
                assert!(row.arity.is_none() && row.returns.is_some(), "{id}");
                continue;
            }
        }
        // J105-VR2: only the position-guarded global rows (the eval class, the Error constructors) and the
        // `spread = false` console rows are guarded, and `global.eval.value` was the one core refuse row.
        // J105-VRX (m1): every other guarded row is guarded by `spread = false` alone, so a spread argument
        // is refused as a builtin call (C12) and not as `spread argument` (C14).
        // J105-RF1: a static member read as a value (`Symbol.iterator`, the 15 well-known symbols) is guarded
        // by `position = "value"` alone, like the global value rows.
        assert!(
            !row.guarded
                || matches!(row.js, Js::Global(_))
                || (matches!(row.js, Js::Static(..)) && position_value(&row.file, id))
                || matches!(&row.js, Js::Static(ns, _) if ns == "console")
                || (matches!(row.js, Js::Static(..)) && id.ends_with(".value"))
                || spread_only_guard(&row.file, id)
                || arity_spread_guard(&row.file, id)
                || LM_STATICS.contains(&id.as_str())
                || row.fast
                || row.is_read()
                // J105-TF1: the receiver-typed `.concat` rows (a proven array or string answers
                // its own type fact) and the two-argument rows of `.split` and `.includes` (their
                // own helper, so the one-argument helper pays nothing for the second).
                || matches!(
                    id.as_str(),
                    "method.concat.array"
                        | "method.concat.string"
                        | "method.split.limit"
                        | "method.includes.position"
                ),
            "{id}: the migrated rows are unguarded"
        );
        if row.status == Status::Refuse {
            // J105-LM2 (M15): and `new Float64Array` outside a const.
            // J105-LM1: and the legacy accessors of `Object.prototype` read as values.
            assert!(
                id == "global.eval.value"
                    || id == "global.Float64Array.new"
                    || id == "global.Float64Array.new.none"
                    || id == "global.Float64Array.new.many"
                    || LM_STATICS.contains(&id.as_str())
                    || id.starts_with("object.prototype.__"),
                "{id}"
            );
            continue;
        }
        assert_eq!(row.status, Status::Verified, "{id}");
        assert_eq!(row.node.as_deref(), Some(dictionary::NODE), "{id}");
        assert_eq!(
            row.proof.as_deref(),
            Some(format!("proofs/{id}.jsonl").as_str()),
            "{id}"
        );
        assert!(row.returns.is_some() && row.arity.is_some(), "{id}");
        assert!(row.guarded || row.node_flags.is_empty(), "{id}");
        let form = FAST_FORMS.iter().find(|(f, _)| f == id);
        assert_eq!(row.fast, form.is_some(), "{id}");
        if let Some((_, writes)) = form {
            assert!(row.helper().ends_with(writes), "{id}: {}", row.helper());
            continue;
        }
        let read = READS.iter().find(|(r, _)| r == id);
        assert_eq!(row.is_read(), read.is_some(), "{id}");
        if let Some((_, writes)) = read {
            assert_eq!(row.helper(), *writes, "{id}");
            continue;
        }
        // J105-TF1: the two-argument rows of `.split` and `.includes` name their own helper.
        if let Js::Method(m) = &row.js {
            // J105-NG2X: an arity-split row's helper is `_js_m_<name><count>` (`_js_m_set1`).
            let own = match id.as_str() {
                "method.split.limit" => "_js_split_limit".to_string(),
                "method.includes.position" => "_js_includes_from".to_string(),
                _ if id == &format!("method.{m}.one") => format!("_js_m_{m}1"),
                _ => format!("_js_m_{m}"),
            };
            assert_eq!(row.helper(), own, "{id}");
        }
    }
    // Array.from's callback index is data now (it was code in `static_call`).
    let from = dictionary::core().static_call("Array", "from").unwrap();
    assert_eq!(from.callback, Some(1));
}

/// The names the runtime defines at module level, read independently of the loader (J105-VR3: the
/// core and its submodules, as a row's helper may be a submodule's).
fn runtime_defines(name: &str) -> bool {
    crabpot::runtime_single().lines().any(|line| {
        let rest = line
            .strip_prefix("def ")
            .or_else(|| line.strip_prefix("async def "))
            .or_else(|| line.strip_prefix("class "));
        match rest {
            Some(r) => r
                .strip_prefix(name)
                .is_some_and(|t| t.starts_with(['(', ':'])),
            None => line
                .strip_prefix(name)
                .is_some_and(|t| t.starts_with(" =") || t.starts_with(':')),
        }
    })
}

#[test]
fn every_py_is_defined_by_the_runtime() {
    for row in &dictionary::core().meanings {
        if let Some(py) = &row.py {
            // J105-OP1: a `binop` row's `py` is a Python operator (spec 2.3), not a runtime name.
            // J105-LM1: nor is a numeric literal (X1), checked by the loader.
            // J105-LM7: a template's own runtime names are checked in `tests/lw_schema.rs`.
            if matches!(row.emit, Emit::Binop | Emit::Template)
                || dictionary::is_numeric_literal(py)
                || dictionary::negated_loanword(py).is_some()
            {
                continue;
            }
            assert!(runtime_defines(py), "{}: {py}", row.id);
        }
    }
}

fn list(kind: NamesKind) -> Vec<&'static str> {
    dictionary::core()
        .names
        .iter()
        .filter(|l| l.kind == kind)
        .flat_map(|l| l.names.iter().map(String::as_str))
        .collect()
}

#[test]
fn the_names_lists_are_what_the_lowering_expects() {
    let d = dictionary::core();
    let builtin = list(NamesKind::BuiltinMethods);
    let distinct: BTreeSet<&str> = builtin.iter().copied().collect();
    assert_eq!((builtin.len(), distinct.len()), (112, 112));
    let protos: Vec<(&str, usize)> = d
        .names
        .iter()
        .filter(|l| l.kind == NamesKind::BuiltinMethods)
        .map(|l| (l.proto.as_deref().unwrap(), l.names.len()))
        .collect();
    let mut sorted = protos.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        [
            ("Array", 30),
            ("Buffer", 1),
            ("Function", 3),
            ("Map/Set", 13),
            ("Number", 3),
            ("Object", 11),
            ("RegExp", 3),
            ("String", 48),
        ]
    );
    // Spec 7.1: `subarray` is the one method row whose name no builtin-methods list holds (the
    // lowering checks the two separately), `__proto__` the one object-prototype name.
    let unlisted: Vec<&str> = d
        .meanings
        .iter()
        .filter_map(|r| match &r.js {
            // J105-LM4: a property that is read is no method.
            Js::Method(m) if !r.is_read() && !distinct.contains(m.as_str()) => Some(m.as_str()),
            _ => None,
        })
        .collect();
    // J105-DT2: the Date method rows are keyed by name like the others and no builtin-methods list holds them, except
    // `toLocaleString`, which the Array and Number lists already name.
    let (date, rest): (Vec<&str>, Vec<&str>) =
        unlisted.iter().partition(|m| DATE_METHODS.contains(m));
    assert_eq!(rest, ["subarray"]);
    assert_eq!(date.len() + 1, DATE_METHODS.len(), "{date:?}");
    assert!(distinct.contains("toLocaleString") && !date.contains(&"toLocaleString"));
    let proto = list(NamesKind::ObjectPrototype);
    assert_eq!(proto.len(), 12);
    let not_methods: Vec<&str> = proto
        .iter()
        .copied()
        .filter(|n| !distinct.contains(n))
        .collect();
    assert_eq!(not_methods, ["__proto__"]);
    // The object-prototype list equals the runtime's `_JS_OBJECT_PROTO_NAMES` (spec 2.6).
    let start = crabpot::RUNTIME
        .find("_JS_OBJECT_PROTO_NAMES: _Final = frozenset(")
        .unwrap();
    let end = start + crabpot::RUNTIME[start..].find("\n)\n").unwrap();
    let runtime: BTreeSet<&str> = crabpot::RUNTIME[start..end]
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
        .collect();
    assert_eq!(runtime, proto.iter().copied().collect::<BTreeSet<_>>());
    // `is_mapped_global`'s literal names. J105-LM2c: + the 32 that were mapped by having a row.
    assert_eq!(list(NamesKind::ReservedGlobals).len(), 28 + 32);
    for name in ["globalThis", "parseFloat", "queueMicrotask"] {
        assert!(d.is_reserved_global(name), "{name}");
    }
    for ns in [
        "Array", "Date", "JSON", "Math", "Number", "Object", "String",
    ] {
        assert!(d.is_namespace(ns), "{ns}");
    }
}

// ---- the proof half (J105-DX3a, spec 5.5): every proven row's cases, Python against the recording ----

use crabpot::dictverify::{self, NodeSource, Tools};

fn tools() -> Tools {
    Tools {
        node: "node".to_string(),
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    }
}

fn proof_exists(row: &crabpot::dictionary::Meaning) -> bool {
    row.proof.as_ref().is_some_and(|p| root().join(p).is_file())
}

/// Every verified core row: its cases (hand-written and generated) are compiled and the
/// Python half runs under both hash seeds against `<id>.node.jsonl`; no Node is needed. A recording whose header
/// is not Node 26.13.0 fails (`read_recording`).
///
/// J105-TST: `crabpot dict verify` (the gate's `dict` row) asks a live Node the same cases and checks the
/// recordings too, so where it runs on this Python it proves all of this. This test is for where it does not
/// run: a machine without Node 26.13.0, and the other Pythons. A row's proof writes its own runtime, so
/// `CRABPOT_TEST_LAYOUT=split` changes nothing in it: the test does not run again there.
#[test]
fn proven_rows_agree_with_their_recordings() {
    if std::env::var("CRABPOT_TEST_LAYOUT").is_ok_and(|v| v == "split") {
        eprintln!("skipped: the same proof as without CRABPOT_TEST_LAYOUT=split");
        return;
    }
    let rows: Vec<_> = dictionary::core()
        .meanings
        .iter()
        .filter(|row| row.status == Status::Verified && proof_exists(row))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        // as many workers as `dict verify` has by default
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(row) =
                    rows.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let outcome =
                        dictverify::verify_row(row, &root(), &tools(), NodeSource::Recorded)
                            .unwrap();
                    for f in &outcome.failures {
                        failures.lock().unwrap().push(format!(
                            "{} {}: {}\n  node:   {:?}\n  python: {:?}",
                            row.id, f.case, f.reason, f.node, f.python
                        ));
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    assert!(
        failures.is_empty(),
        "{} rows:\n{}",
        rows.len(),
        failures.join("\n")
    );
}

/// The load rule's proof half (spec 6): every verified core row has a proof file
/// with at least 5 hand-written cases, a recording made on Node 26.13.0, and a written `why`.
#[test]
fn every_verified_row_is_proven() {
    for row in &dictionary::core().meanings {
        if row.status != Status::Verified {
            continue;
        }
        let proof = root().join(row.proof.as_ref().unwrap());
        let text = std::fs::read_to_string(&proof).unwrap_or_else(|e| panic!("{}: {e}", row.id));
        assert!(
            text.lines().filter(|l| !l.trim().is_empty()).count() >= 5,
            "{}: at least 5 hand-written cases",
            row.id
        );
        let rec = proof.with_file_name(format!("{}.node.jsonl", row.id));
        let first = std::fs::read_to_string(&rec).unwrap_or_else(|e| panic!("{}: {e}", row.id));
        let flags: Vec<String> = row.node_flags.iter().map(|f| format!("\"{f}\"")).collect();
        assert!(
            first.starts_with(&format!(
                "{{\"node\": \"26.13.0\", \"flags\": [{}]}}",
                flags.join(", ")
            )),
            "{}: recording header",
            row.id
        );
        assert!(
            !row.why.contains("DX3 states") && row.why.len() > 40,
            "{}: the why is written",
            row.id
        );
    }
}

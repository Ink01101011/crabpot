//! J105-DX2: the core meaning dictionary (`dictionary/`, `docs/compiler/dictionary.md`), the load
//! half of section 5.5: it loads (schema, ids, guards, specificity), every file is embedded, every
//! `py` is defined by the runtime, and every `[[names]]` list is what the lowering expects. The
//! proof half (every verified row's cases against Node's recorded answers) is DX3's.

use std::collections::{BTreeMap, BTreeSet};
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

#[test]
fn appendix_a_counts() {
    let d = dictionary::core();
    let mut per_file: BTreeMap<&str, usize> = BTreeMap::new();
    for row in &d.meanings {
        *per_file.entry(row.file.as_str()).or_default() += 1;
    }
    let expected: BTreeMap<&str, usize> = [
        // J105-TF1: + 3 string and 3 array method rows. J105-LM2 (M12): + `Array(...)`, `Array()`, `Map(...)`,
        // `Set(...)` and `RegExp(...)` called without `new`; (M15): + `new` of Set, WeakMap, WeakSet (empty),
        // Error, TypeError and RangeError, and 8 `refuse` rows of `new X(...)`.
        // J105-LM7 (M17): + the fast forms of a receiver proven a list, a string or an index.
        ("ecma/string.toml", 44 + 1),
        // J105-LM9 (M30): + `Array(n)` and `new Array(n)`.
        ("ecma/array.toml", 38 + 2),
        // J105-RF1: + 10 descriptor and integrity rows; J105-RF2: + `Object(v)` and `new Object(v)`,
        // `.hasOwnProperty` and `.propertyIsEnumerable`; J105-PM1: + object.create, object.setPrototypeOf.
        // J105-LM1: + Object.prototype, three of its functions, four refusals, eight stand-ins.
        ("ecma/object.toml", 59 + 1),
        // J105-LM1: Function.prototype and its toString.
        ("ecma/function.toml", 2),
        ("ecma/reflect.toml", 14),
        ("ecma/symbol.toml", 17),
        ("ecma/math.toml", 20),
        // J105-LM1: + seven constants; J105-LM1b: + Number.NEGATIVE_INFINITY.
        ("ecma/number.toml", 21),
        // J105-FM4 and J105-NG2X: + one row each; J105-NG1: + WeakSet with entries.
        // J105-LM2b: + `new Map(...)`. J105-LM4: + `.size`. J105-LM2c: + `new WeakRef(...)` and its count refusal.
        ("ecma/collection.toml", 23),
        // J105-FM2b row 5: + global.Boolean.
        // J105-FM4: + the builtin value rows (`<id>.value`, FM1 spec 7.1) of every file.
        // J105-BI1: + 3 rows. J105-NG1: + 14 (the Node host globals and their values).
        // J105-LM3 (M18): + `globalThis.structuredClone` and its two count refusals; (M09): + `process.stdout.write`
        // and `process.stderr.write` as statements. J105-LM1: + NaN, Infinity, process.env and process.pid.
        // J105-LM9 (M20): + `Atomics.wait` as a sleep, and its refusal. J105-LM2b: + undefined,
        // `BigInt` of a number and of an int. J105-LM2c: + `new Proxy(...)`, its count refusal and `Proxy.revocable`,
        // and `const t = new Float64Array(n)` with its two count refusals.
        ("ecma/global.toml", 106),
        // J105-LM3 (M18): + json.stringify.with.
        ("ecma/json.toml", 3),
        ("ecma/regexp.toml", 4),
        ("ecma/date.toml", 49),
        // J105-BY1: + 13 rows; J105-FMX: FM4's and BY's Uint8Array value rows are one row.
        ("ecma/buffer.toml", 29),
        ("ecma/operator.toml", OP_ROWS),
        // J105-NG2: URL and URLSearchParams.
        ("ecma/url.toml", 10),
        // J105-G1B row 5: the first `node:` row group, `node:crypto` `createHash`.
        ("node/crypto.toml", 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(per_file, expected);
    let kinds = |pick: fn(&Js) -> bool| d.meanings.iter().filter(|r| pick(&r.js)).count();
    // J105-NG2: + url.canParse, url.parse and their two `.value` rows; + six URL / URLSearchParams
    // global rows. J105-TF1: + method.concat, method.concat.array, method.concat.string,
    // method.shift, method.split.limit, method.includes.position. J105-NG2X: + method.set.one.
    // J105-FM4: + the builtin value rows (statics and globals). Merged in J105-FMX: both sides' additions.
    // J105-BI1: + bigint.asIntN, bigint.asUintN (Static) and global.BigInt.value (Global).
    // J105-BY1: + 7 Static (Buffer.from / alloc / allocUnsafe / allocUnsafeSlow / isBuffer, Uint8Array.fromBase64
    // and its `.value` row) and + 6 Global rows (Buffer, Uint8Array, atob, btoa as values; TextEncoder / TextDecoder).
    // J105-RF2: + method.hasOwnProperty, method.propertyIsEnumerable.
    assert_eq!(
        kinds(|j| matches!(j, Js::Method(_))),
        111 + FAST_FORMS.len() + READS.len()
    );
    // J105-NG1: + 5 static (process.emitWarning, crypto.randomUUID and its value, console.debug,
    // console.dir) and + 10 global (process, navigator, console, global, self, escape, unescape and
    // their two values, WeakSet with entries); J105-NG2: + 4 static, + 6 global; J105-BI1: + 2 static
    // (bigint.asIntN, bigint.asUintN), + 1 global (global.BigInt.value). Merged with J105-BY1 (+7 static, +6 global): 65 and 59.
    // Merged with J105-FM (#91: 91 and 83 from the same base): 60 + 5 + 31 = 96 and 49 + 10 + 34 = 93.
    // J105-RF1: + 39 statics (object 10, reflect 13, `Symbol.keyFor` and the 15 well-known symbols) and
    // + 2 globals (`Reflect`, `Symbol` as values); J105-RF2: + 2 globals (`Object(v)`, `new Object(v)`).
    // Merged in J105-RFX. J105-PM1: + 2 statics (`Object.create`, `Object.setPrototypeOf`).
    // J105-G1B: + 3 statics (`AbortSignal.abort`, `Object.create` and `Object.getOwnPropertySymbols` as values).
    // J105-LM1: + 8 statics (the Number constants, one of J105-LM1b), + 18 (the prototypes and their functions),
    // + 2 (process.env, process.pid). J105-LM9 (M20): + atomics.wait.sleep and the refusal atomics.wait.
    assert_eq!(kinds(|j| matches!(j, Js::Static(..))), 146 + 28 + 2 + 1);
    // J105-LM3: + 6 statics (json.stringify.with, globalThis.structuredClone and its two refusals, two stream writes).
    // J105-LM2: + 11 globals (5 builtin constructors called without `new`; 6 `new X(...)`, 8 of its refusals).
    // J105-LM1: + 2 globals (NaN, Infinity). J105-LM9 (M30): + `Array(n)` and `new Array(n)`.
    // J105-LM2b: + undefined, `new Map(...)`, `BigInt` of a number and of an int.
    // J105-LM2c: + `Proxy.revocable` above; + `new Proxy(...)`, `new WeakRef(...)` and their count refusals,
    // `new Float64Array(n)` and its two, here.
    assert_eq!(
        kinds(|j| matches!(j, Js::Global(_))),
        116 + 2 + 2 + 4 + 4 + 3
    );
    assert_eq!(kinds(|j| matches!(j, Js::Op(_))), OP_ROWS);
}

/// J105-LM7 (M17): the fast forms (spec 2.7) and what each writes: a helper, or the end of its template.
const FAST_FORMS: &[(&str, &str)] = &[
    ("method.push.array", "_js_m_push"),
    ("method.push.append", "{x}.append({0})"),
    ("method.push.extend", "{x}.extend(({*},))"),
    ("method.includes.array", "{0} in {x}"),
    ("method.includes.string", "_js_str_includes"),
    ("method.indexOf.string", "_js_str_index_of"),
    ("method.slice.string", "_js_str_slice"),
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

/// J105-LM1: the verified value rows of `tests/lw_values.rs`: the eight Number constants, the
/// three constant globals, the prototypes and their functions (less four refusals),
/// `process.env` and `process.pid`.
const LM1_ROWS: usize = 8 + 3 + 14 + 2;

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

/// J105-OP1: the operator rows of `ecma/operator.toml`.
// J105-BIX: + op.pow; J105-LM5: + 25 of instanceof, + 6 unary; J105-LM5b: + 9 of `===` and `!==`, + `x == null`, + `??`, `&&` and `||`.
// J105-LM10: + 8 of `<`, `<=`, `>` and `>=`, + 10 of `+ - * / %`, + 6 of `& | ^ << >> >>>`, + 8 of two BigInts.
const OP_ROWS: usize = 43 + 9 + 1 + 3 + 8 + 10 + 6 + 8;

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
            // J105-LM2 (M15): and the refusals of `new X(...)`: too many arguments, `new Float64Array` outside a const.
            // J105-LM1: and the legacy accessors of `Object.prototype` read as values.
            assert!(
                id == "global.eval.value"
                    || id == "global.Float64Array.new"
                    || id == "global.Float64Array.new.none"
                    || LM_STATICS.contains(&id.as_str())
                    || id.starts_with("object.prototype.__")
                    || (id.starts_with("global.") && id.ends_with(".new.many")),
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
#[test]
fn proven_rows_agree_with_their_recordings() {
    let mut proven = 0;
    let mut failures = Vec::new();
    for row in &dictionary::core().meanings {
        if row.status != Status::Verified || !proof_exists(row) {
            continue;
        }
        proven += 1;
        let outcome = dictverify::verify_row(row, &root(), &tools(), NodeSource::Recorded).unwrap();
        for f in &outcome.failures {
            failures.push(format!(
                "{} {}: {}\n  node:   {:?}\n  python: {:?}",
                row.id, f.case, f.reason, f.node, f.python
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{proven} rows:\n{}",
        failures.join("\n")
    );
}

/// The load rule's proof half (spec 6): every verified core row (J105-DX3b: all 92 of Appendix A; J105-VR1 adds rows, each counted in `appendix_a_counts`) has a proof file
/// with at least 5 hand-written cases, a recording made on Node 26.13.0, and a written `why`.
#[test]
fn every_verified_row_is_proven() {
    let mut seen = 0;
    for row in &dictionary::core().meanings {
        if row.status != Status::Verified {
            continue;
        }
        seen += 1;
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
    // J105-DT1: five Date rows (`global.Date.new`, `.new.now`, `.call`, `date.UTC`, `method.valueOf`);
    // J105-DT2: one row per `Date.prototype` method of `DATE_METHODS`.
    // J105-CM1: + global.Symbol.call and symbol.for.
    // J105-NG1: + 15 (process, navigator, console, global, self, escape, unescape and their values,
    // crypto.randomUUID and its value, process.emitWarning, console.debug, console.dir, WeakSet).
    // J105-FM2b row 5: + global.Boolean.
    // J105-FM4: + 54 builtin value rows (row 1) and 11 rows of driver note 3 (the URI functions and
    // AggregateError, calls and values).
    // J105-BI1: + global.BigInt.value, bigint.asIntN and bigint.asUintN.
    // J105-NG2: + the ten rows of `ecma/url.toml`.
    // J105-TF1: + method.concat, method.concat.array, method.concat.string, method.shift,
    // method.split.limit, method.includes.position. J105-NG2X: + method.set.one.
    // J105-BY1: + 13 rows of ecma/buffer.toml (Buffer, Uint8Array, atob, btoa and fromBase64 as values;
    // Buffer.from / alloc / allocUnsafe / allocUnsafeSlow / isBuffer; Uint8Array.fromBase64; TextEncoder / TextDecoder).
    // J105-FMX: less the Uint8Array value row FM4 also added (one row now).
    // J105-RF1: + 41 (object 10, reflect 14, symbol 17). J105-RF2: + 2 (`global.Object.call`, `.new`)
    // and + method.hasOwnProperty, method.propertyIsEnumerable. Merged in J105-RFX. J105-PM1: + 2
    // (object.create, object.setPrototypeOf).
    // J105-G1B: + node.crypto.createHash, abortsignal.abort, object.create.value,
    // object.getOwnPropertySymbols.value.
    // J105-LM2 (M12): + 5 (Array (two rows), RegExp, Map and Set called without `new`); (M15): + 6 (`new` of
    // Set, WeakMap, Error, TypeError and RangeError, and `new WeakSet()`).
    // J105-LM3 (M18): + json.stringify.with, globalthis.structuredClone; (M09): + process.stdout.write, process.stderr.write.
    // J105-LM9 (M30): + `Array(n)` and `new Array(n)`; (M20): + atomics.wait.sleep.
    // J105-LM2b: + `new Map(...)`, `BigInt` of a number and of an int.
    // J105-LM2c: + `new Proxy(...)`, `Proxy.revocable`, `new WeakRef(...)`, `const t = new Float64Array(n)`.
    assert_eq!(
        seen,
        232 + 15 + 47 + OP_ROWS + DATE_METHODS.len() + 13 - 1
            + 4
            + 5
            + 6
            + 2
            + 2
            + LM1_ROWS
            + 6
            + 4
            + FAST_FORMS.len()
            + READS.len()
    );
}

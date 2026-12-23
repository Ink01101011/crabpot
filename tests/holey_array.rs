//! ADLC B3 (#27, owner ruling 2026-12-18: a list that tracks its holes): `new Array(n)` /
//! `Array(n)` is `_js_array_holey(n)`, `n` holes. A hole reads as `undefined`; what tells a hole
//! from `undefined` (forEach, map, filter, reduce, some, every, indexOf, sort, slice, reverse,
//! pop, flatMap) raises outside the subset while any hole is left, and answers as on any array
//! once every slot is written; `Object.keys`, `in` and `Object.hasOwn` leave a hole out, as JS
//! does. exsorted's `keyCache` (an in-order fill) and `radixSort` (a counting sort's permutation
//! writes) fill every slot before reading. The expected values are Node 26.13.0's, pinned below.
use std::process::Command;

mod b3_support;

const SOURCE: &str = "function keys(xs: number[]): number[] {\n  const cached = new Array<number>(xs.length);\n  for (let i = 0; i < xs.length; i++) {\n    cached[i] = xs[i] * 2;\n  }\n  return cached;\n}\n\nfunction byDigit(xs: number[]): number[] {\n  const count = new Array<number>(10).fill(0);\n  const output = new Array<number>(xs.length);\n  for (const x of xs) {\n    const digit = x % 10;\n    count[digit]++;\n  }\n  for (let i = 1; i < count.length; i++) {\n    count[i] += count[i - 1];\n  }\n  for (let i = xs.length - 1; i >= 0; i--) {\n    const digit = xs[i] % 10;\n    const at = --count[digit];\n    output[at] = xs[i];\n  }\n  return output;\n}\n\nfunction caught(f: () => unknown): string {\n  try {\n    return JSON.stringify(f());\n  } catch (e) {\n    return e instanceof Error ? e.name + \":\" + e.message : \"?\";\n  }\n}\n\nexport function probe(): string {\n  const k = keys([3, 1, 2]);\n  const sorted = byDigit([31, 12, 7, 22, 5]);\n  const h = new Array<number>(3);\n  h[0] = 1;\n  const seen: unknown[] = [];\n  for (const x of h) {\n    seen.push(x);\n  }\n  const spread = [...h];\n  const callForm = Array(2);\n  callForm[1] = \"b\";\n  const out: unknown[] = [\n    k.map((x) => x + 1),\n    k.indexOf(4),\n    k.reduce((a, b) => a + b, 0),\n    sorted,\n    sorted.filter((x) => x > 10),\n    h.length,\n    h[1] === undefined,\n    seen,\n    spread.length,\n    h.join(\"-\"),\n    JSON.stringify(h),\n    Object.keys(h),\n    1 in h,\n    0 in h,\n    Array.from(h),\n    Object.keys(callForm),\n    new Array<string>(\"x\"),\n    caught(() => new Array<number>(-1)),\n    caught(() => Array(1.5)),\n  ];\n  return JSON.stringify(out);\n}\n\nexport function holeyMap(): unknown {\n  const h = new Array<number>(2);\n  h[0] = 1;\n  return h.map((x) => x);\n}\n\nexport function holeyIndexOf(): unknown {\n  const h = new Array<number>(2);\n  return h.indexOf(undefined as unknown as number);\n}\n";
// Node 26.13.0: `probe()`.
const NODE: &str = "[[7,3,5],2,12,[31,12,22,5,7],[31,12,22],3,true,[1,null,null],3,\"1--\",\"[1,null,null]\",[\"0\"],false,true,[1,null,null],[\"1\"],[\"x\"],\"RangeError:Invalid array length\",\"RangeError:Invalid array length\"]\n";

/// Each function takes `make()`'s array, `[hole, 5, hole]`. On Node 26.13.0 the hole-blind ones
/// answer what `BLIND` pins and the others what only a hole gives (`map` keeps the holes, `forEach`
/// visits one element, ...); crabpot refuses those.
const PROBES: &str = "function mapIt(xs: number[]): number[] { return xs.map((x) => x + 1); }\nfunction filterIt(xs: number[]): number[] { return xs.filter((x) => x === undefined); }\nfunction eachIt(xs: number[]): number { let n = 0; xs.forEach(() => { n += 1; }); return n; }\nfunction someIt(xs: number[]): boolean { return xs.some((x) => x === undefined); }\nfunction sortIt(xs: number[]): number[] { return xs.sort(); }\nfunction sliceIt(xs: number[]): number[] { return xs.slice(0); }\nfunction revIt(xs: number[]): number[] { return xs.reverse(); }\nfunction popIt(xs: number[]): number { return xs.pop() as number; }\nfunction sumIt(xs: number[]): number { let s = 0; for (let i = 0; i < xs.length; i++) { s += xs[i] ?? 100; } return s; }\nfunction make(): number[] { const h = new Array<number>(3); h[1] = 5; return h; }\nfunction entriesIt(xs: number[]): unknown { return Object.entries(xs); }\nfunction spreadObj(xs: number[]): unknown { return { ...xs }; }\nfunction reduceIt(xs: number[]): number { return xs.reduce((a, b) => a + (b ?? 0), 0); }\nfunction everyIt(xs: number[]): boolean { return xs.every((x) => x !== undefined); }\nfunction flat(xs: number[]): unknown { return [1].flatMap(() => xs); }\nfunction hasOwn(xs: number[]): unknown { return [Object.hasOwn(xs, 0), Object.hasOwn(xs, 1)]; }\nfunction incl(xs: number[]): unknown { return xs.includes(undefined as unknown as number); }\nfunction findIt(xs: number[]): unknown { return xs.find((x) => x === undefined) === undefined; }\nfunction typeIt(xs: number[]): unknown { return [typeof xs, Array.isArray(xs)]; }\nfunction strIt(xs: number[]): unknown { return String(xs) + \"|\" + xs.toString(); }\nfunction mapCopy(xs: number[]): unknown { return new Map(xs.entries()).size; }\nfunction setIt(xs: number[]): unknown { return new Set(xs).size; }\n\nfunction run(name: string, f: (xs: number[]) => unknown): string {\n  try {\n    return name + \"=\" + JSON.stringify(f(make()));\n  } catch (e) {\n    return name + \"!\";\n  }\n}\n\nexport function probe(): string {\n  return [\n    run(\"map\", mapIt), run(\"filter\", filterIt), run(\"each\", eachIt), run(\"some\", someIt),\n    run(\"sort\", sortIt), run(\"slice\", sliceIt), run(\"rev\", revIt), run(\"pop\", popIt),\n    run(\"sum\", sumIt), run(\"entries\", entriesIt), run(\"spread\", spreadObj),\n    run(\"reduce\", reduceIt), run(\"every\", everyIt), run(\"flat\", flat), run(\"hasOwn\", hasOwn),\n    run(\"incl\", incl), run(\"find\", findIt), run(\"type\", typeIt), run(\"str\", strIt),\n    run(\"mapc\", mapCopy), run(\"set\", setIt),\n  ].join(\" \");\n}\n";
// Node 26.13.0, for the hole-blind probes.
const BLIND: &str = "sum_it=205 entries_it=[[\"1\",5]] spread_obj={\"1\":5} has_own=[false,true] incl=true find_it=true type_it=[\"object\",true] str_it=\",5,|,5,\" map_copy=3 set_it=2\n";

const DRIVER: &str = r#"
import sys
import pkg.adv as adv
from pkg._crabpot_runtime import _js_json_stringify
out = []
for name in sys.argv[1].split():
    try:
        out.append(name + "=" + _js_json_stringify(getattr(adv, "_" + name)(adv._make())))
    except TypeError as e:
        assert "on an array with holes is outside the subset" in str(e), (name, e)
        out.append(name + "!")
print(" ".join(out))
"#;

fn run(name: &str, source: &str, script: &str, args: &[&str]) -> String {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(&[(name, source)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!(
        "crabpot-holey-{}-{}",
        std::process::id(),
        name.trim_end_matches(".ts")
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    let stem = name.trim_end_matches(".ts");
    std::fs::write(package.join(format!("{stem}.py")), &modules[0].code).unwrap();
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .env("PYTHONPATH", &package)
        .args(["-c", script])
        .args(args)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn filled_holes_answer_as_node() {
    let script = "from pkg.t import probe; print(probe())";
    assert_eq!(run("t.ts", SOURCE, script, &[]), NODE);
}

#[test]
fn a_hole_left_answers_as_node_or_is_refused() {
    let blind = run(
        "adv.ts",
        PROBES,
        DRIVER,
        &["sum_it entries_it spread_obj has_own incl find_it type_it str_it map_copy set_it"],
    );
    assert_eq!(blind, BLIND);
    let refused = run(
        "adv.ts",
        PROBES,
        DRIVER,
        &[
            "map_it filter_it each_it some_it sort_it slice_it rev_it pop_it reduce_it every_it flat",
        ],
    );
    let expected: Vec<String> =
        "map_it filter_it each_it some_it sort_it slice_it rev_it pop_it reduce_it every_it flat"
            .split(' ')
            .map(|n| format!("{n}!"))
            .collect();
    assert_eq!(refused, format!("{}\n", expected.join(" ")));
}

#[test]
fn a_shadowed_array_is_no_builtin() {
    let source = "class Array {}\nexport function f(): unknown { return new Array(3); }\n";
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    if let Ok(modules) = crabpot::compile_modules(&[("t.ts", source)], &options) {
        assert!(
            !modules[0].code.contains("_js_array_holey"),
            "{}",
            modules[0].code
        );
    }
}

/// J105-TF1X (B1, TF1R x01): the list fact is `isinstance(v, list)`, so a `_JsHoleyArray` gets it
/// through `Array.isArray` narrowing and the facts that carry it on. The inline `every` / `some` /
/// `filter` / `map` comprehension then read a hole as `undefined`. Each fixture's `.node.txt` is
/// Node v26.13.0's answer (TF1R's probes r01-r05, r59, r60, run as written).
macro_rules! holey_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/holey/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/holey/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("holey-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

holey_probe!(isarray_filter_skips_holes, "r01_isarray_filter_holey");
holey_probe!(isarray_some_skips_holes, "r02_isarray_some_holey");
holey_probe!(isarray_every_skips_holes, "r03_isarray_every_holey");
holey_probe!(return_fact_filter_skips_holes, "r05_return_fact_holey");
holey_probe!(param_fact_filter_skips_holes, "r59_param_fact_holey");
holey_probe!(element_fact_filter_skips_holes, "r60_elem_fact_holey");

/// `map` keeps a hole (Node: `false|2`), which a comprehension cannot make: refused, with the
/// general path's text.
#[test]
fn isarray_map_with_holes_is_refused() {
    let src = include_str!("fixtures/holey/r04_isarray_map_in.ts");
    assert_eq!(
        include_str!("fixtures/holey/r04_isarray_map_in.node.txt"),
        "false|2\n"
    );
    let err = b3_support::try_run(
        "holey-r04",
        &[("src/r04_isarray_map_in.ts", src)],
        "r04_isarray_map_in",
    )
    .unwrap_err();
    assert!(
        err.contains(".map() on an array with holes is outside the subset"),
        "{err}"
    );
}

/// The rule table: a holey array `[<hole>, 5, <hole>]` that reaches each list-fact source (a
/// fixture: `Array.isArray` narrowing, a return fact, a parameter fact, an element fact) read by
/// each inline sink (an exported `sink_<name>()` of the fixture). Every cell answers Node's line
/// (`.node.txt`) or, where `REFUSED` names the sink, is a crabpot refusal at run time.
const SOURCES: [&str; 4] = ["narrowing", "return_fact", "param_fact", "element_fact"];
const SINKS: [&str; 16] = [
    "every",
    "some",
    "filter",
    "map",
    "length",
    "index",
    "spread",
    "args",
    "destructure",
    "forof",
    "includes",
    "join",
    "in",
    "slice",
    "concat",
    "push",
];
/// The sinks whose answer depends on a hole that the subset cannot represent: `map` (a hole in
/// the result) and `slice` (`_js_array` refuses holes). `concat` keeps the holes (J105-TF1X M2).
const REFUSED: [&str; 2] = ["map", "slice"];

const RULE_DRIVER: &str = r#"
import sys, importlib
m = importlib.import_module("pkg." + sys.argv[1])
for name in sys.argv[2].split():
    try:
        print(name + "=" + getattr(m, "sink_" + name)())
    except TypeError as e:
        assert str(e).startswith("crabpot: ") and "on an array with holes is outside the subset" in str(e), (name, e)
        print(name + "=refused")
"#;

#[test]
fn every_list_fact_source_through_every_inline_sink_answers_as_node_or_is_refused() {
    let sinks = SINKS.join(" ");
    for source in SOURCES {
        let file = format!("rule_{source}");
        let text = std::fs::read_to_string(format!("tests/fixtures/holey/{file}.ts")).unwrap();
        let node =
            std::fs::read_to_string(format!("tests/fixtures/holey/{file}.node.txt")).unwrap();
        let got = run(&format!("{file}.ts"), &text, RULE_DRIVER, &[&file, &sinks]);
        let node: Vec<&str> = node.lines().collect();
        let got: Vec<&str> = got.lines().collect();
        assert_eq!(node.len(), SINKS.len(), "{file}: one Node line per sink");
        for ((sink, want), have) in SINKS.iter().zip(&node).zip(&got) {
            let expected = if REFUSED.contains(sink) {
                format!("{sink}=refused")
            } else {
                want.to_string()
            };
            assert_eq!(*have, expected, "{source} x {sink} (Node: {want})");
        }
    }
}

/// Each inline path `lower.rs` guards with a list fact by method or member name is a sink of the
/// table above, so a new one must join it (and answer as Node or be refused for a holey array).
#[test]
fn the_rule_table_covers_every_named_list_sink() {
    // J105-LS: the lowering is src/lower.rs and its submodules src/lower/*.rs.
    let mut paths = vec![std::path::PathBuf::from("src/lower.rs")];
    let mut subs: Vec<_> = std::fs::read_dir("src/lower")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    subs.sort();
    paths.extend(subs);
    let lower: String = paths
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    let mut named = Vec::new();
    for owner in ["receiver", "object"] {
        let guard = format!("\" if {owner}.is_list");
        for (at, _) in lower.match_indices(&guard) {
            let start = lower[..at].rfind('"').unwrap() + 1;
            named.push(lower[start..at].to_string());
        }
    }
    // J105-LM8: a method's inline path is a row whose guard is an array, so the row names the sink.
    for (_, text) in crabpot::dictionary::CORE_FILES {
        let file: toml::Table = text.parse().unwrap();
        for row in file
            .get("meaning")
            .and_then(|m| m.as_array())
            .into_iter()
            .flatten()
        {
            let guard = row.get("when").and_then(|when| when.get("receiver"));
            if guard.and_then(|g| g.as_str()) == Some("array") {
                named.push(row["js"].as_str().unwrap()[1..].to_string());
            }
        }
    }
    assert!(named.iter().any(|name| name == "slice"));
    for name in &named {
        assert!(
            SINKS.contains(&name.as_str()),
            "list sink `{name}` is not in the holey rule table"
        );
    }
    // The `every` / `some` / `filter` / `map` comprehension (J90-P2) iterates `_js_bounded` /
    // `_js_bounded_map`, which carry the hole test.
    assert!(lower.contains("format!(\"_js_bounded_map({items})\")"));
    assert!(lower.contains("format!(\"_js_bounded({items})\")"));
}

//! J105-MS2: static CommonJS (class C01). Each case is a directory of `tests/fixtures/ms2/`: its
//! `.js`, `.cjs`, `.mjs`, `.ts` files and `package.json` files are compiled together in the package
//! layout (the directory is the package root; a `package.json` is its directory's package
//! scope), and `main.probe()` is printed. `probe.node.txt` is what Node v26.13.0 printed for the
//! same files (`record_node.mjs` in `J105-MS2-scripts/`: `import('<case>/main.mjs')`, then
//! `probe()`; a throw as `THROW <name>: <message>`). A case Node answers but the subset does not
//! compile is pinned by its refusal sentence.
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ms2")
}

fn options(root: &str) -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some(root.to_string()),
        // J105-MSX (MSR B2): the files on disk, as the CLI looks them up (a `.json`, an addon).
        exists: Some(std::sync::Arc::new(|path: &str| {
            fixtures().join(path).is_file()
        })),
        ..crabpot::Options::default()
    }
}

/// The case's sources, as `(<case>/<path below it>, text)`, sorted.
fn sources(case: &str) -> Vec<(String, String)> {
    fn walk(dir: &Path, below: &str, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_string();
            let shown = format!("{below}/{name}");
            if path.is_dir() {
                walk(&path, &shown, out);
            } else if name == "package.json"
                || [".js", ".mjs", ".cjs", ".ts"]
                    .iter()
                    .any(|ext| name.ends_with(ext))
            {
                out.push((shown, std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(&fixtures().join(case), case, &mut out);
    out.sort();
    out
}

fn compile(case: &str) -> Result<Vec<crabpot::Compiled>, Vec<String>> {
    let owned = sources(case);
    let pairs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    crabpot::compile_modules(&pairs, &options(case))
}

/// Compile the case, run `main.probe()` under Python and return what it printed, or
/// `THROW <the last line of the error it raised>`.
fn run(case: &str) -> String {
    let modules = compile(case).unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = compile(case).unwrap();
    let dir = std::env::temp_dir().join(format!("crabpot-ms2-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    for (module, repeated) in modules.iter().zip(&again) {
        assert_eq!(
            module.code, repeated.code,
            "non-deterministic {}",
            module.path
        );
        let target = package.join(&module.file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, &module.code).unwrap();
    }
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from pkg.main import probe; print(probe())"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    if out.status.success() {
        String::from_utf8(out.stdout).unwrap()
    } else {
        // `pkg._crabpot_runtime._JsTypeError: m` is Node's `TypeError: m`.
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        let last = err.trim_end().lines().last().unwrap_or("").to_string();
        let shown = match last.split_once(": ") {
            Some((class, message)) => {
                let class = class.rsplit('.').next().unwrap_or(class);
                format!("{}: {message}", class.trim_start_matches("_Js"))
            }
            None => last,
        };
        format!("THROW {shown}\n")
    }
}

fn node(case: &str) -> String {
    std::fs::read_to_string(fixtures().join(case).join("probe.node.txt")).unwrap()
}

fn answers_as_node(case: &str) {
    assert_eq!(run(case), node(case), "{case}");
}

fn refused(case: &str, expected: &str) {
    match compile(case) {
        Ok(_) => panic!("{case}: compiled, not refused ({expected})"),
        Err(lines) => assert!(
            lines.iter().any(|l| l.contains(expected)),
            "{case}: expected {expected:?} in\n  {}",
            lines.join("\n  ")
        ),
    }
}

const REQUIRE_IN_CYCLE: &str = "global require (a require of a module in an import cycle before this module assigns module.exports, where Node hands the cycle a partial exports object)";

// ---- row 1: which `.js` is CommonJS (Node 26: package.json "type", extension, detection)

/// No package.json: `require` makes a `.js` CommonJS, `export` an ES module, and one with
/// neither is CommonJS (its `module.exports` is `{}`).
#[test]
fn p01_syntax_detection_decides_without_a_type() {
    answers_as_node("p01_detect");
}

/// `"type": "module"`: a `.js` is an ES module; a `.cjs` is CommonJS whatever the type.
#[test]
fn p02_type_module_and_cjs_extension() {
    answers_as_node("p02_type_module");
}

/// `"type": "commonjs"`: a `.js` is CommonJS.
#[test]
fn p03_type_commonjs() {
    answers_as_node("p03_type_commonjs");
}

/// `"type": "commonjs"` and `export` syntax: Node's SyntaxError, a syntax error here.
#[test]
fn p04_esm_syntax_in_a_commonjs_scope_is_a_syntax_error() {
    assert!(node("p04_type_commonjs_import").starts_with("THROW SyntaxError"));
    refused(
        "p04_type_commonjs_import",
        "syntax error: Cannot use export statement outside a module",
    );
}

/// The nearest package.json decides, even one with no "type" (then detection does).
#[test]
fn p05_the_nearest_package_json_ends_the_search() {
    answers_as_node("p05_nearest_scope");
}

/// A package.json that is not JSON: Node refuses to load the module.
#[test]
fn p06_a_package_json_that_is_not_json_is_refused() {
    assert!(node("p06_bad_package_json").starts_with("THROW Error: Invalid package config"));
    refused(
        "p06_bad_package_json",
        "unsupported global module (the nearest package.json, p06_bad_package_json/package.json, is not JSON",
    );
}

// ---- row 2: `require('literal')` where it stands, once, cycles

/// A require runs its module where the call stands (not hoisted as an import is).
#[test]
fn p07_a_require_runs_where_it_stands() {
    answers_as_node("p07_order");
}

/// Two requires of one module run it once and share its `module.exports` object.
#[test]
fn p08_a_module_runs_once_and_its_object_is_shared() {
    answers_as_node("p08_once_shared");
}

/// A require cycle hands the partial `exports` object, as Node does.
#[test]
fn p10_a_cycle_sees_the_partial_exports_object() {
    answers_as_node("p10_cycle_partial");
}

/// A static `module.exports = <expression>` read by a cycle before it is assigned: Node reads
/// the partial `{}`; Python's import of the unbound name fails loudly (never another value).
#[test]
fn p11_a_cycle_before_a_fresh_static_export_stops_loudly() {
    assert_eq!(
        node("p11_static_cycle_refused"),
        "[\"f\",[\"object\",false]]\n"
    );
    let got = run("p11_static_cycle_refused");
    assert!(
        got.starts_with("THROW ImportError: cannot import name")
            && got.contains("partially initialized"),
        "{got}"
    );
}

/// A cycle that returns after `module.exports = E` sees `E` (semver's comparator/range shape).
#[test]
fn p12_a_cycle_after_the_static_export_sees_it() {
    answers_as_node("p12_static_cycle_after");
}

/// `module.exports = f`, `f` a hoisted function, and a require cycle before it: Python would
/// hand the cycle `f` where Node hands `{}`: refused.
#[test]
fn p30_a_cycle_before_a_direct_export_is_refused() {
    assert_eq!(node("p30_direct_export_cycle"), "[\"object\"]\n");
    refused("p30_direct_export_cycle", REQUIRE_IN_CYCLE);
}

/// `require('./dir')` is `dir/index.js`, `require('./x')` is `x.js`.
#[test]
fn p27_require_resolves_as_commonjs_does() {
    answers_as_node("p27_resolution");
}

// ---- row 3: module.exports / exports

/// `exports.x = 1; module.exports = { y: 2 }`: the requirer sees only `y`.
#[test]
fn p09_a_replaced_module_exports_drops_exports() {
    answers_as_node("p09_exports_then_replace");
}

/// `module.exports.x`, `exports.y`, `const z = exports.z = v`, reassigning `exports` alone,
/// `exports = module.exports = {}`.
#[test]
fn p13_the_exports_forms() {
    answers_as_node("p13_exports_forms");
}

/// A function reads `exports.f` at call time.
#[test]
fn p14_a_function_reads_exports() {
    answers_as_node("p14_exports_read_in_function");
}

/// Top-level `this` (it is `module.exports`): refused.
#[test]
fn p15_top_level_this_is_refused() {
    assert_eq!(node("p15_top_level_this"), "[true]\n");
    refused("p15_top_level_this", "this outside a class");
}

/// `module.exports = { k: require('./m') }`: the requires load in order before the object.
#[test]
fn p28_an_object_of_requires() {
    answers_as_node("p28_object_of_requires");
}

// ---- row 4: destructuring

/// `const { a, b: c, d } = require('./m')`.
#[test]
fn p16_destructuring_a_require() {
    answers_as_node("p16_destructure_require");
}

/// `const { length } = text`, `const { k, missing } = obj` at module level.
#[test]
fn p17_destructuring_a_name() {
    answers_as_node("p17_destructure_name");
}

/// `const { a } = require('./m')` with `module.exports = undefined`: V8's TypeError.
#[test]
fn p18_destructuring_undefined_is_v8s_type_error() {
    answers_as_node("p18_destructure_undefined");
}

// ---- row 5: the ESM/CJS boundary

/// `import f from './cjs.js'` is `module.exports`.
#[test]
fn p19_an_import_default_of_commonjs_is_module_exports() {
    answers_as_node("p19_import_default_fn");
}

/// A named import from CommonJS: J105-G1A (row 3) reads the names Node's CommonJS export lexer
/// finds (`lower::cjs_names`; `tests/g1a_case_programs.rs`).
#[test]
fn p20_a_named_import_from_commonjs_reads_the_lexer_names() {
    assert_eq!(node("p20_import_named_from_cjs"), "1\n");
    answers_as_node("p20_import_named_from_cjs");
}

/// A namespace import of CommonJS: refused.
#[test]
fn p21_a_namespace_import_of_commonjs_is_refused() {
    refused(
        "p21_import_star_cjs",
        "unsupported global module (a namespace import of the CommonJS module ./m.js",
    );
}

/// `require` of an ES module (Node 26 hands its namespace): refused.
#[test]
fn p22_a_require_of_an_es_module_is_refused() {
    assert_eq!(node("p22_require_esm"), "[1]\n");
    refused("p22_require_esm", "unsupported global require: require");
}

// ---- row 6: what stays refused

#[test]
fn p23_a_require_of_an_expression_is_refused() {
    refused("p23_require_expr", "unsupported global require: require");
}

#[test]
fn p24_a_require_inside_a_function_is_refused() {
    refused(
        "p24_require_in_function",
        "unsupported global require: require",
    );
}

#[test]
fn p25_module_id_is_refused() {
    refused("p25_module_id", "unsupported global module: module");
}

/// Sloppy mode (no 'use strict'): J105-MOX (owner ruling Q-MOR-1 (A)) compiles it, with sloppy
/// write semantics (until then one whole-file refusal line).
#[test]
fn p26_a_sloppy_module_compiles() {
    assert_eq!(run("p26_sloppy"), node("p26_sloppy"));
}

/// A require inside an array: refused (its module would load at another time).
#[test]
fn p29_a_require_nested_in_an_expression_is_refused() {
    refused("p29_require_nested", "unsupported global require: require");
}

// ---- J105-MSX (MSR B1): the modules a module imports run in the order its imports stand

/// MSR probe s01: `import { z }` then `import { a }`: `z` runs first (not alphabetical).
#[test]
fn x01_imports_run_in_source_order() {
    answers_as_node("x01_import_order");
}

/// MSR probe s02: the same order when the side effect is an exported initializer.
#[test]
fn x02_imports_run_in_source_order_initializers() {
    answers_as_node("x02_import_order_init");
}

/// MSR probe r20: ES modules and CommonJS modules imported by one module run in source order.
#[test]
fn x03_es_and_commonjs_imports_run_in_source_order() {
    answers_as_node("x03_import_order_mixed_cjs");
}

/// Two live bindings (`from . import m as _jsm_m`): each module object where its import stands.
#[test]
fn x04_live_binding_modules_load_where_their_imports_stand() {
    answers_as_node("x04_live_bindings_order");
}

/// `export { x } from` between two imports loads its module between them.
#[test]
fn x05_a_re_export_loads_where_it_stands() {
    answers_as_node("x05_reexport_order");
}

/// `export * from` between two imports loads its module between them.
#[test]
fn x06_an_export_star_loads_where_it_stands() {
    answers_as_node("x06_export_star_order");
}

/// A live binding imported through a module that re-exports it loads that module too (its side
/// effects run), not only the module that declares the binding.
#[test]
fn x07_a_live_binding_through_a_re_exporter_loads_the_re_exporter() {
    answers_as_node("x07_live_via_reexporter");
}

/// Two live bindings from modules of the same file name in two directories: two module objects.
#[test]
fn x08_module_objects_of_the_same_leaf_do_not_collide() {
    answers_as_node("x08_live_same_leaf");
}

// ---- J105-MSX (MSR B2): `require('./x')` walks Node's CommonJS order against the disk

/// MSR probe q18: `x.json` comes before the directory `x/`: Node loads the JSON file, which the
/// subset does not compile, so the require is refused (never bound to `x/index.js`).
#[test]
fn x09_a_json_file_before_the_directory_is_refused() {
    assert_eq!(node("x09_require_json_before_dir"), "json\n");
    refused(
        "x09_require_json_before_dir",
        "unsupported global require: require",
    );
}

/// MSR probe r31: `x.node` (an addon) comes before the directory `x/`: refused.
#[test]
fn x10_an_addon_before_the_directory_is_refused() {
    assert!(node("x10_require_addon_before_dir").starts_with("THROW Error: dlopen("));
    refused(
        "x10_require_addon_before_dir",
        "unsupported global require: require",
    );
}

/// `x.js` comes before `x.json`: the compiled `x.js` is the module.
#[test]
fn x11_a_js_file_comes_before_json_and_the_directory() {
    answers_as_node("x11_require_js_before_json");
}

/// The CLI looks on disk: the same refusal as the library's for MSR probe q18.
#[test]
fn x12_the_cli_refuses_a_json_file_before_the_directory() {
    let case = fixtures().join("x09_require_json_before_dir");
    let out_dir = std::env::temp_dir().join(format!("crabpot-ms2-x12-{}", std::process::id()));
    let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .current_dir(&case)
        .args(["main.mjs", "r.js", "x/index.js", "--out-dir"])
        .arg(&out_dir)
        .args([
            "--runtime-module",
            "._crabpot_runtime",
            "--package-root",
            ".",
        ])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&out_dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "compiled: {err}");
    assert!(err.contains("unsupported global require: require"), "{err}");
}

// ---- J105-MSX (MSR B3): a dead-zone read of a name that spells a Python builtin

/// The refusal of a module-level binding `name` (Python name `name`) read in its dead zone.
fn builtin_tdz(name: &str) -> String {
    format!(
        "unsupported module-level binding {name} read before its declaration runs, whose Python name {name} is a Python builtin"
    )
}

/// MSR probe s09: `typeof sum` before `export let sum`: Node's ReferenceError; Python would find
/// the builtin `sum`. Refused.
#[test]
fn x13_a_dead_zone_let_that_spells_a_builtin_is_refused() {
    assert_eq!(node("x13_tdz_builtin_let"), "ReferenceError,number\n");
    refused("x13_tdz_builtin_let", &builtin_tdz("sum"));
}

/// MSR probe s11: `format` was not one of the names the runtime mangles, so it was refused like
/// `sum`. J105-FX1 row 6 renamed a source `format` to `format_` (the emitted `n.toString(16)`
/// called `format`), and the probe answered. J105-FX2: the emitted code and the runtime read
/// `format` through their alias `_js_b_format`, so a source `format` keeps its name again (ms
/// exports one); its dead-zone read is refused as `sum`'s is (`min`, `abs` and `sorted` are still
/// `min_`, `abs_` and `sorted_`).
#[test]
fn x14_a_dead_zone_let_named_format_is_refused() {
    assert!(node("x14_tdz_builtin_names").starts_with("ReferenceError/"));
    refused("x14_tdz_builtin_names", &builtin_tdz("format"));
}

/// An exported `const` that spells a builtin, read in its dead zone.
#[test]
fn x15_a_dead_zone_const_that_spells_a_builtin_is_refused() {
    assert_eq!(node("x15_tdz_builtin_const"), "ReferenceError,number\n");
    refused("x15_tdz_builtin_const", &builtin_tdz("sum"));
}

/// An exported class that spells a builtin (`Warning`), read in its dead zone: J105-LMF7 spells it `Warning_`, so the
/// read finds no builtin. It stops loudly, as the read of any other class before its line does.
#[test]
fn x16_a_dead_zone_class_that_spells_a_builtin_stops_loudly() {
    assert_eq!(node("x16_tdz_builtin_class"), "ReferenceError,function\n");
    let got = run("x16_tdz_builtin_class");
    assert!(
        got.starts_with("THROW NameError: name 'Warning_' is not defined"),
        "{got}"
    );
}

/// A module-level statement that reads `open` before `export let open`.
#[test]
fn x17_a_module_statement_reading_a_builtin_named_let_early_is_refused() {
    assert_eq!(node("x17_tdz_builtin_statement"), "ReferenceError,number\n");
    refused("x17_tdz_builtin_statement", &builtin_tdz("open"));
}

/// An exported `const` arrow that spells a builtin, read in its dead zone.
#[test]
fn x18_a_dead_zone_const_arrow_that_spells_a_builtin_is_refused() {
    assert_eq!(
        node("x18_tdz_builtin_const_arrow"),
        "ReferenceError,function\n"
    );
    refused("x18_tdz_builtin_const_arrow", &builtin_tdz("sum"));
}

/// `ｓｕｍ` is `sum` to Python (NFKC): refused as `sum` is.
#[test]
fn x19_a_fullwidth_spelling_of_a_builtin_is_refused() {
    assert_eq!(node("x19_tdz_fullwidth_builtin"), "ReferenceError,number\n");
    refused("x19_tdz_fullwidth_builtin", &builtin_tdz("ｓｕｍ"));
}

/// J105-MSX (MSR m2, probe r18): a `package.json` that starts with a byte order mark is JSON to
/// Node (it skips the mark), so its `"type"` decides.
#[test]
fn x20_a_package_json_with_a_byte_order_mark_is_read() {
    answers_as_node("x20_package_json_bom");
}

/// J105-MSX (MSR probe r01, matched only by the sorted import order before B1): a CommonJS
/// module that a require loads and that then replaces its `module.exports`; an ES import of it,
/// later, reads `module.exports` as the module's body left it (Node's ES wrapper of it), not the
/// replacement a `require` now returns.
#[test]
fn x21_an_es_import_of_commonjs_reads_exports_as_its_body_left_them() {
    answers_as_node("x21_esm_import_after_require_reset");
}

/// J105-MSX2 (MSR i2, probe r19): Node v26.13.0 runs a `.ts` file under `"type": "commonjs"` as
/// CommonJS, so the ES import of its export throws; the compile read it as an ES module and
/// printed `esm-ts` (silent). Refused now, as a C01 `global module` line.
#[test]
fn x22_a_ts_file_under_type_commonjs_is_refused() {
    assert_eq!(
        node("x22_ts_in_commonjs_scope"),
        "THROW SyntaxError: The requested module './c.ts' does not provide an export named 'k'\n"
    );
    refused(
        "x22_ts_in_commonjs_scope",
        "x22_ts_in_commonjs_scope/c.ts:1:1: unsupported global module (a .ts file under \"type\": \"commonjs\" (the nearest package.json, x22_ts_in_commonjs_scope/package.json): Node runs it as CommonJS, the subset compiles a .ts file as an ES module): x22_ts_in_commonjs_scope/c.ts",
    );
}

/// The same files under `"type": "module"`: Node runs the `.ts` file as an ES module and the
/// compile answers as Node does (the refusal is only for `"commonjs"`).
#[test]
fn x23_a_ts_file_under_type_module_still_compiles() {
    answers_as_node("x23_ts_in_module_scope");
}

/// The CLI reads the `.ts` file's nearest `package.json` from disk: the same refusal as the
/// library's for MSR probe r19 (the CLI read it only for a `.js` file before).
#[test]
fn x24_the_cli_refuses_a_ts_file_under_type_commonjs() {
    for (case, refused) in [
        ("x22_ts_in_commonjs_scope", true),
        ("x23_ts_in_module_scope", false),
    ] {
        let out_dir =
            std::env::temp_dir().join(format!("crabpot-ms2-x24-{case}-{}", std::process::id()));
        let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .current_dir(fixtures().join(case))
            .args(["main.mjs", "c.ts", "--out-dir"])
            .arg(&out_dir)
            .args([
                "--runtime-module",
                "._crabpot_runtime",
                "--package-root",
                ".",
            ])
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&out_dir);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(!out.status.success(), refused, "{case}: {err}");
        assert_eq!(
            err.contains("unsupported global module (a .ts file under \"type\": \"commonjs\""),
            refused,
            "{case}: {err}"
        );
    }
}

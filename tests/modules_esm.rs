//! J105-MA1: JavaScript module sources in package mode (research Finding 0) and the ESM forms of
//! class C02 (`export default <expr>`, `export default function f`, `import * as ns`,
//! `export * as ns`, renamed exports and imports, an export of an imported binding, import
//! cycles).
//!
//! Each case is a directory of `tests/fixtures/modules_esm/`: its `.ts`, `.js` and `.mjs` files
//! are compiled together in the package layout (the directory is the package root), and
//! `main.probe()` is printed. `probe.node.txt` is what Node v26.13.0 printed for the same files
//! (`node --input-type=module -e "import {probe} from '<dir>/main.<ext>'; console.log(probe())"`).
//! The refusals are pinned by their sentence.
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/modules_esm")
}

fn options(root: &str) -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some(root.to_string()),
        ..crabpot::Options::default()
    }
}

/// The case's module sources, as `(<case>/<path below it>, text)`, sorted.
fn sources(case: &str) -> Vec<(String, String)> {
    fn walk(dir: &Path, below: &str, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_string();
            let shown = format!("{below}/{name}");
            if path.is_dir() {
                walk(&path, &shown, out);
            } else if [".ts", ".js", ".mjs", ".cjs"]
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

/// Compile the case, run `main.probe()` under Python and return what it printed (or the last
/// line of the error it raised).
fn run(case: &str) -> String {
    let modules = compile(case).unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = compile(case).unwrap();
    let dir = std::env::temp_dir().join(format!("crabpot-esm-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    // J105-RTS: the core alone was enough while no helper these cases reach lived in a submodule; the
    // layout `--emit-runtime` writes is the core and every submodule beside it.
    for (file, text) in crabpot::runtime_files(
        "_crabpot_runtime",
        Some("._crabpot_runtime"),
        &crabpot::Host::default(),
    ) {
        std::fs::write(package.join(file), text).unwrap();
    }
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
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        format!("raised: {}\n", err.trim_end().lines().last().unwrap_or(""))
    }
}

fn node(case: &str) -> String {
    std::fs::read_to_string(fixtures().join(case).join("probe.node.txt")).unwrap()
}

fn refused(case: &str) -> Vec<String> {
    match compile(case) {
        Ok(_) => panic!("{case}: compiled, not refused"),
        Err(lines) => lines,
    }
}

fn assert_refused(case: &str, expected: &str) {
    let lines = refused(case);
    assert!(
        lines.iter().any(|l| l == expected),
        "{case}: expected {expected:?} in\n  {}",
        lines.join("\n  ")
    );
}

/// Finding 0: a two-file `.js` package (one module in a subdirectory, imported as `./lib/util.js`).
#[test]
fn a_js_package_answers_as_node() {
    assert_eq!(run("js_package"), node("js_package"));
}

/// Finding 0: an `.mjs` module importing another `.mjs` one.
#[test]
fn an_mjs_package_answers_as_node() {
    assert_eq!(run("mjs_package"), node("mjs_package"));
}

/// A `.cjs` file is CommonJS (J105-MS2 compiles it, `tests/ms2_commonjs.rs`); this one has no
/// 'use strict' directive: J105-MOX (owner ruling Q-MOR-1 (A)) compiles it in sloppy mode (until
/// then refused whole).
#[test]
fn a_cjs_file_compiles_as_commonjs_in_sloppy_mode() {
    let modules =
        compile("cjs_refused").unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    assert!(modules.iter().any(|m| m.path.ends_with("util.cjs")));
}

/// A `.js` file is parsed as JavaScript: TypeScript-only syntax in it is a syntax error.
#[test]
fn typescript_syntax_in_a_js_file_is_a_syntax_error() {
    let lines = refused("js_is_javascript");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("js_is_javascript/main.js:") && l.contains("syntax error")),
        "{lines:?}"
    );
}

/// C02: `export default <expression>` (a number, an arrow, an object), `export default function f`
/// (also called by name inside its module) and `export default class C`, each default-imported.
#[test]
fn default_export_forms_answer_as_node() {
    assert_eq!(run("default_forms"), node("default_forms"));
}

/// C02: `import * as ns`: `ns.f(...)`, `ns.x`, `new ns.C(...)`, and the namespace object as a
/// value (keys in code-unit order, `JSON.stringify`, `in`, `typeof`, writes throw Node's TypeError).
#[test]
fn namespace_imports_answer_as_node() {
    assert_eq!(run("namespace"), node("namespace"));
}

/// C02: `export * as ns from`, imported by name from the module that exports it.
#[test]
fn export_star_as_answers_as_node() {
    assert_eq!(run("export_star_as"), node("export_star_as"));
}

/// C02: `export { a as b }`, `export { a as default }` and `import { b as c }`.
#[test]
fn renamed_exports_and_imports_answer_as_node() {
    assert_eq!(run("renamed"), node("renamed"));
}

/// C02: `export { x }` of an imported `x`, re-exported again by `export { x } from`, imported from
/// both modules (the same function).
#[test]
fn an_imported_binding_exported_again_answers_as_node() {
    assert_eq!(run("reexport_import"), node("reexport_import"));
}

/// C02: an import cycle whose bindings are read when a function runs.
#[test]
fn an_import_cycle_read_in_functions_answers_as_node() {
    assert_eq!(run("cycle"), node("cycle"));
}

/// C02 (J105-MO1): a module-level read of a binding imported in a cycle runs in Node's order:
/// `main.js` imports `a.js`, which runs `b.js` first, whose `A + 'b'` reads `A` before `a.js`
/// initializes it: Node's ReferenceError.
#[test]
fn a_module_level_read_in_a_cycle_is_nodes_reference_error() {
    assert_eq!(
        node("cycle_module_level"),
        "throws: ReferenceError: Cannot access 'A' before initialization\n"
    );
    assert_eq!(
        run("cycle_module_level"),
        "raised: pkg._crabpot_runtime._JsReferenceError: Cannot access 'A' before initialization\n"
    );
}

/// C02: a namespace of a module in an import cycle, read as a value, is refused (the module may
/// not have run when the object would be built).
#[test]
fn a_namespace_value_in_a_cycle_is_refused() {
    assert_refused(
        "ns_cycle_value",
        "ns_cycle_value/a.js:1:8: unsupported namespace import read as a value, of a module in an import cycle: * as b",
    );
}

/// C02: a namespace member the module does not export (Node reads `undefined`) is refused.
#[test]
fn a_namespace_member_the_module_does_not_export_is_refused() {
    assert_refused(
        "ns_missing_member",
        "ns_missing_member/main.js:1:8: unsupported namespace import member absent that ./lib.js does not export (Node reads undefined): * as lib",
    );
}

/// C02: an anonymous `export default function () {}` stays refused (its function is named
/// `default`, which no subset name spells).
#[test]
fn an_anonymous_default_function_is_refused() {
    let lines = refused("anonymous_default");
    assert!(
        lines.iter().any(|l| l.starts_with("anonymous_default/lib.js:1:1: unsupported export default of anything but a class, function or const this module declares")),
        "{lines:?}"
    );
}

/// J105-MAX (J105-MAR B1): a parameter named like a namespace import (of a function, an arrow, a
/// method) shadows it: `L.x` in that function reads the parameter, as in Node. At 589410f the
/// namespace member rewrite turned it into the module's `x` (a silent `[1,1]`).
#[test]
fn a_parameter_that_shadows_a_namespace_answers_as_node() {
    for case in [
        "ns_shadow_param",
        "ns_shadow_arrow",
        "ns_shadow_method",
        "ns_shadow_reads",
    ] {
        assert_eq!(run(case), node(case), "{case}");
    }
}

/// J105-MAX (J105-MAR B1): a for-of binding named like a namespace import. At 589410f it
/// silently swallowed the namespace for the whole function (`[9,9]`); J105-MAX refused it.
/// J105-SC1: it is a local of its own over the loop (the namespace's entries masked there), so
/// `L.x` after the loop reads the namespace again, as Node answers (`probe.node.txt`).
#[test]
fn a_loop_binding_that_shadows_a_namespace_answers_as_node() {
    assert_eq!(run("ns_shadow_forof"), node("ns_shadow_forof"));
}

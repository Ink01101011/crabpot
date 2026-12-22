//! J105-MO1 (C01, C02): module forms. Each case is a directory of `tests/fixtures/mo1/`: its
//! `.js`, `.cjs`, `.mjs`, `.ts` files and `package.json` files are compiled together in the package
//! layout (the directory is the package root; a `package.json` is its directory's package
//! scope), and `main.probe()` is printed. `probe.node.txt` is what Node v26.13.0 printed for the
//! same files (`node.sh` in `J105-MO1-scripts/`: `import('./main.*')` from a runner file, then
//! `probe()`; a throw as `THROW <name>: <message>`). A case Node answers but the subset does not
//! compile is pinned by its refusal sentence.
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mo1")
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
    let dir = std::env::temp_dir().join(format!("crabpot-mo1-{case}-{}", std::process::id()));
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

// ---- row 1: `module`, `exports` and `require` in an ES module (no such bindings)

/// `typeof` of each is `"undefined"`, folded (no read).
#[test]
fn r1_typeof_in_an_es_module_is_undefined() {
    answers_as_node("r1_typeof_esm");
}

/// A read throws Node's ReferenceError, which a `catch` sees as Node's.
#[test]
fn r1_a_read_throws_reference_error() {
    answers_as_node("r1_module_read");
    answers_as_node("r1_module_catch_typeof");
    answers_as_node("r1_optional_member");
}

/// `exports.x = rhs()` throws before the right side runs; `require(arg())` before its argument.
#[test]
fn r1_the_throw_comes_before_the_rest_of_the_expression() {
    answers_as_node("r1_exports_member_order");
    answers_as_node("r1_require_call_order");
}

/// lodash's detection lines (`typeof exports == 'object' && exports && ...`), in a `.js` file of a
/// `"type": "module"` package: every guard is false, as on Node.
#[test]
fn r1_lodash_detection_falls_back_as_on_node() {
    answers_as_node("r1_lodash_detect");
}

/// `typeof require === "function" ? require(...) : null` and `typeof module !== "undefined"`.
#[test]
fn r1_typeof_guards_take_the_es_module_branch() {
    answers_as_node("r1_typeof_guard");
}

/// A parameter or local named `module`, `exports` or `require` is that binding.
#[test]
fn r1_a_binding_of_the_name_is_that_binding() {
    answers_as_node("r1_param_shadow");
}

/// A `.ts` file with a value `export` is an ES module for Node 26 (type stripping, detection).
#[test]
fn r1_a_ts_module_with_an_export_is_an_es_module() {
    answers_as_node("r1_ts_module");
}

/// Neighbours stay refused: a `.ts` file Node detects as CommonJS (no value import or export),
/// an assignment to `module`, and CommonJS's own `typeof module` (a binding there).
#[test]
fn r1_neighbours_stay_refused() {
    refused("r1_ts_detected_cjs", "global module");
    refused(
        "r1_module_assign",
        "assignment to a module-level name: module",
    );
    refused("r1_cjs_shim", "global module");
}

// ---- row 2: `export * as ns` and namespace objects

/// `export * as ns` re-exports the namespace object: keys in code-unit order, `default` among
/// them, values as the module's, writes refused with Node's TypeError, `Object.isFrozen` false.
#[test]
fn r2_export_star_as_is_the_namespace_object() {
    answers_as_node("r2_keys");
    answers_as_node("r2_write");
    answers_as_node("r2_frozen2");
}

/// One namespace object per module, as Node's: two importers, two `import * as` of one module,
/// and an `export * as` re-export all read the same object.
#[test]
fn r2_one_namespace_object_per_module() {
    answers_as_node("r2_identity");
    answers_as_node("r2_reexport_identity");
    answers_as_node("r2_ns_import_two");
}

/// `export * as ns` binds no local name: a module that spells `ns` elsewhere is refused (the
/// rewrite into an import would bind it); `Symbol.toStringTag` of a namespace is not modelled.
#[test]
fn r2_neighbours_stay_refused() {
    assert_eq!(node("r2_uncompiled"), "undefined\n");
    refused(
        "r2_uncompiled",
        "export * as a namespace, locales, which the module also spells as a name",
    );
    refused(
        "r2_default_key",
        "export * as a namespace, everything, which the module also spells as a name",
    );
    refused("r2_tag", "global Symbol");
}

// ---- row 4: module-level reads in an import cycle, in Node's evaluation order

/// A two-module cycle, each module as the entry: Node evaluates the one imported second first;
/// a module-level read of a binding not initialized yet is Node's ReferenceError, a function
/// declaration is initialized before any module runs, and Python's order follows whichever module
/// is imported first.
#[test]
fn r4_two_modules_each_entry() {
    answers_as_node("r4_ab_entry_a");
    answers_as_node("r4_ab_entry_b");
}

/// A three-module cycle, each module as the entry.
#[test]
fn r4_three_modules_each_entry() {
    answers_as_node("r4_abc_a");
    answers_as_node("r4_abc_b");
    answers_as_node("r4_abc_c");
}

/// Node names the importer's own binding (a renamed import, a namespace member); a default
/// export, a hoisted function reading a binding of the cycle, and a `let`.
#[test]
fn r4_reference_errors_name_the_importers_binding() {
    answers_as_node("r4_renamed");
    answers_as_node("r4_default_fn");
}

/// Re-exports through a barrel of the cycle (`export { X } from`, `export *`), from two entries.
#[test]
fn r4_re_exports_in_a_cycle_are_indirect_bindings() {
    answers_as_node("r4_reexport");
    answers_as_node("r4_reexport_x");
    answers_as_node("r4_star");
}

/// A class extending an Error class of the cycle at module level (TDZ when its base's module has
/// not run), a live `let` of the cycle, and a cycle whose reads are all inside functions.
#[test]
fn r4_class_bases_live_lets_and_function_reads() {
    answers_as_node("r4_error_extends");
    answers_as_node("r4_error_extends_use");
    answers_as_node("r4_let_live");
    answers_as_node("r4_fn_only");
}

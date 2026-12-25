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
    compile_with(case, &options(case))
}

fn compile_with(
    case: &str,
    options: &crabpot::Options,
) -> Result<Vec<crabpot::Compiled>, Vec<String>> {
    let owned = sources(case);
    let pairs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    crabpot::compile_modules(&pairs, options)
}

/// Compile the case, run `main.probe()` under Python and return what it printed, or
/// `THROW <the last line of the error it raised>`.
fn run(case: &str) -> String {
    run_with(case, &options(case))
}

fn run_with(case: &str, options: &crabpot::Options) -> String {
    let modules = compile_with(case, options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let again = compile_with(case, options).unwrap();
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
        // Python 3.15 prints its own guess after an uncaught NameError; the error's message has none.
        let last = match last.split_once(". Did you mean: ") {
            Some((said, _)) => said.to_string(),
            None => last,
        };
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

/// J105-MOX (MOR M3): an error escaping a module's evaluation gets Node's ` in ES module scope`
/// (`require`: `, you can use import instead`), raised in the module or in a function of another
/// module its module-time code calls, or thrown as made; inside a `catch` the text is plain; a
/// `TypeError` of the same text is not changed; two wrapped modules change it once. At START the
/// escaping message was the plain one.
#[test]
fn r1_an_escaping_error_reads_es_module_scope_as_on_node() {
    for case in [
        "r1_module_level_throw",
        "m3_require",
        "m3_cross",
        "m3_caught",
        "m3_thrown",
        "m3_not_reference",
        "m3_two_levels",
    ] {
        answers_as_node(case);
    }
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
    // J105-RFX (merge of RF1): `Symbol` is a value now; a namespace answers as Node does.
    answers_as_node("r2_tag");
}

/// J105-MOX (MOR B3): a namespace of a module whose names come from `export *` holds them all:
/// with two `export *` that both provide `dup` from different modules, the unambiguous names stay
/// (Node: `only1,only2`, `dup` in neither); the same binding through both is not ambiguous. At
/// START the namespace was empty (`barrel_skips` left out what only a namespace reads).
#[test]
fn r2_star_conflict_keeps_the_unambiguous_names() {
    answers_as_node("r2_star_conflict");
    answers_as_node("r2_ns_of_a_barrel");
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

/// A function module-time code calls that reads a name of the cycle (directly at module level, or
/// in a `try`) orders the cycle too: Node's value, or Node's ReferenceError (not Python's NameError).
#[test]
fn r4_a_function_run_at_module_time_orders_the_cycle() {
    answers_as_node("r4_fn_at_module_time");
    answers_as_node("r4_fn_at_module_time_nocatch");
    answers_as_node("r4_fn_at_module_time_b");
}

/// J105-MOX (MOR M1): in an ordered cycle a partner may run a hoisted function before this
/// module's own `let`, class or `const` is bound (a read of one, a default parameter's value):
/// Node's catchable ReferenceError, never Python's NameError; a plain write there throws too,
/// after its value is evaluated, innermost target first (`x = y = v`). At START: NameError, or a
/// silent write.
#[test]
fn r4_a_partner_running_a_hoisted_function_sees_the_dead_zone() {
    answers_as_node("r4_own_let_via_fn");
    answers_as_node("r4_own_class_tdz");
    answers_as_node("r4_default_param_tdz");
    answers_as_node("r4_let_write_tdz");
    // A write whose right side reads the binding raises at that read (no write check).
    answers_as_node("r4_let_rw_tdz");
}

/// J105-MOX (MOR M2): an import of a module outside the cycle is bound at the imports mark, after
/// the partner ran: a hoisted function reading it before is in its dead zone (Node evaluates the
/// partner first); imported before the partner, it is bound.
#[test]
fn r4_an_import_bound_after_the_partner_is_in_its_dead_zone() {
    answers_as_node("r4_third_module_tdz");
    answers_as_node("r4_import_order_c_first");
}

/// J105-MOX (MOR m1, kept as is): a partner's function is read through its module object at each
/// call, not bound by value at the mark: when the partner's body calls a function of this module
/// before this module's import of it returns (`b` runs `useBump` inside `a`'s mark), a by-value
/// name would not be bound yet (Python `NameError`; Node `11|2`).
#[test]
fn r4_a_partner_calling_back_before_the_mark_returns_reads_its_function() {
    answers_as_node("r4_partner_calls_back");
}

/// J105-MOX (driver item 2): a module-level `var` is exported as a `let` is: `undefined` before
/// its declaration runs (a partner reading it in an ordered cycle), then the live value, also a
/// `var` a block or loop declares and one `export { }` renames. At START each import was refused.
#[test]
fn x2_an_exported_var_is_a_live_binding() {
    for case in [
        "x2_export_var",
        "x2_var_default",
        "x2_var_forms",
        "x2_var_forms2",
        "x2_block_var_live",
        "x2_var_cycle",
    ] {
        answers_as_node(case);
    }
}

/// J105-MOX (MOR, qs closure `gopd`): a `var` / `let` a require initializes that the module writes
/// again (in a `catch` at module level, from a function, `++`) is the module's own binding; a
/// parameter of the same name is untouched. At START the write was refused (`assignment to a
/// module-level name`).
#[test]
fn g1_a_require_var_the_module_writes_again_is_its_own() {
    for case in ["g1_require_var_written", "g2_require_var_fn_write"] {
        answers_as_node(case);
    }
}

/// J105-MOX (owner ruling Q-MOR-1 (A)): a CommonJS module without 'use strict' compiles in sloppy
/// mode: a failed property write is ignored (frozen object and array, primitive, `Map.size`,
/// getter-only accessor; `=`, compound, logical, `++`, as a value; at module level and in a counted
/// loop), a failed `delete` is `false`, a write to `null` still throws, and a class body stays
/// strict. The same module with 'use strict' answers Node's TypeErrors, and strict-legal forms are
/// not taken for sloppy ones. At START each module was refused whole.
#[test]
fn q1_a_sloppy_module_ignores_a_failed_write_as_node() {
    for case in [
        "q1_sloppy_writes",
        "q2_strict_control",
        "q4_strict_legal",
        "q6_sloppy_module_level",
        "q7_sloppy_loop_fn",
    ] {
        answers_as_node(case);
    }
}

/// J105-MOX (Q-MOR-1 (A)): every other construct only sloppy mode allows is refused where it stands,
/// with its reason (Node ran the module: `probe.node.txt`).
#[test]
fn q3_a_construct_only_sloppy_mode_allows_is_refused_where_it_stands() {
    let Err(lines) = compile("q3_sloppy_syntax") else {
        panic!("q3_sloppy_syntax: compiled");
    };
    let expected = [
        "q3_sloppy_syntax/lib.js:2:9: unsupported sloppy-mode syntax (a legacy octal or leading-zero number): 010",
        "q3_sloppy_syntax/lib.js:3:9: unsupported sloppy-mode syntax (an octal escape in a string): '\\101'",
        "q3_sloppy_syntax/lib.js:4:9: unsupported sloppy-mode syntax (a legacy octal or leading-zero number): 08",
        "q3_sloppy_syntax/lib.js:5:17: unsupported sloppy-mode syntax (a repeated parameter name): a",
        "q3_sloppy_syntax/lib.js:8:1: unsupported sloppy-mode syntax (a with statement): with",
        "q3_sloppy_syntax/lib.js:9:11: unsupported sloppy-mode syntax (delete of a name): delete",
        "q3_sloppy_syntax/lib.js:10:5: unsupported sloppy-mode syntax (a name strict mode reserves): let",
        "q3_sloppy_syntax/lib.js:11:5: unsupported sloppy-mode syntax (a name strict mode reserves): implements",
        "q3_sloppy_syntax/lib.js:12:23: unsupported sloppy-mode syntax (a function-level 'use strict' directive (its function would be strict)): 'use strict'",
        "q3_sloppy_syntax/lib.js:13:50: unsupported sloppy-mode syntax (a name strict mode reserves): let",
        "q3_sloppy_syntax/lib.js:13:55: unsupported sloppy-mode syntax (a name strict mode reserves): implements",
    ];
    assert_eq!(lines, expected);
}

// ---- row 5: the `node:` module seam

/// The core layer with the test row group `tests/fixtures/dictionary/node/buffer.toml` loaded as
/// `node/buffer.toml`, through the loader the core layer uses (the core holds no `node/` group).
fn node_options(case: &str) -> crabpot::Options {
    let group = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dictionary/node/buffer.toml"),
    )
    .unwrap();
    let mut files: Vec<(&str, &str)> = crabpot::dictionary::CORE_FILES.to_vec();
    files.push(("node/buffer.toml", group.as_str()));
    let dictionary = crabpot::dictionary::load(&files, crabpot::runtime_single()).unwrap();
    let host = crabpot::Host {
        dictionary: Some(crabpot::dictionary::HostLayer {
            rows: Vec::new(),
            dictionary: Box::leak(Box::new(dictionary)),
        }),
        ..crabpot::Host::default()
    };
    crabpot::Options {
        host: std::sync::Arc::new(host),
        ..options(case)
    }
}

fn node_answers_as_node(case: &str) {
    assert_eq!(run_with(case, &node_options(case)), node(case), "{case}");
}

fn node_refused(case: &str, expected: &str) {
    match compile_with(case, &node_options(case)) {
        Ok(_) => panic!("{case}: compiled, not refused ({expected})"),
        Err(lines) => assert!(
            lines.iter().any(|l| l.contains(expected)),
            "{case}: expected {expected:?} in\n  {}",
            lines.join("\n  ")
        ),
    }
}

/// An import of a `node:` builtin module whose row group holds the export binds it to the row:
/// a call is the row's helper (renamed imports too; a parameter of the same name shadows it).
#[test]
fn r5_a_node_import_binds_its_dictionary_rows() {
    node_answers_as_node("r5_buffer");
    node_answers_as_node("r5_buffer_renamed");
    node_answers_as_node("r5_buffer_shadow");
}

/// An export with no row keeps today's refusal; a `refuse` row refuses with its `why`; a call row
/// read as a value is refused; without the row group (the core layer) the import is refused as
/// before.
#[test]
fn r5_what_the_row_group_does_not_hold_stays_refused() {
    node_refused(
        "r5_buffer_norow",
        "import of isUtf8 from node:buffer: no compiled module and no declared adapter",
    );
    node_refused(
        "r5_buffer_refuse",
        "node:buffer transcode (no Python form yet)",
    );
    node_refused(
        "r5_buffer_value",
        "import of btoa from node:buffer read as a value (no dictionary row reads it so)",
    );
    refused(
        "r5_buffer",
        "import of btoa from node:buffer: no compiled module and no declared adapter",
    );
}

/// The loader takes `node:<module>.<name>` rows from `node/<module>.toml` only.
#[test]
fn r5_node_rows_load_from_their_group_only() {
    let row = "[[meaning]]\nid = \"node.buffer.btoa\"\njs = \"node:buffer.btoa\"\npy = \"_js_btoa\"\narity = [1, 1]\nreturns = \"string\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n";
    let runtime = crabpot::runtime_single();
    if let Err(e) = crabpot::dictionary::load(&[("node/buffer.toml", row)], runtime) {
        panic!("{e}");
    }
    let elsewhere = crabpot::dictionary::load(&[("ecma/x.toml", row)], runtime).unwrap_err();
    assert!(
        elsewhere.contains("npm: and node: rows belong to the community layer"),
        "{elsewhere}"
    );
    let other = crabpot::dictionary::load(&[("node/fs.toml", row)], runtime).unwrap_err();
    assert!(
        other.contains("a row of node/fs.toml means node:fs.<name>, an export of node:fs"),
        "{other}"
    );
}

// ---- row 3: a package's dependency closure, resolved as Node resolves it

/// The case's sources with each `deps/<name>/...` file printed `<name>/...` (the package `<name>`,
/// mapped as `--package <name>=<case>/deps/<name>` maps it), and the options mapping them. The
/// directory is `node_modules/` when Node ran it (`node.sh`; git keeps no `node_modules/`).
fn packaged(case: &str) -> (Vec<(String, String)>, crabpot::Options) {
    let mut names = std::collections::BTreeSet::new();
    let out: Vec<(String, String)> = sources(case)
        .into_iter()
        .map(
            |(path, text)| match path.strip_prefix(&format!("{case}/deps/")) {
                Some(rest) => {
                    names.insert(rest.split('/').next().unwrap().to_string());
                    (rest.to_string(), text)
                }
                None => (path, text),
            },
        )
        .collect();
    let options = crabpot::Options {
        packages: names
            .into_iter()
            .map(|name| crabpot::Package {
                name,
                ..crabpot::Package::default()
            })
            .collect(),
        exists: None,
        ..options(case)
    };
    (out, options)
}

fn packaged_compile(case: &str) -> Result<Vec<crabpot::Compiled>, Vec<String>> {
    let (owned, options) = packaged(case);
    let pairs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    crabpot::compile_modules(&pairs, &options)
}

/// `require` of a mapped package: its `exports` with the require conditions (an `import` of it
/// takes the import conditions), a `*` subpath pattern, a subpath of a package without `exports`
/// as a file, `main` as a file and as a directory, a `"main": false` (ignored: `index.js`), and a
/// directory's own package.json `main` (`require('./lib')`, `require('./')` of a package root).
#[test]
fn r3_requires_resolve_as_node_resolves_them() {
    packaged_answers_as_node("r3_closure");
}

/// One module instance for a package an `import` and a `require` both load (its state shared,
/// `===` the same object), and an ES package's default export beside a CommonJS one.
#[test]
fn r3_a_package_loads_once_for_import_and_require() {
    packaged_answers_as_node("r3_instances");
}

/// `require` of a `.json` file stays refused (the subset compiles no JSON module).
#[test]
fn r3_a_json_require_stays_refused() {
    refused(
        "r3_json",
        "r3_json/use.cjs:2:14: unsupported global require: require",
    );
}

/// J105-MOX (MOR B2): Node's resolver, branch by branch (each probe's Node answer is in its
/// `probe.node.txt`): the `node-addons` default condition; a directory `main` that leaves the
/// directory (`path.resolve`, not `index.js`).
#[test]
fn r3_node_addons_condition_and_a_main_outside_its_directory() {
    packaged_answers_as_node("r3_r02_node_addons");
    packaged_answers_as_node("r3_r11_rel_dir_main");
}

/// J105-MOX (MOR B2, m2): where Node's resolver throws, the require is refused with Node's reason
/// and error code: a `null` condition stops the search (no fall-through to `default`); a target
/// without `./`; `exports` mixing subpath and condition keys; a `null` pattern and an unexported
/// subpath of a sugar `exports`.
#[test]
fn r3_where_node_throws_the_require_is_refused_with_its_code() {
    let cases = [
        (
            "r3_r01_null_condition",
            "unsupported global require (pk: pk's \"exports\" defines no main export for these conditions (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)): require",
        ),
        (
            "r3_r10_cond_bad_target",
            "unsupported global require (pk: an invalid \"exports\" target \"lib.js\" (Node: ERR_INVALID_PACKAGE_TARGET)): require",
        ),
        (
            "r3_r12_mixed_keys",
            "unsupported global require (pk: pk's \"exports\" mixes keys that start with '.' and keys that do not (Node: ERR_INVALID_PACKAGE_CONFIG)): require",
        ),
        (
            "r3_r04b_pattern_null",
            "unsupported global require (pk/private/p: a subpath pk's \"exports\" does not export (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)): require",
        ),
        (
            "r3_r08b_sugar_sub",
            "unsupported global require (pk/other.js: a subpath pk's \"exports\" does not export (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)): require",
        ),
    ];
    for (case, expected) in cases {
        let node = node(case);
        assert!(
            node.starts_with("THROW Error: "),
            "{case}: Node threw: {node}"
        );
        match packaged_compile(case) {
            Ok(_) => panic!("{case}: compiled; Node throws {node}"),
            Err(lines) => assert!(
                lines.iter().any(|l| l.ends_with(expected)),
                "{case}: expected {expected:?} in\n  {}",
                lines.join("\n  ")
            ),
        }
    }
}

fn packaged_answers_as_node(case: &str) {
    let modules =
        packaged_compile(case).unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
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
    for module in &modules {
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
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap(), node(case), "{case}");
}

/// A subpath the package's `exports` does not list (Node: ERR_PACKAGE_PATH_NOT_EXPORTED) is
/// refused, from a `require` and from an `import`.
#[test]
fn r3_a_subpath_not_exported_is_refused() {
    let Err(lines) = packaged_compile("r3_not_exported") else {
        panic!("r3_not_exported compiled");
    };
    for expected in [
        // J105-MOX (MOR m2): the refusal names Node's reason and error code.
        "r3_not_exported/use.cjs:2:11: unsupported global require (alpha/req.js: a subpath alpha's \"exports\" does not export (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)): require",
        "r3_not_exported/main.mjs:2:8: unsupported import of default from alpha/main.js (alpha/main.js: a subpath alpha's \"exports\" does not export (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)): m",
    ] {
        assert!(
            lines.iter().any(|l| l == expected),
            "{expected:?} in\n  {}",
            lines.join("\n  ")
        );
    }
}

/// J105-FMX (merge of main 3264386 into FM): `this` in a sloppy function is its receiver when the
/// call passes an object (`o.g()`, `g.call({...})`); called without one, Node gives `globalThis`
/// (or a boxed primitive), which the subset does not model, so it stops loudly
/// (function-model.md 4.2). Before, FM's strict `this` answered `undefined` there (FM4 probes
/// p31, p32, p36: SILENT).
#[test]
fn fmx_sloppy_this_needs_an_object_receiver() {
    answers_as_node("fmx_sloppy_this_object");
    let got = run("fmx_sloppy_this_plain");
    assert!(
        got.contains("crabpot: `this` of a sloppy-mode function called without an object receiver"),
        "{got}"
    );
}

//! J105-G1A: the compiler gaps that kept the case programs of three corpus packages refused
//! (a class declared in a function, a call of a function value with properties at another arity,
//! a named ES import of a CommonJS module). Each case is a directory of `tests/fixtures/g1a/`
//! compiled together in the package layout (the directory is the package root), and
//! `main.probe()` printed. `probe.node.txt` is what Node v26.13.0 printed for the same files
//! (`node.sh` in `J105-G1A-scripts/`: `import('./main.*')`, then `probe()`; a throw as
//! `THROW <name>: <first line of its message>`). A case Node answers but the subset refuses is
//! pinned by its refusal sentence.
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/g1a")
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
    let dir = std::env::temp_dir().join(format!("crabpot-g1a-{case}-{}", std::process::id()));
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

/// Node answers, the compiled program stops loudly with `expected` (never a wrong answer).
fn loud(case: &str, expected: &str) {
    let got = run(case);
    assert_ne!(got, node(case), "{case}");
    assert!(
        got.starts_with("THROW ") && got.contains(expected),
        "{case}: {got}"
    );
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

// ---- row 3: a named ES import of a CommonJS module (Node's CommonJS export lexer names)

#[test]
fn cjs01_exports_dot_names() {
    answers_as_node("cjs01_dot");
}

#[test]
fn cjs02_exports_bracket_names_and_a_string_import_name() {
    answers_as_node("cjs02_bracket");
}

#[test]
fn cjs03_module_exports_dot_names() {
    answers_as_node("cjs03_module_dot");
}

/// The lexer looks at one character after `exports.b`: `==` counts, and `b` is `undefined`.
#[test]
fn cjs04_a_comparison_is_found_as_a_name() {
    answers_as_node("cjs04_compare_quirk");
}

#[test]
fn cjs05_an_object_literal_up_to_its_first_other_property() {
    answers_as_node("cjs05_literal");
}

/// `{ a: x.y, b }`: the lexer stops after `a`, so `b` is Node's SyntaxError.
#[test]
fn cjs06_a_name_after_the_literal_stops_is_refused() {
    assert!(
        node("cjs06_literal_stop").starts_with("THROW SyntaxError: Named export 'b' not found")
    );
    refused(
        "cjs06_literal_stop",
        "Node's CommonJS export lexer does not find that name, and Node throws SyntaxError: Named export 'b' not found",
    );
}

#[test]
fn cjs07_define_property_value_and_es_module_flag() {
    answers_as_node("cjs07_define_value");
}

/// The getter runs once, when the snapshot is made.
#[test]
fn cjs08_a_getter_export_is_read_once() {
    answers_as_node("cjs08_getter_once");
}

/// A getter that throws leaves the name `undefined` (Node's wrapper catches it).
#[test]
fn cjs09_a_throwing_getter_reads_undefined() {
    answers_as_node("cjs09_getter_throws");
}

/// A name the lexer finds that `module.exports` does not hold is `undefined`.
#[test]
fn cjs10_a_found_name_never_written_is_undefined() {
    answers_as_node("cjs10_absent");
}

/// A later write to `exports.x` is not seen by the named import.
#[test]
fn cjs11_a_later_write_is_not_seen() {
    answers_as_node("cjs11_later_write");
}

/// The snapshot is made when the first ES import of the module evaluates (here a default import
/// in another module), before that module's body writes `y`.
#[test]
fn cjs12_the_snapshot_is_taken_at_the_first_es_import() {
    answers_as_node("cjs12_sibling_write");
}

#[test]
fn cjs13_a_reexport_adds_its_names() {
    answers_as_node("cjs13_reexport");
}

#[test]
fn cjs14_a_reexport_chain() {
    answers_as_node("cjs14_reexport_chain");
}

#[test]
fn cjs15_a_spread_require_reexport() {
    answers_as_node("cjs15_spread_require");
}

/// A later `module.exports =` forgets the re-exports before it.
#[test]
fn cjs16_a_later_module_exports_forgets_the_reexport() {
    assert!(
        node("cjs16_reexport_reset").starts_with("THROW SyntaxError: Named export 'zz' not found")
    );
    refused(
        "cjs16_reexport_reset",
        "import of zz from the CommonJS module ./m.cjs: Node's CommonJS export lexer does not find that name",
    );
}

#[test]
fn cjs17_the_module_exports_name_is_the_default() {
    answers_as_node("cjs17_module_exports_name");
}

#[test]
fn cjs18_names_of_a_function_module_exports() {
    answers_as_node("cjs18_function_exports");
}

#[test]
fn cjs19_a_name_not_found_is_refused() {
    assert!(
        node("cjs19_not_found").starts_with("THROW SyntaxError: Named export 'nope' not found")
    );
    refused(
        "cjs19_not_found",
        "import of nope from the CommonJS module ./m.cjs: Node's CommonJS export lexer does not find that name",
    );
}

/// TypeScript's `__exportStar` re-export is a lexer form the port does not take: Node answers,
/// the import is refused loudly (never a silent `undefined`).
#[test]
fn cjs20_a_lexer_form_not_ported_is_refused() {
    assert_eq!(node("cjs20_ts_export_star"), "1\n");
    // J105-G1X (G1R m2): the refusal names the form, not Node's SyntaxError (Node finds the name).
    refused(
        "cjs20_ts_export_star",
        "import of zz from the CommonJS module ./m.cjs: TypeScript's __exportStar(require(...), exports) is a re-export form the subset does not port",
    );
}

/// J105-G1X (G1R m2): Babel's `Object.keys(_n).forEach(...)` re-export loop, a lexer form the port
/// does not take either: Node finds `b`, the import is refused naming the form.
#[test]
fn cjs28_babel_reexport_loop_is_refused() {
    assert_eq!(node("cjs28_babel_reexport_loop"), "bee\n");
    refused(
        "cjs28_babel_reexport_loop",
        "import of b from the CommonJS module ./m.cjs: Babel's Object.keys(_m).forEach(...) re-export loop is a re-export form the subset does not port",
    );
}

/// A regular expression after `)`: a character lexer may read the file otherwise, so the names
/// are not trusted.
#[test]
fn cjs21_a_doubtful_regex_refuses_named_imports() {
    assert_eq!(node("cjs21_regex_doubt"), "true\n");
    refused(
        "cjs21_regex_doubt",
        "whose export names Node's CommonJS lexer may read otherwise",
    );
}

/// Two ES importers share one snapshot.
#[test]
fn cjs22_two_importers_share_the_snapshot() {
    answers_as_node("cjs22_two_importers");
}

#[test]
fn cjs23_a_write_in_a_function_is_found() {
    answers_as_node("cjs23_nested_write");
}

#[test]
fn cjs24_a_keyword_name_and_an_exports_default() {
    answers_as_node("cjs24_keyword_name");
}

/// `export { x } from './m.cjs'` in an ES module: not compiled (a re-export of a CommonJS name),
/// refused loudly where Node answers.
#[test]
fn cjs25_an_es_reexport_of_a_commonjs_name_is_refused() {
    assert_eq!(node("cjs25_reexport_from_esm"), "ex\n");
    refused(
        "cjs25_reexport_from_esm",
        "unsupported re-export of x from ./m.cjs, which that module does not export",
    );
}

/// `export * from './m.cjs'`: refused loudly where Node answers.
#[test]
fn cjs26_an_export_star_of_commonjs_is_refused() {
    assert_eq!(node("cjs26_export_star"), "ex\n");
    refused(
        "cjs26_export_star",
        "unsupported import of x from ./mid.mjs, which that module does not export",
    );
}

/// `module.exports = null` with a name found: Node's wrapper throws its TypeError.
#[test]
fn cjs27_null_module_exports_throws_as_node() {
    answers_as_node("cjs27_null_exports");
}

// ---- row 2: a call of a function value with properties at another arity than its declaration

#[test]
fn fn01_missing_destructured() {
    answers_as_node("fn01_missing_destructured");
}

#[test]
fn fn02_extra_args() {
    answers_as_node("fn02_extra_args");
}

#[test]
fn fn03_through_variable() {
    answers_as_node("fn03_through_variable");
}

#[test]
fn fn04_through_call() {
    answers_as_node("fn04_through_call");
}

#[test]
fn fn05_missing_pattern_no_default() {
    answers_as_node("fn05_missing_pattern_no_default");
}

#[test]
fn fn06_plain_object_method() {
    answers_as_node("fn06_plain_object_method");
}

/// `tool.slice()` with no argument fits the Array row, which stops loudly on a function at run
/// time (the 4-argument call is the property's, row 2).
#[test]
fn fn07_rest_param() {
    loud(
        "fn07_rest_param",
        "crabpot: .slice() on function is outside the subset",
    );
}

#[test]
fn fn08_this_property() {
    answers_as_node("fn08_this_property");
}

/// One argument fits RegExp's `test` row: a function receiver stops loudly at run time.
#[test]
fn fn09_fits_row() {
    loud(
        "fn09_fits_row",
        "crabpot: .test() on function is outside the subset",
    );
}

#[test]
fn fn10_local_let() {
    answers_as_node("fn10_local_let");
}

/// A RegExp nothing proves, called with an extra argument: the property path reads the builtin
/// method as a value, which stops loudly (Node ignores the extra argument).
#[test]
fn fn11_regex_extra_args() {
    // J105-G1X (G1R m1): a regex at run time runs `test` with the argument it reads
    // (`_js_member_extra`); it stopped loudly before.
    answers_as_node("fn11_regex_extra_args");
}

/// A proven string's `split` with an extra argument: still refused.
#[test]
fn fn12_string_extra_args() {
    assert_eq!(node("fn12_string_extra_args"), "a,b\n");
    refused(
        "fn12_string_extra_args",
        "unsupported argument count for .split",
    );
}

#[test]
fn fn13_fits_row_chain() {
    answers_as_node("fn13_fits_row_chain");
}

// ---- row 1: a class declared in a function

#[test]
fn cls01_default_param() {
    answers_as_node("cls01_default_param");
}

#[test]
fn cls02_capture_mutated_let() {
    answers_as_node("cls02_capture_mutated_let");
}

#[test]
fn cls03_distinct_per_call() {
    answers_as_node("cls03_distinct_per_call");
}

#[test]
fn cls04_loop_per_iteration() {
    answers_as_node("cls04_loop_per_iteration");
}

#[test]
fn cls05_shadow_module_class() {
    answers_as_node("cls05_shadow_module_class");
}

#[test]
fn cls06_by_value() {
    answers_as_node("cls06_by_value");
}

#[test]
fn cls07_extends_local() {
    answers_as_node("cls07_extends_local");
}

#[test]
fn cls08_static_and_accessors() {
    answers_as_node("cls08_static_and_accessors");
}

#[test]
fn cls09_class_expression() {
    answers_as_node("cls09_class_expression");
}

#[test]
fn cls10_name_and_string() {
    answers_as_node("cls10_name_and_string");
}

/// A method writing a binding of the enclosing function would need `nonlocal`: refused (LOUD).
#[test]
fn cls11_write_outer() {
    assert_eq!(node("cls11_write_outer"), "2\n");
    refused(
        "cls11_write_outer",
        "assignment to `total` from a method of the function-local class Adder",
    );
}

#[test]
fn cls12_closure_in_method() {
    answers_as_node("cls12_closure_in_method");
}

#[test]
fn cls13_returned_used_outside() {
    answers_as_node("cls13_returned_used_outside");
}

/// A function reading the class before its declaration runs (Node's TDZ ReferenceError):
/// refused, as for any block-scoped binding.
#[test]
fn cls14_use_before_declaration() {
    assert_eq!(
        node("cls14_use_before_declaration"),
        "ReferenceError true\n"
    );
    refused(
        "cls14_use_before_declaration",
        "function declaration used before a binding it reads is initialized (Late)",
    );
}

#[test]
fn cls15_nested_block() {
    answers_as_node("cls15_nested_block");
}

#[test]
fn cls16_loop_counter() {
    answers_as_node("cls16_loop_counter");
}

#[test]
fn cls17_loop_let_assigned_after() {
    answers_as_node("cls17_loop_let_assigned_after");
}

#[test]
fn cls18_for_head_let() {
    answers_as_node("cls18_for_head_let");
}

#[test]
fn cls19_in_arrow() {
    answers_as_node("cls19_in_arrow");
}

#[test]
fn cls20_same_name_two_functions() {
    answers_as_node("cls20_same_name_two_functions");
}

#[test]
fn cls21_static_method_this() {
    answers_as_node("cls21_static_method_this");
}

#[test]
fn cls22_in_class_method() {
    answers_as_node("cls22_in_class_method");
}

#[test]
fn cls23_dequal_shape() {
    answers_as_node("cls23_dequal_shape");
}

#[test]
fn cls24_in_generator() {
    answers_as_node("cls24_in_generator");
}

#[test]
fn cls25_in_async() {
    answers_as_node("cls25_in_async");
}

/// `new C()` in the class's temporal dead zone, in the same block: Node's ReferenceError, caught.
/// Python's unbound local is no error a JS `catch` takes (`_js_catch` re-raises it), so the
/// program stops loudly, as for a function-local `const` read in its dead zone.
#[test]
fn cls26_new_before_declaration() {
    loud("cls26_new_before_declaration", "UnboundLocalError");
}

#[test]
fn cls27_extra_and_missing_args() {
    answers_as_node("cls27_extra_and_missing_args");
}

#[test]
fn cls28_typed_twin() {
    answers_as_node("cls28_typed_twin");
}

#[test]
fn cls29_arrow_class_this() {
    answers_as_node("cls29_arrow_class_this");
}

// ---- J105-G1X (G1R B1): a closure that names a function-local class reaches the class of its
// own loop iteration and of its own block (Node's answer), never the last one made.

#[test]
fn cls30_loop_closure_names_class() {
    answers_as_node("cls30_loop_closure_names_class");
}

#[test]
fn cls31_loop_closure_reads_class() {
    answers_as_node("cls31_loop_closure_reads_class");
}

#[test]
fn cls32_loop_closure_static_call() {
    answers_as_node("cls32_loop_closure_static_call");
}

#[test]
fn cls33_sibling_blocks_new() {
    answers_as_node("cls33_sibling_blocks_new");
}

#[test]
fn cls34_sibling_blocks_static() {
    answers_as_node("cls34_sibling_blocks_static");
}

#[test]
fn cls35_nested_loops() {
    answers_as_node("cls35_nested_loops");
}

/// A loop class that names itself (no other binding of its loop): made by its maker, so each
/// instance's method answers its own iteration's class.
#[test]
fn cls36_loop_class_names_itself() {
    answers_as_node("cls36_loop_class_names_itself");
}

/// A closure made before the class declaration it names, in the same iteration: Python cannot
/// bind that iteration's class there, so it is refused at compile time (never the previous one).
#[test]
fn cls37_loop_closure_before_class() {
    refused(
        "cls37_loop_closure_before_class",
        "it reads `K` before its declaration is complete",
    );
}

// ---- J105-G1X (G1R m1): a call with more arguments than any builtin row of its name takes, on a
// receiver nothing proves, runs the builtin's method on a builtin value (with the arguments it
// reads: JS ignores the rest) and the property's value on anything else.

#[test]
fn fn14_unproven_string_extra() {
    answers_as_node("fn14_unproven_string_extra");
}

#[test]
fn fn15_unproven_regex_extra() {
    answers_as_node("fn15_unproven_regex_extra");
}

#[test]
fn fn16_unproven_number_extra() {
    answers_as_node("fn16_unproven_number_extra");
}

#[test]
fn fn17_unproven_map_extra() {
    answers_as_node("fn17_unproven_map_extra");
}

/// Every argument is evaluated, in order, before the builtin drops the extra ones.
#[test]
fn fn18_extra_args_side_effects() {
    answers_as_node("fn18_extra_args_side_effects");
}

#[test]
fn fn19_plain_object_own_extra() {
    answers_as_node("fn19_plain_object_own_extra");
}

/// J105-G1X (G1A report, core item 1): the runtime's per-class name cache (`_js_class_names`)
/// keeps at most 512 entries of classes made in a function, so 10,000 calls leave at most 512
/// entries and 512 live classes (at 9319c5da: 20,000 entries, 10,000 classes kept alive); the
/// answer is Node's.
#[test]
fn cls38_class_per_call_cache_is_bounded() {
    let case = "cls38_class_per_call_cache";
    let modules = compile(case).unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-g1a-{case}-{}", std::process::id()));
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
    let check = "import gc\nimport pkg.main as M, pkg._crabpot_runtime as R\nprint(M.probe())\ngc.collect()\n\
                 print(len(R._JS_CLASS_NAMES), sum(1 for o in gc.get_objects() if isinstance(o, type) and o.__name__ in ('K', '_K')))";
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", check])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let (answer, counts) = text.split_once('\n').unwrap();
    assert_eq!(format!("{answer}\n"), node(case));
    let counts: Vec<usize> = counts
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    assert!(
        counts.len() == 2 && counts.iter().all(|n| *n <= 512),
        "cache entries, live classes: {counts:?}"
    );
}

//! J105-FM2: functions as values without `this` (FM1's spec, `docs/compiler/function-model.md`).
//! Each probe under `tests/fixtures/fm2/` answers as Node v26.13.0 does: the `.node.txt` beside it
//! was recorded once by running Node on the fixture as written, and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("fixtures/fm2/", $name))
    };
}

/// Runs `probe` of the one-module fixture `src` (saved as `src/<name>.<ext>`) and compares it with
/// Node's `node`.
fn agrees(name: &str, ext: &str, src: &str, node: &str) {
    let path = format!("src/{name}.{ext}");
    match b3_support::try_run_entry(&format!("fm2-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
        Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
    }
}

/// Row 1 (FM1 spec 5.2, probe p03; loud): `function after(x, y = 1, z)` was Python that does not
/// parse (`parameter without a default follows parameter with a default`), and (CM1's arity
/// finding) a JavaScript function, method or constructor called with fewer arguments than it
/// declares raised Python's `missing 1 required positional argument`, or with more `takes 2
/// positional arguments but 3 were given`, where JS reads `undefined` and ignores the extra one.
#[test]
fn a_javascript_function_takes_any_argument_count() {
    agrees(
        "arity_js",
        "mjs",
        fixture!("arity_js.mjs"),
        fixture!("arity_js.node.txt"),
    );
}

/// Row 1 (CM1's arity finding, semver's `createToken` and `new SemVer(v)` shape; loud): in
/// TypeScript, an unannotated parameter is one a call may leave out, and a direct call of a
/// function with an annotated one passes `_JS_UNDEFINED` for a missing argument and evaluates
/// (then drops) an extra one.
#[test]
fn a_typescript_call_with_fewer_arguments_reads_undefined() {
    agrees(
        "arity_ts",
        "ts",
        fixture!("arity_ts.ts"),
        fixture!("arity_ts.node.txt"),
    );
}
